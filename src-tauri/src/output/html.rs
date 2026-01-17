use crate::llm::SummaryResult;
use crate::state::FrameInfo;
use std::fs;
use std::path::{Path, PathBuf};

pub struct HtmlGenerator;

impl HtmlGenerator {
    pub fn generate(
        output_path: &Path,
        summary: &SummaryResult,
        frames: &[FrameInfo],
        video_title: &str,
    ) -> Result<(), std::io::Error> {
        let mut html = String::new();

        html.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
        html.push_str("<meta charset=\"UTF-8\">\n");
        html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n");
        html.push_str(&format!("<title>{} - Summary</title>\n", video_title));
        html.push_str("<style>\n");
        html.push_str(include_str!("style.css"));
        html.push_str("</style>\n");
        html.push_str("</head>\n<body>\n");

        html.push_str("<div class=\"container\">\n");
        
        // Header
        html.push_str(&format!("<h1>{}</h1>\n", video_title));
        
        // Overview
        html.push_str("<div class=\"section overview\">\n");
        html.push_str("<h2>Overview</h2>\n");
        html.push_str(&format!("<p>{}</p>\n", summary.overview));
        html.push_str("</div>\n");

        // Key Points
        if !summary.key_points.is_empty() {
            html.push_str("<div class=\"section key-points\">\n");
            html.push_str("<h2>Key Points</h2>\n<ul>\n");
            for point in &summary.key_points {
                html.push_str(&format!("<li>{}</li>\n", point.text));
            }
            html.push_str("</ul>\n</div>\n");
        }

        // Content (from markdown conversion)
        // For simplicity we'll just wrap the raw response in a div
        // In a real app we'd need a markdown->html converter here
        html.push_str("<div class=\"section content\">\n");
        html.push_str("<h2>Detailed Summary</h2>\n");
        html.push_str("<div class=\"markdown-body\">\n");
        
        // Simple line-break conversion for now
        let formatted = summary.raw_response
            .replace("\n\n", "<p></p>")
            .replace("\n", "<br>");
            
        html.push_str(&formatted);
        html.push_str("\n</div>\n</div>\n");

        // Gallery of captured frames
        html.push_str("<div class=\"section gallery\">\n");
        html.push_str("<h2>Captured Frames</h2>\n");
        html.push_str("<div class=\"grid\">\n");
        
        for frame in frames.iter().take(20) { // Limit to 20 frames
            html.push_str("<div class=\"frame-item\">\n");
            // Note: In a real app we'd embed the image as base64 for portability
            // or use relative paths. Here assuming relative paths.
            let path_obj = Path::new(&frame.path);
            let filename = path_obj.file_name().unwrap_or_default().to_string_lossy();
            
            html.push_str(&format!(
                "<img src=\"frames/{}\" alt=\"Frame at {}\" loading=\"lazy\">\n",
                filename, frame.timestamp_formatted
            ));
            html.push_str(&format!("<span class=\"timestamp\">{}</span>\n", frame.timestamp_formatted));
            html.push_str("</div>\n");
        }
        
        html.push_str("</div>\n</div>\n");

        html.push_str("</div>\n</body>\n</html>");

        fs::write(output_path, html)?;

        Ok(())
    }
}
