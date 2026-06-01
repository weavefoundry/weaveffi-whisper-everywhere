#!/usr/bin/env bash
# Build the generated N-API addon and stage it (plus the native core) into the
# shared JS package consumed by Node, React Native, and NativeScript.
#
# The N-API addon (generated/node/weaveffi_addon.c) is a thin C shim that calls
# the same weaveffi_whisper_* C ABI symbols as every other binding. It links
# against libweaveffi (the Rust core) and is the *same* .node module that runs
# under Node, under React Native via react-native-node-api, and under
# NativeScript's N-API runtime.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
GEN_NODE="$ROOT/generated/node"
PKG="$ROOT/packages/whisper-weave-node"

case "$(uname -s)" in
  Darwin) LIB="libweaveffi.dylib" ;;
  Linux)  LIB="libweaveffi.so" ;;
  *)      LIB="weaveffi.dll" ;;
esac

# 1. Make sure the native core exists.
CORE="$ROOT/rust/target/release/$LIB"
if [[ ! -f "$CORE" ]]; then
  echo "native core not found, building it..."
  "$ROOT/scripts/build-core.sh"
fi

# 2. Stage the dylib next to the addon so `-lweaveffi` resolves at link time.
cp "$CORE" "$GEN_NODE/$LIB"

# 3. Build the addon with node-gyp, pointing the linker at the staged dylib.
echo "building N-API addon with node-gyp..."
(
  cd "$GEN_NODE"
  LIBRARY_PATH="$GEN_NODE${LIBRARY_PATH:+:$LIBRARY_PATH}" \
  LD_LIBRARY_PATH="$GEN_NODE${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
    npx --yes node-gyp rebuild
  # node-gyp emits build/Release/weaveffi.node; index.js wants ./index.node
  cp build/Release/weaveffi.node index.node
)

# 4. Make the addon find the core relative to itself at runtime.
if [[ "$(uname -s)" == "Darwin" ]]; then
  install_name_tool -change "$LIB" "@loader_path/$LIB" "$GEN_NODE/index.node" || true
elif [[ "$(uname -s)" == "Linux" ]]; then
  patchelf --set-rpath '$ORIGIN' "$GEN_NODE/index.node" 2>/dev/null || true
fi

# 5. Stage everything into the shared JS package.
mkdir -p "$PKG/native"
cp "$GEN_NODE/index.node" "$PKG/native/index.node"
cp "$GEN_NODE/$LIB" "$PKG/native/$LIB"
cp "$GEN_NODE/types.d.ts" "$PKG/native/weaveffi.d.ts"

echo
echo "✓ N-API addon built and staged into $PKG/native/"
echo "    index.node  (the generated addon)"
echo "    $LIB  (the native whisper core)"
