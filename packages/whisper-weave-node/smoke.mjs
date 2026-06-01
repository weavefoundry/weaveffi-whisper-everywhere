// Node smoke test: drive the shared core through the generated N-API addon.
//
//   node smoke.mjs [model.bin] [audio.wav] [lang]
//
// Proves the JS -> N-API -> C ABI -> whisper.cpp path works under plain Node,
// the same path React Native and NativeScript take at runtime.

import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const require = createRequire(import.meta.url);
const { Model, version } = require('./index.js');

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, '..', '..');

const model = process.argv[2] ?? path.join(repo, 'models', 'ggml-tiny.en.bin');
const audio = process.argv[3] ?? path.join(repo, 'assets', 'jfk.wav');
const lang = process.argv[4] ?? 'en';

console.log('core:', version());

const m = Model.load(model);
const info = m.info();
console.log('model:', info);

const t = m.transcribeFile(audio, lang);
console.log(`\n--- transcript (${t.language}, ${t.durationMs} ms, ${t.segmentCount} segments) ---`);
for (const s of t.segments) {
  console.log(`[${String(s.startMs).padStart(6)} -> ${String(s.endMs).padStart(6)} ms] ${s.text}`);
}
console.log('\nfull:', t.fullText);

t.free();
m.free();
