# Finapse Video Summary Tool

A powerful desktop application that extracts key insights from videos using AI audio transcription and vision analysis.

## Features

- **Video Processing**: Supports MP4, MKV, AVI, MOV formats
- **Smart Transcription**: 
  - Local processing via Whisper (privacy-focused)
  - API processing via OpenAI Whisper (faster)
- **Visual Intelligence**: Captures key frames to provide context to the LLM
- **Multi-LLM Support**:
  - OpenAI GPT-4o
  - Anthropic Claude 3.5 Sonnet
  - Google Gemini 1.5 Pro
- **Rich Output**: Generates Markdown and HTML summaries with embedded images

## Prerequisites

Before running the application, you need to install the following dependencies:

### 1. Rust (for building the backend)
Download and install Rust from [rustup.rs](https://rustup.rs/).
- On Windows, this also requires the **C++ build tools** from Visual Studio.

### 2. FFmpeg (for video processing)
The app needs `ffmpeg` and `ffprobe` in your system PATH.
1. Download full build from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/)
2. Extract to a folder (e.g., `C:\ffmpeg`)
3. Add `C:\ffmpeg\bin` to your System PATH environment variable

### 3. Whisper (for local transcription)
If you want to use local transcription (free/private):
1. Download `whisper.cpp` prebuilt binary for Windows
2. Rename it to `whisper.exe` or `main.exe`
3. Add it to your PATH
4. Download a model file (e.g., `ggml-base.bin`) to `%USERPROFILE%\.cache\whisper\`

## Development

```bash
# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev
```

## Build

```bash
# Build for production
npm run tauri build
```

## Troubleshooting

- **"FFmpeg not found"**: Ensure `ffmpeg.exe` is commandable from a fresh terminal.
- **"API Key Error"**: Verify your API keys in the settings panel.
- **Build fails**: Ensure specific compilation dependencies (like WebView2 for Windows) are installed.
