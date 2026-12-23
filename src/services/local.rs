use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

use listenook_core::{
    Document, Job, TranscriptAcquisitionMode, TranscriptionProvider,
    media::audio,
    transcript::local::{self, Model, Word},
};
use nsh_core::prelude::*;
use qwen_asr::{
    align,
    context::{QwenCtx, QwenModel},
    transcribe,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub(crate) use listenook_core::transcript::local as catalog;

use super::remote::Failure;
use crate::services::persist;

const MAX_DURATION_MS: i64 = 300 * 60 * 1000;

fn worker_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("LISTENOOK_SPEECH_WORKER").map(PathBuf::from) {
        return path.is_file().then_some(path);
    }
    let exe = std::env::current_exe().ok()?;
    let bundled = exe.parent()?.parent()?.join("Helpers/ListenookSpeechWorker");
    bundled.is_file().then_some(bundled)
}

fn worker_supported() -> bool {
    cfg!(all(target_os = "macos", target_arch = "aarch64")) && worker_path().is_some()
}

/// Whether this device can run the Qwen3 engine. On an Intel or AMD processor its kernels
/// need AVX2 and FMA (every one since about 2013 has them); without them the app runs, but
/// local transcription is not offered.
pub(crate) fn supported() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
    }
    #[cfg(not(target_arch = "x86_64"))]
    true
}

static BUSY: AtomicBool = AtomicBool::new(false);
static TURN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static STOPS: RefCell<HashMap<&'static str, Arc<AtomicBool>>> = RefCell::new(HashMap::new());
}

pub(crate) struct Lane(&'static AtomicBool);

impl Lane {
    async fn of(flag: &'static AtomicBool) -> Lane {
        while flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
            timer(Duration::from_millis(300)).await;
        }
        Lane(flag)
    }

    async fn take() -> Lane {
        Self::of(&BUSY).await
    }

    pub(crate) async fn turn() -> Lane {
        Self::of(&TURN).await
    }
}

