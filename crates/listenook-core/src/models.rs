use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::playback::Loudness;

pub const MANIFEST_VERSION: u32 = 15;
pub const MAX_MEDIA_DURATION_MS: i64 = 300 * 60 * 1000;

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn iso_from_millis(milliseconds: i64) -> Option<String> {
    chrono::DateTime::from_timestamp_millis(milliseconds)
        .map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Micros, true))
}

macro_rules! named_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? } default $default:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn parse(text: &str) -> Self {
                match text { $($text => $name::$variant,)+ _ => $name::$default }
            }
        }

        impl Default for $name {
            fn default() -> Self { $name::$default }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = Value::deserialize(deserializer)?;
                Ok(value.as_str().map(Self::parse).unwrap_or_default())
            }
        }
    };
}

named_enum!(
    JobStatus {
        Pending = "pending", Probing = "probing", Ready = "ready", Downloading = "downloading",
        Converting = "converting", Uploading = "uploading", QueuedRemote = "queuedRemote",
        Processing = "processing", Fetching = "fetching", Aligning = "aligning",
        Completed = "completed", Empty = "empty", Failed = "failed", Cancelled = "cancelled",
        MissingSource = "missingSource", Paused = "paused",
    } default Pending
);

impl JobStatus {
    pub fn is_active(self) -> bool {
        use JobStatus::*;
        matches!(self, Probing | Downloading | Converting | Uploading | QueuedRemote | Processing | Fetching | Aligning)
    }

    pub fn is_terminal(self) -> bool {
        use JobStatus::*;
        matches!(self, Completed | Empty | Failed | Cancelled | MissingSource)
    }

    pub fn is_transcribable(self) -> bool {
        matches!(self, JobStatus::Ready | JobStatus::Paused)
    }

    pub fn is_retryable(self) -> bool {
        use JobStatus::*;
        matches!(self, Failed | Cancelled | MissingSource | Empty)
    }
}

named_enum!(CleanupState { None = "none", Pending = "pending", Complete = "complete" } default None);
named_enum!(JobSourceOrigin { Manual = "manual", MonitoredFolder = "monitoredFolder", Podcast = "podcast" } default Manual);
named_enum!(
    TranscriptionProvider {
        Soniox = "soniox", MossPro = "mossPro", MossLocal = "mossLocal", Qwen3Local = "qwen3Local",
    } default Soniox
);
named_enum!(
    TranscriptAcquisitionMode {
        Soniox = "soniox", MossPro = "mossPro", MossLocal = "mossLocal",
        PublisherCaptions = "publisherCaptions", Qwen3Local = "qwen3Local",
        ImportedSubtitles = "importedSubtitles",
    } default Soniox
);
named_enum!(
    TranslationStatus {
        Idle = "idle", Translating = "translating", Completed = "completed", Partial = "partial",
        Failed = "failed", Cancelled = "cancelled", Interrupted = "interrupted",
    } default Idle
);
named_enum!(
    AiGenerationStatus {
        Idle = "idle", Generating = "generating", Completed = "completed", Failed = "failed",
        Cancelled = "cancelled", Interrupted = "interrupted",
    } default Idle
);
named_enum!(
    AiBriefSection {
        Overview = "overview", Chapters = "chapters", KeyIdeas = "keyIdeas", Decisions = "decisions",
        ActionItems = "actionItems", OpenQuestions = "openQuestions", LanguageNotes = "languageNotes",
    } default Overview
);
named_enum!(
    AiInsightType {
        KeyIdea = "keyIdea", NotableMoment = "notableMoment", Decision = "decision",
        ActionItem = "actionItem", OpenQuestion = "openQuestion",
    } default KeyIdea
);
named_enum!(AiLanguageNoteKind { Vocabulary = "vocabulary", Expression = "expression", Grammar = "grammar" } default Vocabulary);
named_enum!(AiLearningLevel { Auto = "auto", Beginner = "beginner", Intermediate = "intermediate", Advanced = "advanced" } default Intermediate);
named_enum!(ThemeMode { System = "system", Light = "light", Dark = "dark" } default System);
named_enum!(LocaleMode { System = "system", English = "english", SimplifiedChinese = "simplifiedChinese" } default System);
named_enum!(ExportFormat { Txt = "txt", Markdown = "markdown", Srt = "srt", WebVtt = "webVtt" } default Txt);
named_enum!(
    ContentMode { Original = "original", Translated = "translated", Bilingual = "bilingual" } default Original
);
named_enum!(
    LlmProvider {
        Custom = "custom", ChatGpt = "chatGpt", OpenAi = "openAi", OpenRouter = "openRouter", DeepSeek = "deepSeek",
        Groq = "groq", NvidiaNim = "nvidiaNim", TogetherAi = "togetherAi", MistralAi = "mistralAi",
        LmStudio = "lmStudio", Ollama = "ollama", FireworksAi = "fireworksAi",
        Perplexity = "perplexity", VolcengineArk = "volcengineArk",
    } default Custom
);

