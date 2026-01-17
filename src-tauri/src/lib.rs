pub mod video;
pub mod transcription;
pub mod llm;
pub mod output;
pub mod state;

use state::AppState;
use std::sync::Arc;
use tokio::sync::Mutex;

// Re-export commands
pub use video::commands::*;
pub use transcription::commands::*;
pub use llm::commands::*;
pub use output::commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = Arc::new(Mutex::new(AppState::default()));

    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            // Video commands
            video::commands::extract_audio,
            video::commands::extract_frames,
            video::commands::get_video_info,
            // Transcription commands
            transcription::commands::transcribe_audio,
            transcription::commands::get_transcription_progress,
            // LLM commands
            llm::commands::summarize_content,
            llm::commands::test_api_connection,
            // Output commands
            output::commands::generate_markdown,
            output::commands::generate_html,
            // State commands
            state::commands::get_processing_status,
            state::commands::cancel_processing,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
