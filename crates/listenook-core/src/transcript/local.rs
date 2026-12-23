use serde_json::Value;

use crate::models::{Document, Segment, Speaker, Token, now_iso};
use crate::playback::{FRAME_MS, Loudness};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelFile {
    pub path: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub repository: &'static str,
    pub revision: &'static str,
    pub files: &'static [ModelFile],
}

impl Model {
    pub fn size(&self) -> u64 {
        self.files.iter().map(|file| file.size).sum()
    }

    pub fn url(&self, file: &ModelFile) -> String {
        format!("https://huggingface.co/{}/resolve/{}/{}?download=true", self.repository, self.revision, file.path)
    }
}

const fn f(path: &'static str, size: u64, sha256: &'static str) -> ModelFile {
    ModelFile { path, size, sha256 }
}

pub const MOSS: Model = Model {
    id: "moss-transcribe-diarize-0.9b-coreml-int8",
    name: "MOSS transcription",
    repository: "aufklarer/MOSS-Transcribe-Diarize-0.9B-CoreML-INT8",
    revision: "1cd68cfc84a26f0df95ba0868982d2c185839b62",
    files: &[
        f("config.json", 844, "0bedeebf2874b14940d6182a149c3e106adad1198450eeae8c55a44150c73c42"),
        f(
            "audio_encoder.mlmodelc/metadata.json",
            1841,
            "a7c3fe71682a3aafc0d282bc71824092bde4d69b81f400bc8c16b9c3a556c21a",
        ),
        f(
            "audio_encoder.mlmodelc/model.mil",
            272486,
            "468f9ba7bf4530320144c1acfd4c64985539660f6273dc2f276129a24d2ed614",
        ),
        f(
            "audio_encoder.mlmodelc/coremldata.bin",
            329,
            "d866c92c5fa0f42e78c34e94da40fea00c5daa9b93e0d012795c0eb35d5bc04e",
        ),
        f(
            "audio_encoder.mlmodelc/weights/weight.bin",
            624952768,
            "44ec78b8f543db6ef3facafeb044e443e7c449f3a84f803944c2e8bcd43b4c89",
        ),
        f("decoder/config.json", 1261, "4043dff653976e44fad480de5f92c9b16c519e2560e092d310d4f0010c8d94ff"),
        f(
            "decoder/decoder.mlmodelc/metadata.json",
            39418,
            "e632a67e70f4b674510f80d5a6fdf718ea9ffd33149e816128ebb887d0824b9e",
        ),
        f(
            "decoder/decoder.mlmodelc/model.mil",
            751282,
            "e00406cefded8c35715a2d19e0e0b910b4d3b285a67805c94a362ce5c0d3b8f7",
        ),
        f(
            "decoder/decoder.mlmodelc/coremldata.bin",
            2154,
            "3a746712824b2ea02a0978681098d28008aa4fd4784f554941752d7c21c63342",
        ),
        f(
            "decoder/decoder.mlmodelc/weights/weight.bin",
            633713600,
            "d1d9b4e9879b7971034bbf7ea4d6d8c6cd5078c0acf87928dd079aab6bcce140",
        ),
        f("processor_config.json", 292, "a978c2dd54a65b576c3dae4b654fe9bcbac1184c6db2df0afb2c90fcdc872ae7"),
        f("preprocessor_config.json", 315, "ba2e601484abc80f4cded977f9a4fd4a53175b7d35c2f2511f0cfc3a32ad2499"),
        f("generation_config.json", 107, "e53a4b3ce4f944230cf1ca8fed0c42f4ff0d8c1443eaf98b5315d987334dd9e4"),
        f("tokenizer.json", 11423222, "bcf03774334462d6e34b5005cb11120a62275f146ee2953e68731ecdbce84fbb"),
        f("tokenizer_config.json", 503, "61d04c96104177240688396655ae3f7cf38ce2ea036db867a1d2b6883e27c3d5"),
    ],
};

pub const QWEN3: Model = Model {
    id: "qwen3-asr-0.6b",
    name: "Qwen3 ASR 0.6B",
    repository: "Qwen/Qwen3-ASR-0.6B",
    revision: "5eb144179a02acc5e5ba31e748d22b0cf3e303b0",
    files: &[
        f("config.json", 6193, "76d3ae4601ce939830b2517f4a6cadb86cc51316c3900af6b020b051c21a478c"),
        f("generation_config.json", 142, "1da527824d81e07118facff437e03f2e24a23311e3bdeb2368973fe77e5f275c"),
        f("merges.txt", 1671853, "8831e4f1a044471340f7c0a83d7bd71306a5b867e95fd870f74d0c5308a904d5"),
        f("model.safetensors", 1876091704, "79d6cbd4c98c7bbffe9db2edac07f56cd6637d0d5944b27f6c2b8353840323ea"),
        f("preprocessor_config.json", 330, "45e120a4eda2c20c5d7f2ea9354e63536bf35e27aa573fb7cdf78017b378770d"),
        f("tokenizer_config.json", 12487, "4942d005604266809309cabc9f4e9cb89ce855d59b14681fdc0e1cc62ea26c4c"),
        f("vocab.json", 2776833, "ca10d7e9fb3ed18575dd1e277a2579c16d108e32f27439684afa0e10b1440910"),
    ],
};

pub const QWEN3_LARGE: Model = Model {
    id: "qwen3-asr-1.7b",
    name: "Qwen3 ASR 1.7B",
    repository: "Qwen/Qwen3-ASR-1.7B",
    revision: "7278e1e70fe206f11671096ffdd38061171dd6e5",
    files: &[
        f("config.json", 6194, "2e74a751548b8ad7d7526d29365ad8144c345d8b412b1152d25dc6698452712f"),
        f("generation_config.json", 142, "1da527824d81e07118facff437e03f2e24a23311e3bdeb2368973fe77e5f275c"),
        f("merges.txt", 1671853, "8831e4f1a044471340f7c0a83d7bd71306a5b867e95fd870f74d0c5308a904d5"),
        f(
            "model-00001-of-00002.safetensors",
            4220320824,
            "a4cd1f1a04d90b757dc7f7dd26254e69a013b19e80efe590a83c6a3bde8608d6",
        ),
        f(
            "model-00002-of-00002.safetensors",
            478200688,
            "6e0b9d9e09e2e0238e7ef3cc8a484ab387e91b90f1900bedf88bc92d7929ccfc",
        ),
        f("model.safetensors.index.json", 64821, "f994739fe38e5210b9e3e8ce6c6307315e2ceac3cb630e7b7414d69dce520f60"),
        f("preprocessor_config.json", 330, "45e120a4eda2c20c5d7f2ea9354e63536bf35e27aa573fb7cdf78017b378770d"),
        f("tokenizer_config.json", 12487, "4942d005604266809309cabc9f4e9cb89ce855d59b14681fdc0e1cc62ea26c4c"),
        f("vocab.json", 2776833, "ca10d7e9fb3ed18575dd1e277a2579c16d108e32f27439684afa0e10b1440910"),
    ],
};

