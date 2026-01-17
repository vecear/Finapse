export interface VideoInfo {
  duration_seconds: number;
  width: number;
  height: number;
  fps: number;
  has_audio: boolean;
  codec: string;
}

export interface ProcessingJob {
  id: string;
  video_path: string;
  status: JobStatus;
  progress: number;
  current_step: string;
  transcript: string | null;
  frames: FrameInfo[];
  summary: string | null;
  error: string | null;
  cancelled: boolean;
}

export type JobStatus = 
  | 'Idle' 
  | 'ExtractingAudio' 
  | 'ExtractingFrames' 
  | 'Transcribing' 
  | 'Summarizing' 
  | 'GeneratingOutput' 
  | 'Completed' 
  | 'Error' 
  | 'Cancelled';

export interface FrameInfo {
  path: string;
  timestamp_seconds: number;
  timestamp_formatted: string;
}

export interface Settings {
  transcription_mode: 'Local' | 'Api';
  whisper_model: 'Tiny' | 'Base' | 'Small' | 'Medium' | 'Large';
  llm_provider: 'OpenAI' | 'Claude' | 'Gemini';
  frame_interval_seconds: number;
  output_format: 'Markdown' | 'Html' | 'Both';
  output_directory: string | null;
}

export interface ApiKeys {
  openai: string | null;
  claude: string | null;
  gemini: string | null;
}

export interface SummaryResult {
  overview: string;
  key_points: KeyPoint[];
  sections: Section[];
  raw_response: string;
}

export interface KeyPoint {
  text: string;
  timestamp: string | null;
}

export interface Section {
  title: string;
  content: string;
  start_timestamp: string | null;
  end_timestamp: string | null;
  related_frames: string[];
}
