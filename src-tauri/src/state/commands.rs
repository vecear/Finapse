use super::{AppState, JobStatus};
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

#[derive(serde::Serialize)]
pub struct ProcessingStatus {
    pub is_processing: bool,
    pub status: JobStatus,
    pub progress: f32,
    pub current_step: String,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn get_processing_status(
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<ProcessingStatus, String> {
    let state = state.lock().await;
    
    if let Some(job) = &state.current_job {
        Ok(ProcessingStatus {
            is_processing: job.status != JobStatus::Idle 
                && job.status != JobStatus::Completed 
                && job.status != JobStatus::Error
                && job.status != JobStatus::Cancelled,
            status: job.status.clone(),
            progress: job.progress,
            current_step: job.current_step.clone(),
            error: job.error.clone(),
        })
    } else {
        Ok(ProcessingStatus {
            is_processing: false,
            status: JobStatus::Idle,
            progress: 0.0,
            current_step: String::new(),
            error: None,
        })
    }
}

#[tauri::command]
pub async fn cancel_processing(
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<bool, String> {
    let mut state = state.lock().await;
    
    if let Some(job) = &mut state.current_job {
        job.cancelled = true;
        job.status = JobStatus::Cancelled;
        Ok(true)
    } else {
        Ok(false)
    }
}