impl LlmProvider {
    pub fn base_url(self) -> &'static str {
        match self {
            LlmProvider::Custom => "",
            LlmProvider::ChatGpt | LlmProvider::OpenAi => "https://api.openai.com/v1",
            LlmProvider::OpenRouter => "https://openrouter.ai/api/v1",
            LlmProvider::DeepSeek => "https://api.deepseek.com/v1",
            LlmProvider::Groq => "https://api.groq.com/openai/v1",
            LlmProvider::NvidiaNim => "https://integrate.api.nvidia.com/v1",
            LlmProvider::TogetherAi => "https://api.together.xyz/v1",
            LlmProvider::MistralAi => "https://api.mistral.ai/v1",
            LlmProvider::LmStudio => "http://localhost:1234/v1",
            LlmProvider::Ollama => "http://localhost:11434/v1",
            LlmProvider::FireworksAi => "https://api.fireworks.ai/inference/v1",
            LlmProvider::Perplexity => "https://api.perplexity.ai",
            LlmProvider::VolcengineArk => "https://ark.cn-beijing.volces.com/api/v3",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LlmProvider::Custom => "Custom",
            LlmProvider::ChatGpt => "ChatGPT Plus or Pro",
            LlmProvider::OpenAi => "OpenAI",
            LlmProvider::OpenRouter => "OpenRouter",
            LlmProvider::DeepSeek => "DeepSeek",
            LlmProvider::Groq => "Groq",
            LlmProvider::NvidiaNim => "NVIDIA NIM",
            LlmProvider::TogetherAi => "Together AI",
            LlmProvider::MistralAi => "Mistral AI",
            LlmProvider::LmStudio => "LM Studio",
            LlmProvider::Ollama => "Ollama",
            LlmProvider::FireworksAi => "Fireworks AI",
            LlmProvider::Perplexity => "Perplexity",
            LlmProvider::VolcengineArk => "Volcengine Ark",
        }
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn truthy() -> bool {
    true
}

fn loose_string<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::Null => None,
        Value::String(text) => Some(text),
        other => Some(other.to_string()),
    })
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Token {
    pub text: String,
    pub start_ms: i64,
    pub end_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "loose_string")]
    pub speaker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translation_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Segment {
    pub id: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "loose_string")]
    pub speaker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translated_text: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub preserve_boundary_before: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub highlights: Vec<Highlight>,
    /// Left out of playback and the transcript, as an ad is. The media keeps
    /// it: bringing it back undoes nothing but this.
    #[serde(skip_serializing_if = "is_false")]
    pub skipped: bool,
    /// Typed wrong at its first check in Type answer: to practice again until
    /// it is typed right at the first try. Kept with the recording, so it
    /// lasts and syncs.
    #[serde(skip_serializing_if = "is_false")]
    pub to_review: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Highlight {
    pub start: u32,
    pub end: u32,
}

impl Segment {
    pub fn has_translation(&self) -> bool {
        self.translated_text.as_deref().is_some_and(|t| !t.trim().is_empty())
    }