pub const ALIGNER: Model = Model {
    id: "qwen3-forced-aligner-0.6b",
    name: "Qwen3 word alignment",
    repository: "Qwen/Qwen3-ForcedAligner-0.6B",
    revision: "c7cbfc2048c462b0d63a45797104fc9db3ad62b7",
    files: &[
        f("config.json", 5982, "d616c65d46c4b90bdc651b0a0963ea932732241140f337f9bb6b0335a9c8ef09"),
        f("generation_config.json", 115, "948d089b23bca1d214e768d59c4438365665f52ec6d33678f4062206b3fbbb8c"),
        f("merges.txt", 1671853, "8831e4f1a044471340f7c0a83d7bd71306a5b867e95fd870f74d0c5308a904d5"),
        f("model.safetensors", 1835544544, "47831d0e82f96b20e9034dba01a075ee06436654719f6a68289e49f1b65ce0e7"),
        f("preprocessor_config.json", 330, "45e120a4eda2c20c5d7f2ea9354e63536bf35e27aa573fb7cdf78017b378770d"),
        f("tokenizer_config.json", 12666, "3ab80063f8511deb9566e6ad438d17b7a6277fcffd52d92854112f19d36bd81c"),
        f("vocab.json", 2776833, "ca10d7e9fb3ed18575dd1e277a2579c16d108e32f27439684afa0e10b1440910"),
    ],
};

pub const MODELS: &[Model] = &[MOSS, QWEN3, QWEN3_LARGE, ALIGNER];

pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|model| model.id == id)
}

fn int(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))
}

pub fn moss_document(result: &Value, duration_ms: i64) -> Document {
    let mut segments = Vec::new();
    let mut speakers: Vec<Speaker> = Vec::new();
    for entry in result.get("segments").and_then(Value::as_array).into_iter().flatten() {
        let text = entry.get("text").and_then(Value::as_str).unwrap_or("").trim();
        let (Some(start), Some(end)) = (int(entry, "start_ms"), int(entry, "end_ms")) else {
            continue;
        };
        let start = start.clamp(0, duration_ms.max(0));
        let end = if duration_ms > 0 { end.clamp(start, duration_ms.max(start)) } else { end };
        if text.is_empty() || end <= start {
            continue;
        }
        let speaker =
            entry.get("speaker").and_then(Value::as_str).map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty());
        if let Some(id) = &speaker
            && !speakers.iter().any(|known| &known.id == id)
        {
            speakers.push(Speaker { id: id.clone(), name: format!("Speaker {}", speakers.len() + 1) });
        }
        segments.push(Segment {
            id: format!("moss-{}", segments.len()),
            start_ms: start,
            end_ms: end,
            text: text.to_owned(),
            speaker,
            ..Segment::default()
        });
    }
    if segments.is_empty()
        && let Some(text) = result.get("text").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty())
    {
        segments.push(Segment {
            id: "moss-0".into(),
            end_ms: duration_ms,
            text: text.to_owned(),
            ..Segment::default()
        });
    }
    Document { tokens: Vec::new(), segments, speakers, updated_at: now_iso() }
}

pub const LANGUAGES: &[(&str, &str)] = &[
    ("Chinese", "zh"),
    ("English", "en"),
    ("Cantonese", "yue"),
    ("Arabic", "ar"),
    ("German", "de"),
    ("French", "fr"),
    ("Spanish", "es"),
    ("Portuguese", "pt"),
    ("Indonesian", "id"),
    ("Italian", "it"),
    ("Korean", "ko"),
    ("Russian", "ru"),
    ("Thai", "th"),
    ("Vietnamese", "vi"),
    ("Japanese", "ja"),
    ("Turkish", "tr"),
    ("Hindi", "hi"),
    ("Malay", "ms"),
    ("Dutch", "nl"),
    ("Swedish", "sv"),
    ("Danish", "da"),
    ("Finnish", "fi"),
    ("Polish", "pl"),
    ("Czech", "cs"),
    ("Filipino", "fil"),
    ("Persian", "fa"),
    ("Greek", "el"),
    ("Romanian", "ro"),
    ("Hungarian", "hu"),
    ("Macedonian", "mk"),
];

pub fn language_name(hint: &str) -> Option<&'static str> {
    let code = hint.split(['-', '_']).next().unwrap_or("").to_lowercase();
    LANGUAGES.iter().find(|(_, known)| *known == code).map(|(name, _)| *name)
}

pub fn known_language(name: &str) -> Option<&'static str> {
    LANGUAGES.iter().find(|(known, _)| known.eq_ignore_ascii_case(name)).map(|(known, _)| *known)
}

pub fn guess_language(text: &str) -> &'static str {
    let has = |from: u32, to: u32| text.chars().any(|c| (from..=to).contains(&(c as u32)));
    if has(0x3040, 0x30FF) {
        "Japanese"
    } else if has(0xAC00, 0xD7AF) {
        "Korean"
    } else if has(0x3400, 0x9FFF) {
        "Chinese"
    } else {
        "English"
    }
}

/// Whether `text` can be what a recording said in one of `hints` says, going by the script it is
/// written in, so that subtitles translating a recording (Chinese ones over English speech) are
/// not timed against its sound. Scripts tell apart only Chinese, Japanese, Korean and the rest,
/// and Chinese characters are written in Japanese too. With no hint known, it can.
pub fn may_be_said_in(text: &str, hints: &[String]) -> bool {
    let said: Vec<&str> = hints.iter().filter_map(|hint| language_name(hint)).collect();
    let written = guess_language(text);
    said.is_empty()
        || said.iter().any(|said| match written {
            "Chinese" => matches!(*said, "Chinese" | "Cantonese" | "Japanese"),
            "Japanese" | "Korean" => *said == written,
            _ => !matches!(*said, "Chinese" | "Cantonese" | "Japanese" | "Korean"),
        })
}

