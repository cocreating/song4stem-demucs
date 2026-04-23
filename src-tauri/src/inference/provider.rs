use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::inference::models::{
    ProviderDescriptor, ProviderProgress, ProviderReadiness, SeparationRequest, SeparationResult, StemTrack
};

pub trait SeparationProvider: Send + Sync {
    fn descriptor(&self) -> ProviderDescriptor;
    
    fn separate(
        &self,
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send>,
        cancel_token: Arc<AtomicBool>,
    ) -> Result<SeparationResult, String>;
}

pub struct MockProvider;

impl SeparationProvider for MockProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            id: "spleeter".to_string(),
            display_name: "Spleeter (Mock)".to_string(),
            description: "Default 4-stem separation (Mock implementation)".to_string(),
            readiness: ProviderReadiness::Ready,
            can_run: true,
            unavailable_reason: None,
        }
    }

    fn separate(
        &self,
        request: SeparationRequest,
        progress_callback: Box<dyn Fn(ProviderProgress) + Send>,
        cancel_token: Arc<AtomicBool>,
    ) -> Result<SeparationResult, String> {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if cancel_token.load(Ordering::Relaxed) {
            return Err("Canceled by user".to_string());
        }

        progress_callback(ProviderProgress {
            job_id: request.job_id.clone(),
            message: "Running separation...".to_string(),
        });

        for _ in 0..6 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            if cancel_token.load(Ordering::Relaxed) {
                return Err("Canceled by user".to_string());
            }
        }

        Ok(SeparationResult {
            job_id: request.job_id,
            stems: vec![
                StemTrack { name: "vocals".to_string(), file_path: "/mock/stems/vocals.wav".to_string() },
                StemTrack { name: "drums".to_string(), file_path: "/mock/stems/drums.wav".to_string() },
                StemTrack { name: "bass".to_string(), file_path: "/mock/stems/bass.wav".to_string() },
                StemTrack { name: "other".to_string(), file_path: "/mock/stems/other.wav".to_string() },
            ]
        })
    }
}