    pub fn content(&self, mode: ContentMode) -> String {
        let translated = self.translated_text.as_deref().map(str::trim).filter(|t| !t.is_empty());
        match (mode, translated) {
            (ContentMode::Translated, Some(translated)) => translated.to_owned(),
            (ContentMode::Bilingual, Some(translated)) => format!("{translated}\n{}", self.text),
            _ => self.text.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Speaker {
    #[serde(deserialize_with = "loose_id")]
    pub id: String,
    pub name: String,
}

fn loose_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(loose_string(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    pub tokens: Vec<Token>,
    pub segments: Vec<Segment>,
    pub speakers: Vec<Speaker>,
    pub updated_at: String,
}

impl Document {
    pub fn speaker_name(&self, id: Option<&str>) -> String {
        let Some(id) = id.filter(|id| !id.is_empty()) else {
            return String::new();
        };
        self.speakers
            .iter()
            .find(|speaker| speaker.id == id)
            .map(|speaker| speaker.name.clone())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("Speaker {id}"))
    }

    pub fn touch(&mut self) {
        self.updated_at = now_iso();
    }

    /// Where sentence `index` starts playing: in the pause before it when
    /// `loudness` shows one, else a little before its marked start, but not
    /// before the sentence ahead of it ends.
    pub fn play_start(&self, index: usize, loudness: Option<&Loudness>) -> Option<i64> {
        let segment = self.segments.get(index)?;
        let heard = loudness.and_then(|loudness| self.pause_before(index, loudness));
        let heard = heard.filter(|start| *start < segment.end_ms);
        Some(heard.unwrap_or_else(|| {
            let before = index.checked_sub(1).map_or(0, |before| self.segments[before].end_ms);
            (segment.start_ms - LEAD_IN_MS).max(before).max(0).min(segment.start_ms)
        }))
    }

    /// Where sentence `index` stops playing: in the pause after it when
    /// `loudness` shows one, else its marked end, or the next sentence's
    /// start where the two overlap.
    pub fn play_end(&self, index: usize, loudness: Option<&Loudness>) -> Option<i64> {
        let segment = self.segments.get(index)?;
        let heard = loudness.and_then(|loudness| self.pause_after(index, loudness));
        let heard = heard.filter(|end| *end > segment.start_ms);
        Some(heard.unwrap_or_else(|| {
            let next = self.segments.get(index + 1).map_or(i64::MAX, |next| next.start_ms);
            segment.end_ms.min(next).max(segment.start_ms)
        }))
    }

    // A dip in volume can fall inside a short word. If a sentence has a timed
    // word at its edge, keep that word in the sentence during playback and seeks.
    fn word_at_edge(&self, segment: &Segment, position_ms: i64) -> bool {
        let after = self.tokens.partition_point(|word| word.start_ms <= position_ms);
        self.tokens[..after].last().is_some_and(|word| {
            word.segment_id.as_deref() == Some(&segment.id)
                && word.end_ms > position_ms
                && word.translation_status.as_deref() != Some("translation")
        })
    }

    fn pause_at_boundary(&self, mut pause: i64, next: usize) -> i64 {
        if let Some(before) = next.checked_sub(1).and_then(|i| self.segments.get(i))
            && pause < before.end_ms
            && self.word_at_edge(before, before.end_ms - 1)
        {
            pause = before.end_ms;
        }
        if let Some(after) = self.segments.get(next)
            && pause > after.start_ms
            && self.word_at_edge(after, after.start_ms)
        {
            pause = after.start_ms;
        }
        pause
    }

    /// The pause where sentence `index` hands over to the next one. Sentences
    /// closer than [`PAUSE_REACH_MS`] share one; further apart, each looks on
    /// its own side of the middle.
    fn pause_after(&self, index: usize, loudness: &Loudness) -> Option<i64> {
        let end = self.segments.get(index)?.end_ms;
        let next_ms = self.segments.get(index + 1).map_or(i64::MAX, |next| next.start_ms);
        let to = match self.segments.get(index + 1) {
            Some(next) if next.start_ms - end <= PAUSE_REACH_MS => next.start_ms + PAUSE_INTO_NEXT_MS,
            Some(next) => (end + PAUSE_REACH_MS).min((end + next.start_ms) / 2),
            None => end + PAUSE_REACH_MS,
        };
        loudness
            .pause_between(end - PAUSE_BEFORE_END_MS, to, next_ms)
            .map(|pause| self.pause_at_boundary(pause, index + 1))
    }

    fn pause_before(&self, index: usize, loudness: &Loudness) -> Option<i64> {
        let start = self.segments.get(index)?.start_ms;
        let from = match index.checked_sub(1).map(|before| &self.segments[before]) {
            Some(before) if start - before.end_ms <= PAUSE_REACH_MS => return self.pause_after(index - 1, loudness),
            Some(before) => (start - PAUSE_REACH_MS).max((before.end_ms + start) / 2),
            None => start - PAUSE_REACH_MS,
        };
        loudness
            .pause_between(from.max(0), start + PAUSE_INTO_NEXT_MS, start)
            .map(|pause| self.pause_at_boundary(pause, index))
    }

    /// The first sentence at or after `index` that is not skipped.
    pub fn next_kept(&self, index: usize) -> Option<usize> {
        (index..self.segments.len()).find(|&at| !self.segments[at].skipped)
    }

    /// The first sentence to review ([`Segment::to_review`]) at or after
    /// `index`, else the first from the start; `None` when none is left.
    pub fn next_to_review(&self, index: usize) -> Option<usize> {
        let due = |at: &usize| !self.segments[*at].skipped && self.segments[*at].to_review;
        (index..self.segments.len()).find(due).or_else(|| (0..index.min(self.segments.len())).find(due))
    }

    /// How many sentences are left to review.
    pub fn left_to_review(&self) -> usize {
        self.segments.iter().filter(|segment| !segment.skipped && segment.to_review).count()
    }

    /// The last sentence at or before `index` that is not skipped.
    pub fn prev_kept(&self, index: usize) -> Option<usize> {
        let last = index.min(self.segments.len().checked_sub(1)?);
        (0..=last).rev().find(|&at| !self.segments[at].skipped)
    }

    /// Where to play on after sentence `index` when the one after it is
    /// skipped: the next sentence that is not, or `Some(None)` when none is.
    /// `None` when the next sentence is not skipped.
    pub fn after_skip(&self, index: usize) -> Option<Option<usize>> {
        if !self.segments.get(index + 1)?.skipped {
            return None;
        }
        Some(self.next_kept(index + 1))
    }

    /// Each stretch of skipped sentences, first and last index.
    pub fn skipped_runs(&self) -> Vec<(usize, usize)> {
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for (at, segment) in self.segments.iter().enumerate() {
            if !segment.skipped {
                continue;
            }
            match runs.last_mut() {
                Some(run) if run.1 + 1 == at => run.1 = at,
                _ => runs.push((at, at)),
            }
        }
        runs
    }

    /// The skipped run that sentence `index` is in.
    pub fn skipped_run(&self, index: usize) -> Option<(usize, usize)> {
        if !self.segments.get(index)?.skipped {
            return None;
        }
        let first = (0..index).rev().take_while(|&at| self.segments[at].skipped).last().unwrap_or(index);
        let last = (index + 1..self.segments.len()).take_while(|&at| self.segments[at].skipped).last().unwrap_or(index);
        Some((first, last))
    }

    /// How long sentences `first` through `last` take.
    pub fn span_ms(&self, first: usize, last: usize) -> i64 {
        match (self.segments.get(first), self.segments.get(last)) {
            (Some(first), Some(last)) => (last.end_ms - first.start_ms).max(0),
            _ => 0,
        }
    }

    pub fn segment_at(&self, position_ms: i64, loudness: Option<&Loudness>) -> Option<usize> {
        let after = self.segments.partition_point(|segment| segment.start_ms <= position_ms);
        if self.play_start(after, loudness).is_some_and(|start| start <= position_ms) {
            return Some(after);
        }
        let current = after.checked_sub(1)?;
        // Its sound may start after its marked start: until then, the one
        // before it is still playing.
        if current > 0 && self.play_start(current, loudness).is_some_and(|start| position_ms < start) {
            return Some(current - 1);
        }
        Some(current)
    }

    /// The sentence being said at `position_ms`: the one playing there
    /// ([`Self::segment_at`]) until a little past its last sound. In a long
    /// pause after it there is none: it has been said and the next one has
    /// yet to start ("はい。" answered, then seconds of a scene). Through a
    /// short pause it stays, rather than blink off and on, and it stays when
    /// its end is not known.
    pub fn segment_heard_at(&self, position_ms: i64, loudness: Option<&Loudness>) -> Option<usize> {
        let index = self.segment_at(position_ms, loudness)?;
        let segment = &self.segments[index];
        if segment.end_ms <= segment.start_ms {
            return Some(index);
        }
        let end = self.play_end(index, loudness)?;
        let bridged = self.play_start(index + 1, loudness).is_some_and(|next| next - end <= HEARD_THROUGH_MS);
        (bridged || position_ms < end + HEARD_AFTER_MS).then_some(index)
    }
}

/// How long a sentence is still heard after its last sound.
const HEARD_AFTER_MS: i64 = 500;

/// The longest pause a sentence is heard through, until the next one starts.
const HEARD_THROUGH_MS: i64 = 1500;

pub const LEAD_IN_MS: i64 = 250;

/// How far past a sentence's marked end, and before the next one's marked
/// start, the pause between them is looked for.
pub const PAUSE_REACH_MS: i64 = 300;

/// How far into the next sentence: its first sound often starts after its
/// marked start (up to 170 ms in Soniox transcripts).
const PAUSE_INTO_NEXT_MS: i64 = 150;

/// How far back from a marked end: the last sound can stop just short of it.
const PAUSE_BEFORE_END_MS: i64 = 40;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JobProgress {
    pub stage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fraction: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl Default for JobProgress {
    fn default() -> Self {
        Self { stage: "pending".into(), fraction: None, detail: None }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaMetadata {
    pub size_bytes: i64,
    pub duration_ms: i64,
    pub has_audio: bool,
    pub has_video: bool,
    pub format_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
}

impl Default for MediaMetadata {
    fn default() -> Self {
        Self {
            size_bytes: 0,
            duration_ms: 0,
            has_audio: false,
            has_video: false,
            format_name: "unknown".into(),
            audio_codec: None,
            video_codec: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SonioxTranslationOptions {
    pub enabled: bool,
    pub target_language: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TranscriptionOptions {
    pub language_hints: Vec<String>,
    pub context_terms: Vec<String>,
    pub soniox_translation: SonioxTranslationOptions,
    pub enable_speaker_diarization: bool,
    pub enable_language_identification: bool,
}

impl Default for TranscriptionOptions {
    fn default() -> Self {
        Self {
            language_hints: Vec::new(),
            context_terms: Vec::new(),
            soniox_translation: SonioxTranslationOptions::default(),
            enable_speaker_diarization: true,
            enable_language_identification: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TranslationOptions {
    pub enabled: bool,
    pub target_language: String,
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TranslationState {
    pub status: TranslationStatus,
    pub target_language: String,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    pub completed_segments: u32,
    pub total_segments: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PodcastTranscriptReference {
    pub url: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PodcastProvenance {
    pub feed_url: String,
    pub episode_id: String,
    pub enclosure_url: String,
    pub show_title: String,
    pub episode_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artwork_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transcripts: Vec<PodcastTranscriptReference>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiChapter {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub evidence_segment_ids: Vec<String>,
    pub edited: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiInsight {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: AiInsightType,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    pub evidence_segment_ids: Vec<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub highlighted: bool,
    pub edited: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiLanguageNote {
    pub id: String,
    pub kind: AiLanguageNoteKind,
    pub term: String,
    pub explanation: String,
    pub source_excerpt: String,
    pub evidence_segment_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub usage: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pitfalls: String,
    pub edited: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiBrief {
    pub overview: String,
    pub overview_evidence_segment_ids: Vec<String>,
    pub chapters: Vec<AiChapter>,
    pub insights: Vec<AiInsight>,
    pub language_notes: Vec<AiLanguageNote>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub learner_profile: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub highlights_seen: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub learning_language: Option<String>,
    pub learning_level: AiLearningLevel,
    pub output_language: String,
    pub model: String,
    pub selected_sections: Vec<AiBriefSection>,
    pub generated_at: String,
    pub source_transcript_updated_at: String,
    pub edited: bool,
}

impl AiBrief {
    pub fn is_empty(&self) -> bool {
        self.overview.trim().is_empty()
            && self.chapters.is_empty()
            && self.insights.is_empty()
            && self.language_notes.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiGenerationState {
    pub status: AiGenerationStatus,
    pub stage: String,
    pub completed_chunks: u32,
    pub total_chunks: u32,
    pub output_language: String,
    pub model: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub selected_sections: Vec<AiBriefSection>,
    pub learning_level: AiLearningLevel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A stretch the AI took for an ad: sentences `first_id` through `last_id`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AdFinding {
    pub first_id: String,
    pub last_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

/// A search for ads: running, or what it found and nobody has acted on yet.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AdScan {
    pub status: AiGenerationStatus,
    pub completed_chunks: u32,
    pub total_chunks: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub found: Vec<AdFinding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl AdScan {
    pub fn is_idle(&self) -> bool {
        self.status == AiGenerationStatus::Idle && self.found.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Job {
    pub manifest_version: u32,
    pub id: String,
    pub batch_id: String,
    pub source_path: String,
    pub created_at: String,
    pub updated_at: String,
    pub status: JobStatus,
    pub queue_index: i64,
    pub progress: JobProgress,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<MediaMetadata>,
    pub options: TranscriptionOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<std::sync::Arc<Document>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_file_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_transcription_id: Option<String>,
    pub cleanup_state: CleanupState,
    pub translation_options: TranslationOptions,
    pub translation_state: TranslationState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_brief: Option<AiBrief>,
    pub ai_generation_state: AiGenerationState,
    #[serde(skip_serializing_if = "AdScan::is_idle")]
    pub ad_scan: AdScan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_title: Option<String>,
    pub source_origin: JobSourceOrigin,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tag_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub podcast_provenance: Option<PodcastProvenance>,
    pub transcript_acquisition_mode: TranscriptAcquisitionMode,
    pub transcription_provider: TranscriptionProvider,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Job {
    fn default() -> Self {
        let now = now_iso();
        Self {
            manifest_version: MANIFEST_VERSION,
            id: String::new(),
            batch_id: "recovered".into(),
            source_path: String::new(),
            created_at: now.clone(),
            updated_at: now,
            status: JobStatus::Pending,
            queue_index: 0,
            progress: JobProgress::default(),
            metadata: None,
            options: TranscriptionOptions::default(),
            document: None,
            error_code: None,
            error_message: None,
            remote_file_id: None,
            remote_transcription_id: None,
            cleanup_state: CleanupState::None,
            translation_options: TranslationOptions::default(),
            translation_state: TranslationState::default(),
            ai_brief: None,
            ai_generation_state: AiGenerationState::default(),
            ad_scan: AdScan::default(),
            display_title: None,
            source_origin: JobSourceOrigin::Manual,
            group_id: None,
            tag_ids: Vec::new(),
            podcast_provenance: None,
            transcript_acquisition_mode: TranscriptAcquisitionMode::Soniox,
            transcription_provider: TranscriptionProvider::Soniox,
            extra: Map::new(),
        }
    }
}

impl Job {
    pub fn is_valid_id(id: &str) -> bool {
        !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    }

    pub fn file_name(&self) -> String {
        self.source_path.rsplit(['/', '\\']).next().unwrap_or(&self.source_path).to_owned()
    }

    pub fn title(&self) -> String {
        if let Some(title) = self.display_title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            return title.to_owned();
        }
        if let Some(podcast) = &self.podcast_provenance
            && !podcast.episode_title.trim().is_empty()
        {
            return podcast.episode_title.trim().to_owned();
        }
        let name = self.file_name();
        match name.rsplit_once('.') {
            Some((stem, _)) if !stem.is_empty() => stem.to_owned(),
            _ => name,
        }
    }

    pub fn duration_ms(&self) -> i64 {
        self.metadata.as_ref().map_or(0, |m| m.duration_ms)
    }

    pub fn has_video(&self) -> bool {
        self.metadata.as_ref().is_some_and(|m| m.has_video)
    }

    pub fn is_busy(&self) -> bool {
        self.status.is_active()
            || self.translation_state.status == TranslationStatus::Translating
            || self.ai_generation_state.status == AiGenerationStatus::Generating
            || self.ad_scan.status == AiGenerationStatus::Generating
    }

    /// Moves a recording from another device onto this device's groups and tags (`map` says
    /// what each of theirs is called here), and out of any that were deleted.
    pub fn refile(&mut self, map: &std::collections::HashMap<String, String>, catalog: &LibraryCatalog) {
        if let Some(group) = &mut self.group_id
            && let Some(here) = map.get(group)
        {
            *group = here.clone();
        }
        if self.group_id.as_ref().is_some_and(|group| catalog.is_removed(group)) {
            self.group_id = None;
        }
        for tag in &mut self.tag_ids {
            if let Some(here) = map.get(tag) {
                *tag = here.clone();
            }
        }
        self.tag_ids.retain(|tag| !catalog.is_removed(tag));
        self.tag_ids.sort();
        self.tag_ids.dedup();
    }

    pub fn has_transcript(&self) -> bool {
        self.document.as_ref().is_some_and(|d| !d.segments.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Named {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryCatalog {
    pub version: u32,
    pub groups: Vec<Named>,
    pub tags: Vec<Named>,
    /// Groups and tags deleted here or on a paired device, by id, with when: sync never brings
    /// them back. A new group or tag gets a new id, so a name can be used again.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub removed: BTreeMap<String, String>,
}

impl Default for LibraryCatalog {
    fn default() -> Self {
        Self { version: 1, groups: Vec::new(), tags: Vec::new(), removed: BTreeMap::new() }
    }
}

/// The two kinds of label a library files recordings by: one group each, and any number of tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    Group,
    Tag,
}

impl LibraryCatalog {
    fn list_mut(&mut self, label: Label) -> &mut Vec<Named> {
        match label {
            Label::Group => &mut self.groups,
            Label::Tag => &mut self.tags,
        }
    }

    /// The groups or the tags, in the order they were made.
    pub fn named(&self, label: Label) -> Vec<Named> {
        match label {
            Label::Group => self.groups.clone(),
            Label::Tag => self.tags.clone(),
        }
    }

    /// The id of the group or tag called `name`.
    pub fn find(&self, label: Label, name: &str) -> Option<String> {
        let list = if label == Label::Group { &self.groups } else { &self.tags };
        list.iter().find(|named| named.name == name).map(|named| named.id.clone())
    }

    pub fn add(&mut self, label: Label, id: String, name: &str) {
        self.list_mut(label).push(Named { id, name: name.to_owned() });
    }

    /// Renames the group or tag `id`.
    pub fn rename(&mut self, id: &str, name: &str) {
        for named in self.groups.iter_mut().chain(self.tags.iter_mut()).filter(|named| named.id == id) {
            named.name = name.to_owned();
        }
    }

    /// Deletes a group or tag here and remembers it so sync deletes it on the other devices.
    pub fn remove(&mut self, id: &str) {
        self.groups.retain(|group| group.id != id);
        self.tags.retain(|tag| tag.id != id);
        self.removed.entry(id.to_owned()).or_insert_with(now_iso);
    }

    /// Whether the group or tag `id` was deleted, here or on a paired device.
    pub fn is_removed(&self, id: &str) -> bool {
        self.removed.contains_key(id)
    }

    /// Takes in another device's groups and tags: those deleted on either side go, and one
    /// that has a name here already is that one. What each of theirs is called here, by id,
    /// where the ids differ.
    pub fn merge(&mut self, remote: &LibraryCatalog) -> std::collections::HashMap<String, String> {
        fn merge(
            local: &mut Vec<Named>,
            remote: &[Named],
            removed: &BTreeMap<String, String>,
            map: &mut std::collections::HashMap<String, String>,
        ) {
            local.retain(|named| !removed.contains_key(&named.id));
            for other in remote {
                if other.id.is_empty()
                    || removed.contains_key(&other.id)
                    || local.iter().any(|named| named.id == other.id)
                {
                    continue;
                }
                match local.iter().find(|named| named.name == other.name) {
                    Some(same) => drop(map.insert(other.id.clone(), same.id.clone())),
                    None => local.push(other.clone()),
                }
            }
        }
        for (id, at) in &remote.removed {
            self.removed.entry(id.clone()).or_insert_with(|| at.clone());
        }
        let removed = self.removed.clone();
        let mut map = std::collections::HashMap::new();
        merge(&mut self.groups, &remote.groups, &removed, &mut map);
        merge(&mut self.tags, &remote.tags, &removed, &mut map);
        map
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportOptions {
    pub format: ExportFormat,
    pub show_speakers: bool,
    pub show_timestamps: bool,
    pub locale_code: String,
    pub content_mode: ContentMode,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: ExportFormat::Txt,
            show_speakers: true,
            show_timestamps: false,
            locale_code: "en".into(),
            content_mode: ContentMode::Original,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LlmProviderSettings {
    pub provider: LlmProvider,
    pub base_url: String,
    pub model: String,
}

impl LlmProviderSettings {
    /// Where requests go: the base URL, or OpenAI's own for a ChatGPT plan, whose sign-in is
    /// never sent anywhere else.
    pub fn endpoint(&self) -> String {
        if self.signs_in() {
            return self.provider.base_url().to_owned();
        }
        self.base_url.trim().trim_end_matches('/').to_owned()
    }

    /// Whether the provider takes a ChatGPT sign-in rather than an API key.
    pub fn signs_in(&self) -> bool {
        self.provider == LlmProvider::ChatGpt
    }

    pub fn is_loopback(&self) -> bool {
        let url = self.endpoint();
        let host = url.split("://").nth(1).unwrap_or("").split(['/', ':']).next().unwrap_or("");
        matches!(host, "localhost" | "127.0.0.1") || url.contains("://[::1]")
    }

    pub fn validate(&self) -> Option<&'static str> {
        let url = self.endpoint();
        let Some((scheme, rest)) = url.split_once("://") else {
            return Some("translation_invalid_url");
        };
        let host = rest.split('/').next().unwrap_or("");
        if !matches!(scheme, "http" | "https")
            || host.is_empty()
            || host.contains('@')
            || rest.contains('?')
            || rest.contains('#')
        {
            return Some("translation_invalid_url");
        }
        if scheme != "https" && !self.is_loopback() {
            return Some("translation_https_required");
        }
        if self.model.trim().is_empty() {
            return Some("translation_model_required");
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TranslationPreferences {
    pub target_language: String,
    pub auto_translate: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BriefAnchor {
    pub part: String,
    pub offset: f32,
}

/// The sentences the reader repeats, first and last, by their ids: kept for each recording,
/// so a repeat left on is still on when the recording is opened again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepeatSpan {
    pub first: String,
    pub last: String,
}

impl RepeatSpan {
    pub fn one(id: String) -> RepeatSpan {
        RepeatSpan { first: id.clone(), last: id }
    }

    /// Its first and last sentence in `document`, in order: none once either is gone.
    pub fn range_in(&self, document: &Document) -> Option<(usize, usize)> {
        let at = |id: &str| document.segments.iter().position(|segment| segment.id == id);
        let (first, last) = (at(&self.first)?, at(&self.last)?);
        Some((first.min(last), first.max(last)))
    }

    /// Whether a reader opening `document` at `position_ms` takes the repeat up again: at a
    /// place in it, the pause before it included (a repeat starts over where its first
    /// sound starts, often a little ahead of the sentence's marked start), or at no place
    /// (0). Opened elsewhere, as at a sentence a search found, the repeat would pull
    /// playback away from there.
    pub fn resumes_at(&self, document: &Document, position_ms: i64) -> bool {
        self.range_in(document).is_some_and(|(first, last)| {
            let from = first.checked_sub(1).map_or(0, |before| document.segments[before].end_ms);
            let to = document.segments.get(last + 1).map_or(i64::MAX, |after| after.start_ms);
            position_ms == 0 || (from..to).contains(&position_ms)
        })
    }
}

pub const DAILY_GOAL_MINUTES: u32 = 20;

/// Whether a recording is hidden from a Home shelf, and when that was chosen: sync keeps the later choice.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mark {
    pub hidden: bool,
    pub at: String,
}

/// The person's choices, as `settings.json` keeps them: values out of range are read as the
/// defaults, so what is read can be used as it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(deserialize_with = "this_version")]
    pub manifest_version: u32,
    pub theme_mode: ThemeMode,
    pub locale_mode: LocaleMode,
    pub show_speakers: bool,
    pub show_timestamps: bool,
    pub blind_listening_enabled: bool,
    #[serde(deserialize_with = "rep_goal")]
    pub mimic_rep_goal: u32,
    #[serde(deserialize_with = "pause_seconds")]
    pub mimic_pause_seconds: u32,
    pub export_options: ExportOptions,
    pub llm_provider_settings: LlmProviderSettings,
    pub translation_preferences: TranslationPreferences,
    pub soniox_translation: SonioxTranslationOptions,
    pub default_transcription_provider: TranscriptionProvider,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub playback_positions_ms: BTreeMap<String, i64>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub playback_played_at: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub continue_hidden: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub recent_hidden: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub shelf_marks: BTreeMap<String, Mark>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub brief_anchors: BTreeMap<String, BriefAnchor>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub reader_repeats: BTreeMap<String, RepeatSpan>,
    #[serde(default = "truthy")]
    pub auto_align_transcripts: bool,
    #[serde(deserialize_with = "goal_minutes")]
    pub daily_goal_minutes: u32,
    /// When the goal was last chosen here or on another device; empty for
    /// one never chosen since this was kept. Sync keeps the later choice.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub daily_goal_set_at: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            manifest_version: MANIFEST_VERSION,
            theme_mode: ThemeMode::System,
            locale_mode: LocaleMode::System,
            show_speakers: true,
            show_timestamps: false,
            blind_listening_enabled: false,
            mimic_rep_goal: 3,
            mimic_pause_seconds: 0,
            export_options: ExportOptions::default(),
            llm_provider_settings: LlmProviderSettings::default(),
            translation_preferences: TranslationPreferences::default(),
            soniox_translation: SonioxTranslationOptions::default(),
            default_transcription_provider: TranscriptionProvider::Soniox,
            playback_positions_ms: BTreeMap::new(),
            playback_played_at: BTreeMap::new(),
            continue_hidden: BTreeSet::new(),
            recent_hidden: BTreeSet::new(),
            shelf_marks: BTreeMap::new(),
            brief_anchors: BTreeMap::new(),
            reader_repeats: BTreeMap::new(),
            auto_align_transcripts: true,
            daily_goal_minutes: DAILY_GOAL_MINUTES,
            daily_goal_set_at: String::new(),
            extra: Map::new(),
        }
    }
}

/// The version this app writes, whatever the file says: it is saved as this version next.
fn this_version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    serde::de::IgnoredAny::deserialize(deserializer)?;
    Ok(MANIFEST_VERSION)
}

/// How many times to repeat after a sentence: at least once, three times when none is set.
fn rep_goal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    Ok(Some(u32::deserialize(deserializer)?).filter(|goal| *goal > 0).unwrap_or(3))
}

/// The pause after a sentence to repeat it in: ten seconds at most, none past that.
fn pause_seconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    Ok(Some(u32::deserialize(deserializer)?).filter(|seconds| *seconds <= 10).unwrap_or(0))
}

/// The daily goal: one minute to four hours, the default goal past that.
fn goal_minutes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    Ok(Some(u32::deserialize(deserializer)?)
        .filter(|minutes| (1..=240).contains(minutes))
        .unwrap_or(DAILY_GOAL_MINUTES))
}

pub const TRANSLATION_LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("zh-Hans", "Simplified Chinese"),
    ("zh-Hant", "Traditional Chinese"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("es", "Spanish"),
    ("fr", "French"),
    ("de", "German"),
    ("it", "Italian"),
    ("pt", "Portuguese"),
    ("ru", "Russian"),
    ("ar", "Arabic"),
    ("hi", "Hindi"),
    ("vi", "Vietnamese"),
    ("th", "Thai"),
    ("yue", "Cantonese"),
    ("nl", "Dutch"),
    ("pl", "Polish"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("cs", "Czech"),
    ("sv", "Swedish"),
    ("da", "Danish"),
    ("fi", "Finnish"),
    ("el", "Greek"),
    ("he", "Hebrew"),
    ("id", "Indonesian"),
    ("ms", "Malay"),
];

pub fn language_name(code: &str) -> Option<&'static str> {
    TRANSLATION_LANGUAGES.iter().find(|(c, _)| *c == code).map(|(_, name)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_sentence_to_review_comes_round_from_the_start() {
        let mut document = skipping(&[false, false, true, false, false]);
        for at in [1, 2, 4] {
            document.segments[at].to_review = true;
        }
        assert_eq!(document.left_to_review(), 2, "a skipped one is not reviewed");
        assert_eq!(document.next_to_review(0), Some(1));
        assert_eq!(document.next_to_review(2), Some(4));
        assert_eq!(document.next_to_review(5), Some(1), "round from the start");
        document.segments[1].to_review = false;
        document.segments[4].to_review = false;
        assert_eq!(document.next_to_review(0), None);
        let saved = serde_json::to_string(&document.segments[0]).unwrap();
        assert!(!saved.contains("to_review"), "not written while false");
    }

    fn skipping(skipped: &[bool]) -> Document {
        let segments = skipped
            .iter()
            .enumerate()
            .map(|(at, &skipped)| Segment {
                id: format!("s{at}"),
                start_ms: at as i64 * 1000,
                end_ms: at as i64 * 1000 + 900,
                skipped,
                ..Default::default()
            })
            .collect();
        Document { segments, ..Default::default() }
    }

    #[test]
    fn a_remembered_repeat_resumes_only_where_the_reader_opens_inside_it() {
        let document = skipping(&[false; 5]);
        let span = RepeatSpan { first: "s3".into(), last: "s1".into() };
        assert_eq!(span.range_in(&document), Some((1, 3)), "in order, whichever end came first");
        assert!(span.resumes_at(&document, 2500), "opened inside it");
        assert!(span.resumes_at(&document, 950), "opened in the pause before it, where it starts over");
        assert!(!span.resumes_at(&document, 850), "opened in the sentence before it");
        assert!(span.resumes_at(&document, 0), "opened at no place in particular");
        assert!(!span.resumes_at(&document, 4100), "opened at a sentence after it");
        let gone = RepeatSpan::one("s9".into());
        assert_eq!(gone.range_in(&document), None);
        assert!(!gone.resumes_at(&document, 0), "its sentence is gone");
    }

    #[test]
    fn skipped_sentences_are_found_in_runs_and_stepped_over() {
        let document = skipping(&[false, true, true, false, true]);
        assert_eq!(document.skipped_runs(), vec![(1, 2), (4, 4)]);
        assert_eq!(document.skipped_run(2), Some((1, 2)));
        assert_eq!(document.skipped_run(3), None);
        assert_eq!(document.next_kept(1), Some(3));
        assert_eq!(document.next_kept(4), None);
        assert_eq!(document.prev_kept(2), Some(0));
        assert_eq!(document.prev_kept(9), Some(3));
        assert_eq!(document.after_skip(0), Some(Some(3)), "on past the run");
        assert_eq!(document.after_skip(3), Some(None), "nothing kept after it");
        assert_eq!(document.after_skip(2), None, "the next one plays");
        assert_eq!(document.span_ms(1, 2), 1900);
    }

    #[test]
    fn a_sentence_is_kept_unless_marked_and_the_mark_is_left_out_when_off() {
        let segment: Segment = serde_json::from_str(r#"{"id":"a","start_ms":0,"end_ms":1,"text":"Hi"}"#).unwrap();
        assert!(!segment.skipped);
        assert!(!serde_json::to_string(&segment).unwrap().contains("skipped"));
        let job: Job = serde_json::from_str(r#"{"id":"a"}"#).unwrap();
        assert!(job.ad_scan.is_idle());
        assert!(!serde_json::to_string(&job).unwrap().contains("ad_scan"));
    }

    #[test]
    fn a_manifest_of_the_flutter_app_reads_and_keeps_unknown_keys() {
        let json = r#"{"manifest_version":15,"id":"a-1","source_path":"/m/talk.mp3","status":"queuedRemote",
            "tag_ids":["x"],"forced_alignment":{"status":"completed"},
            "document":{"segments":[{"id":"segment-1","start_ms":0,"end_ms":900,"text":"Hi.","speaker":1}],
            "speakers":[{"id":1,"name":"Ann"}]}}"#;
        let job: Job = serde_json::from_str(json).unwrap();
        assert_eq!(job.status, JobStatus::QueuedRemote);
        assert_eq!(job.title(), "talk");
        let document = job.document.as_ref().unwrap();
        assert_eq!(document.speaker_name(Some("1")), "Ann");
        assert_eq!(document.speaker_name(Some("7")), "Speaker 7");
        let written = serde_json::to_value(&job).unwrap();
        assert_eq!(written["tag_ids"][0], "x");
        assert_eq!(written["forced_alignment"]["status"], "completed");
    }

    #[test]
    fn a_sentence_plays_from_a_little_before_its_marked_start() {
        let segment = |start_ms, end_ms| Segment { start_ms, end_ms, ..Default::default() };
        let document = Document {
            segments: vec![segment(210, 5070), segment(5200, 9000), segment(9900, 12000), segment(11900, 13000)],
            ..Default::default()
        };
        assert_eq!(document.play_start(0, None), Some(0));
        assert_eq!(document.play_start(1, None), Some(5070));
        assert_eq!(document.play_start(2, None), Some(9650));
        assert_eq!(document.play_start(3, None), Some(11900));
        assert_eq!(document.play_start(4, None), None);
        assert_eq!(document.segment_at(0, None), Some(0));
        assert_eq!(document.segment_at(5069, None), Some(0));
        assert_eq!(document.segment_at(5070, None), Some(1));
        assert_eq!(document.segment_at(9649, None), Some(1));
        assert_eq!(document.segment_at(9650, None), Some(2));
        assert_eq!(document.segment_at(11950, None), Some(3));
        assert_eq!(Document::default().segment_at(100, None), None);
    }

    #[test]
    fn a_sentence_lets_go_in_a_long_pause_after_it() {
        let segment = |start_ms, end_ms| Segment { start_ms, end_ms, ..Default::default() };
        // A short pause after the first sentence, a long one after the
        // second ("はい。" at 01:59, the next at 02:06), then the last.
        let document = Document {
            segments: vec![segment(0, 1000), segment(2200, 3000), segment(10_000, 10_500)],
            ..Default::default()
        };
        assert_eq!(document.segment_heard_at(1900, None), Some(0), "heard through a short pause");
        assert_eq!(document.segment_heard_at(1950, None), Some(1));
        assert_eq!(document.segment_heard_at(3499, None), Some(1), "a moment past its last sound");
        assert_eq!(document.segment_heard_at(3500, None), None, "then the long pause");
        assert_eq!(document.segment_at(3500, None), Some(1), "still the sentence playing");
        assert_eq!(document.segment_heard_at(9749, None), None);
        assert_eq!(document.segment_heard_at(9750, None), Some(2), "the next from where it plays");
        assert_eq!(document.segment_heard_at(11_000, None), None, "and past the last");
        let untimed = Document { segments: vec![segment(0, 0)], ..Default::default() };
        assert_eq!(untimed.segment_heard_at(60_000, None), Some(0), "no end to let go at");
    }

    #[test]
    fn a_dip_inside_a_timed_word_cannot_cut_it_out_of_playback() {
        let segment = |id: &str, start_ms, end_ms| Segment { id: id.into(), start_ms, end_ms, ..Default::default() };
        let word =
            |id: &str, start_ms, end_ms| Token { segment_id: Some(id.into()), start_ms, end_ms, ..Default::default() };
        let doc = Document {
            segments: vec![segment("a", 0, 1000), segment("b", 1000, 2000)],
            tokens: vec![word("a", 920, 1000), word("b", 1000, 1080), word("b", 1080, 2000)],
            ..Default::default()
        };
        for dip in [98, 110] {
            let mut levels = vec![150; 250];
            levels[dip] = 0;
            let loudness = Loudness::from_frames(levels);
            assert_eq!(doc.play_end(0, Some(&loudness)), Some(1000));
            assert_eq!(doc.play_start(1, Some(&loudness)), Some(1000));
            assert_eq!(doc.segment_heard_at(995, Some(&loudness)), Some(0));
            assert_eq!(doc.segment_heard_at(1020, Some(&loudness)), Some(1));
        }
    }

    #[test]
    fn a_sentence_starts_and_stops_in_the_pause_the_recording_shows() {
        let segment = |start_ms, end_ms| Segment { start_ms, end_ms, ..Default::default() };
        // The first sentence's last sound runs on to 1100 ms, past its marked
        // end; the second's first sound starts at 1190 ms, after its marked
        // start. A long pause follows, then a sentence with no pause before it.
        let document = Document {
            segments: vec![segment(0, 1000), segment(1000, 2000), segment(3000, 4000), segment(4000, 5000)],
            ..Default::default()
        };
        let mut frames = vec![150_u8; 600];
        frames[110..119].fill(60);
        frames[220..295].fill(60);
        frames[230] = 55;
        frames[290] = 55;
        let loudness = Loudness::from_frames(frames);
        let loudness = Some(&loudness);
        assert_eq!(document.play_end(0, loudness), Some(1105));
        assert_eq!(document.play_start(1, loudness), Some(1105));
        assert_eq!(document.segment_at(1050, loudness), Some(0), "still the first sentence's last sound");
        assert_eq!(document.segment_at(1105, loudness), Some(1));
        assert_eq!(document.play_end(1, loudness), Some(2305), "in the pause, on its own side of the middle");
        assert_eq!(document.play_start(2, loudness), Some(2905));
        assert_eq!(document.play_end(2, loudness), Some(4000), "no pause: the marked end");
        assert_eq!(document.play_start(3, loudness), Some(4000));
    }

    #[test]
    fn a_stop_in_the_next_sentences_first_word_is_not_its_pause() {
        let segment = |start_ms, end_ms| Segment { start_ms, end_ms, ..Default::default() };
        // "…all the time." then "It got to…", over background music: the
        // pause after "time" (109 at 66 290 ms) is shallower than the "t" of
        // "It" (98 at 66 390 ms), which comes after the sound of "It".
        let document =
            Document { segments: vec![segment(63_090, 66_210), segment(66_330, 71_610)], ..Default::default() };
        let mut frames = vec![140_u8; 6650];
        frames[6617..=6648].copy_from_slice(&[
            142, 139, 135, 136, 133, 131, 131, 126, 119, 115, 114, 112, 109, 118, 128, 135, 137, 137, 136, 121, 112,
            103, 98, 114, 123, 131, 137, 141, 146, 146, 145, 143,
        ]);
        let loudness = Loudness::from_frames(frames);
        assert_eq!(document.play_end(0, Some(&loudness)), Some(66_295), "before \"It\", not inside it");
        assert_eq!(document.play_start(1, Some(&loudness)), Some(66_295));
    }

    #[test]
    fn a_sentence_stops_where_the_next_one_starts_when_they_overlap() {
        let segment = |start_ms, end_ms| Segment { start_ms, end_ms, ..Default::default() };
        let document = Document {
            segments: vec![segment(0, 5070), segment(5070, 9000), segment(8800, 12000)],
            ..Default::default()
        };
        assert_eq!(document.play_end(0, None), Some(5070));
        assert_eq!(document.play_end(1, None), Some(8800));
        assert_eq!(document.play_end(2, None), Some(12000));
        assert_eq!(document.play_end(3, None), None);
    }

    #[test]
    fn an_unknown_enum_name_reads_as_the_default() {
        let job: Job = serde_json::from_str(r#"{"id":"a","status":"teleporting"}"#).unwrap();
        assert_eq!(job.status, JobStatus::Pending);
    }

    #[test]
    fn llm_settings_validate_as_the_app_does() {
        let mut settings = LlmProviderSettings { base_url: "http://example.com/v1".into(), ..Default::default() };
        assert_eq!(settings.validate(), Some("translation_https_required"));
        settings.base_url = "http://localhost:1234/v1/".into();
        assert_eq!(settings.validate(), Some("translation_model_required"));
        settings.model = "m".into();
        assert_eq!(settings.validate(), None);
        assert!(settings.is_loopback());
    }

    #[test]
    fn a_chatgpt_plan_always_goes_to_openai() {
        let settings = LlmProviderSettings {
            provider: LlmProvider::ChatGpt,
            base_url: "http://example.com/v1".into(),
            model: "gpt-5".into(),
        };
        assert_eq!(settings.endpoint(), "https://api.openai.com/v1");
        assert_eq!(settings.validate(), None);
        assert!(!settings.is_loopback());
    }

    #[test]
    fn settings_out_of_range_are_read_as_the_defaults() {
        let read: Settings = serde_json::from_str(
            r#"{"manifest_version": 2, "mimic_rep_goal": 0, "mimic_pause_seconds": 30, "daily_goal_minutes": 999}"#,
        )
        .unwrap();
        assert_eq!(
            (read.manifest_version, read.mimic_rep_goal, read.mimic_pause_seconds, read.daily_goal_minutes),
            (MANIFEST_VERSION, 3, 0, DAILY_GOAL_MINUTES)
        );
        let kept: Settings =
            serde_json::from_str(r#"{"mimic_rep_goal": 5, "mimic_pause_seconds": 4, "daily_goal_minutes": 45}"#)
                .unwrap();
        assert_eq!((kept.mimic_rep_goal, kept.mimic_pause_seconds, kept.daily_goal_minutes), (5, 4, 45));
    }
}