impl Drop for Lane {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

struct Stop {
    pid: Arc<AtomicU32>,
    done: Arc<AtomicBool>,
}

impl Drop for Stop {
    fn drop(&mut self) {
        let (pid, done) = (self.pid.load(Ordering::Relaxed), self.done.clone());
        if pid == 0 || done.load(Ordering::Relaxed) {
            return;
        }
        std::thread::spawn(move || {
            let signal = |name: &str| drop(Command::new("/bin/kill").args([name, &pid.to_string()]).output());
            signal("-TERM");
            std::thread::sleep(Duration::from_secs(2));
            if !done.load(Ordering::Relaxed) {
                signal("-KILL");
            }
        });
    }
}

fn temporary() -> PathBuf {
    let directory = persist::data_root().map_or_else(std::env::temp_dir, |root| root.join("temporary"));
    let _ = std::fs::create_dir_all(&directory);
    directory
}

fn private(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}

const NO_FRACTION: u64 = u64::MAX;

fn run_worker(
    program: &Path,
    command: &str,
    request: &Value,
    pid: &AtomicU32,
    fraction: &AtomicU64,
) -> Result<Value, Failure> {
    let stamp = format!("speech-{}-{}", std::process::id(), uuid::Uuid::new_v4().simple());
    let directory = temporary();
    let (request_path, output_path) =
        (directory.join(format!("{stamp}-request.json")), directory.join(format!("{stamp}-output.json")));
    let launch = |error: std::io::Error| Failure::new("local_worker_launch_failed", error.to_string());
    std::fs::write(&request_path, serde_json::to_vec(request).unwrap_or_default()).map_err(launch)?;
    std::fs::write(&output_path, b"").map_err(launch)?;
    private(&request_path);
    private(&output_path);
    let result = (|| {
        let mut child = Command::new(program)
            .arg(command)
            .arg("--request")
            .arg(&request_path)
            .arg("--output")
            .arg(&output_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(launch)?;
        pid.store(child.id(), Ordering::Relaxed);
        if let Some(stdout) = child.stdout.take() {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Ok(event) = serde_json::from_str::<Value>(&line)
                    && event["event"] == "progress"
                {
                    let value = event["fraction"].as_f64().map_or(NO_FRACTION, |f| f.clamp(0.0, 1.0).to_bits());
                    fraction.store(value, Ordering::Relaxed);
                }
            }
        }
        let status = child.wait().map_err(launch)?;
        let output: Value = serde_json::from_slice(&std::fs::read(&output_path).unwrap_or_default())
            .map_err(|e| Failure::new("local_worker_invalid_output", format!("{status}: {e}")))?;
        if status.success() && output["ok"] == true {
            return Ok(output["result"].clone());
        }
        let error = &output["error"];
        Err(Failure::new(
            error["code"].as_str().unwrap_or("local_worker_failed"),
            error["message"].as_str().unwrap_or("The speech worker failed."),
        ))
    })();
    let _ = std::fs::remove_file(&request_path);
    let _ = std::fs::remove_file(&output_path);
    result
}

async fn worker(command: &'static str, mut request: Value, progress: impl Fn(f64) + 'static) -> Result<Value, Failure> {
    let program =
        worker_path().ok_or_else(|| Failure::new("local_worker_missing", "The speech worker is not installed."))?;
    let _lane = Lane::take().await;
    request["protocol"] = json!(1);
    request["parent_pid"] = json!(std::process::id());
    let (pid, done) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
    let fraction = Arc::new(AtomicU64::new(NO_FRACTION));
    let _stop = Stop { pid: pid.clone(), done: done.clone() };
    let seen = fraction.clone();
    let _watcher = super::Ends::with(spawn(async move {
        loop {
            timer(Duration::from_millis(400)).await;
            let bits = seen.load(Ordering::Relaxed);
            if bits != NO_FRACTION {
                progress(f64::from_bits(bits));
            }
        }
    }));
    let result = blocking(move || {
        let result = run_worker(&program, command, &request, &pid, &fraction);
        done.store(true, Ordering::Relaxed);
        result
    })
    .await;
    result.unwrap_or_else(|_| Err(Failure::new("local_worker_failed", "The speech worker stopped.")))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ModelState {
    Missing,
    Partial,
    Downloading(f64),
    Ready,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Models {
    changes: u32,
    downloading: BTreeMap<&'static str, f64>,
    failed: BTreeMap<&'static str, String>,
}

fn models_root() -> Option<PathBuf> {
    persist::data_root().map(|root| root.join("models"))
}

fn directory_of(model: &Model) -> Option<PathBuf> {
    models_root().map(|root| root.join(model.id))
}

fn installed(model: &Model) -> bool {
    let Some(directory) = directory_of(model) else {
        return false;
    };
    let verified: Option<Value> =
        std::fs::read(directory.join(".verified.json")).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    verified.is_some_and(|verified| verified["revision"] == model.revision)
        && model
            .files
            .iter()
            .all(|file| std::fs::metadata(directory.join(file.path)).is_ok_and(|found| found.len() == file.size))
}

pub(crate) fn model_state(model: &'static Model) -> ModelState {
    if let Some(fraction) = global::<Models>().with(|models| models.downloading.get(model.id).copied()) {
        return ModelState::Downloading(fraction);
    }
    if installed(model) {
        ModelState::Ready
    } else if models_root().is_some_and(|root| root.join(format!(".{}.part", model.id)).is_dir()) {
        ModelState::Partial
    } else {
        ModelState::Missing
    }
}

pub(crate) fn model_error(model: &'static Model) -> Option<String> {
    global::<Models>().with(|models| models.failed.get(model.id).cloned())
}

pub(crate) fn is_local(provider: TranscriptionProvider) -> bool {
    matches!(provider, TranscriptionProvider::MossLocal | TranscriptionProvider::Qwen3Local)
}

pub(crate) fn offered(provider: TranscriptionProvider) -> bool {
    match provider {
        TranscriptionProvider::MossLocal => worker_supported(),
        TranscriptionProvider::Qwen3Local => supported(),
        _ => false,
    }
}

/// The Qwen3 model to transcribe with: the `large` one when it is chosen, or whichever is
/// installed.
fn qwen3_model(large: bool) -> &'static Model {
    match (installed(&local::QWEN3), installed(&local::QWEN3_LARGE)) {
        (true, true) if large => &local::QWEN3_LARGE,
        (false, true) => &local::QWEN3_LARGE,
        _ => &local::QWEN3,
    }
}

/// Whether `provider` can transcribe here now, with the `large` Qwen3 model when it is chosen.
pub(crate) fn provider_ready(provider: TranscriptionProvider, large: bool) -> bool {
    global::<Models>().with(|_| ());
    offered(provider)
        && match provider {
            TranscriptionProvider::MossLocal => installed(&local::MOSS),
            _ => installed(qwen3_model(large)) && installed(&local::ALIGNER),
        }
}

fn fetch_model(model: &Model, root: &Path, received: &AtomicU64, stop: &AtomicBool) -> Result<(), String> {
    let io = |error: std::io::Error| format!("model_download_failed: {error}");
    let staging = root.join(format!(".{}.part", model.id));
    let mut buffer = vec![0_u8; 256 * 1024];
    let mut before = 0_u64;
    for file in model.files {
        let staged = staging.join(file.path);
        if std::fs::metadata(&staged).is_ok_and(|found| found.len() == file.size) {
            before += file.size;
            received.store(before, Ordering::Relaxed);
            continue;
        }
        if let Some(parent) = staged.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        let part = PathBuf::from(format!("{}.part", staged.display()));
        let mut have = std::fs::metadata(&part).map_or(0, |found| found.len());
        if have > file.size {
            let _ = std::fs::remove_file(&part);
            have = 0;
        }
        if have < file.size {
            let mut request = super::http().get(&model.url(file)).set("User-Agent", "Listenook");
            if have > 0 {
                request = request.set("Range", &format!("bytes={have}-"));
            }
            let response = request.call().map_err(|error| format!("model_download_failed: {error}"))?;
            let resumed = response.status() == 206;
            if !resumed {
                have = 0;
            }
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(resumed)
                .truncate(!resumed)
                .open(&part)
                .map_err(io)?;
            let mut reader = response.into_reader();
            loop {
                if stop.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                let read = reader.read(&mut buffer).map_err(io)?;
                if read == 0 {
                    break;
                }
                out.write_all(&buffer[..read]).map_err(io)?;
                have += read as u64;
                received.store(before + have, Ordering::Relaxed);
            }
            out.flush().map_err(io)?;
        }
        if have != file.size {
            let _ = std::fs::remove_file(&part);
            return Err("model_size_mismatch".into());
        }
        let mut hasher = Sha256::new();
        let mut reader = std::fs::File::open(&part).map_err(io)?;
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let read = reader.read(&mut buffer).map_err(io)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        let digest: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
        if digest != file.sha256 {
            let _ = std::fs::remove_file(&part);
            return Err("model_checksum_mismatch".into());
        }
        std::fs::rename(&part, &staged).map_err(io)?;
        before += file.size;
        received.store(before, Ordering::Relaxed);
    }
    let target = root.join(model.id);
    let _ = std::fs::remove_dir_all(&target);
    std::fs::rename(&staging, &target).map_err(io)?;
    let files: serde_json::Map<String, Value> = model
        .files
        .iter()
        .map(|file| {
            let modified = std::fs::metadata(target.join(file.path))
                .and_then(|found| found.modified())
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |since| since.as_micros() as u64);
            (file.path.to_owned(), json!({"size_bytes": file.size, "modified_us": modified, "sha256": file.sha256}))
        })
        .collect();
    let verified = json!({"version": 2, "revision": model.revision, "files": files});
    std::fs::write(target.join(".verified.json"), serde_json::to_vec_pretty(&verified).unwrap_or_default()).map_err(io)
}

/// Starts downloading `model`: the work to run for as long as the app does, unless it is
/// already downloading or there is nowhere to keep it.
pub(crate) fn download_model(model: &'static Model) -> Option<impl Future<Output = ()> + 'static> {
    let root = models_root()?;
    let state = global::<Models>();
    if state.with_untracked(|models| models.downloading.contains_key(model.id)) {
        return None;
    }
    let stop = Arc::new(AtomicBool::new(false));
    STOPS.with(|stops| stops.borrow_mut().insert(model.id, stop.clone()));
    state.update(|models| {
        models.failed.remove(model.id);
        models.downloading.insert(model.id, 0.0);
    });
    Some(async move {
        let received = Arc::new(AtomicU64::new(0));
        let seen = received.clone();
        let total = model.size().max(1) as f64;
        let _watcher = super::Ends::with(spawn(async move {
            loop {
                timer(Duration::from_millis(500)).await;
                let fraction = seen.load(Ordering::Relaxed) as f64 / total;
                state.update(|models| {
                    models.downloading.insert(model.id, fraction.min(1.0));
                });
            }
        }));
        let result = blocking(move || fetch_model(model, &root, &received, &stop)).await;
        STOPS.with(|stops| stops.borrow_mut().remove(model.id));
        let failure = match result {
            Ok(Ok(())) => None,
            Ok(Err(error)) if error == "cancelled" => None,
            Ok(Err(error)) => Some(error),
            Err(_) => Some("model_download_failed".to_owned()),
        };
        if let Some(error) = &failure {
            log::warn!("downloading {}: {error}", model.id);
        }
        state.update(|models| {
            models.changes += 1;
            models.downloading.remove(model.id);
            if let Some(error) = failure {
                models.failed.insert(model.id, error.split(':').next().unwrap_or("model_download_failed").to_owned());
            }
        });
    })
}

pub(crate) fn cancel_download(model: &'static Model) {
    STOPS.with(|stops| {
        if let Some(stop) = stops.borrow().get(model.id) {
            stop.store(true, Ordering::Relaxed);
        }
    });
}

pub(crate) fn remove_model(model: &'static Model) {
    cancel_download(model);
    if let Some(root) = models_root() {
        let _ = std::fs::remove_dir_all(root.join(model.id));
        let _ = std::fs::remove_dir_all(root.join(format!(".{}.part", model.id)));
    }
    global::<Models>().update(|models| {
        models.changes += 1;
        models.failed.remove(model.id);
    });
}

pub(crate) async fn prepare_audio(job: &Job) -> Result<Arc<Vec<i16>>, Failure> {
    let source = PathBuf::from(&job.source_path);
    if !source.exists() {
        return Err(Failure::new("missing_source", "The recording is gone."));
    }
    blocking(move || super::audio::decode(&source, RATE as u32))
        .await
        .ok()
        .flatten()
        .map(Arc::new)
        .ok_or_else(|| Failure::new("unsupported_format", "The audio could not be decoded."))
}

pub(crate) fn duration_ms(samples: &[i16]) -> i64 {
    milliseconds(samples.len())
}

const RATE: usize = 16_000;
const PIECE_SECONDS: usize = 28;
const SEARCH_SECONDS: usize = 6;

struct Halt(Arc<AtomicBool>);

impl Drop for Halt {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn stopped() -> Failure {
    Failure::new("cancelled", "Stopped.")
}

fn load(model: &Model) -> Result<Arc<QwenModel>, Failure> {
    let directory = directory_of(model).map(|path| path.display().to_string()).unwrap_or_default();
    QwenModel::load(&directory).ok_or_else(|| Failure::new("local_stt_model_missing", "The model could not be loaded."))
}

fn workers(pieces: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(2, |count| count.get());
    (cores / 2).clamp(1, 4).min(pieces.max(1))
}

fn in_parallel<T: Send>(
    model: &Arc<QwenModel>,
    count: usize,
    stop: &AtomicBool,
    done: &(dyn Fn() + Sync),
    prepare: &(dyn Fn(&mut QwenCtx) + Sync),
    work: &(dyn Fn(&mut QwenCtx, usize) -> T + Sync),
) -> Result<Vec<T>, Failure> {
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<T>>> = Mutex::new((0..count).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..workers(count) {
            scope.spawn(|| {
                let mut session = model.new_session();
                prepare(&mut session);
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= count || stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let value = work(&mut session, index);
                    if let Ok(mut results) = results.lock() {
                        results[index] = Some(value);
                    }
                    done();
                }
            });
        }
    });
    if stop.load(Ordering::Relaxed) {
        return Err(stopped());
    }
    results
        .into_inner()
        .ok()
        .and_then(|results| results.into_iter().collect::<Option<Vec<T>>>())
        .ok_or_else(|| Failure::new("local_worker_failed", "Transcription stopped."))
}

fn floats(samples: &[i16]) -> Vec<f32> {
    samples.iter().map(|sample| f32::from(*sample) / 32768.0).collect()
}

fn milliseconds(samples: usize) -> i64 {
    (samples * 1000 / RATE) as i64
}

fn timed_words(
    aligner: &mut QwenCtx,
    samples: &[i16],
    from: usize,
    to: usize,
    text: &str,
    language: &str,
) -> Vec<Word> {
    let piece = &samples[from..to];
    let mut words: Vec<Word> = align::forced_align(aligner, &floats(piece), text, language)
        .unwrap_or_default()
        .into_iter()
        .map(|word| Word { text: word.text, start_ms: word.start_ms as i64, end_ms: word.end_ms as i64 })
        .collect();
    // The forced aligner sees the entire window. Searching backwards through
    // continuous speech would pull onsets into the preceding word or speaker.
    let offset = milliseconds(from);
    let levels = listenook_core::playback::Loudness::measure(piece, RATE as u32);
    for word in &mut words {
        let (start, end) = local::trim_silence(word.start_ms, word.end_ms, &levels);
        word.start_ms = offset + start;
        word.end_ms = offset + end;
    }
    words
}

async fn engine<T: Send + 'static>(
    progress: impl Fn(f64) + 'static,
    work: impl FnOnce(&AtomicBool, &AtomicU64) -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    let lane = Lane::take().await;
    let (stop, fraction) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(NO_FRACTION)));
    let _halt = Halt(stop.clone());
    let seen = fraction.clone();
    let _watcher = super::Ends::with(spawn(async move {
        loop {
            timer(Duration::from_millis(400)).await;
            let bits = seen.load(Ordering::Relaxed);
            if bits != NO_FRACTION {
                progress(f64::from_bits(bits));
            }
        }
    }));
    let result = blocking(move || {
        let _lane = lane;
        work(&stop, &fraction)
    })
    .await;
    result.unwrap_or_else(|_| Err(Failure::new("local_worker_failed", "Transcription stopped.")))
}

