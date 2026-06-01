// Resolve the WeaveFFI-generated N-API addon.
//
// This is the ONE place that knows how to obtain the native module. The exact
// same `weaveffi_addon` (built from generated/node/weaveffi_addon.c) is loaded
// by every JS runtime in this repo:
//
//   * Node.js          -> require('./native/index.node')           (this file)
//   * React Native     -> require('@weaveffi-whisper/core/native/index.node')
//                         resolved by `react-native-node-api`, which bundles
//                         .node addons into the app and patches require().
//   * NativeScript     -> its built-in N-API runtime loads the same .node.
//
// Keeping resolution isolated here means the wrapper in index.js is identical
// across all three frameworks.

'use strict';

function loadAddon() {
  // react-native-node-api / NativeScript both honor a normal require of a
  // `.node` file; Node does too. The path is relative to this package.
  // eslint-disable-next-line global-require, import/no-unresolved
  return require('./native/index.node');
}

module.exports = { loadAddon };
