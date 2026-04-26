use crate::error::AppError;
use crate::inference::{Job, JobState, ProviderDescriptor, ProviderProgress, SeparationRequest};
use crate::state::AppState;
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
    // Check for existing active job (scoped lock)
    {
        let job_guard = state.active_job.lock().unwrap();
        if let Some(ref current_job) = *job_guard {
            if matches!(current_job.state, JobState::Queued | JobState::Running) {
                return Err(AppError::InvalidState(
                    "A separation job is already in progress.".to_string(),
                ));
            }
        }
    }

    let provider_id = {
        state
            .active_provider_id
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| AppError::InvalidState("No active provider selected".to_string()))?
    };

    let job_id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .to_string();
    let job = Job {
        id: job_id.clone(),
        file_path: file_path.clone(),
        state: JobState::Queued,
        progress_percent: Some(0.0),
        progress_message: Some("Queued".to_string()),
        stems: None,
        error: None,
    };

    // Store the job (scoped lock)
    {
        *state.active_job.lock().unwrap() = Some(job.clone());
    }

    let cancel_token = CancellationToken::new();
    {
        *state.active_job_cancel_token.lock().unwrap() = Some(cancel_token.clone());
    }

    let return_job = job.clone();

    tokio::spawn(async move {
        let app_state = app_handle.state::<AppState>();

        let provider = match app_state.registry.get(&provider_id) {
            Some(p) => p,
            None => {
                let job = Job {
                    id: job_id.clone(),
                    file_path: file_path.clone(),
                    state: JobState::Failed,
                    progress_percent: Some(0.0),
                    progress_message: Some("Provider not found".to_string()),
                    stems: None,
                    error: Some("Provider not found".to_string()),
                };
                *app_state.active_job.lock().unwrap() = Some(job.clone());
                let _ = app_handle.emit("job-failed", &job);
                return;
            }
        };

        let request = SeparationRequest {
            job_id: job_id.clone(),
            input_file: file_path,
        };

        // Update state to Running
        {
            let mut guard = app_state.active_job.lock().unwrap();
            if let Some(ref mut current_job) = *guard {
                if current_job.id == job_id {
                    current_job.state = JobState::Running;
                    current_job.progress_percent = Some(5.0);
                    current_job.progress_message = Some("Starting Demucs sidecar".to_string());
                    let _ = app_handle.emit("job-progress", current_job.clone());
                }
            }
        }

        let progress_app_handle = app_handle.clone();
        let progress_job_id = job_id.clone();
        let progress_callback = Box::new(move |progress: ProviderProgress| {
            if progress.job_id != progress_job_id {
                return;
            }

            let app_state = progress_app_handle.state::<AppState>();
            let mut updated_job = None;
            {
                let mut guard = app_state.active_job.lock().unwrap();
                if let Some(ref mut current_job) = *guard {
                    if current_job.id == progress.job_id {
                        current_job.progress_message = Some(progress.message.clone());
                        if let Some(percent) = progress.percent {
                            current_job.progress_percent = Some(percent.clamp(0.0, 100.0));
                        }
                        updated_job = Some(current_job.clone());
                    }
                }
            }

            if let Some(job) = updated_job {
                let _ = progress_app_handle.emit("job-progress", job);
            }
        });

        match provider
            .separate(app_handle.clone(), request, progress_callback, cancel_token)
            .await
        {
            Ok(result) => {
                let mut guard = app_state.active_job.lock().unwrap();
                if let Some(ref mut current_job) = *guard {
                    if current_job.id == job_id && !matches!(current_job.state, JobState::Failed) {
                        current_job.state = JobState::Completed;
                        current_job.progress_percent = Some(100.0);
                        current_job.progress_message = Some("Separation complete".to_string());
                        current_job.stems = Some(result.stems);
                        let _ = app_handle.emit("job-completed", current_job.clone());
                    }
                }
            }
            Err(e) => {
                let mut guard = app_state.active_job.lock().unwrap();
                if let Some(ref mut current_job) = *guard {
                    if current_job.id == job_id {
                        current_job.state = JobState::Failed;
                        current_job.progress_message = Some("Separation failed".to_string());
                        current_job.error = Some(e.to_string());
                        let _ = app_handle.emit("job-failed", current_job.clone());
                    }
                }
            }
        }
    });

    Ok(return_job)
}

#[tauri::command]
pub fn cancel_separation(state: State<'_, AppState>) -> Result<(), AppError> {
    if let Some(token) = state.active_job_cancel_token.lock().unwrap().as_ref() {
        token.cancel();
    }
    Ok(())
}

#[tauri::command]
pub fn export_stems(state: State<'_, AppState>, target_dir: String) -> Result<(), AppError> {
    let job = state.active_job.lock().unwrap().clone();

    if let Some(job) = job {
        if job.state != JobState::Completed {
            return Err(AppError::InvalidState(
                "Job is not completed yet".to_string(),
            ));
        }

        if let Some(stems) = job.stems {
            let target = std::path::Path::new(&target_dir);
            let original_path = std::path::Path::new(&job.file_path);
            let original_name = original_path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();

            // Create target dir if it doesn't exist
            std::fs::create_dir_all(target).map_err(AppError::Io)?;

            for stem in stems {
                let source = std::path::Path::new(&stem.file_path);
                if source.exists() {
                    let file_name = source.file_name().unwrap().to_string_lossy();
                    let new_file_name = format!("{}_{}", original_name, file_name);
                    let dest = target.join(new_file_name);
                    std::fs::copy(source, dest).map_err(AppError::Io)?;
                }
            }
            return Ok(());
        }
    }

    Err(AppError::InvalidState(
        "No completed job to export".to_string(),
    ))
}
