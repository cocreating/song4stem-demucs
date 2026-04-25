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
        // Try to find the project .venv first, then fall back to system Python
        let python_cmd = Self::find_python();

        let mut can_run = true;
        let mut reason = None;

        if python_cmd.is_empty() {
            can_run = false;
            reason = Some("Python is not installed or not in PATH.".to_string());
        } else if !Self::demucs_installed(&python_cmd) {
            can_run = false;
            reason = Some("Demucs is not installed in the Python environment.".to_string());
        }

        let readiness = if can_run { ProviderReadiness::Ready } else { ProviderReadiness::Stub };

        Self {
            python_cmd,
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

    fn find_python() -> String {
        // 1. Check for .venv in the project directory (next to the src-tauri folder)
        let venv_candidates = vec![
            // When running in dev mode, CWD is the project root
            std::path::PathBuf::from(".venv/bin/python3"),
            // Also try relative to the executable
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|pp| pp.join("../../../.venv/bin/python3")))
                .unwrap_or_default(),
        ];

        for candidate in &venv_candidates {
            if candidate.exists() {
                // IMPORTANT: Do NOT canonicalize — that follows symlinks and resolves
                // to the system Python, losing access to venv site-packages.
                // Instead, get the absolute path of the parent dir and join the filename.
                if let Some(parent) = candidate.parent() {
                    if let Ok(abs_parent) = std::fs::canonicalize(parent) {
                        if let Some(filename) = candidate.file_name() {
                            let abs_path = abs_parent.join(filename);
                            if let Some(path_str) = abs_path.to_str() {
                                println!("[SpleeterProvider] Found venv Python at: {}", path_str);
                                return path_str.to_string();
                            }
                        }
                    }
                }
            }
        }

        // 2. Fall back to system Python
        if Self::command_exists("python3") {
            "python3".to_string()
        } else if Self::command_exists("python") {
            "python".to_string()
        } else {
            String::new()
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

    fn demucs_installed(python_cmd: &str) -> bool {
        let status = StdCommand::new(python_cmd)
            .args(["-c", "import demucs"])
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
            message: "Running Demucs separation... This may take a while depending on your hardware.".to_string(),
        });

        let mut child = AsyncCommand::new(&self.python_cmd)
            .args([
                "-m", "demucs",
                "-o", output_dir.to_str().unwrap(),
                request.input_file.as_str()
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| AppError::Process(format!("Failed to spawn Demucs process: {}", e)))?;

        // Take stderr handle before waiting so we can read it on failure
        let stderr_handle = child.stderr.take();

        // Race the child process against the cancellation token
        tokio::select! {
            status_res = child.wait() => {
                match status_res {
                    Ok(status) => {
                        if !status.success() {
                            let mut stderr_text = String::new();
                            if let Some(mut stderr) = stderr_handle {
                                use tokio::io::AsyncReadExt;
                                let _ = stderr.read_to_string(&mut stderr_text).await;
                            }
                            let combined = format!("Demucs failed ({})\n{}", 
                                status, stderr_text.chars().take(500).collect::<String>());
                            println!("[SpleeterProvider] {}", combined);
                            return Err(AppError::Process(combined));
                        }
                    }
                    Err(e) => {
                        return Err(AppError::Process(format!("Error waiting for Demucs process: {}", e)));
                    }
                }
            }
            _ = cancel_token.cancelled() => {
                let _ = child.kill().await;
                return Err(AppError::Canceled);
            }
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
