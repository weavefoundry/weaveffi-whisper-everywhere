import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:path_provider/path_provider.dart' as pp;

import 'whisper_service.dart';

void main() {
  runApp(const WhisperApp());
}

class WhisperApp extends StatelessWidget {
  const WhisperApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'whisper · Flutter (dart:ffi)',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        colorSchemeSeed: const Color(0xFF6C5CE7),
        brightness: Brightness.dark,
        useMaterial3: true,
      ),
      home: const HomePage(),
    );
  }
}

class HomePage extends StatefulWidget {
  const HomePage({super.key});

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  // Default the model path from the WHISPER_MODEL env var when present, so
  // `WHISPER_MODEL=$PWD/models/ggml-tiny.en.bin flutter run` just works.
  final _modelCtrl = TextEditingController(
    text: Platform.environment['WHISPER_MODEL'] ?? '',
  );
  String _coreVersion = '(loading…)';
  String _status = 'Idle';
  bool _busy = false;
  Transcript? _result;

  @override
  void initState() {
    super.initState();
    try {
      _coreVersion = WhisperService.version();
    } catch (e) {
      _coreVersion = 'error: $e';
    }
  }

  /// The bundled jfk.wav is an asset; copy it to a real file path so the native
  /// core (which takes a filesystem path) can read it.
  Future<String> _bundledWavPath() async {
    final bytes = await rootBundle.load('assets/jfk.wav');
    final dir = await pp.getTemporaryDirectory();
    final file = File('${dir.path}/jfk.wav');
    await file.writeAsBytes(bytes.buffer.asUint8List(), flush: true);
    return file.path;
  }

  Future<void> _transcribe() async {
    final model = _modelCtrl.text.trim();
    if (model.isEmpty) {
      setState(() => _status = 'Set a model path first (e.g. models/ggml-tiny.en.bin)');
      return;
    }
    setState(() {
      _busy = true;
      _status = 'Transcribing on-device…';
      _result = null;
    });
    try {
      final wav = await _bundledWavPath();
      // Run off the UI thread frame; whisper is CPU-bound.
      final t = await Future(() =>
          WhisperService.transcribeFile(model, wav, language: 'en'));
      setState(() {
        _result = t;
        _status = 'Done · ${t.language} · ${t.durationMs} ms · '
            '${t.segments.length} segments';
      });
    } catch (e) {
      setState(() => _status = 'Error: $e');
    } finally {
      setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('whisper-everywhere · Flutter'),
      ),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Card(
              child: ListTile(
                leading: const Icon(Icons.memory),
                title: const Text('Native core (dart:ffi → C ABI → whisper.cpp)'),
                subtitle: Text(_coreVersion),
              ),
            ),
            const SizedBox(height: 12),
            TextField(
              controller: _modelCtrl,
              decoration: const InputDecoration(
                labelText: 'ggml model path',
                hintText: '/abs/path/to/models/ggml-tiny.en.bin',
                border: OutlineInputBorder(),
              ),
            ),
            const SizedBox(height: 12),
            FilledButton.icon(
              onPressed: _busy ? null : _transcribe,
              icon: _busy
                  ? const SizedBox(
                      width: 18,
                      height: 18,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Icon(Icons.graphic_eq),
              label: const Text('Transcribe bundled jfk.wav'),
            ),
            const SizedBox(height: 8),
            Text(_status, style: Theme.of(context).textTheme.bodySmall),
            const Divider(height: 24),
            Expanded(
              child: _result == null
                  ? const Center(child: Text('No transcript yet'))
                  : ListView(
                      children: [
                        SelectableText(
                          _result!.fullText,
                          style: Theme.of(context).textTheme.titleMedium,
                        ),
                        const SizedBox(height: 16),
                        ..._result!.segments.map(
                          (s) => ListTile(
                            dense: true,
                            leading: Text('${s.startMs}–${s.endMs}\nms',
                                style: const TextStyle(fontSize: 11)),
                            title: Text(s.text),
                          ),
                        ),
                      ],
                    ),
            ),
          ],
        ),
      ),
    );
  }
}
