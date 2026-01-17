import { useState, useEffect } from "react";
import { SettingsPanel } from "./components/SettingsPanel";
import { VideoSelector } from "./components/VideoSelector";
import { ProgressButton } from "./components/ProgressButton";
import { useVideoProcessor } from "./hooks/useVideoProcessor";
import { Settings, ApiKeys } from "./types";
import { Ghost, FileText, LayoutTemplate, Github } from "lucide-react";

function App() {
  const [selectedVideo, setSelectedVideo] = useState<string | null>(null);
  const [apiKeys, setApiKeys] = useState<ApiKeys>({
    openai: localStorage.getItem("apikey_openai"),
    claude: localStorage.getItem("apikey_claude"),
    gemini: localStorage.getItem("apikey_gemini"),
  });

  const [settings, setSettings] = useState<Settings>({
    transcription_mode: "Api",
    whisper_model: "Base",
    llm_provider: "OpenAI",
    frame_interval_seconds: 30,
    output_format: "Both",
    output_directory: null
  });

  const {
    currentJob,
    isProcessing,
    videoInfo,
    loadVideo,
    startProcessing
  } = useVideoProcessor();

  // Persist API keys
  useEffect(() => {
    if (apiKeys.openai) localStorage.setItem("apikey_openai", apiKeys.openai);
    if (apiKeys.claude) localStorage.setItem("apikey_claude", apiKeys.claude);
    if (apiKeys.gemini) localStorage.setItem("apikey_gemini", apiKeys.gemini);
  }, [apiKeys]);

  const handleVideoSelect = async (path: string) => {
    setSelectedVideo(path);
    await loadVideo(path);
  };

  const handleStart = async () => {
    if (!selectedVideo) return;

    // Validation
    if (settings.transcription_mode === 'Api' && !apiKeys.openai) {
      alert("Please provide OpenAI API key for API transcription");
      return;
    }

    if (settings.llm_provider === 'OpenAI' && !apiKeys.openai) {
      alert("Please provide OpenAI API key");
      return;
    }

    if (settings.llm_provider === 'Claude' && !apiKeys.claude) {
      alert("Please provide Claude API key");
      return;
    }

    if (settings.llm_provider === 'Gemini' && !apiKeys.gemini) {
      alert("Please provide Gemini API key");
      return;
    }

    await startProcessing(selectedVideo, settings, apiKeys);
  };

  return (
    <div className="flex h-screen bg-[#0f0f11] text-white overflow-hidden">
      {/* Sidebar / Settings */}
      <div className="w-80 border-r border-[#2d2d35] flex flex-col">
        <div className="p-6 border-b border-[#2d2d35]">
          <div className="flex items-center gap-3 text-primary">
            <Ghost size={28} />
            <h1 className="text-xl font-bold tracking-tight">Finapse Video</h1>
          </div>
        </div>

        <div className="flex-1 overflow-hidden">
          <SettingsPanel
            settings={settings}
            onSettingsChange={setSettings}
            apiKeys={apiKeys}
            onApiKeysChange={setApiKeys}
          />
        </div>

        <div className="p-4 border-t border-[#2d2d35] text-center text-xs text-gray-600">
          v0.1.0 • Built with Tauri
        </div>
      </div>

      {/* Main Content */}
      <div className="flex-1 flex flex-col p-8 overflow-y-auto">
        <div className="max-w-4xl mx-auto w-full space-y-8">

          <div className="space-y-2">
            <h2 className="text-3xl font-bold">Video Summarizer</h2>
            <p className="text-gray-400">
              Extract key insights from your videos using AI audio transcription and vision analysis.
            </p>
          </div>

          <VideoSelector
            selectedPath={selectedVideo}
            onSelect={handleVideoSelect}
            videoInfo={videoInfo}
          />

          <div className="grid grid-cols-2 gap-4">
            <div className="glass-panel p-4 flex items-center gap-4">
              <div className="w-10 h-10 rounded-full bg-blue-500/10 text-blue-400 flex items-center justify-center">
                <FileText size={20} />
              </div>
              <div>
                <h3 className="font-medium text-sm">Transcript</h3>
                <p className="text-xs text-gray-500">Whisper {settings.transcription_mode}</p>
              </div>
            </div>

            <div className="glass-panel p-4 flex items-center gap-4">
              <div className="w-10 h-10 rounded-full bg-purple-500/10 text-purple-400 flex items-center justify-center">
                <LayoutTemplate size={20} />
              </div>
              <div>
                <h3 className="font-medium text-sm">Summary</h3>
                <p className="text-xs text-gray-500">{settings.llm_provider} Vision</p>
              </div>
            </div>
          </div>

          <div className="pt-4">
            <ProgressButton
              status={currentJob?.status || 'Idle'}
              progress={currentJob?.progress || 0}
              currentStep={currentJob?.current_step || ''}
              onClick={handleStart}
              disabled={!selectedVideo}
            />
          </div>

          {/* Result Preview (Simple) */}
          {(currentJob?.status === 'Completed' || currentJob?.summary) && (
            <div className="glass-panel p-6 animate-fade-in mt-8">
              <div className="flex justify-between items-center mb-4">
                <h3 className="font-bold">Result Available</h3>
                <span className="text-xs bg-green-900/30 text-green-400 px-2 py-1 rounded">Saved to output folder</span>
              </div>
              <div className="bg-[#0f0f11] p-4 rounded-lg overflow-hidden max-h-64 relative">
                <div className="absolute inset-0 bg-gradient-to-t from-[#0f0f11] to-transparent pointer-events-none" />
                <pre className="text-xs text-gray-400 whitespace-pre-wrap font-mono">
                  {currentJob.summary?.slice(0, 500)}...
                </pre>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default App;