fn run_qwen3(
    samples: &[i16],
    model: &'static Model,
    hints: &[String],
    terms: &[String],
    stop: &AtomicBool,
    fraction: &AtomicU64,
) -> Result<Document, Failure> {
    let cuts = local::cut_points(samples, RATE, PIECE_SECONDS, SEARCH_SECONDS);
    let pieces: Vec<(usize, usize)> =
        std::iter::once(0).chain(cuts.iter().copied()).zip(cuts.iter().copied()).collect();
    let finished = AtomicUsize::new(0);
    let done = || {
        let finished = finished.fetch_add(1, Ordering::Relaxed) + 1;
        fraction.store((finished as f64 / (pieces.len() as f64 * 2.0)).to_bits(), Ordering::Relaxed);
    };
    let hinted: Vec<&'static str> = hints.iter().filter_map(|hint| local::language_name(hint)).collect();
    let prompt = terms.join(", ");

    let asr = load(model)?;
    let prepare = |session: &mut QwenCtx| {
        if let [only] = hinted.as_slice() {
            let _ = session.set_force_language(only);
        }
        if !prompt.is_empty() {
            let _ = session.set_prompt(&prompt);
        }
    };
    let hear = |session: &mut QwenCtx, index: usize| -> (String, &'static str) {
        let (from, to) = pieces[index];
        let audio = floats(&samples[from..to]);
        let text = transcribe::transcribe_audio(session, &audio).unwrap_or_default();
        let detected = session.detected_language.as_deref().and_then(local::known_language);
        if hinted.len() > 1 && !text.trim().is_empty() && detected.is_none_or(|name| !hinted.contains(&name)) {
            let fallback = local::language_for(hints, &text);
            let again = match session.set_force_language(fallback) {
                Ok(()) => transcribe::transcribe_audio(session, &audio).unwrap_or(text),
                Err(()) => text,
            };
            let _ = session.set_force_language("");
            return (again.trim().to_owned(), fallback);
        }
        let language = match hinted.as_slice() {
            [only] => only,
            _ => detected.unwrap_or_else(|| local::guess_language(&text)),
        };
        (text.trim().to_owned(), language)
    };
    let heard = in_parallel(&asr, pieces.len(), stop, &done, &prepare, &hear)?;
    drop(asr);

    let aligner = load(&local::ALIGNER)?;
    let time = |session: &mut QwenCtx, index: usize| -> Vec<Word> {
        let ((from, to), (text, language)) = (pieces[index], &heard[index]);
        if text.is_empty() { Vec::new() } else { timed_words(session, samples, from, to, text, language) }
    };
    let timed = in_parallel(&aligner, pieces.len(), stop, &done, &|_| (), &time)?;

    let mut document = Document::default();
    for (((from, to), (text, language)), words) in pieces.iter().zip(&heard).zip(&timed) {
        if text.is_empty() {
            continue;
        }
        let (mut segments, tokens) = local::timed_sentences(text, words, milliseconds(*to), document.segments.len());
        if segments.is_empty() {
            segments.push(listenook_core::Segment {
                id: format!("qwen3-{}", document.segments.len()),
                start_ms: milliseconds(*from),
                end_ms: milliseconds(*to),
                text: text.clone(),
                ..Default::default()
            });
        }
        let code = local::LANGUAGES.iter().find(|known| known.0 == *language).map(|known| known.1.to_owned());
        for segment in &mut segments {
            segment.language = code.clone();
        }
        document.segments.extend(segments);
        document.tokens.extend(tokens);
    }
    document.touch();
    Ok(document)
}

