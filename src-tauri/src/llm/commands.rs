use super::{
    build_summary_prompt, ClaudeClient, FrameDescription, GeminiClient, KeyPoint, LlmProvider,
    OpenAIClient, Section, SummaryResult,
};
use crate::state::{AppState, JobStatus};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

#[derive(serde::Deserialize)]
pub struct SummarizeOptions {
    pub provider: LlmProvider,
    pub api_key: String,
    pub transcript: String,
    pub video_duration: f64,
    pub frames_dir: String,
    pub custom_prompt: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct TestConnectionOptions {
    pub provider: LlmProvider,
    pub api_key: String,
}

#[tauri::command]
pub async fn summarize_content(
    options: SummarizeOptions,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<SummaryResult, String> {
    // Update state
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.status = JobStatus::Summarizing;
            job.current_step = "Generating summary with AI...".to_string();
            job.progress = 0.7;
        }
    }

    // Load images for vision context
    let mut frame_descriptions = Vec::new();
    let mut images_base64 = Vec::new();

    // Read frames directory to find images
    if let Ok(entries) = fs::read_dir(&options.frames_dir) {
        let mut frames: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|d| d.path()))
            .filter(|p| {
                p.extension()
                    .map(|e| e == "jpg" || e == "jpeg" || e == "png")
                    .unwrap_or(false)
            })
            .collect();

        // Sort by filename (which contains timestamp)
        frames.sort();

        // Select up to 10 evenly spaced frames for the LLM
        // We can't send too many images due to token limits/cost
        let step = if frames.len() > 10 {
            frames.len() / 10
        } else {
            1
        };

        for (i, frame_path) in frames.iter().enumerate().step_by(step).take(10) {
            if let Ok(bytes) = fs::read(frame_path) {
                let b64 = base64::encode(&bytes);
                
                // Estimate timestamp from filename or index
                // Filename format: frame_0001.jpg
                // Logic assumes 30s interval (default) - real timestamp is better if we had it here
                // But for now detailed timestamps come from the transcript
                let _timestamp = (i as f64) * 30.0; // Approximation if not tracked
                
                frame_descriptions.push(FrameDescription {
                    timestamp: _timestamp,
                    timestamp_formatted: format_timestamp(_timestamp),
                    image_base64: None, // Don't duplicate data in description
                    image_path: frame_path.to_string_lossy().to_string(),
                });
                
                images_base64.push(b64);
            }
        }
    }

    let request = super::SummaryRequest {
        transcript: options.transcript,
        frame_descriptions: frame_descriptions,
        video_duration_seconds: options.video_duration,
        custom_prompt: options.custom_prompt,
    };

    let prompt = build_summary_prompt(&request);

    let raw_response = match options.provider {
        LlmProvider::OpenAI => {
            let client = OpenAIClient::new(options.api_key);
            client.complete_with_images(&prompt, images_base64).await
        }
        LlmProvider::Claude => {
            let client = ClaudeClient::new(options.api_key);
            client.complete_with_images(&prompt, images_base64).await
        }
        LlmProvider::Gemini => {
            let client = GeminiClient::new(options.api_key);
            client.complete_with_images(&prompt, images_base64).await
        }
    }
    .map_err(|e| e.to_string())?;

    // Parse the markdown response into structured data
    // This is a simple parser - a more robust one involves asking LLM for JSON
    // or using regex. For now, we return raw + simple parsing.
    let result = parse_markdown_summary(&raw_response);

    // Update state
    {
        let mut state = state.lock().await;
        if let Some(job) = &mut state.current_job {
            job.summary = Some(raw_response.clone());
            job.progress = 0.9;
            job.current_step = "Summary generated".to_string();
        }
    }

    Ok(result)
}

#[tauri::command]
pub async fn test_api_connection(options: TestConnectionOptions) -> Result<bool, String> {
    match options.provider {
        LlmProvider::OpenAI => {
            let client = OpenAIClient::new(options.api_key);
            client.test_connection().await
        }
        LlmProvider::Claude => {
            let client = ClaudeClient::new(options.api_key);
            client.test_connection().await
        }
        LlmProvider::Gemini => {
            let client = GeminiClient::new(options.api_key);
            client.test_connection().await
        }
    }
    .map_err(|e| e.to_string())
}

fn format_timestamp(seconds: f64) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = seconds % 60.0;
    format!("{:02}:{:02}:{:02}", hours, minutes, secs)
}

fn parse_markdown_summary(markdown: &str) -> SummaryResult {
    // Basic parser for now - in production this would be more robust
    // or we'd simply ask for JSON from the LLM
    
    let mut overview = String::new();
    let mut key_points = Vec::new();
    let mut sections = Vec::new();
    
    // Split by headers
    // This is a simplified heuristic parser
    let lines: Vec<&str> = markdown.lines().collect();
    let mut current_section = "";
    
    for line in lines {
        if line.starts_with("### Overview") || line.starts_with("## Overview") {
            current_section = "overview";
            continue;
        } else if line.starts_with("### Key Points") || line.starts_with("## Key Points") {
            current_section = "key_points";
            continue;
        } else if line.starts_with("### Detailed") || line.starts_with("## Detailed") {
            current_section = "sections";
            continue;
        }
        
        match current_section {
            "overview" => {
                if !line.trim().is_empty() && !line.starts_with('#') {
                    overview.push_str(line);
                    overview.push(' ');
                }
            }
            "key_points" => {
                let trimmed = line.trim();
                if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                    key_points.push(KeyPoint {
                        text: trimmed[2..].to_string(),
                        timestamp: None,
                    });
                }
            }
            _ => {}
        }
    }
    
    // Fallback if parsing failed drastically
    if overview.is_empty() {
        overview = "Could not parse specific sections from AI response.".to_string();
    }

    SummaryResult {
        overview: overview.trim().to_string(),
        key_points,
        sections,
        raw_response: markdown.to_string(),
    }
}
