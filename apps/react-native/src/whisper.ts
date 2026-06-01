// React Native's view of the shared native core.
//
// This imports the SAME `@weaveffi-whisper/core` package that the Node CLI and
// the NativeScript app use. That package wraps the WeaveFFI-generated N-API
// addon (`weaveffi_addon` → the `weaveffi_whisper_*` C ABI → whisper.cpp).
//
// In React Native, the `.node` addon is loaded by `react-native-node-api`,
// which bundles native addons into the app and patches `require()` so that the
// `require('./native/index.node')` inside the package resolves on-device. The
// JS you write here is byte-for-byte identical to the Node path.

import { Model, version, type TranscriptJSON } from '@weaveffi-whisper/core';

export type { TranscriptJSON };

export function coreVersion(): string {
  return version();
}

/** Load a model, transcribe a 16 kHz mono WAV file, return a plain object. */
export function transcribeFile(
  modelPath: string,
  wavPath: string,
  language: string | null = 'en',
): TranscriptJSON {
  const model = Model.load(modelPath);
  try {
    const t = model.transcribeFile(wavPath, language);
    return t.toJSON(); // snapshots + frees the native transcript
  } finally {
    model.free();
  }
}
