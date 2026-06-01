# NativeScript app — whisper via the N-API runtime

This app imports the shared `@weaveffi-whisper/core` package — the *same*
JavaScript the Node CLI and the React Native app use — and relies on
NativeScript's N-API runtime to load the WeaveFFI-generated `.node` addon.

## Files that matter

- `app/home/home-view-model.ts` — binds the UI to the shared core
  (`version`, `Model.load`, `transcribeFile().toJSON()`). Identical logic to the
  Node path.
- `app/home/home-page.xml` — the UI (core version, model path field,
  "Transcribe" button, segment `ListView`).
- `app/assets/jfk.wav` — bundled sample, resolved at runtime via
  `knownFolders.currentApp()`.
- `package.json` — depends on `@weaveffi-whisper/core` (file: link).

## Native build status (read this)

NativeScript's N-API support loads Node-API addons, but a device build still
requires:

1. The Rust core built for the device architecture (`aarch64-apple-ios` /
   `aarch64-linux-android`) and the `.node` addon compiled against that runtime.
2. Bundling both the addon and `libweaveffi` so the runtime can `require` and
   `dlopen` them on device.

The view-model JavaScript is the verified Node path
(`packages/whisper-weave-node`), so once the addon is built for the target the
behavior matches `make node-smoke`.

## Run

```bash
cd apps/nativescript
npm install
ns run ios          # or: ns run android
```

Enter a model path reachable by the app and tap **Transcribe bundled jfk.wav**.

## Scaffolding note (`min-release-age`)

If you re-scaffold and hit `this.before.toISOString is not a function` from
`ns create`, it's NativeScript's bundled `pacote` mishandling npm's
`min-release-age` → `before` value. Bypass it for that one command only:

```bash
npm_config_userconfig=/dev/null ns create nativescript \
  --template @nativescript/template-blank-ts --appid com.weavefoundry.whisperns
```
