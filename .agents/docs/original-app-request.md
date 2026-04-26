# Original App Request (Migrated to Demucs)

This document is the implementation request for building a new application from scratch that uses audio source separation as the primary feature. Originally designed around Deezer Spleeter, the app now uses **Meta's Demucs** (Hybrid Transformer) as the primary separation engine due to Spleeter's broken TensorFlow compatibility on Apple Silicon.

## 1) Product brief

- Product name: `Song4Stem`
- Product type: local desktop application
- Primary job: import one song and export 4 stems:
  - vocals
  - drums
  - bass
  - other
- Primary inference engine:
  - Demucs htdemucs (Hybrid Transformer) 4-stem provider (replaced Spleeter due to TF incompatibility on Apple Silicon)
- Secondary inference strategy:
  - optional pluggable provider contract for future backends

## 2) Product goals

- Deliver a simple local-first stem separation workflow.
- Make Demucs the default and primary provider (originally Spleeter, switched due to TensorFlow incompatibilities).
- Keep the app usable by non-technical creators.
- Preserve a provider abstraction so newer backends can be added later.
- Treat provider readiness as a first-class UX concept.

## 3) Non-goals for v1

- Cloud inference
- Batch multi-song processing
- DAW plugin integration
- Real-time live separation
- Advanced model training or fine-tuning UI

## 4) Target users

- Musicians extracting stems for remix or practice
- DJs creating instrumental or vocal edits
- Content creators isolating music components locally

## 5) Core user flow

1. User opens the app.
2. App checks provider availability.
3. User imports one audio file by picker or drag/drop.
4. User sees selected provider and runtime readiness state.
5. User starts separation.
6. App shows staged progress:
   - validate input
   - prepare runtime
   - run provider
   - collect stems
   - write outputs
7. User auditions stems in-app.
8. User exports stems to a chosen folder.

## 6) Primary feature set

### Input and validation

- Native file picker
- Drag/drop input
- Supported formats:
  - wav
  - mp3
  - flac
  - aiff / aif
  - m4a
- Input validation before job start
- Clear errors for:
  - unsupported extension
  - missing file
  - unreadable file

### Provider management

- Demucs shown as the default provider
- Provider status surface:
  - ready
  - planned
  - stub
- Provider runnability surface:
  - runnable / not runnable
  - exact reason when blocked
- Future provider support via stable provider interface

### Separation job UX

- Single active job at a time
- Progress updates from backend
- Cancel current job
- Completed / failed / canceled states
- Clear mapping from runtime failures to user-facing messages

### Stem playback and export

- 4-stem mixer
- mute / solo / volume per stem
- preview waveform per stem
- export stems as WAV

## 7) Technical architecture

### Desktop shell

- Tauri v2
- Rust backend as job and provider orchestrator
- Vue 3 + TypeScript frontend

### Architectural principles

1. Rust is the source of truth for job lifecycle.
2. Frontend only reflects state and triggers commands.
3. Provider runtime checks happen before a job is queued.
4. Each provider returns the same normalized output contract.
5. External ML runtimes are isolated behind provider implementations.

### Backend layers

- `commands`
  - typed Tauri command boundary
- `state`
  - active provider
  - active job
  - job snapshots
- `inference`
  - provider trait
  - provider registry
  - separation request/result models
- `audio`
  - decode
  - normalize
  - preview waveform generation
  - write rendered WAV outputs
- `error`
  - stable internal error enum
  - frontend-safe command error mapping

### Provider contract

Every provider must implement:

- `descriptor()`
  - id
  - display name
  - description
  - availability
  - can_run
  - unavailable_reason
- `separate()`
  - consume normalized request
  - report staged progress
  - honor cancellation
  - return rendered stem metadata

## 8) Spleeter runtime logic

### Primary runtime model

- Launch Spleeter through a dedicated Python environment.
- Execute via:
  - `python -m spleeter separate -p spleeter:4stems -o <output> <input>`
- Treat Python runtime and `ffmpeg` as external dependencies.

### Runtime prerequisites

- Compatible Python environment with Spleeter installed
- `ffmpeg` available on PATH or explicitly configured
- Local filesystem write access for output artifacts

### Readiness checks before run

- Python binary exists and is runnable
- `import spleeter` succeeds
- `ffmpeg -version` succeeds
- input file exists
- output directory can be created

### Output expectations

Spleeter writes:

- `vocals.wav`
- `drums.wav`
- `bass.wav`
- `other.wav`

The backend must:

- validate those files exist
- copy them to app-owned output names
- generate waveform previews
- return typed `StemTrack` records

## 9) Frontend state model

The frontend should maintain:

- runtime type
- provider list
- active provider id
- selected input file
- current job
- export state
- mixer controls
- error message

The frontend should never infer provider readiness on its own. It should render backend-supplied capability state.

## 10) Command and event contract

### Commands

- `list_provider_state`
- `set_active_provider`
- `start_separation`
- `get_job`
- `cancel_separation`
- `export_stems`