pub fn language_for(hints: &[String], text: &str) -> &'static str {
    let hinted: Vec<&'static str> = hints.iter().filter_map(|hint| language_name(hint)).collect();
    let guess = guess_language(text);
    let spaced = |name: &str| !matches!(name, "Chinese" | "Cantonese" | "Japanese" | "Korean");
    match hinted.as_slice() {
        [] => guess,
        [only] => only,
        many if many.contains(&guess) => guess,
        many => many.iter().find(|name| spaced(name) == spaced(guess)).unwrap_or(&many[0]),
    }
}

pub fn cut_points(samples: &[i16], rate: usize, piece_seconds: usize, search_seconds: usize) -> Vec<usize> {
    let (piece, search, frame) = (piece_seconds * rate, search_seconds * rate, (rate / 10).max(1));
    let mut cuts = Vec::new();
    let mut at = 0;
    while samples.len() - at > piece {
        let (from, to) = (at + piece - search, at + piece);
        let energy = |start: usize| -> u64 {
            samples[start..(start + frame).min(to)].iter().map(|s| u64::from(s.unsigned_abs()).pow(2)).sum()
        };
        let quietest = (from..to).step_by(frame).min_by_key(|start| energy(*start)).unwrap_or(to);
        at = (quietest + frame / 2).min(to);
        cuts.push(at);
    }
    cuts.push(samples.len());
    cuts
}

#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub text: String,
    pub start_ms: i64,
    pub end_ms: i64,
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        current.push(c);
        if matches!(c, '.' | '?' | '!' | '…' | '。' | '？' | '！') {
            while let Some(close) = chars.next_if(|next| matches!(next, '"' | '”' | '’' | '」' | '』' | ')' | '）'))
            {
                current.push(close);
            }
        }
        let next_breaks = chars.peek().is_none_or(|next| next.is_whitespace());
        let length = current.chars().map(|c| if is_cjk(c) { 3 } else { 1 }).sum::<usize>();
        let ends = match c {
            '。' | '？' | '！' => true,
            '.' => next_breaks && !super::parser::ends_in_abbreviation(&current),
            '?' | '!' | '…' => next_breaks,
            '，' | '、' | '；' => length > 120,
            ',' | ';' => next_breaks && length > 120,
            _ => false,
        };
        if ends {
            let sentence = current.trim();
            if !sentence.is_empty() {
                out.push(sentence.to_owned());
            }
            current.clear();
        }
    }
    let rest = current.trim();
    if !rest.is_empty() {
        match out.last_mut() {
            Some(last) if !rest.chars().any(char::is_alphanumeric) => last.push_str(rest),
            _ => out.push(rest.to_owned()),
        }
    }
    out
}

pub fn distribute(words: &[Word], texts: &[&str]) -> Vec<Vec<Word>> {
    let mut out = vec![Vec::new(); texts.len()];
    let (mut text, mut at) = (0, 0);
    for word in words {
        let needle = word.text.trim();
        if needle.is_empty() {
            continue;
        }
        let found = (text..texts.len()).find_map(|index| {
            let from = if index == text { at } else { 0 };
            texts[index][from..].find(needle).map(|offset| (index, from + offset + needle.len()))
        });
        if let Some((index, end)) = found {
            (text, at) = (index, end);
            out[index].push(word.clone());
        }
    }
    out
}

fn word_token(segment: &Segment, text: String, start_ms: i64, end_ms: i64) -> Token {
    Token {
        text,
        start_ms,
        end_ms,
        segment_id: Some(segment.id.clone()),
        speaker: segment.speaker.clone(),
        language: segment.language.clone(),
        ..Token::default()
    }
}

pub fn word_tokens(segment: &Segment, words: &[Word]) -> Vec<Token> {
    let mut times: Vec<_> = words.iter().map(|w| (w, w.start_ms, w.end_ms)).collect();
    if !fit_word_times(&mut times, segment.start_ms, segment.end_ms) {
        return Vec::new();
    }
    times.into_iter().map(|(word, start, end)| word_token(segment, word.text.clone(), start, end)).collect()
}

/// Once a Qwen transcript has been aligned, its sentence boundaries follow the words.
/// For authored subtitles and other providers the original cues remain authoritative.
pub fn take_aligned(document: &mut Document, aligned: Vec<Token>, qwen: bool) {
    let mut bounds = std::collections::HashMap::new();
    for token in &aligned {
        if let Some(id) = token.segment_id.as_deref() {
            let span = bounds.entry(id).or_insert((token.start_ms, token.end_ms));
            span.0 = span.0.min(token.start_ms);
            span.1 = span.1.max(token.end_ms);
        }
    }
    if qwen {
        for segment in &mut document.segments {
            if let Some(&range) = bounds.get(segment.id.as_str()) {
                (segment.start_ms, segment.end_ms) = range;
            }
        }
    }
    document.tokens.retain(|token| token.segment_id.as_deref().is_none_or(|id| !bounds.contains_key(id)));
    document.tokens.extend(aligned);
    document.tokens.sort_by_key(|token| token.start_ms);
}

/// Fit consecutive aligned sentences together so an inaccurate old cue cannot
/// clip a new onset. A skipped sentence limits the available space on either side.
pub fn qwen_tokens(
    document: &Document,
    mut by_id: std::collections::HashMap<&str, Vec<Word>>,
    duration_ms: i64,
) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut run = Vec::new();
    let mut floor = 0;
    for segment in &document.segments {
        if let Some(words) = by_id.remove(segment.id.as_str()).filter(|words| !words.is_empty()) {
            for word in words {
                run.push(((segment, word.text), word.start_ms, word.end_ms));
            }
        } else {
            append_qwen_run(&mut tokens, &mut run, floor, segment.start_ms.min(duration_ms));
            floor = floor.max(segment.end_ms);
        }
    }
    append_qwen_run(&mut tokens, &mut run, floor, duration_ms);
    tokens
}

