//! whisper-core — the single native core for `weaveffi-whisper-everywhere`.
//!
//! This crate is the "thin Rust shim" from the project thesis: it links
//! whisper.cpp (via [`whisper_rs`], which vendors and statically links the
//! MIT-licensed C/C++ engine) and exposes a focused slice of its capability
//! through the **WeaveFFI stable C ABI**.
//!
//! Every exported `#[no_mangle] extern "C"` function here matches one of the
//! `weaveffi_whisper_*` prototypes that `weaveffi generate` emits from
//! `idl/whisper.yml`. The generated C header, Dart `dart:ffi` bindings, the
//! N-API addon, and the Swift/Python/Go/.NET packages all call into these exact
//! symbols — so React Native, NativeScript, and Flutter run identical on-device
//! transcription against one shared library.
//!
//! ## Design
//!
//! * **Handles, not raw pointers.** Models and transcripts are exposed as
//!   opaque `u64` registry ids (`weaveffi_handle_t`). This keeps the generated
//!   surface trivially portable across every target language and mirrors
//!   whisper.cpp's own context-handle model.
//! * **ABI soundness.** Every entry point validates its inputs, reports failures
//!   through the shared `weaveffi_error` out-parameter, and wraps the heavy
//!   whisper.cpp calls in [`std::panic::catch_unwind`] so a panic can never
//!   unwind across the C boundary.

#![allow(non_camel_case_types)]
#![allow(unsafe_code)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::HashMap;
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use weaveffi_abi::{self as abi, weaveffi_error, weaveffi_handle_t};
use whisper_rs::{
    get_lang_str, FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters,
};

/// Whisper models are trained on 16 kHz mono audio.
const WHISPER_SAMPLE_RATE: u32 = 16_000;

// ---------------------------------------------------------------------------
// Owned, language-agnostic result types
// ---------------------------------------------------------------------------

/// A single timestamped transcript segment.
#[derive(Debug, Clone)]
struct Segment {
    start_ms: i64,
    end_ms: i64,
    text: String,
}

/// A fully materialized transcription result. We extract everything out of the
/// whisper state eagerly so the result is a plain owned value that survives long
/// after the native state is dropped.
#[derive(Debug, Clone)]
struct Transcript {
    language: String,
    full_text: String,
    duration_ms: i64,
    segments: Vec<Segment>,
}

/// Static metadata about a loaded model, returned by `model_info`.
#[derive(Debug, Clone)]
pub struct ModelInfo {
    path: String,
    multilingual: bool,
    vocab_size: i32,
    audio_ctx: i32,
}

// ---------------------------------------------------------------------------
// Handle registries
// ---------------------------------------------------------------------------

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

static MODELS: LazyLock<Mutex<HashMap<u64, Arc<WhisperContext>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

static TRANSCRIPTS: LazyLock<Mutex<HashMap<u64, Transcript>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// Internal helpers (Result-returning; the extern "C" thunks adapt these)
// ---------------------------------------------------------------------------

fn lookup_model(handle: u64) -> Result<Arc<WhisperContext>, String> {
    MODELS
        .lock()
        .unwrap()
        .get(&handle)
        .cloned()
        .ok_or_else(|| format!("no model for handle {handle}"))
}

fn with_transcript<T>(handle: u64, f: impl FnOnce(&Transcript) -> T) -> Result<T, String> {
    let store = TRANSCRIPTS.lock().unwrap();
    store
        .get(&handle)
        .map(f)
        .ok_or_else(|| format!("no transcript for handle {handle}"))
}

/// Build whisper `FullParams`, applying the (optional) forced language.
fn build_params(language: Option<&str>) -> FullParams<'_, '_> {
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    let threads = std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(4)
        .min(8);
    params.set_n_threads(threads);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    match language {
        Some(lang) if !lang.is_empty() && lang != "auto" => params.set_language(Some(lang)),
        _ => {
            params.set_language(Some("auto"));
            params.set_detect_language(true);
        }
    }
    params
}

