# Packaging Options for Demucs Engine

Packaging a modern ML pipeline (like Demucs + PyTorch) inside a lightweight Tauri desktop app presents a significant challenge: Tauri apps are normally ~5-10MB, while PyTorch alone is ~1GB. 

Here are the 4 primary strategies for packaging this application for end users, along with their pros and cons.

## Option 1: Tauri Bundle + Bundled Python Sidecar (PyInstaller)
**How it works**: We use `PyInstaller` to freeze the Demucs Python script, the Python interpreter, and all dependencies (PyTorch, TorchAudio, TorchCodec, etc.) into a single executable file. We also bundle the official `htdemucs` checkpoint. We then register this binary as a Tauri sidecar. When Tauri builds the `.dmg` or `.app`, it embeds this binary inside the app bundle.

| Pros | Cons |
|---|---|
| **Zero setup** for the end-user (download and double-click). | **Large app size** due to embedded PyTorch and the model. The verified Apple Silicon DMG is about 211MB, but size can vary by dependency versions. |
| Works on machines that do not have Python installed. | Build process is slow and resource-intensive. |
| Tauri sidecar is a first-class, officially supported feature. | Requires separate CI/CD builds for every OS/Architecture (e.g., Apple Silicon vs Intel). |
| Predictable environment (no system dependency conflicts). | First-time startup of the sidecar process is slow because PyInstaller has to extract the environment to a temporary folder. |

## Option 2: Auto-Setup on First Launch
**How it works**: We ship a tiny Tauri `.app` (~10MB). When the user opens the app for the first time, the Rust backend detects if Demucs is installed. If not, it shows a nice UI progress bar while it automatically:
1. Creates a local `.venv` in the app's AppData folder.
2. Runs `pip install demucs`.
3. Downloads the `htdemucs` pre-trained model.

| Pros | Cons |
|---|---|
| **Tiny initial download** (~10MB `.dmg`). | Requires the user to have Python 3.9+ pre-installed on their Mac. |
| Always fetches the latest compatible version of Demucs. | **First launch takes 5-10 minutes** depending on internet speed. |
| Simple and fast Tauri build pipeline. | Vulnerable to network failures or PyPI outages during first launch. |
| Doesn't bloat the app binary with PyTorch. | |

## Option 3: Replace Python with ONNX Runtime (Rust-Native)
**How it works**: We completely eliminate Python. We export the Demucs ML model from PyTorch into the universal ONNX format. We then use the Rust `ort` crate (ONNX Runtime) to load the model and perform inference directly inside our compiled Tauri binary.

| Pros | Cons |
|---|---|
| **Smallest possible binary** (~100-200MB total). | **Massive engineering effort**. Requires rewriting audio preprocessing, tensor manipulation, and post-processing in Rust. |
| Insanely fast inference, low memory overhead. | Exporting PyTorch models to ONNX often has edge-case bugs. |
| Completely native, no external dependencies or sidecars. | Hard to update: if Demucs releases a new model architecture, the Rust code must be rewritten. |

## Option 4: Require User Python Setup
**How it works**: We ship the tiny Tauri app, but we don't try to manage Python at all. The app simply requires the user to install Python and Demucs themselves, either via a script we provide or manual instructions.

| Pros | Cons |
|---|---|
| Extremely simple to build and maintain. | **Terrible UX** for non-technical users. |
| Tiny app size. | High support burden (users will have path issues, version conflicts). |

---

### Conclusion & Implementation
For this commercial/consumer desktop app, **we have officially selected and implemented Option 1 (PyInstaller Sidecar)**. 

While this results in a larger app due to the bundled PyTorch/Demucs environment, it is the most practical path to provide a zero-setup, double-click experience for the end-user. It completely bypasses the Spleeter/TensorFlow incompatibility issues on Apple Silicon and eliminates the support burden of requiring users to manage their own Python environments. 

The build pipeline uses `scripts/build_sidecar.sh` to:
1. Create or reuse a local `models/` cache.
2. Download `955717e8-8726e21a.th` if the `htdemucs` checkpoint is missing.
3. Validate the checkpoint checksum prefix.
4. Compile Demucs via PyInstaller with TorchAudio, TorchCodec, and the bundled model repo.
5. Copy the resulting `demucs-cli-<target-triple>` binary into `src-tauri/binaries/`.

Tauri automatically bundles the resulting sidecar into `Song4Stem.app` and `Song4Stem_0.1.0_aarch64.dmg`.

### Safe Cleanup

The following generated outputs are safe to delete when disk usage grows:

```bash
rm -rf dist build demucs-cli.spec models silent.wav src-tauri/target src-tauri/gen
```

Deleting `models/` means the next sidecar build will download the model again. Keep `src-tauri/binaries/` if you want `cargo check` and `npm run tauri build` to work immediately. Deleting `src-tauri/binaries/` is safe only when you plan to run `./scripts/build_sidecar.sh` before the next Tauri build.