fn run_alignment(
    samples: &[i16],
    document: &Document,
    hints: &[String],
    qwen: bool,
    stop: &AtomicBool,
    fraction: &AtomicU64,
) -> Result<Vec<listenook_core::Token>, Failure> {
    let plan = local::plan(document);
    let aligner = load(&local::ALIGNER)?;
    let finished = AtomicUsize::new(0);
    let done = || {
        let finished = finished.fetch_add(1, Ordering::Relaxed) + 1;
        fraction.store((finished as f64 / plan.windows.len() as f64).to_bits(), Ordering::Relaxed);
    };
    let by_id: HashMap<_, _> = document.segments.iter().map(|s| (s.id.as_str(), s)).collect();
    let time = |session: &mut QwenCtx, index: usize| {
        let window = &plan.windows[index];
        let from = (window.start_ms.max(0) as usize * RATE / 1000).min(samples.len());
        let to = (window.end_ms.max(0) as usize * RATE / 1000).clamp(from, samples.len());
        let sentences: Vec<_> = window.segments.iter().filter_map(|s| by_id.get(s.id.as_str()).copied()).collect();
        let texts: Vec<&str> = sentences.iter().map(|sentence| sentence.text.as_str()).collect();
        let text = texts.join(" ");
        let words = timed_words(session, samples, from, to, &text, local::language_for(hints, &text));
        sentences.into_iter().zip(local::distribute(&words, &texts)).collect::<Vec<_>>()
    };
    let aligned = in_parallel(&aligner, plan.windows.len(), stop, &done, &|_| (), &time)?;
    let aligned = aligned.into_iter().flatten();
    if qwen {
        let words = aligned.map(|(s, words)| (s.id.as_str(), words)).collect();
        return Ok(local::qwen_tokens(document, words, duration_ms(samples)));
    }
    Ok(aligned.flat_map(|(s, words)| local::word_tokens(s, &words)).collect())
}

