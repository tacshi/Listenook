//! Forced alignment: word- and character-level timestamps.

use crate::audio;
use crate::config::*;
use crate::context::QwenCtx;
use crate::decoder::{self, tok_embed_bf16_to_f32};
use crate::kernels;
use crate::tokenizer::QwenTokenizer;

use std::time::Instant;

// The forced aligner was trained on audio immediately followed by timestamped words.
// A transcription chat template shifts the predicted times by several 80 ms bins.
const AUDIO_START: i32 = 151669;
const AUDIO_END: i32 = 151670;

/// A single word (or character for CJK) with its aligned time span.
///
/// * `text`     – the word or character this entry covers.
/// * `start_ms` – start time in milliseconds from the beginning of the audio.
/// * `end_ms`   – end time in milliseconds.
#[derive(Debug, Clone)]
pub struct AlignResult {
    pub text: String,
    pub start_ms: f32,
    pub end_ms: f32,
}

fn get_time_ms() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(Instant::now);
    start.elapsed().as_secs_f64() * 1000.0
}

fn elapsed_ms(t0: f64) -> f64 {
    get_time_ms() - t0
}

/// Split text into words based on language.
/// English/space-delimited: split on whitespace.
/// CJK (Chinese, Japanese, Korean, Cantonese): character-level split.
fn split_words(text: &str, language: &str) -> Vec<String> {
    let is_cjk = matches!(language, "Chinese" | "Japanese" | "Korean" | "Cantonese");

    if is_cjk {
        // Character-level split (each Unicode character is a "word")
        text.chars().filter(|c| !c.is_whitespace()).map(|c| c.to_string()).collect()
    } else {
        // Space-delimited split
        text.split_whitespace().map(|s| s.to_string()).collect()
    }
}

/// Return the original words and their spoken token IDs, each followed by two timestamps.
fn encode_timestamp(text: &str, language: &str, tokenizer: &QwenTokenizer) -> Option<(Vec<String>, Vec<i32>)> {
    let mut words = Vec::new();
    let mut token_ids = Vec::new();
    for word in split_words(text, language) {
        // Keep the original surface form for mapping back to the transcript.
        let spoken: String = word.chars().filter(|c| c.is_alphanumeric() || *c == '\'').collect();
        if !spoken.chars().any(char::is_alphanumeric) {
            continue;
        }
        let ids = tokenizer.encode(&spoken)?;
        if ids.is_empty() {
            return None;
        }
        words.push(word);
        token_ids.extend(ids);
        token_ids.extend([TOKEN_TIMESTAMP, TOKEN_TIMESTAMP]);
    }
    (!words.is_empty()).then_some((words, token_ids))
}

/// Find the longest increasing subsequence indices.
fn longest_increasing_subsequence(vals: &[f32]) -> Vec<usize> {
    let n = vals.len();
    if n == 0 {
        return Vec::new();
    }

    // dp[i] = length of LIS ending at i
    let mut dp = vec![1usize; n];
    let mut prev = vec![usize::MAX; n];

    for i in 1..n {
        for j in 0..i {
            if vals[j] <= vals[i] && dp[j] + 1 > dp[i] {
                dp[i] = dp[j] + 1;
                prev[i] = j;
            }
        }
    }

    // Find the end of the longest sequence
    let mut best_len = 0;
    let mut best_end = 0;
    for (i, &dp_val) in dp.iter().enumerate().take(n) {
        if dp_val > best_len {
            best_len = dp_val;
            best_end = i;
        }
    }

    // Trace back
    let mut lis_indices = Vec::with_capacity(best_len);
    let mut idx = best_end;
    loop {
        lis_indices.push(idx);
        if prev[idx] == usize::MAX {
            break;
        }
        idx = prev[idx];
    }
    lis_indices.reverse();
    lis_indices
}

/// Fix anomalous timestamps using LIS + interpolation.
fn fix_timestamps(timestamps: &mut [f32]) {
    if timestamps.len() <= 1 {
        return;
    }

    let lis_indices = longest_increasing_subsequence(timestamps);
    if lis_indices.len() == timestamps.len() {
        return; // Already monotonically increasing
    }

    // Mark which indices are in the LIS (normal)
    let n = timestamps.len();
    let mut is_normal = vec![false; n];
    for &idx in &lis_indices {
        is_normal[idx] = true;
    }

    // Fix anomalous regions
    let mut i = 0;
    while i < n {
        if is_normal[i] {
            i += 1;
            continue;
        }

        // Find the extent of this anomalous block
        let block_start = i;
        while i < n && !is_normal[i] {
            i += 1;
        }
        let block_end = i; // exclusive
        let block_len = block_end - block_start;

        // Get boundary values
        let left_val = if block_start > 0 { timestamps[block_start - 1] } else { 0.0 };
        let right_val = if block_end < n { timestamps[block_end] } else { left_val + block_len as f32 * 80.0 };

        if block_len <= 2 {
            // Small block: fill with nearest normal value
            let fill = if block_start > 0 { left_val } else { right_val };
            for ts in timestamps.iter_mut().take(block_end).skip(block_start) {
                *ts = fill;
            }
        } else {
            // Larger block: linearly interpolate
            for j in 0..block_len {
                let t = (j + 1) as f32 / (block_len + 1) as f32;
                timestamps[block_start + j] = left_val + t * (right_val - left_val);
            }
        }
    }
}

