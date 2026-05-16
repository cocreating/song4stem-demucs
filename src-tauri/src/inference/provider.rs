use async_trait::async_trait;
use tokio::time::{sleep, Duration};
use tokio_util::sync::CancellationToken;

use crate::error::AppError;
use crate::inference::models::{
    ProviderDescriptor, ProviderProgress, ProviderReadiness, SeparationRequest, SeparationResult,
    StemTrack,
};

#[async_trait]
pub trait SeparationProvider: Send + Sync {
    fn descriptor(&self) -> ProviderDescriptor;

    async fn separate(
        &self,
        app_handle: tauri::AppHandle,
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send + Sync>,
        cancel_token: CancellationToken,
    ) -> Result<SeparationResult, AppError>;
}

pub struct MockProvider;

#[async_trait]
impl SeparationProvider for MockProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            id: "mock".to_string(),
            display_name: "Demucs (Mock)".to_string(),
            description: "Default 6-stem separation (Mock implementation)".to_string(),
            readiness: ProviderReadiness::Ready,
            can_run: true,
            unavailable_reason: None,
        }
    }

    async fn separate(
        &self,
        _app_handle: tauri::AppHandle,
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send + Sync>,
        cancel_token: CancellationToken,
    ) -> Result<SeparationResult, AppError> {
        tokio::select! {
            _ = sleep(Duration::from_secs(1)) => {}
            _ = cancel_token.cancelled() => {
                return Err(AppError::Canceled);
            }
        }

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Running separation...".to_string(),
            percent: Some(20.0),
        });

        for _ in 0..6 {
            tokio::select! {
                _ = sleep(Duration::from_millis(500)) => {}
                _ = cancel_token.cancelled() => {
                    return Err(AppError::Canceled);
                }
            }
        }

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Preparing separated stems...".to_string(),
            percent: Some(95.0),
        });

        Ok(SeparationResult {
            job_id: request.job_id,
            stems: vec![
                StemTrack {
                    name: "vocals".to_string(),
                    file_path: request.input_file.clone(),
                },
                StemTrack {
                    name: "drums".to_string(),
                    file_path: request.input_file.clone(),
                },
                StemTrack {
                    name: "bass".to_string(),
                    file_path: request.input_file.clone(),
                },
                StemTrack {
                    name: "other".to_string(),
                    file_path: request.input_file.clone(),
                },
            ],
        })
    }
}
