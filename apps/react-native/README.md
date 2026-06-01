# React Native (Expo) app — whisper via `react-native-node-api`

This Expo app imports the shared `@weaveffi-whisper/core` package — the *same*
JavaScript the Node CLI and the NativeScript app use — and loads the
WeaveFFI-generated N-API addon through
[`react-native-node-api`](https://github.com/callstackincubator/react-native-node-api).

## Files that matter

- `src/whisper.ts` — re-exports the shared core (`Model`, `version`,
  `transcribeFile`) with RN-friendly types. Identical logic to the Node path.
- `App.tsx` — the UI (core version, model path field, "Transcribe" → segments).
- `babel.config.js` — enables `react-native-node-api/babel-plugin`, which
  rewrites `require('*.node')` so the addon is bundled and the on-device N-API
  host resolves it.
- `package.json` — depends on `@weaveffi-whisper/core` (file: link),
  `react-native-node-api`, and `expo-asset` (to materialize the bundled clip).

## Native build status (read this)

`react-native-node-api@1.x` currently peer-depends on **React Native
0.79–0.81**, but `create-expo-app` scaffolded this project on **RN 0.85**. So a
real device build needs one of:

1. Pin this app to an Expo SDK whose RN is ≤ 0.81 (then `npm install` resolves
   cleanly), **or**
2. Use a newer `react-native-node-api` once it supports RN 0.85.

You also need the Rust core built for the device architecture (`aarch64-apple-ios`
/ `aarch64-linux-android`) and bundled as the addon's companion library;
`react-native-node-api` provides CLI tooling for packaging `.node` artifacts.
This requires a custom dev client — **Expo Go cannot load native addons.**

The JS in `src/whisper.ts` is byte-for-byte the verified Node path
(`packages/whisper-weave-node`), so once the addon is built for the target the
behavior matches `make node-smoke` exactly.

## Develop

```bash
cd apps/react-native
npm install
npx expo prebuild        # generate native projects (dev client)
npx expo run:ios         # or run:android — NOT Expo Go
```

Enter a model path (a ggml `.bin` bundled with / reachable by the app) and tap
**Transcribe bundled jfk.wav**.