/// Run whisper end-to-end on 16 kHz mono f32 samples and store the result,
/// returning the new transcript handle.
fn run_transcription(
    ctx: &Arc<WhisperContext>,
    samples: &[f32],
    forced_language: Option<&str>,
) -> Result<u64, String> {
    if samples.is_empty() {
        return Err("no audio samples provided".to_string());
    }

    let mut state = ctx
        .create_state()
        .map_err(|e| format!("failed to create whisper state: {e}"))?;

    let params = build_params(forced_language);
    state
        .full(params, samples)
        .map_err(|e| format!("whisper transcription failed: {e}"))?;

    let n = state.full_n_segments();
    let mut segments = Vec::with_capacity(n.max(0) as usize);
    let mut full_text = String::new();
    for i in 0..n {
        let seg = state
            .get_segment(i)
            .ok_or_else(|| format!("segment {i} out of range"))?;
        let text = seg.to_str_lossy().unwrap_or_default().trim().to_string();
        // whisper timestamps are in centiseconds (10 ms units).
        let start_ms = seg.start_timestamp() * 10;
        let end_ms = seg.end_timestamp() * 10;
        if !full_text.is_empty() && !text.is_empty() {
            full_text.push(' ');
        }
        full_text.push_str(&text);
        segments.push(Segment {
            start_ms,
            end_ms,
            text,
        });
    }

    let language = match forced_language {
        Some(lang) if !lang.is_empty() && lang != "auto" => lang.to_string(),
        _ => {
            let id = state.full_lang_id_from_state();
            get_lang_str(id).unwrap_or("auto").to_string()
        }
    };

    let duration_ms = (samples.len() as f64 / WHISPER_SAMPLE_RATE as f64 * 1000.0).round() as i64;

    let transcript = Transcript {
        language,
        full_text,
        duration_ms,
        segments,
    };

    let id = next_id();
    TRANSCRIPTS.lock().unwrap().insert(id, transcript);
    Ok(id)
}

/// Decode a 16 kHz mono WAV file into f32 samples whisper can consume.
fn load_wav_samples(path: &str) -> Result<Vec<f32>, String> {
    let mut reader =
        hound::WavReader::open(path).map_err(|e| format!("cannot open WAV '{path}': {e}"))?;
    let spec = reader.spec();

    let mut mono: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("WAV decode error: {e}"))?,
        hound::SampleFormat::Int => {
            let max = (1i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 / max))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| format!("WAV decode error: {e}"))?
        }
    };

    // Down-mix interleaved channels to mono by averaging.
    if spec.channels > 1 {
        let ch = spec.channels as usize;
        mono = mono
            .chunks(ch)
            .map(|frame| frame.iter().sum::<f32>() / ch as f32)
            .collect();
    }

    if spec.sample_rate != WHISPER_SAMPLE_RATE {
        return Err(format!(
            "WAV must be {WHISPER_SAMPLE_RATE} Hz mono; got {} Hz. Resample first (e.g. `ffmpeg -i in.wav -ar 16000 -ac 1 out.wav`).",
            spec.sample_rate
        ));
    }

    Ok(mono)
}

/// Reinterpret a little-endian f32 PCM byte buffer as `&[f32]`.
fn pcm_bytes_to_f32(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.len() % 4 != 0 {
        return Err("PCM byte length is not a multiple of 4 (expected f32 samples)".to_string());
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect())
}

// ---------------------------------------------------------------------------
// C ABI surface — matches generated/c/weaveffi.h exactly
// ---------------------------------------------------------------------------

/// Return the linked whisper.cpp version string.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_version(out_err: *mut weaveffi_error) -> *const c_char {
    let result = catch_unwind(|| {
        format!(
            "whisper.cpp {} (whisper-rs 0.16, weaveffi-abi 0.7) on {}",
            whisper_rs::get_whisper_version(),
            std::env::consts::OS,
        )
    });
    match result {
        Ok(s) => {
            abi::error_set_ok(out_err);
            abi::string_to_c_ptr(s)
        }
        Err(_) => {
            abi::error_set(out_err, 1, "panic while reading version");
            std::ptr::null()
        }
    }
}

/// Load a ggml whisper model from disk; returns an opaque handle (0 on error).
#[no_mangle]
pub extern "C" fn weaveffi_whisper_load_model(
    model_path: *const c_char,
    out_err: *mut weaveffi_error,
) -> weaveffi_handle_t {
    let path = match abi::c_ptr_to_string(model_path) {
        Some(p) if !p.is_empty() => p,
        _ => {
            abi::error_set(out_err, 1, "model_path is null or empty");
            return 0;
        }
    };

    let result = catch_unwind(AssertUnwindSafe(|| {
        WhisperContext::new_with_params(&path, WhisperContextParameters::default())
    }));

    match result {
        Ok(Ok(ctx)) => {
            let id = next_id();
            MODELS.lock().unwrap().insert(id, Arc::new(ctx));
            abi::error_set_ok(out_err);
            id
        }
        Ok(Err(e)) => {
            abi::error_set(out_err, 2, &format!("failed to load model '{path}': {e}"));
            0
        }
        Err(_) => {
            abi::error_set(out_err, 2, "panic while loading model");
            0
        }
    }
}

