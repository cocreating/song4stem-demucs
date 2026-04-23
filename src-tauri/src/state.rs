use crate::inference::{ProviderRegistry, MockProvider, Job};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub struct AppState {
    pub active_provider_id: Mutex<Option<String>>,
    pub active_job: Mutex<Option<Job>>,
    pub active_job_cancel_token: Mutex<Option<Arc<AtomicBool>>>,
    pub registry: ProviderRegistry,
}

impl AppState {
    pub fn new() -> Self {
        let mut registry = ProviderRegistry::new();
        registry.register(Box::new(MockProvider));
        
        Self {
            active_provider_id: Mutex::new(Some("spleeter".to_string())),
            active_job: Mutex::new(None),
            active_job_cancel_token: Mutex::new(None),
            registry,
        }
    }
}
