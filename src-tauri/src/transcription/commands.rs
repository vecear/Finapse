use super::{WhisperApiClient, WhisperLocal, TranscriptResult};
use crate::state::{AppState, JobStatus, TranscriptionMode};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

#[derive(serde::Deserialize)]
pub struct TranscribeOptions {
    pub audio_path: String,
    pub mode: TranscriptionMode,
    pub api_key: Option<String>,
    pub model: Option<String>,
}

#[tauri::command]
pub async fn transcribe_audio(
    options: TranscribeOptions,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<TranscriptResult, String> {
    let audio_path = PathBuf::from(&options.audio_path);

    // Update state
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.status = JobStatus::Transcribing;
            job.current_step = "Transcribing audio...".to_string();
            job.progress = 0.35;
        }
    }

    let result = match options.mode {
        TranscriptionMode::Api => {
            let api_key = options.api_key
                .ok_or("OpenAI API key required for API transcription")?;
            
            let client = WhisperApiClient::new(api_key);
            client.transcribe(&audio_path).await
                .map_err(|e| e.to_string())?
        }
        TranscriptionMode::Local => {
            let model = options.model.as_deref().unwrap_or("base");
            let whisper = WhisperLocal::new(model)
                .map_err(|e| e.to_string())?;
            
            // Run in blocking task since it's CPU-bound
            tokio::task::spawn_blocking(move || {
                whisper.transcribe(&audio_path)
            })
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?
        }
    };

    // Update state with transcript
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.transcript = Some(result.full_text.clone());
            job.progress = 0.6;
            job.current_step = "Transcription complete".to_string();
        }
    }

    Ok(result)
}

#[derive(serde::Serialize)]
pub struct TranscriptionProgress {
    pub progress: f32,
    pub current_chunk: u32,
    pub total_chunks: u32,
}

#[tauri::command]
pub async fn get_transcription_progress(
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<TranscriptionProgress, String> {
    let state = state.lock().await;
    
    if let Some(job) = &state.current_job {
        Ok(TranscriptionProgress {
            progress: job.progress,
            current_chunk: 0,
            total_chunks: 1,
        })
    } else {
        Ok(TranscriptionProgress {
            progress: 0.0,
            current_chunk: 0,
            total_chunks: 0,
        })
    }
}