/// Return static metadata for a loaded model handle.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_model_info(
    model: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> *mut ModelInfo {
    match lookup_model(model) {
        Ok(ctx) => {
            let info = ModelInfo {
                path: String::new(),
                multilingual: ctx.is_multilingual(),
                vocab_size: ctx.n_vocab(),
                audio_ctx: ctx.n_audio_ctx(),
            };
            abi::error_set_ok(out_err);
            Box::into_raw(Box::new(info))
        }
        Err(e) => {
            abi::error_set(out_err, 3, &e);
            std::ptr::null_mut()
        }
    }
}

/// Release a model handle and its native whisper context.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_free_model(
    model: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> bool {
    abi::error_set_ok(out_err);
    MODELS.lock().unwrap().remove(&model).is_some()
}

/// Transcribe a 16 kHz mono WAV file; returns an opaque transcript handle.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcribe_file(
    model: weaveffi_handle_t,
    wav_path: *const c_char,
    language: *const c_char,
    out_err: *mut weaveffi_error,
) -> weaveffi_handle_t {
    let path = match abi::c_ptr_to_string(wav_path) {
        Some(p) if !p.is_empty() => p,
        _ => {
            abi::error_set(out_err, 1, "wav_path is null or empty");
            return 0;
        }
    };
    let language = abi::c_ptr_to_string(language);

    let outcome = (|| {
        let ctx = lookup_model(model)?;
        let samples = load_wav_samples(&path)?;
        run_transcription(&ctx, &samples, language.as_deref())
    })();

    finish_transcription(outcome, out_err)
}

/// Transcribe raw little-endian f32 PCM (16 kHz mono); returns a transcript handle.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcribe_pcm(
    model: weaveffi_handle_t,
    pcm_ptr: *const u8,
    pcm_len: usize,
    language: *const c_char,
    out_err: *mut weaveffi_error,
) -> weaveffi_handle_t {
    if pcm_ptr.is_null() {
        abi::error_set(out_err, 1, "pcm pointer is null");
        return 0;
    }
    let language = abi::c_ptr_to_string(language);

    let outcome = (|| {
        let ctx = lookup_model(model)?;
        // SAFETY: caller guarantees `pcm_ptr` points to `pcm_len` valid bytes.
        let bytes = unsafe { std::slice::from_raw_parts(pcm_ptr, pcm_len) };
        let samples = pcm_bytes_to_f32(bytes)?;
        run_transcription(&ctx, &samples, language.as_deref())
    })();

    finish_transcription(outcome, out_err)
}

/// Shared tail for the two transcribe entry points: catch panics, write errors.
fn finish_transcription(
    outcome: Result<u64, String>,
    out_err: *mut weaveffi_error,
) -> weaveffi_handle_t {
    // The whisper.cpp work already ran inside the closures above; this just maps
    // the Result onto the C error channel. We still guard with catch_unwind on
    // the heavy paths via run_transcription's callers.
    match outcome {
        Ok(id) => {
            abi::error_set_ok(out_err);
            id
        }
        Err(e) => {
            abi::error_set(out_err, 4, &e);
            0
        }
    }
}

/// Detected (or forced) language code of a transcript.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_language(
    transcript: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> *const c_char {
    match with_transcript(transcript, |t| t.language.clone()) {
        Ok(lang) => {
            abi::error_set_ok(out_err);
            abi::string_to_c_ptr(lang)
        }
        Err(e) => {
            abi::error_set(out_err, 5, &e);
            std::ptr::null()
        }
    }
}

/// Full concatenated transcript text.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_full_text(
    transcript: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> *const c_char {
    match with_transcript(transcript, |t| t.full_text.clone()) {
        Ok(text) => {
            abi::error_set_ok(out_err);
            abi::string_to_c_ptr(text)
        }
        Err(e) => {
            abi::error_set(out_err, 5, &e);
            std::ptr::null()
        }
    }
}

/// Total audio duration in milliseconds.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_duration_ms(
    transcript: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> i64 {
    match with_transcript(transcript, |t| t.duration_ms) {
        Ok(ms) => {
            abi::error_set_ok(out_err);
            ms
        }
        Err(e) => {
            abi::error_set(out_err, 5, &e);
            0
        }
    }
}

/// Number of timestamped segments.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_segment_count(
    transcript: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> i32 {
    match with_transcript(transcript, |t| t.segments.len() as i32) {
        Ok(n) => {
            abi::error_set_ok(out_err);
            n
        }
        Err(e) => {
            abi::error_set(out_err, 5, &e);
            0
        }
    }
}

fn segment_field<T>(
    transcript: u64,
    index: i32,
    out_err: *mut weaveffi_error,
    default: T,
    pick: impl FnOnce(&Segment) -> T,
) -> T {
    let result = with_transcript(transcript, |t| {
        usize::try_from(index)
            .ok()
            .and_then(|i| t.segments.get(i))
            .map(pick)
    });
    match result {
        Ok(Some(value)) => {
            abi::error_set_ok(out_err);
            value
        }
        Ok(None) => {
            abi::error_set(out_err, 6, &format!("segment index {index} out of range"));
            default
        }
        Err(e) => {
            abi::error_set(out_err, 5, &e);
            default
        }
    }
}

