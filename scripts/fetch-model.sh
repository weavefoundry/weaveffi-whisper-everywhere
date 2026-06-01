#!/usr/bin/env bash
# Download a ggml Whisper model + a sample 16 kHz mono WAV for the demos.
#
#   ./scripts/fetch-model.sh [model]
#
# model defaults to "base.en". Other handy options: tiny.en, tiny, base, small.
# Models land in models/, the sample clip in assets/jfk.wav.
set -euo pipefail

MODEL="${1:-base.en}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MODELS_DIR="$ROOT/models"
ASSETS_DIR="$ROOT/assets"
mkdir -p "$MODELS_DIR" "$ASSETS_DIR"

MODEL_FILE="$MODELS_DIR/ggml-${MODEL}.bin"
MODEL_URL="https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-${MODEL}.bin"

if [[ -f "$MODEL_FILE" ]]; then
  echo "✓ model already present: $MODEL_FILE"
else
  echo "↓ downloading ggml-${MODEL}.bin ..."
  curl -L --fail --progress-bar -o "$MODEL_FILE" "$MODEL_URL"
  echo "✓ saved $MODEL_FILE"
fi

WAV="$ASSETS_DIR/jfk.wav"
WAV_URL="https://raw.githubusercontent.com/ggerganov/whisper.cpp/master/samples/jfk.wav"
if [[ -f "$WAV" ]]; then
  echo "✓ sample audio already present: $WAV"
else
  echo "↓ downloading sample jfk.wav ..."
  curl -L --fail --progress-bar -o "$WAV" "$WAV_URL"
  echo "✓ saved $WAV"
fi

echo
echo "Next:"
echo "  cargo run -p whisper-core --example transcribe -- \\"
echo "      \"$MODEL_FILE\" \"$WAV\" en   # (run from ./rust)"
