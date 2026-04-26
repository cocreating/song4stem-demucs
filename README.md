# song4Stem Demucs Edition

A local desktop application for 4-stem separation powered by Meta's Demucs (Hybrid Transformer). 
Built with Tauri v2, Vue 3, TypeScript, and Rust.

## Architecture Overview

- **Frontend**: Vue 3 + TypeScript
- **Desktop Shell**: Tauri v2
- **Backend Orchestration**: Rust
- **Inference Engine**: Demucs (packaged as a Tauri Sidecar via PyInstaller)

### State Management
The Rust backend acts as the single source of truth for the application's state, tracking available inference providers, their readiness, and active jobs. The Vue frontend reads this state and sends typed commands to Rust via Tauri's IPC bridge.

## How it Works
The application bundles a pre-compiled Python environment and Demucs into a single standalone binary using PyInstaller. When you run the application, Rust uses the Tauri Shell plugin to spawn the Demucs sidecar, stream progress via standard output, and then the frontend reads the generated `.wav` files using the Web Audio API.

## Development Setup

1. **Install Dependencies**
   ```bash
   npm install
   ```

2. **Run Development Server**
   ```bash
   # First time only: you must build the Python sidecar before Tauri can run it!
   cd scripts
   ./build_sidecar.sh
   cd ..
   
   npm run tauri dev
   ```
   *Note: Building the sidecar for the first time will take a while and require a local Python environment to package PyTorch. The build script validates the bundled `htdemucs` model and downloads it from Meta's public Demucs model host if it is missing.*

## Production Build

To build the standalone `.app` and `.dmg` installer for macOS:
```bash
npm run tauri build
```

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