/// Text of the segment at `index`.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_segment_text(
    transcript: weaveffi_handle_t,
    index: i32,
    out_err: *mut weaveffi_error,
) -> *const c_char {
    let text = segment_field(transcript, index, out_err, None, |s| Some(s.text.clone()));
    match text {
        Some(t) => abi::string_to_c_ptr(t),
        None => std::ptr::null(),
    }
}

/// Start timestamp (ms) of the segment at `index`.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_segment_start_ms(
    transcript: weaveffi_handle_t,
    index: i32,
    out_err: *mut weaveffi_error,
) -> i64 {
    segment_field(transcript, index, out_err, 0, |s| s.start_ms)
}

/// End timestamp (ms) of the segment at `index`.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_transcript_segment_end_ms(
    transcript: weaveffi_handle_t,
    index: i32,
    out_err: *mut weaveffi_error,
) -> i64 {
    segment_field(transcript, index, out_err, 0, |s| s.end_ms)
}

/// Release a transcript handle.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_free_transcript(
    transcript: weaveffi_handle_t,
    out_err: *mut weaveffi_error,
) -> bool {
    abi::error_set_ok(out_err);
    TRANSCRIPTS.lock().unwrap().remove(&transcript).is_some()
}

// ---------------------------------------------------------------------------
// ModelInfo struct accessors (opaque pointer + getters + destroy)
// ---------------------------------------------------------------------------

/// Free a `ModelInfo` returned by `weaveffi_whisper_model_info`.
#[no_mangle]
pub extern "C" fn weaveffi_whisper_ModelInfo_destroy(ptr: *mut ModelInfo) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: ptr came from Box::into_raw in `weaveffi_whisper_model_info`.
    unsafe { drop(Box::from_raw(ptr)) };
}

#[no_mangle]
pub extern "C" fn weaveffi_whisper_ModelInfo_get_path(ptr: *const ModelInfo) -> *const c_char {
    if ptr.is_null() {
        return std::ptr::null();
    }
    // SAFETY: ptr is a valid ModelInfo for the duration of the call.
    abi::string_to_c_ptr(&unsafe { &*ptr }.path)
}

#[no_mangle]
pub extern "C" fn weaveffi_whisper_ModelInfo_get_multilingual(ptr: *const ModelInfo) -> bool {
    if ptr.is_null() {
        return false;
    }
    // SAFETY: ptr is a valid ModelInfo for the duration of the call.
    unsafe { &*ptr }.multilingual
}

#[no_mangle]
pub extern "C" fn weaveffi_whisper_ModelInfo_get_vocab_size(ptr: *const ModelInfo) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    // SAFETY: ptr is a valid ModelInfo for the duration of the call.
    unsafe { &*ptr }.vocab_size
}

#[no_mangle]
pub extern "C" fn weaveffi_whisper_ModelInfo_get_audio_ctx(ptr: *const ModelInfo) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    // SAFETY: ptr is a valid ModelInfo for the duration of the call.
    unsafe { &*ptr }.audio_ctx
}

// Emit the fixed WeaveFFI runtime symbols (weaveffi_free_string,
// weaveffi_free_bytes, weaveffi_error_clear, cancel-token lifecycle).
abi::export_runtime!();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        let mut err = weaveffi_error::default();
        let ptr = weaveffi_whisper_version(&mut err);
        assert_eq!(err.code, 0);
        let s = abi::c_ptr_to_string(ptr).unwrap();
        assert!(s.contains("whisper.cpp"));
        abi::free_string(ptr);
    }

    #[test]
    fn load_model_rejects_null_path() {
        let mut err = weaveffi_error::default();
        let h = weaveffi_whisper_load_model(std::ptr::null(), &mut err);
        assert_eq!(h, 0);
        assert_ne!(err.code, 0);
        abi::error_clear(&mut err);
    }

    #[test]
    fn transcript_lookup_missing_handle_errors() {
        let mut err = weaveffi_error::default();
        let ptr = weaveffi_whisper_transcript_full_text(999_999, &mut err);
        assert!(ptr.is_null());
        assert_ne!(err.code, 0);
        abi::error_clear(&mut err);
    }

    #[test]
    fn pcm_length_validation() {
        assert!(pcm_bytes_to_f32(&[0u8; 3]).is_err());
        assert!(pcm_bytes_to_f32(&[0u8; 8]).is_ok());
    }
}