/// Transcribes `job` from its `samples` on this device, with the `large` Qwen3 model when it is
/// chosen, telling `progress` how far it is (`None` until it knows).
pub(crate) async fn transcribe(
    job: &Job,
    samples: Arc<Vec<i16>>,
    large: bool,
    progress: impl Fn(Option<f64>) + 'static,
) -> Result<Document, Failure> {
    let duration_ms = duration_ms(&samples);
    let provider = job.transcription_provider;
    if !offered(provider) {
        return Err(Failure::new("local_stt_unsupported", "Local transcription is not available here."));
    }
    if !provider_ready(provider, large) {
        return Err(Failure::new("local_stt_model_missing", "The model is not downloaded."));
    }
    if duration_ms > MAX_DURATION_MS {
        return Err(Failure::new("duration_limit", "The recording is too long."));
    }
    progress(None);
    let heard = move |fraction: f64| progress(Some(fraction));
    if provider == TranscriptionProvider::Qwen3Local {
        let model = qwen3_model(large);
        let (hints, terms) = (job.options.language_hints.clone(), job.options.context_terms.clone());
        return engine(heard, move |stop, fraction| run_qwen3(&samples, model, &hints, &terms, stop, fraction)).await;
    }
    let wav = temporary().join(format!("{}-local.wav", job.id));
    let (target, audio) = (wav.clone(), samples.clone());
    blocking(move || std::fs::write(target, audio::wav(&audio, RATE as u32)))
        .await
        .map_err(|_| Failure::new("local_worker_launch_failed", "The audio could not be written."))?
        .map_err(|error| Failure::new("local_worker_launch_failed", error.to_string()))?;
    private(&wav);
    let directory = directory_of(&local::MOSS).map(|path| path.display().to_string()).unwrap_or_default();
    let request = json!({
        "model_directory": directory, "audio_path": wav.display().to_string(),
        "chunk_seconds": 30, "parallel_chunks": 2, "max_new_tokens_per_chunk": 640,
        "hotwords": job.options.context_terms,
    });
    let result = worker("transcribe-moss", request, heard).await;
    let _ = std::fs::remove_file(&wav);
    Ok(local::moss_document(&result?, duration_ms))
}

