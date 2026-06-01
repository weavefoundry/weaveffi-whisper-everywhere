// Flutter's view of the shared native core.
//
// This file does NOT re-implement anything: it calls the WeaveFFI-generated
// Dart binding (`package:weaveffi/weaveffi.dart`), which uses `dart:ffi` to call
// the same `weaveffi_whisper_*` C ABI symbols that the React Native and
// NativeScript apps reach through the N-API addon. One IDL, one native library.

import 'package:weaveffi/weaveffi.dart' as core;

/// A timestamped transcript segment.
class Segment {
  final int startMs;
  final int endMs;
  final String text;
  const Segment(this.startMs, this.endMs, this.text);
}

/// A materialized transcription result, detached from native memory.
class Transcript {
  final String language;
  final String fullText;
  final int durationMs;
  final List<Segment> segments;
  const Transcript({
    required this.language,
    required this.fullText,
    required this.durationMs,
    required this.segments,
  });
}

class WhisperService {
  /// The linked whisper.cpp / core version string.
  static String version() => core.version();

  /// Load a model, transcribe a 16 kHz mono WAV file, and return a detached
  /// [Transcript]. All native handles are released before returning.
  static Transcript transcribeFile(
    String modelPath,
    String wavPath, {
    String? language,
  }) {
    final model = core.loadModel(modelPath);
    try {
      final t = core.transcribeFile(model, wavPath, language);
      try {
        final count = core.transcriptSegmentCount(t);
        final segments = <Segment>[
          for (var i = 0; i < count; i++)
            Segment(
              core.transcriptSegmentStartMs(t, i),
              core.transcriptSegmentEndMs(t, i),
              core.transcriptSegmentText(t, i),
            ),
        ];
        return Transcript(
          language: core.transcriptLanguage(t),
          fullText: core.transcriptFullText(t),
          durationMs: core.transcriptDurationMs(t),
          segments: segments,
        );
      } finally {
        core.freeTranscript(t);
      }
    } finally {
      core.freeModel(model);
    }
  }

  /// Metadata for a model (loads + frees it).
  static ({bool multilingual, int vocabSize, int audioCtx}) inspectModel(
    String modelPath,
  ) {
    final model = core.loadModel(modelPath);
    try {
      final info = core.modelInfo(model);
      try {
        return (
          multilingual: info.multilingual,
          vocabSize: info.vocabSize,
          audioCtx: info.audioCtx,
        );
      } finally {
        info.dispose();
      }
    } finally {
      core.freeModel(model);
    }
  }
}
