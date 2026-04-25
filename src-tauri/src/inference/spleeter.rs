use std::path::Path;
use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use tauri_plugin_shell::ShellExt;
use tauri_plugin_shell::process::CommandEvent;

use crate::error::AppError;
use crate::inference::models::{
    ProviderDescriptor, ProviderProgress, ProviderReadiness, SeparationRequest, SeparationResult, StemTrack
};
use crate::inference::provider::SeparationProvider;

pub struct SpleeterProvider {
    descriptor: ProviderDescriptor,
}

impl Default for SpleeterProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl SpleeterProvider {
    pub fn new() -> Self {
        Self {
            descriptor: ProviderDescriptor {
                id: "spleeter".to_string(), // Keep ID for backwards compatibility
                display_name: "Demucs (Built-in)".to_string(),
                description: "4-stem source separation using Meta's Demucs Hybrid Transformer".to_string(),
                can_run: true,
                readiness: ProviderReadiness::Ready,
                unavailable_reason: None,
            }
        }
    }
}

#[async_trait]
impl SeparationProvider for SpleeterProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        self.descriptor.clone()
    }

    async fn separate(
        &self,
        app_handle: tauri::AppHandle,
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send>,
        cancel_token: CancellationToken,
    ) -> Result<SeparationResult, AppError> {
        let input_path = Path::new(&request.input_file);
        if !input_path.exists() {
            return Err(AppError::NotFound("Input file does not exist".to_string()));
        }

        let file_stem = input_path.file_stem()
            .ok_or_else(|| AppError::Process("Invalid input file name".to_string()))?
            .to_string_lossy()
            .to_string();

        let output_dir = std::env::temp_dir().join(format!("song4stem_{}", request.job_id));
        std::fs::create_dir_all(&output_dir).map_err(AppError::Io)?;

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Running Demucs separation... This may take a while depending on your hardware.".to_string(),
        });

        let sidecar_cmd = app_handle.shell().sidecar("demucs-cli")
            .map_err(|e| AppError::Process(format!("Failed to find sidecar: {}", e)))?
            .args([
                "-o", output_dir.to_str().unwrap(),
                request.input_file.as_str()
            ]);

        let (mut rx, child) = sidecar_cmd.spawn()
            .map_err(|e| AppError::Process(format!("Failed to spawn Demucs sidecar: {}", e)))?;

        let mut stderr_text = String::new();
        let mut exit_code = None;

        tokio::select! {
            _ = async {
                while let Some(event) = rx.recv().await {
                    match event {
                        CommandEvent::Stderr(line) => {
                            let text = String::from_utf8_lossy(&line);
                            stderr_text.push_str(&text);
                        }
                        CommandEvent::Stdout(_) => {}
                        CommandEvent::Terminated(payload) => {
                            exit_code = payload.code;
                            break;
                        }
                        CommandEvent::Error(err) => {
                            stderr_text.push_str(&err);
                            break;
                        }
                        _ => {}
                    }
                }
            } => {
                // finished reading process output
            }
            _ = cancel_token.cancelled() => {
                let _ = child.kill();
                return Err(AppError::Canceled);
            }
        }

        if let Some(code) = exit_code {
            if code != 0 {
                let combined = format!("Demucs failed (exit code {})\n{}", 
                    code, stderr_text.chars().take(500).collect::<String>());
                println!("[SpleeterProvider] {}", combined);
                return Err(AppError::Process(combined));
            }
        } else {
             return Err(AppError::Process(format!("Demucs process exited without a code. Error: {}", stderr_text)));
        }

        // Demucs outputs to <output_dir>/htdemucs/<file_stem>/
        let stems_dir = output_dir.join("htdemucs").join(&file_stem);

        let stems = vec!["vocals", "drums", "bass", "other"];
        let mut stem_tracks = Vec::new();

        for stem in stems {
            let stem_file = stems_dir.join(format!("{}.wav", stem));
            if !stem_file.exists() {
                return Err(AppError::NotFound(format!("Expected stem file not found: {:?}", stem_file)));
            }
            stem_tracks.push(StemTrack {
                name: stem.to_string(),
                file_path: stem_file.to_string_lossy().to_string(),
            });
        }

        Ok(SeparationResult {
            job_id: request.job_id,
            stems: stem_tracks,
        })
    }
}