fn append_qwen_run(tokens: &mut Vec<Token>, run: &mut Vec<((&Segment, String), i64, i64)>, start: i64, end: i64) {
    if fit_word_times(run, start, end) {
        tokens.extend(run.drain(..).map(|((segment, text), start, end)| word_token(segment, text, start, end)));
    } else {
        run.clear();
    }
}

pub fn timed_sentences(text: &str, words: &[Word], end_ms: i64, first_index: usize) -> (Vec<Segment>, Vec<Token>) {
    let texts = sentences(text);
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let per = distribute(words, &refs);
    let mut pieces: Vec<(String, Vec<Word>)> = Vec::new();
    let mut waiting = String::new();
    for (text, words) in texts.iter().zip(per) {
        if words.is_empty() {
            match pieces.last_mut() {
                Some((before, _)) => *before = format!("{before} {text}"),
                None => waiting = format!("{waiting}{text} "),
            }
        } else {
            pieces.push((format!("{waiting}{text}"), words));
            waiting.clear();
        }
    }
    // A model can assign the same timestamp to two sentence starts. Share the
    // available interval instead of emitting overlapping one-millisecond cues.
    if pieces.is_empty() || end_ms <= 0 {
        return (Vec::new(), Vec::new());
    }
    let mut starts: Vec<_> = pieces.iter().map(|(_, words)| words[0].start_ms).collect();
    let floor = starts[0].clamp(0, end_ms);
    if end_ms - floor < starts.len() as i64 {
        return (Vec::new(), Vec::new());
    }
    fit_starts(&mut starts, floor, end_ms);
    let (mut segments, mut tokens) = (Vec::new(), Vec::new());
    for (index, (text, words)) in pieces.iter().enumerate() {
        let start = starts[index];
        let next = starts.get(index + 1).copied().unwrap_or(end_ms);
        let last = &words[words.len() - 1];
        let end = if last.end_ms > last.start_ms { last.end_ms } else { last.start_ms.saturating_add(600) };
        let segment = Segment {
            id: format!("qwen3-{}", first_index + segments.len()),
            start_ms: start,
            end_ms: sentence_end(start, end, next, words.len()),
            text: text.clone(),
            ..Segment::default()
        };
        tokens.extend(word_tokens(&segment, words));
        segments.push(segment);
    }
    (segments, tokens)
}

pub const WINDOW_MAX_MS: i64 = 29_000;
pub const WINDOW_PADDING_MS: i64 = 250;
const MIN_TOKEN_MS: i64 = 40;

fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF)
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c as u32, 0x00C0..=0x024F | 0x0300..=0x036F | 0x0400..=0x052F)
        || c == '\''
        || c == '\u{2019}'
}

