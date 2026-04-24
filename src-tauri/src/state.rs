use crate::inference::{ProviderRegistry, MockProvider, Job, SpleeterProvider};
use std::sync::Mutex;
use tokio_util::sync::CancellationToken;

pub struct AppState {
    pub active_provider_id: Mutex<Option<String>>,
    pub active_job: Mutex<Option<Job>>,
    pub active_job_cancel_token: Mutex<Option<CancellationToken>>,
    pub registry: ProviderRegistry,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        let mut registry = ProviderRegistry::new();
        registry.register(Box::new(SpleeterProvider::new()));
        registry.register(Box::new(MockProvider));
        
        Self {
            active_provider_id: Mutex::new(Some("spleeter".to_string())),
            active_job: Mutex::new(None),
            active_job_cancel_token: Mutex::new(None),
            registry,
        }
    }
}
