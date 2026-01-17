use crate::transcription::{TranscriptResult, TranscriptSegment};

pub struct VideoChunker;

impl VideoChunker {
    /// Merges multiple transcript segments into a single cohesive transcript
    /// Useful when a long video was split into chunks for transcription
    pub fn merge_transcripts(results: Vec<TranscriptResult>) -> TranscriptResult {
        if results.is_empty() {
            return TranscriptResult {
                full_text: String::new(),
                segments: Vec::new(),
                language: "unknown".to_string(),
                duration_seconds: 0.0,
            };
        }

        let mut full_text = String::new();
        let mut all_segments = Vec::new();
        let mut total_duration = 0.0;
        let language = results[0].language.clone();

        for (i, result) in results.iter().enumerate() {
            if i > 0 {
                full_text.push(' ');
            }
            full_text.push_str(&result.full_text);

            // Adjust segment timestamps based on previous chunks
            let offset = total_duration;
            for segment in &result.segments {
                all_segments.push(TranscriptSegment {
                    start: segment.start + offset,
                    end: segment.end + offset,
                    text: segment.text.clone(),
                });
            }

            total_duration += result.duration_seconds;
        }

        TranscriptResult {
            full_text,
            segments: all_segments,
            language,
            duration_seconds: total_duration,
        }
    }
}