/// Whether the words of `job`'s transcript can be timed on this device: one that times only its
/// sentences (a local transcription, subtitles), on a processor the aligner runs on, with the
/// aligner downloaded. Elsewhere subtitles keep the word times their cues give.
pub(crate) fn can_align(job: &Job) -> bool {
    let sentences_only = matches!(
        job.transcription_provider,
        TranscriptionProvider::MossPro | TranscriptionProvider::MossLocal | TranscriptionProvider::Qwen3Local
    ) || from_subtitles(job);
    supported() && sentences_only && job.has_transcript() && installed(&local::ALIGNER)
}

/// Whether `job`'s transcript was written beside its recording (subtitles, a podcast's captions)
/// rather than heard in it, and so may be in another language than it.
fn from_subtitles(job: &Job) -> bool {
    matches!(
        job.transcript_acquisition_mode,
        TranscriptAcquisitionMode::ImportedSubtitles | TranscriptAcquisitionMode::PublisherCaptions
    )
}

/// Times each word of `job`'s transcript in its `samples`, telling `progress` how far it is:
/// a record of how it went, and the timed words to keep (none when nothing was aligned).
pub(crate) async fn align(
    job: &Job,
    samples: Arc<Vec<i16>>,
    progress: impl Fn(f64) + 'static,
) -> (Value, Vec<listenook_core::Token>) {
    let unavailable = |code: &str| (json!({"status": "unavailable", "warning_code": code}), Vec::new());
    let Some(mut document) = job.document() else {
        return unavailable("alignment_source_missing");
    };
    if !installed(&local::ALIGNER) {
        return unavailable("alignment_model_missing");
    }
    let hints = job.options.language_hints.clone();
    let total = document.segments.len();
    if from_subtitles(job) {
        // Sentences in another language than the recording's keep the times their cues give.
        Arc::make_mut(&mut document).segments.retain(|sentence| local::may_be_said_in(&sentence.text, &hints));
    }
    let other_language = total - document.segments.len();
    let qwen = job.transcript_acquisition_mode == TranscriptAcquisitionMode::Qwen3Local;
    if qwen {
        local::repair_qwen_bounds(&mut Arc::make_mut(&mut document).segments, duration_ms(&samples));
    }
    let plan = local::plan(&document);
    if plan.windows.is_empty() {
        return unavailable(if other_language == total {
            "alignment_language_mismatch"
        } else if plan.too_long > 0 {
            "alignment_segment_too_long"
        } else {
            "alignment_no_eligible_segments"
        });
    }
    let id = job.id.clone();
    let automatic = hints.len() != 1;
    let result =
        engine(progress, move |stop, fraction| run_alignment(&samples, &document, &hints, qwen, stop, fraction)).await;
    let (tokens, failure) = match result {
        Ok(tokens) => (tokens, None),
        Err(error) => {
            log::warn!("aligning {id}: {} ({})", error.code, error.message);
            (Vec::new(), Some(error.code))
        }
    };
    let mut aligned: Vec<&str> = tokens.iter().filter_map(|token| token.segment_id.as_deref()).collect();
    aligned.dedup();
    let aligned = aligned.len();
    let (status, warning) = match (aligned, failure) {
        (0, failure) => ("failed", Some(failure.unwrap_or_else(|| "alignment_failed".into()))),
        (count, None) if count == total => ("completed", None),
        (_, _) if plan.too_long > 0 => ("partial", Some("alignment_segment_too_long".to_owned())),
        (_, _) if other_language > 0 => ("partial", Some("alignment_language_mismatch".to_owned())),
        _ => ("partial", Some("alignment_partial".to_owned())),
    };
    let mut record = json!({
        "status": status,
        "model_id": local::ALIGNER.id,
        "model_revision": local::ALIGNER.revision,
        "aligned_segments": aligned,
        "total_segments": total,
        "language_automatically_determined": automatic,
    });
    if let Some(warning) = warning {
        record["warning_code"] = json!(warning);
    }
    (record, if aligned > 0 { tokens } else { Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires LISTENOOK_DATA_DIR with a local Qwen job, its audio and aligner"]
    fn real_qwen_timing_preserves_the_transcript() {
        let root = PathBuf::from(std::env::var_os("LISTENOOK_DATA_DIR").expect("fixture folder"));
        let job = persist::load_jobs(&root)
            .into_iter()
            .find(|j| j.transcript_acquisition_mode == TranscriptAcquisitionMode::Qwen3Local && j.has_transcript())
            .expect("completed Qwen transcript");
        let audio = super::super::audio::decode(Path::new(&job.source_path), RATE as u32).expect("audio");
        let original = job.document().unwrap();
        let mut doc = (*original).clone();
        local::repair_qwen_bounds(&mut doc.segments, duration_ms(&audio));
        let aligned = run_alignment(
            &audio,
            &doc,
            &job.options.language_hints,
            true,
            &AtomicBool::new(false),
            &Default::default(),
        )
        .unwrap();
        assert!(!aligned.is_empty());
        let mut result = (*original).clone();
        local::take_aligned(&mut result, aligned, true);
        assert_eq!(result.segments.len(), original.segments.len());
        for (s, before) in result.segments.iter().zip(&original.segments) {
            let mut expected = before.clone();
            expected.start_ms = s.start_ms;
            expected.end_ms = s.end_ms;
            assert_eq!(s, &expected);
            let words = result.tokens.iter().filter(|w| w.segment_id.as_ref() == Some(&s.id));
            let mut last = s.start_ms;
            for word in words {
                assert!(last <= word.start_ms && word.start_ms < word.end_ms && word.end_ms <= s.end_ms);
                last = word.end_ms;
            }
        }
        eprintln!("Verified {} sentences and {} tokens", result.segments.len(), result.tokens.len());
    }
}
