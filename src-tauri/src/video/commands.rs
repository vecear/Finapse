use super::{VideoExtractor, VideoInfo, format_timestamp_simple};
use crate::state::{AppState, FrameInfo, JobStatus, ProcessingJob};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(serde::Serialize)]
pub struct ExtractAudioResult {
    pub audio_path: String,
    pub duration_seconds: f64,
}

#[derive(serde::Serialize)]
pub struct ExtractFramesResult {
    pub frames: Vec<FrameInfo>,
    pub output_dir: String,
}

#[tauri::command]
pub async fn get_video_info(video_path: String) -> Result<VideoInfo, String> {
    let extractor = VideoExtractor::new()
        .map_err(|e| e.to_string())?;
    
    let path = PathBuf::from(&video_path);
    extractor.get_video_info(&path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn extract_audio(
    video_path: String,
    output_dir: String,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<ExtractAudioResult, String> {
    let extractor = VideoExtractor::new()
        .map_err(|e| e.to_string())?;

    let video_path_buf = PathBuf::from(&video_path);
    let output_dir_buf = PathBuf::from(&output_dir);
    
    // Create output directory if needed
    std::fs::create_dir_all(&output_dir_buf)
        .map_err(|e| e.to_string())?;

    // Get video info first
    let video_info = extractor.get_video_info(&video_path_buf)
        .map_err(|e| e.to_string())?;

    // Initialize job
    {
        let mut state = state.lock().await;
        state.current_job = Some(ProcessingJob {
            id: Uuid::new_v4().to_string(),
            video_path: video_path.clone(),
            status: JobStatus::ExtractingAudio,
            progress: 0.0,
            current_step: "Extracting audio...".to_string(),
            transcript: None,
            frames: Vec::new(),
            summary: None,
            error: None,
            cancelled: false,
        });
    }

    let audio_path = output_dir_buf.join("audio.wav");
    
    extractor.extract_audio(&video_path_buf, &audio_path)
        .map_err(|e| {
            // Update state on error
            let state_clone = state.inner().clone();
            tokio::spawn(async move {
                let mut state = state_clone.lock().await;
                if let Some(job) = &mut state.current_job {
                    job.status = JobStatus::Error;
                    job.error = Some(e.to_string());
                }
            });
            e.to_string()
        })?;

    // Update progress
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.progress = 0.2;
            job.current_step = "Audio extracted".to_string();
        }
    }

    Ok(ExtractAudioResult {
        audio_path: audio_path.to_string_lossy().to_string(),
        duration_seconds: video_info.duration_seconds,
    })
}

#[tauri::command]
pub async fn extract_frames(
    video_path: String,
    output_dir: String,
    interval_seconds: u32,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<ExtractFramesResult, String> {
    let extractor = VideoExtractor::new()
        .map_err(|e| e.to_string())?;

    let video_path_buf = PathBuf::from(&video_path);
    let frames_dir = PathBuf::from(&output_dir).join("frames");

    // Get video info
    let video_info = extractor.get_video_info(&video_path_buf)
        .map_err(|e| e.to_string())?;

    // Update state
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.status = JobStatus::ExtractingFrames;
            job.current_step = "Extracting key frames...".to_string();
        }
    }

    let extracted = extractor.extract_frames(
        &video_path_buf,
        &frames_dir,
        interval_seconds,
        &video_info
    ).map_err(|e| e.to_string())?;

    let frames: Vec<FrameInfo> = extracted.iter()
        .map(|(path, timestamp)| FrameInfo {
            path: path.to_string_lossy().to_string(),
            timestamp_seconds: *timestamp,
            timestamp_formatted: format_timestamp_simple(*timestamp),
        })
        .collect();

    // Update state with frames
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.frames = frames.clone();
            job.progress = 0.3;
            job.current_step = format!("Extracted {} frames", frames.len());
        }
    }

    Ok(ExtractFramesResult {
        frames,
        output_dir: frames_dir.to_string_lossy().to_string(),
    })
}
