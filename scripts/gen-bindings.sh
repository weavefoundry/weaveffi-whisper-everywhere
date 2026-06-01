#!/usr/bin/env bash
# Regenerate all WeaveFFI bindings from the single IDL.
#
# One IDL -> bindings for every target. The Rust core implements the matching
# C ABI; these are the consumer-side packages each app (and Node) calls.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# Every target language we ship. Add/remove freely — the IDL is the source of truth.
TARGETS="c,dart,node,swift,python,go,dotnet"

echo "weaveffi $(weaveffi --version | awk '{print $2}') -> generating [$TARGETS]"
weaveffi generate idl/whisper.yml -o generated --target "$TARGETS" --force

echo
echo "✓ generated:"
find generated -maxdepth 1 -mindepth 1 -type d | sort | sed 's/^/    /'