### Events

- `song4stem://job-progress`
- `song4stem://job-completed`
- `song4stem://job-failed`

## 11) Suggested directory design

- `src-tauri/src/commands.rs`
- `src-tauri/src/state.rs`
- `src-tauri/src/audio.rs`
- `src-tauri/src/error.rs`
- `src-tauri/src/inference/mod.rs`
- `src-tauri/src/inference/demucs.rs`
- `src/types/models.ts`
- `src/services/tauri-client.ts`
- `src/stores/useSeparatorStore.ts`
- `src/components/*`

## 12) Phased implementation plan

### Phase 0: Project bootstrap (Status: Complete)

- create Tauri + Vue + TypeScript shell
- define typed models on frontend and backend
- add basic docs

Acceptance:

- app launches
- provider state loads
- no real inference yet

### Phase 1: Workflow shell (Status: Complete)

- drag/drop and picker import
- mock job lifecycle
- 4-stem mixer shell
- export flow scaffold

Acceptance:

- one mock provider runs end-to-end
- UI handles queued/running/completed/failed states

### Phase 2: Provider framework hardening (Status: Complete)

- stable provider trait
- provider descriptor metadata
- progress reporting contract
- cancellation path
- single-active-job guard

Acceptance:

- provider readiness appears in UI
- invalid providers cannot start jobs

### Phase 3: Demucs Runtime Integration (Status: Complete)

- implement `DemucsProvider` sidecar execution
- add PyInstaller sidecar binary build script
- shell out to Tauri `tauri-plugin-shell`
- collect and normalize outputs

Acceptance:

- one real input song produces 4 output stems
- failure paths return actionable errors

### Phase 4: Playback and export completion (Status: Complete)

- render preview waveforms
- stem audition
- export real WAV outputs
- show active separation progress with a determinate progress bar

Acceptance:

- exported stems open in external tools
- mixer controls work on real stems
- separation jobs show progress stage text and a percent indicator while running

### Phase 5: Quality and packaging pass (Status: Complete)

- bundle Python environment via PyInstaller
- bundle and validate the official `htdemucs` checkpoint
- handle PyTorch 2.6+ checkpoint loading for the trusted bundled model
- collect TorchCodec so the frozen sidecar can save WAV files
- link sidecar to Tauri `tauri.conf.json`
- verify `Song4Stem.app` and `.dmg` output locally
- document installation constraints

Acceptance:

- `.dmg` generates a completely self-contained installer
- runtime blockers are eliminated by the bundled sidecar

### Phase 6: Rename and cleanup pass (Status: Complete)

- rename app metadata from `tauri-app` to `Song4Stem`
- rename Rust crate/library to `song4stem` / `song4stem_lib`
- rename provider implementation from `SpleeterProvider` to `DemucsProvider`
- rename bundle identifier to `com.song4stem.demucs`
- document safe generated-file cleanup

Acceptance:

- compiled macOS bundle is `Song4Stem.app`
- app bundle metadata reports `Song4Stem`, `com.song4stem.demucs`, and executable `song4stem`
- bundled sidecar produces `bass.wav`, `drums.wav`, `other.wav`, and `vocals.wav`

### Phase 7: Progress indicator pass (Status: Complete)

- add `progress_percent` and `progress_message` to backend/frontend job models
- parse Demucs tqdm-style sidecar output in `DemucsProvider`
- emit progress updates through the existing `job-progress` Tauri event
- render progress stage text and a determinate progress bar in `JobProgress.vue`
- add Rust tests for Demucs progress parsing

Acceptance:

- frontend build passes
- Rust check passes
- progress parser tests pass
- users can see separation activity while stem processing is running

## 13) Acceptance criteria for v1

- User can import one song and separate it locally.
- Demucs is the default provider.
- If Demucs is not runnable, the app explains why before start.
- Running jobs display current progress while Demucs works.
- Separation produces 4 valid WAV stem files.
- User can audition and export stems.
- App never silently falls back to another provider.

## 14) Risks and constraints

### Apple Silicon packaging risk

- Official Spleeter currently depends on TensorFlow packaging that may not work natively on macOS arm64 in all environments.
- The app must treat this as a runtime/environment issue, not hide it.

### External runtime fragility

- Python dependency drift
- `ffmpeg` path issues
- Spleeter CLI behavior changes across versions

### Product risk

- Spleeter is not state of the art by current 2026 separation standards.
- The app should be architected so newer providers can later replace it as the preferred engine without a frontend rewrite.

## 15) Recommended follow-up after v1

1. Add a newer provider while keeping Spleeter as compatibility mode.
2. Add provider-specific benchmark docs.
3. Add fixture-based integration tests for output artifact validation.
4. Add an installation helper for external runtime setup.

## 16) Request summary

Build a local desktop app that is simple, typed, and explicit about runtime readiness.

Use Spleeter as the primary provider for v1.

Do not build the architecture in a way that locks the app permanently to Spleeter.
