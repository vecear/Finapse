use crate::llm::SummaryResult;
use crate::state::FrameInfo;
use std::fs;
use std::path::{Path, PathBuf};

pub struct MarkdownGenerator;

impl MarkdownGenerator {
    pub fn generate(
        output_path: &Path,
        summary: &SummaryResult,
        _frames: &[FrameInfo],
        video_title: &str,
    ) -> Result<(), std::io::Error> {
        let mut content = String::new();

        // Title
        content.push_str(&format!("# {}\n\n", video_title));

        // Overview
        content.push_str("## Overview\n\n");
        content.push_str(&summary.overview);
        content.push_str("\n\n");

        // Key Points
        if !summary.key_points.is_empty() {
            content.push_str("## Key Points\n\n");
            for point in &summary.key_points {
                content.push_str(&format!("- {}\n", point.text));
            }
            content.push_str("\n");
        }

        // Full AI Response (which typically includes detailed sections)
        // We include this because our parsing might lose nuance
        // But we want to avoid duplication if the AI response already has the structure
        
        // Let's just use the raw AI response if it's well structured
        // If the AI response is just the body, we append it.
        // Assuming raw_response is the single source of truth for the comprehensive summary
        
        content.push_str("---\n\n");
        content.push_str(&summary.raw_response);

        fs::write(output_path, content)?;

        Ok(())
    }
}