pub fn units(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut run = String::new();
    let mut run_digits = false;
    for c in text.chars() {
        if is_word(c) {
            if !run.is_empty() && c.is_ascii_digit() != run_digits && (c.is_ascii_digit() || run_digits) {
                out.push(std::mem::take(&mut run));
            }
            run_digits = c.is_ascii_digit();
            run.push(c);
            continue;
        }
        if !run.is_empty() {
            out.push(std::mem::take(&mut run));
        }
        if is_cjk(c) {
            out.push(c.to_string());
        }
    }
    if !run.is_empty() {
        out.push(run);
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlignSegment {
    pub id: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub units: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub id: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub segments: Vec<AlignSegment>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AlignmentPlan {
    pub windows: Vec<Window>,
    pub too_long: usize,
}

fn prompt_tokens(first_start: i64, last_end: i64, segments: &[AlignSegment]) -> i64 {
    let padded = last_end - first_start + 2 * WINDOW_PADDING_MS;
    let units: i64 = segments
        .iter()
        .flat_map(|segment| &segment.units)
        .map(|unit| {
            let runes = unit.chars().count() as i64;
            2 + if runes <= 1 { 1 } else { ((runes + 2) / 3).max(1) }
        })
        .sum();
    15 + (padded * 13 + 999) / 1000 + units
}

pub fn plan(document: &Document) -> AlignmentPlan {
    let mut plan = AlignmentPlan::default();
    let mut eligible: Vec<AlignSegment> = Vec::new();
    for segment in &document.segments {
        let units = units(&segment.text);
        if segment.end_ms - segment.start_ms > WINDOW_MAX_MS {
            plan.too_long += 1;
        } else if !units.is_empty() && segment.end_ms > segment.start_ms {
            eligible.push(AlignSegment {
                id: segment.id.clone(),
                start_ms: segment.start_ms,
                end_ms: segment.end_ms,
                units,
            });
        }
    }
    eligible.sort_by_key(|segment| (segment.start_ms, segment.end_ms));
    let overlaps = |index: usize| {
        let me = &eligible[index];
        eligible.iter().enumerate().any(|(other, s)| other != index && s.start_ms < me.end_ms && me.start_ms < s.end_ms)
    };
    let alone: Vec<bool> = (0..eligible.len()).map(overlaps).collect();
    let mut groups: Vec<Vec<AlignSegment>> = Vec::new();
    for (index, segment) in eligible.iter().enumerate() {
        let joins = !alone[index]
            && index > 0
            && !alone[index - 1]
            && groups.last().is_some_and(|group| {
                let (first, last) = (&group[0], &group[group.len() - 1]);
                let mut with = group.clone();
                with.push(segment.clone());
                segment.start_ms - last.end_ms <= WINDOW_PADDING_MS
                    && segment.end_ms - first.start_ms <= WINDOW_MAX_MS
                    && prompt_tokens(first.start_ms, segment.end_ms, &with) <= 768 - 48
            });
        if joins {
            groups.last_mut().expect("joins needs a group").push(segment.clone());
        } else {
            groups.push(vec![segment.clone()]);
        }
    }
    plan.windows = groups
        .into_iter()
        .enumerate()
        .map(|(index, segments)| Window {
            id: format!("window-{index}"),
            start_ms: (segments[0].start_ms - WINDOW_PADDING_MS).max(0),
            end_ms: segments[segments.len() - 1].end_ms + WINDOW_PADDING_MS,
            segments,
        })
        .collect();
    plan
}

/// A collapsed ASR sentence may use free time before its neighbour, never the neighbour's audio.
fn sentence_end(start: i64, end: i64, next: i64, count: usize) -> i64 {
    end.max(start.saturating_add(count as i64 * MIN_TOKEN_MS)).min(next)
}

/// Give previously collapsed Qwen sentences space only in the unoccupied interval
/// before the next sentence. Authored subtitle cue boundaries stay authoritative.
pub fn repair_qwen_bounds(segments: &mut [Segment], duration_ms: i64) {
    for i in 0..segments.len() {
        let limit = segments.get(i + 1).map_or(duration_ms, |s| s.start_ms.min(duration_ms));
        let s = &mut segments[i];
        if s.end_ms <= limit && limit > s.start_ms {
            s.end_ms = sentence_end(s.start_ms, s.end_ms, limit, units(&s.text).len().max(1));
        }
    }
}

/// Reserve space for every remaining start, even in a cue too short for 40 ms each.
fn fit_starts(starts: &mut [i64], start: i64, end: i64) -> i64 {
    let count = starts.len() as i64;
    let step = MIN_TOKEN_MS.min(end.saturating_sub(start) / count);
    let mut earliest = start;
    for (i, onset) in starts.iter_mut().enumerate() {
        let latest = end - (count - i as i64) * step;
        *onset = (*onset).clamp(earliest, latest);
        earliest = *onset + step;
    }
    step
}

/// Make room for tied or inverted words without moving valid boundaries into pauses.
/// Return false when the sentence only has room for sentence-level timing.
pub fn fit_word_times<S>(times: &mut [(S, i64, i64)], start: i64, end: i64) -> bool {
    if times.is_empty() || end.saturating_sub(start) < times.len() as i64 {
        return false;
    }
    if times[0].1 >= start
        && times.last().is_some_and(|t| t.2 <= end)
        && times.iter().all(|(_, onset, stop)| onset < stop)
        && times.windows(2).all(|pair| pair[0].2 <= pair[1].1)
    {
        return true;
    }
    let mut starts: Vec<_> = times.iter().map(|t| t.1).collect();
    let step = fit_starts(&mut starts, start, end);
    starts.push(end);
    for ((_, onset, stop), pair) in times.iter_mut().zip(starts.windows(2)) {
        *onset = pair[0];
        *stop = if *stop <= *onset { *onset + step } else { (*stop).min(pair[1]) };
    }
    true
}

/// Older transcripts stretched neighbouring words across a pause. Only trim quiet edges
/// when at least 120 ms of near silence is followed or preceded by sound in this word.
pub fn trim_silence(start: i64, end: i64, loudness: &Loudness) -> (i64, i64) {
    const QUIET: u8 = 20;
    const PAUSE_MS: i64 = 120;
    if start < 0 || end.saturating_sub(start) < PAUSE_MS {
        return (start, end);
    }
    let first = start / FRAME_MS;
    let last = (end - 1) / FRAME_MS;
    let Some(frames) = loudness.frames().get(first as usize..=last as usize) else {
        return (start, end);
    };
    let audible = |level: &u8| *level > QUIET;
    let Some(left) = frames.iter().position(audible) else {
        return (start, end);
    };
    let right = frames.iter().rposition(audible).unwrap_or(left);
    let from = (first + left as i64) * FRAME_MS;
    let to = (first + right as i64 + 1) * FRAME_MS;
    let onset = if from - start >= PAUSE_MS { from } else { start };
    let stop = if end - to >= PAUSE_MS { to } else { end };
    (onset, stop)
}

pub fn spans(text: &str, units: &[(String, i64, i64)]) -> Option<Vec<(String, i64, i64)>> {
    let mut at = 0;
    let mut out: Vec<(String, i64, i64)> = Vec::with_capacity(units.len());
    for (index, (unit, start, end)) in units.iter().enumerate() {
        let needle = unit.trim();
        let found = text[at..].find(needle)? + at;
        let stop = if index + 1 == units.len() { text.len() } else { found + needle.len() };
        out.push((text[at..stop].to_owned(), *start, *end));
        at = stop;
    }
    (!out.is_empty()).then_some(out)
}

pub fn whole_words(pieces: &[(String, i64, i64)]) -> Vec<(String, i64, i64)> {
    let mut words: Vec<(String, i64, i64)> = Vec::new();
    for (text, start, end) in pieces {
        let joins = words.last().is_some_and(|(before, ..)| {
            let glued = !text.starts_with(char::is_whitespace) && !before.ends_with(char::is_whitespace);
            let spaced = |c: Option<char>| c.is_some_and(|c| !is_cjk(c));
            let punctuation = !text.chars().any(|c| c.is_alphanumeric() || is_cjk(c));
            glued && (punctuation || (spaced(text.chars().next()) && spaced(before.chars().last())))
        });
        match words.last_mut() {
            Some((before, _, last_end)) if joins => {
                before.push_str(text);
                *last_end = (*last_end).max(*end);
            }
            _ => words.push((text.clone(), *start, *end)),
        }
    }
    words
}

pub fn retimed(text: &str, pieces: &[(String, i64, i64)]) -> Option<Vec<(String, i64, i64)>> {
    let fold = |c: char| c.to_lowercase().next().unwrap_or(c);
    let mut said: Vec<(char, i64, i64)> = Vec::new();
    for (piece, start, end) in pieces {
        let chars: Vec<char> = piece.chars().filter(|c| !c.is_whitespace()).collect();
        let span = (end - start).max(0);
        let count = chars.len() as i64;
        for (at, c) in chars.into_iter().enumerate() {
            let at = at as i64;
            said.push((fold(c), start + span * at / count, start + span * (at + 1) / count));
        }
    }
    let mut units: Vec<String> = Vec::new();
    let mut written: Vec<(char, usize)> = Vec::new();
    for c in text.chars() {
        let content = units.last().and_then(|unit| unit.chars().rev().find(|c| !c.is_whitespace()));
        if units.is_empty()
            || content.is_some_and(|last| c.is_whitespace() || is_cjk(c) || (is_cjk(last) && c.is_alphanumeric()))
        {
            units.push(String::new());
        }
        if let Some(unit) = units.last_mut() {
            unit.push(c);
        }
        if !c.is_whitespace() {
            written.push((fold(c), units.len() - 1));
        }
    }
    let (n, m) = (said.len(), written.len());
    if n == 0 || m == 0 || n * m > 4_000_000 {
        return None;
    }
    let mut table = vec![0_u16; (n + 1) * (m + 1)];
    let cell = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[cell(i, j)] = if said[i].0 == written[j].0 {
                table[cell(i + 1, j + 1)] + 1
            } else {
                table[cell(i + 1, j)].max(table[cell(i, j + 1)])
            };
        }
    }
    if (table[cell(0, 0)] as usize) * 2 < m {
        return None;
    }
    let mut times: Vec<Option<(i64, i64)>> = vec![None; units.len()];
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if said[i].0 == written[j].0 {
            let slot = &mut times[written[j].1];
            *slot =
                Some(slot.map_or((said[i].1, said[i].2), |(start, end)| (start.min(said[i].1), end.max(said[i].2))));
            i += 1;
            j += 1;
        } else if table[cell(i + 1, j)] >= table[cell(i, j + 1)] {
            i += 1;
        } else {
            j += 1;
        }
    }
    let first = said[0].1;
    let mut out: Vec<(String, i64, i64)> = Vec::with_capacity(units.len());
    for (at, unit) in units.into_iter().enumerate() {
        let after = out.last().map_or(first, |(_, _, end)| *end);
        let (start, end) = times[at].unwrap_or_else(|| {
            let next = times[at + 1..].iter().flatten().next().map_or(after, |(start, _)| *start).max(after);
            let waiting = times[at..].iter().take_while(|t| t.is_none()).count().max(1) as i64;
            (after, after + (next - after) / waiting)
        });
        let floor = out.last().map_or(start, |(_, start, _)| *start);
        out.push((unit, start.max(floor), end.max(start.max(floor))));
    }
    Some(out)
}

