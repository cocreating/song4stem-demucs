# Stack Overview & Logic

This document provides a clear, high-level explanation of the technology stack used in **song4Stem Demucs Edition**. It is designed for both junior developers and AI agents to understand the core architecture, libraries, and their distinct roles.

## Architecture Overview

The application follows a standard **Tauri** architecture, bridging a modern web frontend with a fast, system-native backend.

1. **Frontend (UI/UX)**: Built with web technologies. Handles user interactions, file drag-and-drop, audio playback, and rendering dynamic visualizations.
2. **Backend (Core Logic)**: Built in Rust. Handles OS-level operations, file system access, concurrency, and orchestrating the Demucs Python engine.
3. **External Engine**: Meta's Demucs (Hybrid Transformer) Python library, which does the heavy machine learning audio separation.

---

## The Frontend Stack

### Vue 3 (Composition API)
- **What it is**: A progressive JavaScript framework for building user interfaces. We use the modern "Composition API" (`<script setup>`).
- **Purpose**: Powers the entire user interface. Manages the reactive state of the application (e.g., current active screen, separation progress, stem playback state).

### TypeScript
- **What it is**: JavaScript with syntax for types.
- **Purpose**: Ensures type safety across our Vue components and frontend logic, drastically reducing runtime errors.

### Vanilla CSS
- **What it is**: Standard Cascading Style Sheets without heavy utility frameworks like Tailwind.
- **Purpose**: Provides absolute control over the premium, dynamic aesthetic of the app. It relies on standard CSS variables (`index.css`) for theming and micro-animations.

### Web Audio API / Wavesurfer.js
- **What it is**: Browser-native APIs and libraries for manipulating and visualizing audio.
- **Purpose**: Used in the "Mixer" UI to render audio waveforms and synchronize the playback of the 4 separated audio stems with millisecond precision.

---

## The Backend Stack (Rust)

### Tauri v2
- **What it is**: A framework for building tiny, blazing fast binaries for all major desktop platforms.
- **Purpose**: Acts as the bridge. It hosts the Vue frontend in a lightweight webview, and provides secure IPC (Inter-Process Communication) so the frontend can trigger Rust commands (like starting a separation job).

### Rust
- **What it is**: A systems programming language that guarantees memory safety and thread safety.
- **Purpose**: The core backend language. It is responsible for robustly managing the application state, handling errors gracefully, and executing child processes securely.

### Tokio
- **What it is**: An asynchronous runtime for Rust.
- **Purpose**: Allows our backend to perform heavy operations (like waiting for Demucs to finish a 5-minute song separation) without freezing the app or blocking system threads. We use `tokio::spawn` and `tokio::select!` for async execution and instantaneous job cancellation.

### Thiserror & Tokio-Util
- **What they are**: Utility crates (libraries) for Rust.
- **Purpose**: 
  - `thiserror`: Creates strongly-typed, beautifully formatted error messages (`AppError`) that safely cross the Tauri IPC bridge to the frontend.
  - `tokio-util (CancellationToken)`: Allows us to instantly abort a background Demucs process the moment a user clicks "Cancel".

---

## The Machine Learning Engine

### Demucs (by Meta / Facebook Research)
- **What it is**: A Python-based source separation library powered by PyTorch, using a Hybrid Transformer architecture (`htdemucs`).
- **Purpose**: The actual "brain" of the app. It takes a single audio file and uses AI to split it into 4 distinct tracks (Vocals, Drums, Bass, Other).
- **Why Demucs over Spleeter**: Spleeter (by Deezer) was the original engine, but its TensorFlow dependency is hopelessly broken on modern Apple Silicon Macs (produces identical stems due to TF version incompatibilities). Demucs works natively on Apple Silicon, is actively maintained, and produces significantly better separation quality.
- **Integration Logic (Sidecar)**: To avoid forcing the user to install Python and manage a `.venv`, we package Demucs and all its PyTorch dependencies into a massive, single executable binary using `PyInstaller`. Our Rust backend uses the Tauri `shell` plugin to spawn this binary as a background "sidecar" process (`demucs-cli -o <output_dir> <input_file>`). Rust streams its `stdout` progress, catches errors, and maps the output files back into the Tauri application.

---

## Summary of the Data Flow
1. User drops an audio file into the **Vue** UI.
2. Vue sends the file path to **Tauri (Rust)** via an IPC command (`invoke('start_separation')`).
3. Rust validates the file, creates a **Tokio** async task, and spawns the bundled **Demucs** sidecar binary.
4. While the Demucs sidecar works, Rust streams progress updates back to Vue via Tauri Events (`app_handle.emit()`).
5. When Demucs finishes, it writes 4 `.wav` files to a temporary directory. Rust reads these paths and returns a `SeparationResult` object to Vue.
6. Vue loads the 4 `.wav` files into the **Web Audio API** to render waveforms and allow the user to mix/export them.