/// Perform forced alignment on audio samples with a known transcript.
///
/// Requires a ForcedAligner model (one where `config.classify_num > 0`).
/// Returns `None` if the model is not an aligner, the text is empty, or
/// encoding fails.
///
/// `language` controls how `text` is split into units: for CJK languages
/// (`"Chinese"`, `"Japanese"`, `"Korean"`, `"Cantonese"`) each character
/// becomes a separate entry; for all other languages the text is split on
/// whitespace.
///
/// The returned vector has one [`AlignResult`] per word/character with
/// monotonically non-decreasing timestamps (anomalies are corrected via
/// LIS + interpolation).
pub fn forced_align(ctx: &mut QwenCtx, samples: &[f32], text: &str, language: &str) -> Option<Vec<AlignResult>> {
    let cfg = &ctx.config.clone();
    let dim = cfg.dec_hidden;
    let seg_time = cfg.timestamp_segment_time;

    if !cfg.is_aligner() {
        eprintln!("align: model is not a forced aligner (classify_num=0)");
        return None;
    }

    // Shared tokenizer parsed once at model load (was re-parsed per call,
    // i.e. per aligned segment in `transcribe_full`).
    let tokenizer = ctx.model.tokenizer.clone()?;

    ctx.reset_perf();
    ctx.perf_audio_ms = 1000.0 * samples.len() as f64 / SAMPLE_RATE as f64;

    let seg_t0 = get_time_ms();

    // Step 1: Tokenize text with timestamp interleaving
    let (words, text_tokens) = encode_timestamp(text, language, &tokenizer)?;

    if kernels::verbose() >= 2 {
        eprintln!("  Align: {} words, {} text tokens", words.len(), text_tokens.len());
    }

    // Step 2: Mel spectrogram + encoder
    let t0 = get_time_ms();
    let (mel, mel_frames) = audio::mel_spectrogram(samples)?;
    let mel_ms = elapsed_ms(t0);

    let t0 = get_time_ms();
    let (enc_output, enc_seq_len) = ctx.model.encoder.forward(cfg, &mel, mel_frames, Some(&mut ctx.enc_bufs))?;
    let enc_ms = elapsed_ms(t0);

    if kernels::verbose() >= 2 {
        eprintln!(
            "  Mel: {} frames ({:.0} ms), Encoder: {} tokens ({:.0} ms)",
            mel_frames, mel_ms, enc_seq_len, enc_ms
        );
    }

    // Step 3: <|audio_start|> [encoder output] <|audio_end|> word <timestamp> <timestamp> ...
    let text_off = enc_seq_len + 2;
    let total_seq = text_off + text_tokens.len();
    let mut input_embeds = vec![0.0f32; total_seq * dim];
    let tok_emb = ctx.model.decoder.tok_embeddings_bf16;
    input_embeds[dim..(enc_seq_len + 1) * dim].copy_from_slice(&enc_output[..enc_seq_len * dim]);
    let mut embed = |pos: usize, token: i32| unsafe {
        tok_embed_bf16_to_f32(&mut input_embeds[pos * dim..(pos + 1) * dim], tok_emb, token, dim);
    };
    embed(0, AUDIO_START);
    embed(enc_seq_len + 1, AUDIO_END);
    for (i, &tok) in text_tokens.iter().enumerate() {
        embed(text_off + i, tok);
    }

    // Step 4: Single prefill pass → logits for all positions
    let t0 = get_time_ms();
    ctx.kv_cache.len = 0;

    let logits = decoder::decoder_prefill_logits(
        &ctx.model.decoder,
        cfg,
        &mut ctx.kv_cache,
        &mut ctx.rope_cache,
        &mut ctx.dec_bufs,
        &input_embeds,
        total_seq,
    );
    let prefill_ms = elapsed_ms(t0);

    if kernels::verbose() >= 2 {
        eprintln!("  Prefill: {} tokens ({:.0} ms)", total_seq, prefill_ms);
    }

    // Step 5: Extract timestamps from <timestamp> positions
    let out_dim = cfg.lm_head_dim();
    let mut raw_timestamps: Vec<f32> = Vec::new();

    for (i, &tok) in text_tokens.iter().enumerate() {
        if tok == TOKEN_TIMESTAMP {
            let pos = text_off + i;
            let logit_row = &logits[pos * out_dim..(pos + 1) * out_dim];
            // Argmax
            let mut best_idx = 0;
            let mut best_val = logit_row[0];
            for (j, &val) in logit_row.iter().enumerate().take(out_dim).skip(1) {
                if val > best_val {
                    best_val = val;
                    best_idx = j;
                }
            }
            raw_timestamps.push(best_idx as f32 * seg_time);
        }
    }

    // Step 6: Fix timestamps (LIS + interpolation)
    fix_timestamps(&mut raw_timestamps);

    // Step 7: Pair consecutive timestamps into (start, end) per word
    // Each word has 2 timestamps: start, end
    let mut results = Vec::with_capacity(words.len());
    for (i, word) in words.iter().enumerate() {
        let start_ms = raw_timestamps.get(i * 2).copied().unwrap_or(0.0);
        let end_ms = raw_timestamps.get(i * 2 + 1).copied().unwrap_or(start_ms);
        results.push(AlignResult { text: word.clone(), start_ms, end_ms });
    }

    ctx.perf_total_ms += elapsed_ms(seg_t0);
    ctx.perf_encode_ms += mel_ms + enc_ms;
    ctx.perf_decode_ms += prefill_ms;

    Some(results)
}
