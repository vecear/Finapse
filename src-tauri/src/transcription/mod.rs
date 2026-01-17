pub mod commands;
mod whisper_api;
mod whisper_local;

pub use whisper_api::WhisperApiClient;
pub use whisper_local::WhisperLocal;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TranscriptionError {
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Local Whisper error: {0}")]
    LocalError(String),
    #[error("File too large: {0}")]
    FileTooLarge(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptResult {
    pub full_text: String,
    pub segments: Vec<TranscriptSegment>,
    pub language: String,
    pub duration_seconds: f64,
}
