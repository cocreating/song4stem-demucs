# Song4Stem
A local desktop application for 6-stem separation powered by Meta's Demucs (Hybrid Transformer).
Built with Tauri v2, Vue 3, TypeScript, and Rust.

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/cocreating/song4stem-demucs)

## Architecture Overview

- **Frontend**: Vue 3 + TypeScript
- **Desktop Shell**: Tauri v2
- **Backend Orchestration**: Rust
- **Inference Engine**: Demucs (packaged as a Tauri Sidecar via PyInstaller)

### State Management
The Rust backend acts as the single source of truth for the application's state, tracking available inference providers, their readiness, active jobs, and separation progress. The Vue frontend reads this state and sends typed commands to Rust via Tauri's IPC bridge.

## How it Works
The application bundles Demucs, PyTorch, TorchAudio, TorchCodec, and the `htdemucs_6s` model into a standalone PyInstaller sidecar. When you run the application, Rust uses the Tauri Shell plugin to spawn `demucs-cli`, parse Demucs progress output into job progress events, and then the frontend reads the generated `.wav` files using the Web Audio API.

The build script validates the official `htdemucs_6s` checkpoint by checksum prefix and downloads it from Meta's public Demucs model host if it is missing.

## Development Setup

1. **Install Dependencies**
   ```bash
   npm install
   ```

2. **Prepare Python Environment**
   ```bash
   python3 -m venv .venv
   .venv/bin/python -m pip install -U pip
   .venv/bin/python -m pip install pyinstaller demucs torch torchaudio torchcodec
   ```

3. **Build the Demucs Sidecar**
   ```bash
   ./scripts/build_sidecar.sh
   ```

4. **Run Development Server**
   ```bash
   npm run tauri dev
   ```
   *Note: Building the sidecar takes a while because PyInstaller packages PyTorch and the Demucs runtime.*

## Production Build

To build the standalone `.app` and `.dmg` installer for macOS:
```bash
npm run tauri build
```

Expected macOS artifacts:
- `src-tauri/target/release/bundle/macos/Song4Stem.app`
- `src-tauri/target/release/bundle/dmg/Song4Stem_0.1.0_aarch64.dmg`

## Verified Flow

The current working flow has been tested on macOS Apple Silicon:
1. Build `demucs-cli` with `./scripts/build_sidecar.sh`.
2. Build `Song4Stem.app` with `npm run tauri build`.
3. Launch the compiled app.
4. Select an audio file.
5. Confirm the job progress bar advances while Demucs separates the track.
6. Confirm Demucs writes `bass.wav`, `drums.wav`, `other.wav`, `vocals.wav`, `guitar.wav`, and `piano.wav`.

## Cleaning Generated Files

These generated files and folders are safe to delete and can be rebuilt:
```bash
rm -rf dist build demucs-cli.spec models silent.wav src-tauri/target src-tauri/gen
```

Keep `src-tauri/binaries/` if you want `cargo check` and `npm run tauri build` to work immediately. If you delete it, run `./scripts/build_sidecar.sh` before the next Tauri build.

Keep `.venv/` and `node_modules/` if you want fast local rebuilds. Delete them only when you are ready to reinstall Python and JavaScript dependencies.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
