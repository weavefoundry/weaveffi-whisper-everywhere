#!/usr/bin/env bash
# Build the native core (cdylib) that every app loads, and stage the artifact
# where the consumers expect it.
#
#   ./scripts/build-core.sh            # release build for the host
#
# Output: rust/target/release/libweaveffi.{dylib,so,dll}
# Also copied to ./dist/ for convenience.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/rust"

echo "building whisper-core (release)..."
cargo build --release -p whisper-core

case "$(uname -s)" in
  Darwin) LIB="libweaveffi.dylib" ;;
  Linux)  LIB="libweaveffi.so" ;;
  *)      LIB="weaveffi.dll" ;;
esac

SRC="$ROOT/rust/target/release/$LIB"
DIST="$ROOT/dist"
mkdir -p "$DIST"
cp "$SRC" "$DIST/$LIB"

echo "✓ core built: $SRC"
echo "✓ staged:     $DIST/$LIB"
echo
echo "Point dart:ffi / dlopen consumers at it with:"
echo "  export WEAVEFFI_LIBRARY=\"$DIST/$LIB\""
