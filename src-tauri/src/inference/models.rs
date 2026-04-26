use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProviderReadiness {
    Ready,
    Planned,
    Stub,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderDescriptor {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub readiness: ProviderReadiness,
    pub can_run: bool,
    pub unavailable_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JobState {
    Queued,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StemTrack {
    pub name: String,
    pub file_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub file_path: String,
    pub state: JobState,
    pub progress_percent: Option<f32>,
    pub progress_message: Option<String>,
    pub stems: Option<Vec<StemTrack>>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SeparationRequest {
    pub job_id: String,
    pub input_file: String,
}

#[derive(Debug, Clone)]
pub struct ProviderProgress {
    pub job_id: String,
    pub message: String,
    pub percent: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct SeparationResult {
    pub job_id: String,
    pub stems: Vec<StemTrack>,
}
