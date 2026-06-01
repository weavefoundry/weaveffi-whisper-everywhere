// The `react-native-node-api/babel-plugin` rewrites `require('*.node')` calls so
// that the WeaveFFI-generated N-API addon (pulled in via `@weaveffi-whisper/core`)
// is bundled into the app and resolved by the on-device Node-API host.
//
// NOTE: react-native-node-api@1.x currently peer-depends on React Native
// 0.79–0.81. This Expo template scaffolded RN 0.85, so a device build needs the
// app pinned to an Expo SDK on RN ≤0.81 (or a newer react-native-node-api once
// it supports 0.85). See README.md → "Native build status".
module.exports = function (api) {
  api.cache(true);
  return {
    presets: ['babel-preset-expo'],
    plugins: ['react-native-node-api/babel-plugin'],
  };
};
