// Headless proof that the WeaveFFI-generated Dart binding (the one Flutter uses)
// drives the native whisper core over dart:ffi.
//
//   WEAVEFFI_LIBRARY=/abs/dist/libweaveffi.dylib \
//   dart run bin/smoke.dart /abs/models/ggml-tiny.en.bin /abs/assets/jfk.wav

import 'dart:io';
import 'package:weaveffi/weaveffi.dart' as core;

void main(List<String> args) {
  if (args.length < 2) {
    stderr.writeln('usage: smoke.dart <model.bin> <audio.wav>');
    exit(2);
  }
  final model = core.loadModel(args[0]);
  print('core: ${core.version()}');
  final t = core.transcribeFile(model, args[1], 'en');
  final n = core.transcriptSegmentCount(t);
  print('--- ${core.transcriptLanguage(t)} · '
      '${core.transcriptDurationMs(t)} ms · $n segments ---');
  for (var i = 0; i < n; i++) {
    print('[${core.transcriptSegmentStartMs(t, i)}-'
        '${core.transcriptSegmentEndMs(t, i)} ms] '
        '${core.transcriptSegmentText(t, i)}');
  }
  print('full: ${core.transcriptFullText(t)}');
  core.freeTranscript(t);
  core.freeModel(model);
}
