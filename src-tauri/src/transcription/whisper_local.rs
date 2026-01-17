use super::{TranscriptionError, TranscriptResult, TranscriptSegment};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct WhisperLocal {
    whisper_path: PathBuf,
    model: String,
}

impl WhisperLocal {
    pub fn new(model: &str) -> Result<Self, TranscriptionError> {
        // Try to find whisper executable
        // First check if whisper.cpp is bundled, then fall back to system whisper
        let whisper_path = which::which("whisper")
            .or_else(|_| which::which("whisper-cpp"))
            .or_else(|_| which::which("main")) // whisper.cpp default binary name
            .map_err(|_| TranscriptionError::LocalError(
                "Whisper not found. Please install whisper.cpp or OpenAI whisper.".to_string()
            ))?;

        Ok(Self {
            whisper_path,
            model: model.to_string(),
        })
    }

    /// Transcribe using local Whisper installation
    pub fn transcribe(&self, audio_path: &Path) -> Result<TranscriptResult, TranscriptionError> {
        let output_base = audio_path.with_extension("");
        
        // Run whisper with JSON output
        let output = Command::new(&self.whisper_path)
            .args([
                "-m", &self.get_model_path(),
                "-f", audio_path.to_str().unwrap_or_default(),
                "-oj",  // Output JSON
                "-of", output_base.to_str().unwrap_or_default(),
            ])
            .output()
            .map_err(|e| TranscriptionError::LocalError(e.to_string()))?;

        if !output.status.success() {
            // Try alternative whisper format (Python whisper)
            return self.transcribe_python_whisper(audio_path);
        }

        // Read JSON output
        let json_path = output_base.with_extension("json");
        let json_content = std::fs::read_to_string(&json_path)
            .map_err(|e| TranscriptionError::LocalError(e.to_string()))?;

        self.parse_whisper_cpp_json(&json_content)
    }

    fn transcribe_python_whisper(&self, audio_path: &Path) -> Result<TranscriptResult, TranscriptionError> {
        // Try Python whisper
        let output = Command::new("whisper")
            .args([
                audio_path.to_str().unwrap_or_default(),
                "--model", &self.model,
                "--output_format", "json",
                "--output_dir", audio_path.parent().unwrap_or(Path::new(".")).to_str().unwrap_or("."),
            ])
            .output()
            .map_err(|e| TranscriptionError::LocalError(e.to_string()))?;

        if !output.status.success() {
            return Err(TranscriptionError::LocalError(
                String::from_utf8_lossy(&output.stderr).to_string()
            ));
        }

        // Read JSON output
        let json_path = audio_path.with_extension("json");
        let json_content = std::fs::read_to_string(&json_path)
            .map_err(|e| TranscriptionError::LocalError(e.to_string()))?;

        self.parse_python_whisper_json(&json_content)
    }

    fn get_model_path(&self) -> String {
        // Default whisper.cpp model path pattern
        // Users typically store models in ~/.cache/whisper or similar
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_else(|_| ".".to_string());
        
        format!("{}\\.cache\\whisper\\ggml-{}.bin", home, self.model)
    }

    fn parse_whisper_cpp_json(&self, json_content: &str) -> Result<TranscriptResult, TranscriptionError> {
        let json: serde_json::Value = serde_json::from_str(json_content)
            .map_err(|e| TranscriptionError::LocalError(e.to_string()))?;

        let transcription = json["transcription"].as_array()
            .ok_or_else(|| TranscriptionError::LocalError("Invalid JSON format".to_string()))?;

        let mut full_text = String::new();
        let mut segments: Vec<TranscriptSegment> = Vec::new();

        for seg in transcription {
            let text = seg["text"].as_str().unwrap_or("").to_string();
            full_text.push_str(&text);
            full_text.push(' ');

            // Parse timestamps from whisper.cpp format
            let start_str = seg["timestamps"]["from"].as_str().unwrap_or("00:00:00.000");
            let end_str = seg["timestamps"]["to"].as_str().unwrap_or("00:00:00.000");

            segments.push(TranscriptSegment {
                start: parse_timestamp(start_str),
                end: parse_timestamp(end_str),
                text,
            });
        }

        let duration = segments.last()
            .map(|s| s.end)
            .unwrap_or(0.0);

        Ok(TranscriptResult {
            full_text: full_text.trim().to_string(),
            segments,
            language: "auto".to_string(),
            duration_seconds: duration,
        })
    }

    fn parse_python_whisper_json(&self, json_content: &str) -> Result<TranscriptResult, TranscriptionError> {
        let json: serde_json::Value = serde_json::from_str(json_content)
            .map_err(|e| TranscriptionError::LocalError(e.to_string()))?;

        let full_text = json["text"].as_str().unwrap_or("").to_string();
        let language = json["language"].as_str().unwrap_or("unknown").to_string();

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

        let duration = segments.last()
            .map(|s| s.end)
            .unwrap_or(0.0);

        Ok(TranscriptResult {
            full_text,
            segments,
            language,
            duration_seconds: duration,
        })
    }
}

fn parse_timestamp(ts: &str) -> f64 {
    // Parse "HH:MM:SS.mmm" format
    let parts: Vec<&str> = ts.split(':').collect();
    if parts.len() != 3 {
        return 0.0;
    }

    let hours: f64 = parts[0].parse().unwrap_or(0.0);
    let minutes: f64 = parts[1].parse().unwrap_or(0.0);
    let seconds: f64 = parts[2].parse().unwrap_or(0.0);

    hours * 3600.0 + minutes * 60.0 + seconds
}
