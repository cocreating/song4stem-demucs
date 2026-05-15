use async_trait::async_trait;
use std::path::Path;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;
use tokio_util::sync::CancellationToken;

use crate::error::AppError;
use crate::inference::models::{
    ProviderDescriptor, ProviderProgress, ProviderReadiness, SeparationRequest, SeparationResult,
    StemTrack,
};
use crate::inference::provider::SeparationProvider;

fn parse_demucs_percent(text: &str) -> Option<f32> {
    text.split(['\r', '\n']).find_map(|segment| {
        let percent_index = segment.find('%')?;
        segment[..percent_index]
            .split_whitespace()
            .last()?
            .parse::<f32>()
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::parse_demucs_percent;

    #[test]
    fn parses_tqdm_progress_percent() {
        let line = "\r 42%|##########              | 2.46/5.85 [00:01<00:01, 2.10seconds/s]";
        assert_eq!(parse_demucs_percent(line), Some(42.0));
    }

    #[test]
    fn ignores_non_progress_output() {
        assert_eq!(parse_demucs_percent("Separating track song.wav"), None);
    }
}

pub struct DemucsProvider {
    descriptor: ProviderDescriptor,
}

impl Default for DemucsProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl DemucsProvider {
    pub fn new() -> Self {
        Self {
            descriptor: ProviderDescriptor {
                id: "demucs".to_string(),
                display_name: "Demucs (Built-in)".to_string(),
                description: "6-stem source separation using Meta's Demucs Hybrid Transformer"
                    .to_string(),
                can_run: true,
                readiness: ProviderReadiness::Ready,
                unavailable_reason: None,
            },
        }
    }
}

#[async_trait]
impl SeparationProvider for DemucsProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        self.descriptor.clone()
    }

    async fn separate(
        &self,
        app_handle: tauri::AppHandle,
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send + Sync>,
        cancel_token: CancellationToken,
    ) -> Result<SeparationResult, AppError> {
        let input_path = Path::new(&request.input_file);
        if !input_path.exists() {
            return Err(AppError::NotFound("Input file does not exist".to_string()));
        }

        let file_stem = input_path
            .file_stem()
            .ok_or_else(|| AppError::Process("Invalid input file name".to_string()))?
            .to_string_lossy()
            .to_string();

        let output_dir = std::env::temp_dir().join(format!("song4stem_{}", request.job_id));
        std::fs::create_dir_all(&output_dir).map_err(AppError::Io)?;

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Preparing Demucs separation".to_string(),
            percent: Some(8.0),
        });

        let sidecar_cmd = app_handle
            .shell()
            .sidecar("demucs-cli")
            .map_err(|e| AppError::Process(format!("Failed to find sidecar: {}", e)))?
            .args([
                "-n",
                "htdemucs_6s",
                "-o",
                output_dir.to_str().unwrap(),
                request.input_file.as_str(),
            ]);

        let (mut rx, child) = sidecar_cmd
            .spawn()
            .map_err(|e| AppError::Process(format!("Failed to spawn Demucs sidecar: {}", e)))?;

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Loading model and analyzing audio".to_string(),
            percent: Some(10.0),
        });

        let mut stderr_text = String::new();
        let mut exit_code = None;

        tokio::select! {
            _ = async {
                while let Some(event) = rx.recv().await {
                    match event {
                        CommandEvent::Stderr(line) => {
                            let text = String::from_utf8_lossy(&line);
                            stderr_text.push_str(&text);
                            if let Some(demucs_percent) = parse_demucs_percent(&text) {
                                let mapped_percent = 10.0 + (demucs_percent * 0.85);
                                progress_callback(ProviderProgress {
                                    job_id: request.job_id.clone(),
                                    message: format!("Separating stems... {:.0}%", demucs_percent),
                                    percent: Some(mapped_percent.min(95.0)),
                                });
                            }
                        }
                        CommandEvent::Stdout(line) => {
                            let text = String::from_utf8_lossy(&line);
                            if text.contains("Separating track") {
                                progress_callback(ProviderProgress {
                                    job_id: request.job_id.clone(),
                                    message: "Separating stems".to_string(),
                                    percent: Some(12.0),
                                });
                            }
                        }
                        CommandEvent::Terminated(payload) => {
                            exit_code = payload.code;
                            progress_callback(ProviderProgress {
                                job_id: request.job_id.clone(),
                                message: "Collecting separated stems".to_string(),
                                percent: Some(98.0),
                            });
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
                let combined = format!(
                    "Demucs failed (exit code {})\n{}",
                    code,
                    stderr_text.chars().take(500).collect::<String>()
                );
                println!("[DemucsProvider] {}", combined);
                return Err(AppError::Process(combined));
            }
        } else {
            return Err(AppError::Process(format!(
                "Demucs process exited without a code. Error: {}",
                stderr_text
            )));
        }

        // Demucs outputs to <output_dir>/htdemucs_6s/<file_stem>/
        let stems_dir = output_dir.join("htdemucs_6s").join(&file_stem);

        let stems = vec!["vocals", "drums", "bass", "other", "guitar", "piano"];
        let mut stem_tracks = Vec::new();

        for stem in stems {
            let stem_file = stems_dir.join(format!("{}.wav", stem));
            if !stem_file.exists() {
                return Err(AppError::NotFound(format!(
                    "Expected stem file not found: {:?}",
                    stem_file
                )));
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
