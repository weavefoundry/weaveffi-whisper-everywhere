// Headless check that the Flutter app's dart:ffi path reaches the native core.
//
//   WEAVEFFI_LIBRARY=/abs/dist/libweaveffi.dylib \
//   WHISPER_MODEL=/abs/models/ggml-tiny.en.bin \
//   dart run tool/ffi_smoke.dart /abs/assets/jfk.wav
//
// Uses the exact same WhisperService the UI uses.

import 'dart:io';
import '../lib/whisper_service.dart';

void main(List<String> args) {
  final model = Platform.environment['WHISPER_MODEL'];
  if (model == null || model.isEmpty) {
    stderr.writeln('set WHISPER_MODEL');
    exit(2);
  }
  final wav = args.isNotEmpty ? args[0] : 'assets/jfk.wav';

  print('core: ${WhisperService.version()}');
  final t = WhisperService.transcribeFile(model, wav, language: 'en');
  print('--- ${t.language} · ${t.durationMs} ms · ${t.segments.length} segments ---');
  for (final s in t.segments) {
    print('[${s.startMs}-${s.endMs} ms] ${s.text}');
  }
  print('full: ${t.fullText}');
}
