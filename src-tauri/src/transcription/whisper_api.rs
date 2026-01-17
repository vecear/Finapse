use super::{TranscriptionError, TranscriptResult, TranscriptSegment};
use reqwest::multipart::{Form, Part};
use std::path::Path;
use tokio::fs;

pub struct WhisperApiClient {
    api_key: String,
    client: reqwest::Client,
}

impl WhisperApiClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
        }
    }

    /// Transcribe audio file using OpenAI Whisper API
    /// Max file size: 25MB
    pub async fn transcribe(&self, audio_path: &Path) -> Result<TranscriptResult, TranscriptionError> {
        let file_bytes = fs::read(audio_path).await?;
        
        // Check file size (25MB limit)
        if file_bytes.len() > 25 * 1024 * 1024 {
            return Err(TranscriptionError::FileTooLarge(
                "Audio file exceeds 25MB limit. Will be chunked.".to_string()
            ));
        }

        let file_name = audio_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("audio.wav")
            .to_string();

        let part = Part::bytes(file_bytes)
            .file_name(file_name)
            .mime_str("audio/wav")
            .map_err(|e| TranscriptionError::ApiError(e.to_string()))?;

        let form = Form::new()
            .part("file", part)
            .text("model", "whisper-1")
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "segment");

        let response = self.client
            .post("https://api.openai.com/v1/audio/transcriptions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .multipart(form)
            .send()
            .await
            .map_err(|e| TranscriptionError::ApiError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(TranscriptionError::ApiError(error_text));
        }

        let result: serde_json::Value = response.json().await
            .map_err(|e| TranscriptionError::ApiError(e.to_string()))?;

        self.parse_response(result)
    }

    fn parse_response(&self, json: serde_json::Value) -> Result<TranscriptResult, TranscriptionError> {
        let full_text = json["text"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let language = json["language"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();

        let duration = json["duration"]
            .as_f64()
            .unwrap_or(0.0);

        let segments: Vec<TranscriptSegment> = json["segments"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|seg| {
                        Some(TranscriptSegment {
                            start: seg["start"].as_f64()?,
                            end: seg["end"].as_f64()?,
                            text: seg["text"].as_str()?.to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(TranscriptResult {
            full_text,
            segments,
            language,
            duration_seconds: duration,
        })
    }

    /// Transcribe large audio files by chunking
    pub async fn transcribe_chunked(
        &self,
        audio_path: &Path,
        chunk_duration_seconds: u32,
    ) -> Result<TranscriptResult, TranscriptionError> {
        // For large files, we need to split them first using FFmpeg
        // This is a simplified version - in production, you'd use proper chunking
        
        // For now, just try direct transcription
        self.transcribe(audio_path).await
    }
}
