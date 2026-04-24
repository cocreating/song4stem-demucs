use std::process::{Command as StdCommand, Stdio};
use tokio::process::Command as AsyncCommand;
use std::path::Path;
use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

use crate::error::AppError;
use crate::inference::models::{
    ProviderDescriptor, ProviderProgress, ProviderReadiness, SeparationRequest, SeparationResult, StemTrack
};
use crate::inference::provider::SeparationProvider;

pub struct SpleeterProvider {
    python_cmd: String,
    descriptor: ProviderDescriptor,
}

impl Default for SpleeterProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl SpleeterProvider {
    pub fn new() -> Self {
        let python_cmd = if Self::command_exists("python3") {
            "python3"
        } else if Self::command_exists("python") {
            "python"
        } else {
            ""
        };

        let mut can_run = true;
        let mut reason = None;

        if python_cmd.is_empty() {
            can_run = false;
            reason = Some("Python is not installed or not in PATH.".to_string());
        } else if !Self::command_exists("ffmpeg") {
            can_run = false;
            reason = Some("FFmpeg is not installed or not in PATH.".to_string());
        } else if !Self::spleeter_installed(python_cmd) {
            can_run = false;
            reason = Some("Spleeter is not installed in the Python environment.".to_string());
        }

        let readiness = if can_run { ProviderReadiness::Ready } else { ProviderReadiness::Stub };

        Self {
            python_cmd: python_cmd.to_string(),
            descriptor: ProviderDescriptor {
                id: "spleeter".to_string(),
                display_name: "Spleeter (Deezer)".to_string(),
                description: "4-stem source separation using Deezer Spleeter".to_string(),
                readiness,
                can_run,
                unavailable_reason: reason,
            }
        }
    }

    fn command_exists(cmd: &str) -> bool {
        let status = StdCommand::new(cmd)
            .arg("-V")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        match status {
            Ok(_) => true,
            Err(_) => {
                let status2 = StdCommand::new(cmd)
                    .arg("--version")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                
                match status2 {
                    Ok(_) => true,
                    Err(_) => {
                        let status3 = StdCommand::new(cmd)
                            .arg("-version")
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .status();
                        status3.is_ok()
                    }
                }
            }
        }
    }

    fn spleeter_installed(python_cmd: &str) -> bool {
        let status = StdCommand::new(python_cmd)
            .args(["-c", "import spleeter"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        
        match status {
            Ok(s) => s.success(),
            Err(_) => false,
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
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send>,
        cancel_token: CancellationToken,
    ) -> Result<SeparationResult, AppError> {
        if !self.descriptor.can_run {
            return Err(AppError::InvalidState(
                self.descriptor.unavailable_reason.clone().unwrap_or_else(|| "Provider is not runnable".to_string())
            ));
        }

        let input_path = Path::new(&request.input_file);
        if !input_path.exists() {
            return Err(AppError::NotFound("Input file does not exist".to_string()));
        }

        let file_stem = input_path.file_stem().ok_or(AppError::Process("Invalid input file name".to_string()))?.to_string_lossy().to_string();

        let output_dir = std::env::temp_dir().join(format!("song4stem_{}", request.job_id));
        std::fs::create_dir_all(&output_dir).map_err(AppError::Io)?;

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Running Spleeter... This may take a while depending on your hardware.".to_string(),
        });

        let mut child = AsyncCommand::new(&self.python_cmd)
            .args([
                "-m", "spleeter", "separate",
                "-p", "spleeter:4stems",
                "-o", output_dir.to_str().unwrap(),
                request.input_file.as_str()
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| AppError::Process(format!("Failed to spawn Spleeter process: {}", e)))?;

        // Race the child process against the cancellation token
        tokio::select! {
            status_res = child.wait() => {
                match status_res {
                    Ok(status) => {
                        if !status.success() {
                            return Err(AppError::Process(format!("Spleeter failed with status: {}", status)));
                        }
                    }
                    Err(e) => {
                        return Err(AppError::Process(format!("Error waiting for Spleeter process: {}", e)));
                    }
                }
            }
            _ = cancel_token.cancelled() => {
                let _ = child.kill().await;
                return Err(AppError::Canceled);
            }
        }

        let stems_dir = output_dir.join(&file_stem);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_exists() {
        // Checking for a command that almost certainly exists on any OS.
        // 'cargo' exists because we're running tests via cargo.
        assert!(SpleeterProvider::command_exists("cargo"));
        
        // Checking for a command that definitely doesn't exist
        assert!(!SpleeterProvider::command_exists("this_command_does_not_exist_xyz123"));
    }
}
