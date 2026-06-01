// Idiomatic JS wrapper over the raw WeaveFFI N-API addon.
//
// The addon exposes flat functions (whisper_load_model, whisper_transcribe_file,
// ...) operating on opaque BigInt handles — the direct projection of the C ABI.
// This module wraps them in small classes with automatic resource handling so
// app code (React Native + NativeScript) stays clean and identical.

'use strict';

const { loadAddon } = require('./loader');

const addon = loadAddon();

/** A materialized transcript. Call `free()` when done (or use `transcribe*`'s
 *  returned plain object, which is already detached from native memory). */
class Transcript {
  constructor(handle) {
    this._handle = handle; // BigInt
  }

  get language() {
    return addon.whisper_transcript_language(this._handle);
  }

  get fullText() {
    return addon.whisper_transcript_full_text(this._handle);
  }

  get durationMs() {
    return addon.whisper_transcript_duration_ms(this._handle);
  }

  get segmentCount() {
    return addon.whisper_transcript_segment_count(this._handle);
  }

  segment(index) {
    return {
      startMs: addon.whisper_transcript_segment_start_ms(this._handle, index),
      endMs: addon.whisper_transcript_segment_end_ms(this._handle, index),
      text: addon.whisper_transcript_segment_text(this._handle, index),
    };
  }

  get segments() {
    const out = [];
    for (let i = 0; i < this.segmentCount; i += 1) out.push(this.segment(i));
    return out;
  }

  /** Snapshot everything into a plain JS object and release native memory. */
  toJSON() {
    const result = {
      language: this.language,
      fullText: this.fullText,
      durationMs: this.durationMs,
      segments: this.segments,
    };
    this.free();
    return result;
  }

  free() {
    if (this._handle !== undefined) {
      addon.whisper_free_transcript(this._handle);
      this._handle = undefined;
    }
  }
}

/** A loaded whisper model. */
class Model {
  constructor(handle) {
    this._handle = handle; // BigInt
  }

  static load(modelPath) {
    return new Model(addon.whisper_load_model(modelPath));
  }

  info() {
    return addon.whisper_model_info(this._handle);
  }

  /** Transcribe a 16 kHz mono WAV file. Returns a Transcript. */
  transcribeFile(wavPath, language = null) {
    return new Transcript(
      addon.whisper_transcribe_file(this._handle, wavPath, language),
    );
  }

  free() {
    if (this._handle !== undefined) {
      addon.whisper_free_model(this._handle);
      this._handle = undefined;
    }
  }
}

/** The linked whisper.cpp / core version string. */
function version() {
  return addon.whisper_version();
}

module.exports = { Model, Transcript, version, addon };
