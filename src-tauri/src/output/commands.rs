use super::{HtmlGenerator, MarkdownGenerator};
use crate::llm::SummaryResult;
use crate::state::FrameInfo;
use std::path::{Path, PathBuf};

#[derive(serde::Deserialize)]
pub struct GenerateOptions {
    pub output_dir: String,
    pub filename: String,
    pub format: String, // "markdown", "html", or "both"
    pub video_title: String,
    pub summary: SummaryResult,
    pub frames: Vec<FrameInfo>,
}

#[tauri::command]
pub async fn generate_markdown(options: GenerateOptions) -> Result<String, String> {
    let output_dir = PathBuf::from(&options.output_dir);
    let output_path = output_dir.join(format!("{}.md", options.filename));

    MarkdownGenerator::generate(
        &output_path,
        &options.summary,
        &options.frames,
        &options.video_title,
    ).map_err(|e| e.to_string())?;

    Ok(output_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn generate_html(options: GenerateOptions) -> Result<String, String> {
    let output_dir = PathBuf::from(&options.output_dir);
    let output_path = output_dir.join(format!("{}.html", options.filename));

    HtmlGenerator::generate(
        &output_path,
        &options.summary,
        &options.frames,
        &options.video_title,
    ).map_err(|e| e.to_string())?;

    Ok(output_path.to_string_lossy().to_string())
}
