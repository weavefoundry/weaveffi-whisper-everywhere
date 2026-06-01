# Flutter app — whisper via `dart:ffi`

This app talks to the shared native core (`libweaveffi`) through the
WeaveFFI-generated Dart binding at `../../generated/dart`, consumed as a path
dependency named `weaveffi`. No platform channels, no glue you maintain — just
`dart:ffi` calling the same `weaveffi_whisper_*` C symbols the other apps use.

## Files that matter

- `lib/whisper_service.dart` — thin wrapper over `package:weaveffi`; loads a
  model, transcribes a WAV, and returns a detached `Transcript` (all native
  handles freed).
- `lib/main.dart` — the UI (model path field → "Transcribe" → segment list).
- `pubspec.yaml` — adds `ffi`, `path_provider`, and the `weaveffi` path dep,
  plus bundles `assets/jfk.wav`.
- `tool/ffi_smoke.dart` — headless check of the FFI path.

## Run on macOS desktop (verified)

The generated loader opens `libweaveffi.dylib`. Point it at the built core via
`WEAVEFFI_LIBRARY` and pass a model path via `WHISPER_MODEL`:

```bash
# from the repo root
make core                              # builds rust/target/release/libweaveffi.dylib
make run-flutter                       # = flutter run -d macos with the env vars set
```

Or manually:

```bash
cd apps/flutter
flutter pub get
WEAVEFFI_LIBRARY="$PWD/../../rust/target/release/libweaveffi.dylib" \
WHISPER_MODEL="$PWD/../../models/ggml-tiny.en.bin" \
flutter run -d macos
```

Enter the model path is pre-filled from `WHISPER_MODEL`; tap **Transcribe
bundled jfk.wav**.

## Headless proof (no GUI build)

```bash
make dart-smoke
# core: whisper.cpp 1.8.3 (…)
# --- en · 11000 ms · 2 segments ---
# [0-8000 ms] And so my fellow Americans ask not what your country can do for you
# [8000-11000 ms] ask what you can do for your country.
```

## iOS / Android

`dart:ffi` works the same on device, but you must ship a `libweaveffi` built for
that target and the loader must find it:

- **iOS**: build the Rust core for `aarch64-apple-ios`, add the `.dylib`/static
  lib to the Runner (e.g. via a podspec or an Xcode "Link Binary" phase), and it
  loads as `libweaveffi.dylib`. Bundle a model in the app and load it from the
  app's documents directory.
- **Android**: build for `aarch64-linux-android` (and friends), drop the `.so`
  into `android/app/src/main/jniLibs/<abi>/`. The generated loader opens
  `libweaveffi.so` automatically.

The Dart binding and UI are unchanged across all targets — only the native
artifact and how it's bundled differ.
