use crate::inference::{ProviderDescriptor, Job, JobState, SeparationRequest, ProviderProgress};
use crate::state::AppState;
use crate::error::AppError;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio_util::sync::CancellationToken;

#[tauri::command]
pub fn list_provider_state(state: State<'_, AppState>) -> Vec<ProviderDescriptor> {
    state.registry.list_descriptors()
}

#[tauri::command]
pub fn get_active_provider(state: State<'_, AppState>) -> Option<String> {
    state.active_provider_id.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_active_provider(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    if state.registry.get(&id).is_some() {
        *state.active_provider_id.lock().unwrap() = Some(id);
        Ok(())
    } else {
        Err(AppError::NotFound("Provider not found".to_string()))
    }
}

#[tauri::command]
pub fn get_job(state: State<'_, AppState>) -> Option<Job> {
    state.active_job.lock().unwrap().clone()
}

#[tauri::command]
pub async fn start_separation(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
) -> Result<Job, AppError> {
    if let Some(current_job) = state.active_job.lock().unwrap().clone() {
        if matches!(current_job.state, JobState::Queued | JobState::Running) {
            return Err(AppError::InvalidState("A separation job is already in progress.".to_string()));
        }
    }

    let provider_id = state.active_provider_id.lock().unwrap().clone()
        .ok_or_else(|| AppError::InvalidState("No active provider selected".to_string()))?;

    let job_id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis().to_string();
    let job = Job {
        id: job_id.clone(),
        file_path: file_path.clone(),
        state: JobState::Queued,
        stems: None,
        error: None,
    };
    
    *state.active_job.lock().unwrap() = Some(job.clone());
    
    let cancel_token = CancellationToken::new();
    *state.active_job_cancel_token.lock().unwrap() = Some(cancel_token.clone());
    
    tokio::spawn(async move {
        let app_state = app_handle.state::<AppState>();
        
        let provider = match app_state.registry.get(&provider_id) {
            Some(p) => p,
            None => {
                if let Some(mut current_job) = app_state.active_job.lock().unwrap().clone() {
                    if current_job.id == job_id {
                        current_job.state = JobState::Failed;
                        current_job.error = Some("Provider not found".to_string());
                        *app_state.active_job.lock().unwrap() = Some(current_job.clone());
                        let _ = app_handle.emit("song4stem://job-failed", current_job);
                    }
                }
                return;
            }
        };

        let request = SeparationRequest {
            job_id: job_id.clone(),
            input_file: file_path,
        };

        if let Some(mut current_job) = app_state.active_job.lock().unwrap().clone() {
            if current_job.id == job_id {
                current_job.state = JobState::Running;
                *app_state.active_job.lock().unwrap() = Some(current_job.clone());
                let _ = app_handle.emit("song4stem://job-progress", current_job);
            }
        }

        let progress_callback = Box::new(move |progress: ProviderProgress| {
            println!("Progress for job {}: {}", progress.job_id, progress.message);
        });

        match provider.separate(request, progress_callback, cancel_token).await {
            Ok(result) => {
                if let Some(mut current_job) = app_state.active_job.lock().unwrap().clone() {
                    if current_job.id == job_id && !matches!(current_job.state, JobState::Failed) {
                        current_job.state = JobState::Completed;
                        current_job.stems = Some(result.stems);
                        *app_state.active_job.lock().unwrap() = Some(current_job.clone());
                        let _ = app_handle.emit("song4stem://job-completed", current_job);
                    }
                }
            },
            Err(e) => {
                if let Some(mut current_job) = app_state.active_job.lock().unwrap().clone() {
                    if current_job.id == job_id {
                        current_job.state = JobState::Failed;
                        current_job.error = Some(e.to_string());
                        *app_state.active_job.lock().unwrap() = Some(current_job.clone());
                        let _ = app_handle.emit("song4stem://job-failed", current_job);
                    }
                }
            }
        }
    });

    Ok(job)
}

#[tauri::command]
pub fn cancel_separation(state: State<'_, AppState>) -> Result<(), AppError> {
    if let Some(token) = state.active_job_cancel_token.lock().unwrap().as_ref() {
        token.cancel();
    }
    Ok(())
}

#[tauri::command]
pub fn export_stems(target_dir: String) -> Result<(), AppError> {
    println!("Exporting stems to {}", target_dir);
    Ok(())
}
