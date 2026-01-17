use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VideoError {
    #[error("FFmpeg not found. Please install FFmpeg and add to PATH.")]
    FfmpegNotFound,
    #[error("Failed to extract audio: {0}")]
    AudioExtractionFailed(String),
    #[error("Failed to extract frames: {0}")]
    FrameExtractionFailed(String),
    #[error("Failed to get video info: {0}")]
    VideoInfoFailed(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub has_audio: bool,
    pub codec: String,
}

pub struct VideoExtractor {
    ffmpeg_path: PathBuf,
    ffprobe_path: PathBuf,
}

impl VideoExtractor {
    pub fn new() -> Result<Self, VideoError> {
        let ffmpeg_path = which::which("ffmpeg")
            .map_err(|_| VideoError::FfmpegNotFound)?;
        let ffprobe_path = which::which("ffprobe")
            .map_err(|_| VideoError::FfmpegNotFound)?;

        Ok(Self {
            ffmpeg_path,
            ffprobe_path,
        })
    }

    /// Get video information using ffprobe
    pub fn get_video_info(&self, video_path: &Path) -> Result<VideoInfo, VideoError> {
        let output = Command::new(&self.ffprobe_path)
            .args([
                "-v", "quiet",
                "-print_format", "json",
                "-show_format",
                "-show_streams",
                video_path.to_str().unwrap_or_default(),
            ])
            .output()?;

        if !output.status.success() {
            return Err(VideoError::VideoInfoFailed(
                String::from_utf8_lossy(&output.stderr).to_string()
            ));
        }

        let json: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|e| VideoError::VideoInfoFailed(e.to_string()))?;

        // Parse video stream info
        let streams = json["streams"].as_array()
            .ok_or_else(|| VideoError::VideoInfoFailed("No streams found".into()))?;

        let video_stream = streams.iter()
            .find(|s| s["codec_type"].as_str() == Some("video"))
            .ok_or_else(|| VideoError::VideoInfoFailed("No video stream found".into()))?;

        let has_audio = streams.iter()
            .any(|s| s["codec_type"].as_str() == Some("audio"));

        let duration = json["format"]["duration"]
            .as_str()
            .and_then(|d| d.parse::<f64>().ok())
            .unwrap_or(0.0);

        let width = video_stream["width"].as_u64().unwrap_or(0) as u32;
        let height = video_stream["height"].as_u64().unwrap_or(0) as u32;

        // Parse FPS from "30/1" or "29.97" format
        let fps_str = video_stream["r_frame_rate"].as_str().unwrap_or("0/1");
        let fps = if fps_str.contains('/') {
            let parts: Vec<&str> = fps_str.split('/').collect();
            let num = parts[0].parse::<f64>().unwrap_or(0.0);
            let den = parts[1].parse::<f64>().unwrap_or(1.0);
            if den > 0.0 { num / den } else { 0.0 }
        } else {
            fps_str.parse::<f64>().unwrap_or(0.0)
        };

        let codec = video_stream["codec_name"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();

        Ok(VideoInfo {
            duration_seconds: duration,
            width,
            height,
            fps,
            has_audio,
            codec,
        })
    }

    /// Extract audio from video as WAV file (16kHz mono for Whisper)
    pub fn extract_audio(
        &self,
        video_path: &Path,
        output_path: &Path,
    ) -> Result<(), VideoError> {
        let output = Command::new(&self.ffmpeg_path)
            .args([
                "-i", video_path.to_str().unwrap_or_default(),
                "-vn",                      // No video
                "-acodec", "pcm_s16le",     // PCM 16-bit
                "-ar", "16000",             // 16kHz sample rate (Whisper default)
                "-ac", "1",                 // Mono
                "-y",                       // Overwrite output
                output_path.to_str().unwrap_or_default(),
            ])
            .output()?;

        if !output.status.success() {
            return Err(VideoError::AudioExtractionFailed(
                String::from_utf8_lossy(&output.stderr).to_string()
            ));
        }

        Ok(())
    }

    /// Extract frames at specified interval
    pub fn extract_frames(
        &self,
        video_path: &Path,
        output_dir: &Path,
        interval_seconds: u32,
        video_info: &VideoInfo,
    ) -> Result<Vec<(PathBuf, f64)>, VideoError> {
        std::fs::create_dir_all(output_dir)?;

        let fps = 1.0 / interval_seconds as f64;
        
        let output = Command::new(&self.ffmpeg_path)
            .args([
                "-i", video_path.to_str().unwrap_or_default(),
                "-vf", &format!("fps={}", fps),
                "-q:v", "2",                // High quality JPEG
                "-y",
                &format!("{}\\frame_%04d.jpg", output_dir.to_str().unwrap_or_default()),
            ])
            .output()?;

        if !output.status.success() {
            return Err(VideoError::FrameExtractionFailed(
                String::from_utf8_lossy(&output.stderr).to_string()
            ));
        }

        // Collect extracted frames with their timestamps
        let mut frames: Vec<(PathBuf, f64)> = Vec::new();
        let mut frame_num = 1;
        let mut timestamp = 0.0;

        while timestamp < video_info.duration_seconds {
            let frame_path = output_dir.join(format!("frame_{:04}.jpg", frame_num));
            if frame_path.exists() {
                frames.push((frame_path, timestamp));
            }
            frame_num += 1;
            timestamp += interval_seconds as f64;
        }

        Ok(frames)
    }

    /// Extract a single frame at a specific timestamp
    pub fn extract_frame_at(
        &self,
        video_path: &Path,
        output_path: &Path,
        timestamp_seconds: f64,
    ) -> Result<(), VideoError> {
        let timestamp_str = format_timestamp(timestamp_seconds);
        
        let output = Command::new(&self.ffmpeg_path)
            .args([
                "-ss", &timestamp_str,
                "-i", video_path.to_str().unwrap_or_default(),
                "-vframes", "1",
                "-q:v", "2",
                "-y",
                output_path.to_str().unwrap_or_default(),
            ])
            .output()?;

        if !output.status.success() {
            return Err(VideoError::FrameExtractionFailed(
                String::from_utf8_lossy(&output.stderr).to_string()
            ));
        }

        Ok(())
    }
}

pub fn format_timestamp(seconds: f64) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = seconds % 60.0;
    format!("{:02}:{:02}:{:05.2}", hours, minutes, secs)
}

pub fn format_timestamp_simple(seconds: f64) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = (seconds % 60.0).floor() as u32;
    
    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, minutes, secs)
    } else {
        format!("{:02}:{:02}", minutes, secs)
    }
}
