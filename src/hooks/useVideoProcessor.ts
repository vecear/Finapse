import { useState, useCallback, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { ProcessingJob, JobStatus, Settings, ApiKeys, VideoInfo } from '../types';

export function useVideoProcessor() {
    const [currentJob, setCurrentJob] = useState<ProcessingJob | null>(null);
    const [isProcessing, setIsProcessing] = useState(false);
    const [videoInfo, setVideoInfo] = useState<VideoInfo | null>(null);

    // Poll for status directly
    // In a real app we'd use events, but we implemented polling in backend commands
    useEffect(() => {
        let interval: number;

        if (isProcessing) {
            interval = setInterval(async () => {
                try {
                    const status = await invoke<{
                        is_processing: boolean;
                        status: JobStatus;
                        progress: number;
                        current_step: string;
                        error: string | null;
                    }>('get_processing_status');

                    setIsProcessing(status.is_processing);

                    if (currentJob) {
                        setCurrentJob(prev => prev ? {
                            ...prev,
                            status: status.status,
                            progress: status.progress,
                            current_step: status.current_step,
                            error: status.error
                        } : null);
                    }
                } catch (e) {
                    console.error("Failed to poll status", e);
                }
            }, 1000);
        }

        return () => clearInterval(interval);
    }, [isProcessing, currentJob]);

    const loadVideo = useCallback(async (path: string) => {
        try {
            const info = await invoke<VideoInfo>('get_video_info', { videoPath: path });
            setVideoInfo(info);
            return info;
        } catch (e) {
            console.error("Failed to load video info", e);
            throw e;
        }
    }, []);

    const startProcessing = useCallback(async (
        videoPath: string,
        settings: Settings,
        apiKeys: ApiKeys
    ) => {
        setIsProcessing(true);

        // Create output directory structure
        const outputDir = settings.output_directory || 'output';

        // 1. Extract Audio
        await invoke('extract_audio', {
            videoPath,
            outputDir
        });

        // 2. Extract Frames
        await invoke('extract_frames', {
            videoPath,
            outputDir,
            intervalSeconds: settings.frame_interval_seconds
        });

        // 3. Transcribe
        const transcript = await invoke('transcribe_audio', {
            options: {
                audio_path: `${outputDir}/audio.wav`,
                mode: settings.transcription_mode,
                api_key: apiKeys.openai,
                model: settings.whisper_model.toLowerCase()
            }
        });

        // 4. Summarize
        const summary = await invoke('summarize_content', {
            options: {
                provider: settings.llm_provider,
                api_key: settings.llm_provider === 'OpenAI' ? apiKeys.openai :
                    settings.llm_provider === 'Claude' ? apiKeys.claude :
                        apiKeys.gemini,
                transcript: (transcript as any).full_text,
                video_duration: videoInfo?.duration_seconds || 0,
                frames_dir: `${outputDir}/frames`,
                custom_prompt: null
            }
        });

        // 5. Generate Output
        if (settings.output_format === 'Markdown' || settings.output_format === 'Both') {
            await invoke('generate_markdown', {
                options: {
                    output_dir: outputDir,
                    filename: 'summary',
                    format: 'markdown',
                    video_title: 'Video Summary',
                    summary,
                    frames: [] // We'd pass frames here
                }
            });
        }

        if (settings.output_format === 'Html' || settings.output_format === 'Both') {
            await invoke('generate_html', {
                options: {
                    output_dir: outputDir,
                    filename: 'summary',
                    format: 'html',
                    video_title: 'Video Summary',
                    summary,
                    frames: [] // We'd pass frames here
                }
            });
        }

        setIsProcessing(false);
    }, [videoInfo]);

    return {
        currentJob,
        isProcessing,
        videoInfo,
        loadVideo,
        startProcessing
    };
}
