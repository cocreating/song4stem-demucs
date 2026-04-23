# song4Stem Spleeter Edition

A local desktop application for 4-stem separation using Deezer Spleeter. 
Built with Tauri v2, Vue 3, TypeScript, and Rust.

## Architecture Overview

- **Frontend**: Vue 3 + TypeScript
- **Desktop Shell**: Tauri v2
- **Backend Orchestration**: Rust
- **Inference Engine**: Spleeter (Python CLI)

### State Management
The Rust backend acts as the single source of truth for the application's state, tracking available inference providers, their readiness, and active jobs. The Vue frontend reads this state and sends typed commands to Rust via Tauri's IPC bridge.

## Phase 0: Bootstrap

Currently, the app implements a mock provider registry that displays Spleeter as the primary "Ready" provider. No actual Python/Spleeter backend execution happens yet.

## Development Setup

1. **Install Dependencies**
   ```bash
   npm install
   ```

2. **Run Development Server**
   ```bash
   npm run tauri dev
   ```

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
