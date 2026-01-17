pub mod commands;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    pub current_job: Option<ProcessingJob>,
    pub api_keys: ApiKeys,
    pub settings: Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingJob {
    pub id: String,
    pub video_path: String,
    pub status: JobStatus,
    pub progress: f32,
    pub current_step: String,
    pub transcript: Option<String>,
    pub frames: Vec<FrameInfo>,
    pub summary: Option<String>,
    pub error: Option<String>,
    pub cancelled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JobStatus {
    Idle,
    ExtractingAudio,
    ExtractingFrames,
    Transcribing,
    Summarizing,
    GeneratingOutput,
    Completed,
    Error,
    Cancelled,
}

impl Default for JobStatus {
    fn default() -> Self {
        JobStatus::Idle
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameInfo {
    pub path: String,
    pub timestamp_seconds: f64,
    pub timestamp_formatted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiKeys {
    pub openai: Option<String>,
    pub claude: Option<String>,
    pub gemini: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub transcription_mode: TranscriptionMode,
    pub whisper_model: WhisperModel,
    pub llm_provider: LlmProvider,
    pub frame_interval_seconds: u32,
    pub output_format: OutputFormat,
    pub output_directory: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            transcription_mode: TranscriptionMode::Api,
            whisper_model: WhisperModel::Base,
            llm_provider: LlmProvider::OpenAI,
            frame_interval_seconds: 30,
            output_format: OutputFormat::Both,
            output_directory: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TranscriptionMode {
    Local,
    Api,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WhisperModel {
    Tiny,
    Base,
    Small,
    Medium,
    Large,
}

impl WhisperModel {
    pub fn to_string(&self) -> &str {
        match self {
            WhisperModel::Tiny => "tiny",
            WhisperModel::Base => "base",
            WhisperModel::Small => "small",
            WhisperModel::Medium => "medium",
            WhisperModel::Large => "large",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LlmProvider {
    OpenAI,
    Claude,
    Gemini,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OutputFormat {
    Markdown,
    Html,
    Both,
}
