pub mod commands;
mod openai;
mod claude;
mod gemini;

pub use openai::OpenAIClient;
pub use claude::ClaudeClient;
pub use gemini::GeminiClient;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LlmError {
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Rate limited: {0}")]
    RateLimited(String),
    #[error("Invalid API key")]
    InvalidApiKey,
    #[error("Request error: {0}")]
    RequestError(#[from] reqwest::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryRequest {
    pub transcript: String,
    pub frame_descriptions: Vec<FrameDescription>,
    pub video_duration_seconds: f64,
    pub custom_prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameDescription {
    pub timestamp: f64,
    pub timestamp_formatted: String,
    pub image_base64: Option<String>,
    pub image_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryResult {
    pub overview: String,
    pub key_points: Vec<KeyPoint>,
    pub sections: Vec<Section>,
    pub raw_response: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPoint {
    pub text: String,
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub title: String,
    pub content: String,
    pub start_timestamp: Option<String>,
    pub end_timestamp: Option<String>,
    pub related_frames: Vec<String>,
}

pub fn build_summary_prompt(request: &SummaryRequest) -> String {
    let custom = request.custom_prompt.as_deref().unwrap_or("");
    
    let frame_info: String = request.frame_descriptions.iter()
        .map(|f| format!("- [{}] Frame captured", f.timestamp_formatted))
        .collect::<Vec<_>>()
        .join("\n");

    format!(r#"You are analyzing a video transcript to create a comprehensive summary.

## Video Information
- Duration: {duration:.0} seconds
- Key frames captured at: 
{frames}

## Transcript
{transcript}

## Instructions
{custom}

Please provide a structured summary in the following format:

### Overview
Provide a 2-3 sentence summary of the entire video content.

### Key Points
List the main takeaways as bullet points. Include relevant timestamps when possible.

### Detailed Sections
Break down the content into logical sections by topic. For each section include:
- Section title
- Content summary
- Relevant timestamps
- Which captured frames are most relevant (by timestamp)

Format your response in clean Markdown. Use headers, bullet points, and formatting for readability.
"#,
        duration = request.video_duration_seconds,
        frames = frame_info,
        transcript = request.transcript,
        custom = if custom.is_empty() { 
            "Focus on extracting actionable insights and important information." 
        } else { 
            custom 
        }
    )
}
