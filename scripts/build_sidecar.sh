#!/usr/bin/env bash
set -e

echo "Building Demucs PyInstaller Sidecar..."

# Ensure we're in the project root
cd "$(dirname "$0")/.."

MODEL_DIR="models"
MODEL_FILE="$MODEL_DIR/5c90dfd2-34c22ccb.th"
MODEL_CONFIG="$MODEL_DIR/htdemucs_6s.yaml"
MODEL_URL="https://dl.fbaipublicfiles.com/demucs/hybrid_transformer/5c90dfd2-34c22ccb.th"
MODEL_CHECKSUM_PREFIX="34c22ccb"

mkdir -p "$MODEL_DIR"

if [ ! -f "$MODEL_CONFIG" ]; then
  printf "models: ['5c90dfd2']\n" > "$MODEL_CONFIG"
fi

if [ ! -f "$MODEL_FILE" ]; then
  echo "Downloading Demucs htdemucs model..."
  curl -L "$MODEL_URL" -o "$MODEL_FILE"
fi

ACTUAL_CHECKSUM_PREFIX=$(shasum -a 256 "$MODEL_FILE" | awk '{print substr($1, 1, 8)}')
if [ "$ACTUAL_CHECKSUM_PREFIX" != "$MODEL_CHECKSUM_PREFIX" ]; then
  echo "Invalid Demucs model checksum: expected prefix $MODEL_CHECKSUM_PREFIX, got $ACTUAL_CHECKSUM_PREFIX" >&2
  exit 1
fi

PYTHON=".venv/bin/python"
if [ ! -x "$PYTHON" ]; then
  echo "Missing Python virtual environment. Create it at .venv and install Demucs/PyInstaller first." >&2
  exit 1
fi

# Create the bin folder
mkdir -p src-tauri/binaries

# Build with PyInstaller
# We need to collect PyTorch, TorchAudio, and Demucs
"$PYTHON" -m PyInstaller --name demucs-cli \
            --onefile \
            --add-data "models:models" \
            --collect-all demucs \
            --collect-all torch \
            --collect-all torchaudio \
            --collect-all torchcodec \
            --hidden-import=julius \
            --hidden-import=lameenc \
            --hidden-import=openunmix \
            --hidden-import=numpy.core.multiarray \
            scripts/demucs_entry.py

# Move to Tauri sidecar location
TARGET_TRIPLE=$(rustc -vV | awk '/host:/ {print $2}')
cp dist/demucs-cli src-tauri/binaries/demucs-cli-$TARGET_TRIPLE

echo "Built sidecar at src-tauri/binaries/demucs-cli-$TARGET_TRIPLE"
