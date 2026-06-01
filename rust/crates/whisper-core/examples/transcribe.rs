//! End-to-end smoke test for the native core, exercised through the *C ABI*
//! exactly as the generated bindings do (no Rust convenience wrappers).
//!
//! Usage:
//!     cargo run -p whisper-core --example transcribe -- <model.bin> <audio.wav> [lang]
//!
//! Example:
//!     cargo run -p whisper-core --example transcribe -- \
//!         ../../models/ggml-base.en.bin ../../assets/jfk.wav en

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use weaveffi::*;
use weaveffi_abi::weaveffi_error;

fn take_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: the core returns NUL-terminated strings allocated by weaveffi-abi.
    let s = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
    weaveffi_free_string(ptr);
    s
}

fn check(err: &weaveffi_error, what: &str) {
    if err.code != 0 {
        let msg = if err.message.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(err.message) }
                .to_string_lossy()
                .into_owned()
        };
        eprintln!("error during {what}: ({}) {msg}", err.code);
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: transcribe <model.bin> <audio.wav> [lang]");
        std::process::exit(2);
    }
    let model_path = CString::new(args[1].clone()).unwrap();
    let wav_path = CString::new(args[2].clone()).unwrap();
    let lang = args.get(3).cloned();
    let lang_c = lang.as_ref().map(|l| CString::new(l.clone()).unwrap());
    let lang_ptr = lang_c
        .as_ref()
        .map(|c| c.as_ptr())
        .unwrap_or(std::ptr::null());

    let mut err = weaveffi_error::default();

    let version = take_string(weaveffi_whisper_version(&mut err));
    check(&err, "version");
    println!("core: {version}");

    let model = weaveffi_whisper_load_model(model_path.as_ptr(), &mut err);
    check(&err, "load_model");
    println!("loaded model handle = {model}");

    let info = weaveffi_whisper_model_info(model, &mut err);
    check(&err, "model_info");
    println!(
        "model: multilingual={} vocab={} audio_ctx={}",
        weaveffi_whisper_ModelInfo_get_multilingual(info),
        weaveffi_whisper_ModelInfo_get_vocab_size(info),
        weaveffi_whisper_ModelInfo_get_audio_ctx(info),
    );
    weaveffi_whisper_ModelInfo_destroy(info);

    println!("transcribing {}...", args[2]);
    let t = weaveffi_whisper_transcribe_file(model, wav_path.as_ptr(), lang_ptr, &mut err);
    check(&err, "transcribe_file");

    let detected = take_string(weaveffi_whisper_transcript_language(t, &mut err));
    check(&err, "transcript_language");
    let duration = weaveffi_whisper_transcript_duration_ms(t, &mut err);
    check(&err, "transcript_duration_ms");
    let count = weaveffi_whisper_transcript_segment_count(t, &mut err);
    check(&err, "transcript_segment_count");

    println!("\n--- transcript ({detected}, {duration} ms, {count} segments) ---");
    for i in 0..count {
        let start = weaveffi_whisper_transcript_segment_start_ms(t, i, &mut err);
        let end = weaveffi_whisper_transcript_segment_end_ms(t, i, &mut err);
        let text = take_string(weaveffi_whisper_transcript_segment_text(t, i, &mut err));
        println!("[{start:>6} -> {end:>6} ms] {text}");
    }

    let full = take_string(weaveffi_whisper_transcript_full_text(t, &mut err));
    println!("\nfull: {full}");

    weaveffi_whisper_free_transcript(t, &mut err);
    weaveffi_whisper_free_model(model, &mut err);
}