pub fn last_started<S>(words: &[(S, i64, i64)], position_ms: i64) -> Option<usize> {
    words.partition_point(|(_, start, _)| *start <= position_ms).checked_sub(1)
}

pub fn word_at<S>(words: &[(S, i64, i64)], position_ms: i64) -> Option<usize> {
    last_started(words, position_ms).filter(|&i| position_ms < words[i].2)
}

pub fn lead_and_word(text: &str) -> (&str, &str) {
    let at = text.find(|c: char| c.is_alphanumeric() || is_cjk(c)).unwrap_or(text.len());
    text.split_at(at)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_catalog_is_complete_and_urls_are_pinned() {
        assert_eq!(MODELS.len(), 4);
        assert_eq!(MOSS.size(), 1_271_160_422);
        assert_eq!(
            QWEN3.url(&QWEN3.files[0]),
            "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/5eb144179a02acc5e5ba31e748d22b0cf3e303b0/config.json?download=true"
        );
        assert!(MODELS.iter().flat_map(|m| m.files).all(|file| file.sha256.len() == 64));
        assert_eq!(model("qwen3-asr-1.7b").map(|m| m.name), Some("Qwen3 ASR 1.7B"));
    }

    #[test]
    fn moss_results_become_segments_with_speakers_in_order() {
        let result = json!({"segments": [
            {"start_ms": 100, "end_ms": 900, "text": " Hi. ", "speaker": "s02"},
            {"start_ms": 900, "end_ms": 99999, "text": "Yes.", "speaker": "S01"},
            {"start_ms": 5, "end_ms": 5, "text": "zero"},
        ]});
        let document = moss_document(&result, 2000);
        assert_eq!(document.segments.len(), 2);
        assert_eq!(document.segments[1].end_ms, 2000);
        assert_eq!(document.speaker_name(Some("S02")), "Speaker 1");
        assert_eq!(document.segments[0].id, "moss-0");
    }

    #[test]
    fn units_split_words_digits_and_cjk() {
        assert_eq!(units("Don’t stop, room42!"), ["Don’t", "stop", "room", "42"]);
        assert_eq!(units("你好 world"), ["你", "好", "world"]);
        assert!(units("…!").is_empty());
    }

    fn document() -> Document {
        let segment = |id: &str, start, end, text: &str| Segment {
            id: id.into(),
            start_ms: start,
            end_ms: end,
            text: text.into(),
            ..Segment::default()
        };
        Document {
            segments: vec![
                segment("a", 0, 1000, "Hello there"),
                segment("b", 1100, 2000, "friend"),
                segment("c", 9000, 50_000, "far too long"),
                segment("d", 60_000, 61_000, "later"),
            ],
            ..Document::default()
        }
    }

    #[test]
    fn close_sentences_share_a_window_and_long_ones_are_left_out() {
        let plan = plan(&document());
        assert_eq!(plan.too_long, 1);
        assert_eq!(plan.windows.len(), 2);
        assert_eq!(plan.windows[0].segments.len(), 2);
        assert_eq!((plan.windows[0].start_ms, plan.windows[0].end_ms), (0, 2250));
        assert_eq!(plan.windows[1].id, "window-1");
    }

    fn word(text: &str, start_ms: i64, end_ms: i64) -> Word {
        Word { text: text.into(), start_ms, end_ms }
    }

    #[test]
    fn text_is_cut_into_sentences() {
        assert_eq!(
            sentences("Hi there. It costs 3.5 dollars! Really?"),
            ["Hi there.", "It costs 3.5 dollars!", "Really?"]
        );
        assert_eq!(sentences("你好。今天天气不错！"), ["你好。", "今天天气不错！"]);
        assert_eq!(sentences("He said \"go.\" Then left"), ["He said \"go.\"", "Then left"]);
    }

    #[test]
    fn words_go_to_the_sentence_they_are_in() {
        let words = [word("Hi", 0, 200), word("there.", 200, 500), word("lost", 500, 600), word("Yes!", 900, 900)];
        let per = distribute(&words, &["Hi there.", "Yes!"]);
        assert_eq!(per[0].len(), 2);
        assert_eq!(per[1], [word("Yes!", 900, 900)]);
    }

    #[test]
    fn a_piece_becomes_timed_sentences() {
        let words =
            [word("Hi", 100, 300), word("there.", 300, 300), word("Yes", 2000, 2400), word("indeed.", 2400, 2900)];
        let (segments, tokens) = timed_sentences("Hi there. Yes indeed.", &words, 5000, 4);
        assert_eq!(segments.len(), 2);
        assert_eq!((segments[0].id.as_str(), segments[0].start_ms, segments[0].end_ms), ("qwen3-4", 100, 900));
        assert_eq!((segments[1].start_ms, segments[1].end_ms), (2000, 2900));
        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[1].segment_id.as_deref(), Some("qwen3-4"));
        assert!(tokens[1].end_ms > tokens[1].start_ms, "a word with no length gets some");
    }

    #[test]
    fn recordings_are_cut_where_they_are_quiet() {
        let mut samples = vec![1000_i16; 100];
        samples[70..80].fill(0);
        assert_eq!(cut_points(&samples, 10, 8, 4), [70, 100]);
        assert_eq!(cut_points(&samples[..50], 10, 8, 4), [50]);
    }

    #[test]
    fn hints_choose_the_language_words_are_split_by() {
        let hints = |codes: &[&str]| codes.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>();
        assert_eq!(language_for(&hints(&[]), "你好"), "Chinese");
        assert_eq!(language_for(&hints(&["fr"]), "你好"), "French");
        assert_eq!(language_for(&hints(&["de", "ja"]), "こんにちは"), "Japanese");
        assert_eq!(language_for(&hints(&["de", "yue"]), "Guten Tag"), "German");
        assert_eq!(language_for(&hints(&["de", "yue"]), "你好"), "Cantonese");
    }

    #[test]
    fn pieces_are_joined_into_whole_words() {
        let piece = |text: &str, start, end| (text.to_owned(), start, end);
        let pieces = [
            piece("As", 0, 100),
            piece(" like", 100, 300),
            piece(" a", 300, 350),
            piece(" rem", 400, 500),
            piece("inder", 500, 700),
            piece(".", 700, 720),
            piece(" I", 800, 850),
            piece("'ve", 850, 950),
        ];
        let words = whole_words(&pieces);
        let texts: Vec<&str> = words.iter().map(|word| word.0.as_str()).collect();
        assert_eq!(texts, ["As", " like", " a", " reminder.", " I've"]);
        assert_eq!((words[3].1, words[3].2), (400, 720));
        let chinese = whole_words(&[piece("你", 0, 100), piece("好", 100, 200), piece("。", 200, 210)]);
        assert_eq!(chinese.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ["你", "好。"]);
    }

    #[test]
    fn an_edited_sentence_keeps_its_word_timings() {
        let piece = |text: &str, start, end| (text.to_owned(), start, end);
        let pieces = [
            piece(" where", 0, 100),
            piece(" you", 100, 200),
            piece(" are", 200, 300),
            piece("right", 300, 400),
            piece(" now,", 400, 500),
            piece(" ok.", 500, 600),
        ];
        let split = retimed(" where you are right now, ok.", &pieces).unwrap();
        let texts: Vec<&str> = split.iter().map(|w| w.0.as_str()).collect();
        assert_eq!(texts, [" where", " you", " are", " right", " now,", " ok."]);
        assert_eq!((split[2].1, split[2].2), (200, 300));
        assert_eq!((split[3].1, split[3].2), (300, 400));
        assert_eq!(texts.concat(), " where you are right now, ok.");

        let glued = retimed("where youare right now, OK.", &pieces).unwrap();
        assert_eq!(
            glued.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(),
            ["where", " youare", " right", " now,", " OK."]
        );
        assert_eq!((glued[1].1, glued[1].2), (100, 300));

        let one = retimed("Areright", &[piece(" areright", 1000, 1800)]).unwrap();
        assert_eq!(one, [piece("Areright", 1000, 1800)]);
        let halves = retimed("are right", &[piece(" areright", 1000, 1800)]).unwrap();
        assert_eq!((halves[0].1, halves[1].1), (1000, 1300));

        let fixed = retimed(" where you were right now, ok.", &pieces).unwrap();
        assert!(fixed.windows(2).all(|w| w[0].1 <= w[1].1));
        assert_eq!(fixed[2].0, " were");

        assert_eq!(retimed("Something else entirely.", &pieces), None);
        let chinese =
            retimed("你好，世界。", &[piece("你", 0, 100), piece("好", 100, 200), piece("世界", 300, 500)]).unwrap();
        assert_eq!(chinese.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ["你", "好，", "世", "界。"]);
    }

    #[test]
    fn a_pause_keeps_the_caption_line_but_clears_the_word() {
        let word = |start| (String::new(), start, start + 50);
        let words = [word(100), word(300), word(300), word(900)];
        assert_eq!(word_at(&words, 50), None, "nothing is said yet");
        assert_eq!(word_at(&words, 100), Some(0));
        assert_eq!(word_at(&words, 150), None);
        assert_eq!(word_at(&words, 250), None);
        assert_eq!(last_started(&words, 250), Some(0));
        assert_eq!(word_at(&words, 300), Some(2));
        assert_eq!(word_at(&words, 5000), None);
        assert_eq!(lead_and_word(" \u{201c}Hello,"), (" \u{201c}", "Hello,"));
        assert_eq!(lead_and_word(" — "), (" — ", ""));
    }

    #[test]
    fn a_pause_belongs_to_neither_word_even_when_aligning_again() {
        let segment = Segment { start_ms: 100, end_ms: 2400, ..Segment::default() };
        let words = [word("Да", 200, 600), word("понятно", 1800, 2200)];
        let tokens = word_tokens(&segment, &words);
        assert_eq!((tokens[0].start_ms, tokens[0].end_ms), (200, 600));
        assert_eq!((tokens[1].start_ms, tokens[1].end_ms), (1800, 2200));
    }

    #[test]
    fn crowded_words_stay_inside_their_cue_or_keep_sentence_only_timing() {
        let mut segment = Segment { start_ms: 100, end_ms: 150, ..Segment::default() };
        let words = [word("a", 148, 160), word("b", 148, 148), word("c", 140, 140)];
        let tokens = word_tokens(&segment, &words);
        assert_eq!(tokens.len(), 3);
        assert!(tokens.iter().all(|t| 100 <= t.start_ms && t.start_ms < t.end_ms && t.end_ms <= 150));
        assert!(tokens.windows(2).all(|w| w[0].end_ms <= w[1].start_ms));
        segment.end_ms = 101;
        assert!(word_tokens(&segment, &words).is_empty());
    }

    #[test]
    fn old_words_cannot_spill_into_a_sentence_with_the_same_start() {
        let mut spans = [("Ну", 100, 140), (" да", 140, 180)];
        assert!(!fit_word_times(&mut spans, 100, 100));
        assert!(!fit_word_times(&mut spans, 100, 101));
        assert!(fit_word_times(&mut spans, 100, 150));
        assert_eq!(spans, [("Ну", 100, 125), (" да", 125, 150)]);
    }

    #[test]
    fn old_pauses_are_trimmed_only_where_the_audio_is_quiet() {
        let mut frames = vec![110; 240];
        frames[60..180].fill(0);
        let levels = Loudness::from_frames(frames);
        assert_eq!(trim_silence(200, 1200, &levels), (200, 600));
        assert_eq!(trim_silence(1200, 2200, &levels), (1800, 2200));
        assert_eq!(trim_silence(1750, 2000, &levels), (1750, 2000));
        assert_eq!(trim_silence(100, 5000, &levels), (100, 5000));
    }

    #[test]
    fn collapsed_sentences_use_only_available_space_and_keep_the_translation() {
        let words = [word("Да", 100, 100), word("Нет", 100, 300)];
        let (mut segments, tokens) = timed_sentences("Да. Нет.", &words, 300, 0);
        assert_eq!(segments.len(), 2);
        assert_eq!(tokens.len(), 2);
        assert!(segments[0].end_ms <= segments[1].start_ms);
        assert!(tokens.iter().all(|t| t.end_ms > t.start_ms));
        segments[0].end_ms = 101;
        segments[0].translated_text = Some("是".into());
        repair_qwen_bounds(&mut segments, 300);
        assert_eq!(segments[0].end_ms, 140);
        assert_eq!(segments[0].translated_text.as_deref(), Some("是"));
        assert_eq!(segments[1].start_ms, 140);
    }

    #[test]
    fn languages_are_named_and_guessed() {
        assert_eq!(language_name("en-US"), Some("English"));
        assert_eq!(language_name("xx"), None);
        assert_eq!(guess_language("こんにちは世界"), "Japanese");
        assert_eq!(guess_language("你好"), "Chinese");
    }

    #[test]
    fn spans_cover_the_whole_sentence() {
        let units = vec![("Hello".to_owned(), 0, 400), ("there".to_owned(), 400, 1000)];
        let spans = spans("Hello, there!", &units).unwrap();
        assert_eq!(spans[0].0, "Hello");
        assert_eq!(spans[1].0, ", there!");
        assert!(super::spans("Other text", &units).is_none());
    }

    #[test]
    fn subtitles_in_another_script_than_the_recording_are_not_said_in_it() {
        let hints = |codes: &[&str]| codes.iter().map(|code| code.to_string()).collect::<Vec<_>>();
        assert!(!may_be_said_in("但这些人中有多少是乘小船来的？", &hints(&["en"])));
        assert!(!may_be_said_in("But how many came by small boat?", &hints(&["zh"])));
        assert!(may_be_said_in("But how many came?", &hints(&["es"])), "both are written in Latin letters");
        assert!(may_be_said_in("東京に行きます", &hints(&["ja"])));
        assert!(may_be_said_in("東京", &hints(&["ja"])), "kanji alone are Japanese too");
        assert!(may_be_said_in("我们用了AI。", &hints(&["en", "zh"])));
        assert!(may_be_said_in("anything", &[]), "with no hint, any can be");
    }

    #[test]
    fn realignment_can_move_qwen_words_across_an_old_sentence_boundary() {
        let mut doc = document();
        doc.segments.truncate(2);
        doc.segments[1].translated_text = Some("朋友".into());
        let words =
            [("a", vec![word("Hello", 60, 300), word("there", 300, 680)]), ("b", vec![word("friend", 600, 1040)])];
        let tokens = qwen_tokens(&doc, words.into(), 2200);
        take_aligned(&mut doc, tokens, true);
        assert_eq!(doc.tokens.len(), 3);
        assert_eq!((doc.tokens[1].end_ms, doc.tokens[2].start_ms), (600, 600));
        assert_eq!((doc.segments[0].start_ms, doc.segments[0].end_ms), (60, 600));
        assert_eq!((doc.segments[1].start_ms, doc.segments[1].end_ms), (600, 1040));
        assert_eq!(doc.segments[1].translated_text.as_deref(), Some("朋友"));
        assert_eq!(doc.tokens[2].segment_id.as_deref(), Some("b"));
    }

    #[test]
    fn a_missing_alignment_protects_the_original_sentence_and_its_words() {
        let mut doc = document();
        doc.segments.truncate(3);
        let skipped = doc.segments[1].clone();
        let original = word_token(&skipped, "friend".into(), 1150, 1900);
        doc.tokens.push(original.clone());
        let words = [("a", vec![word("Hello", 300, 1200)]), ("b", vec![]), ("c", vec![word("far", 1920, 2400)])];
        let tokens = qwen_tokens(&doc, words.into(), 50_000);
        take_aligned(&mut doc, tokens, true);
        assert_eq!(doc.segments[1], skipped);
        assert_eq!(doc.tokens[1], original);
        assert_eq!(doc.tokens[0].end_ms, skipped.start_ms);
        assert_eq!(doc.tokens[2].start_ms, skipped.end_ms);
    }

    #[test]
    fn authored_cues_keep_their_boundaries_when_the_words_move() {
        let mut doc = document();
        let before = doc.segments.clone();
        let tokens = word_tokens(&doc.segments[1], &[word("friend", 600, 1650)]);
        take_aligned(&mut doc, tokens, false);
        assert_eq!(doc.segments, before);
        assert_eq!((doc.tokens[0].start_ms, doc.tokens[0].end_ms), (1100, 1650));
    }

    #[test]
    fn aligned_words_replace_only_the_sentences_they_time() {
        let word = |text: &str, start_ms, owner: &str| Token {
            text: text.into(),
            start_ms,
            end_ms: start_ms + 100,
            segment_id: Some(owner.into()),
            ..Token::default()
        };
        let mut document = Document {
            tokens: vec![word("a", 0, "s1"), word("b", 500, "s2"), word("c", 900, "s2")],
            ..Document::default()
        };
        take_aligned(&mut document, vec![word("A", 40, "s1")], false);
        let kept: Vec<(&str, i64)> = document.tokens.iter().map(|t| (t.text.as_str(), t.start_ms)).collect();
        assert_eq!(kept, [("A", 40), ("b", 500), ("c", 900)]);
    }
}
