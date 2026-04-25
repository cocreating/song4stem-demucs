#!/usr/bin/env bash
set -e

echo "Building Demucs PyInstaller Sidecar..."

# Ensure we're in the project root
cd "$(dirname "$0")/.."

# Activate virtual environment
source .venv/bin/activate

# Create the bin folder
mkdir -p src-tauri/binaries

# Build with PyInstaller
# We need to collect PyTorch, TorchAudio, and Demucs
pyinstaller --name demucs-cli \
            --onefile \
            --collect-all demucs \
            --collect-all torch \
            --collect-all torchaudio \
            --hidden-import=julius \
            --hidden-import=lameenc \
            --hidden-import=openunmix \
            scripts/demucs_entry.py

# Move to Tauri sidecar location
TARGET_TRIPLE=$(rustc -vV | awk '/host:/ {print $2}')
cp dist/demucs-cli src-tauri/binaries/demucs-cli-$TARGET_TRIPLE

echo "Built sidecar at src-tauri/binaries/demucs-cli-$TARGET_TRIPLE"
