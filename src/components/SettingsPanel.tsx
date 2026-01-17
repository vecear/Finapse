import React from 'react';
import { Settings, ApiKeys } from '../types';
import { ApiKeyInput } from './ApiKeyInput';
import { Settings as SettingsIcon, Cpu, Cloud, FileText, Image } from 'lucide-react';

interface Props {
    settings: Settings;
    onSettingsChange: (settings: Settings) => void;
    apiKeys: ApiKeys;
    onApiKeysChange: (keys: ApiKeys) => void;
}

export const SettingsPanel: React.FC<Props> = ({
    settings,
    onSettingsChange,
    apiKeys,
    onApiKeysChange
}) => {
    return (
        <div className="glass-panel p-6 h-full overflow-y-auto">
            <div className="flex items-center gap-2 mb-6">
                <SettingsIcon className="text-primary" size={24} />
                <h2 className="text-xl font-bold">Configuration</h2>
            </div>

            <div className="space-y-8">
                {/* API Keys Section */}
                <section>
                    <h3 className="text-sm uppercase tracking-wider text-gray-500 font-semibold mb-4">API Keys</h3>
                    <ApiKeyInput
                        label="OpenAI API Key"
                        value={apiKeys.openai || ''}
                        onChange={(v) => onApiKeysChange({ ...apiKeys, openai: v })}
                        placeholder="sk-..."
                    />
                    <ApiKeyInput
                        label="Claude API Key"
                        value={apiKeys.claude || ''}
                        onChange={(v) => onApiKeysChange({ ...apiKeys, claude: v })}
                        placeholder="sk-ant-..."
                    />
                    <ApiKeyInput
                        label="Gemini API Key"
                        value={apiKeys.gemini || ''}
                        onChange={(v) => onApiKeysChange({ ...apiKeys, gemini: v })}
                        placeholder="AIza..."
                    />
                </section>

                {/* Processing Settings */}
                <section>
                    <h3 className="text-sm uppercase tracking-wider text-gray-500 font-semibold mb-4">Processing</h3>

                    <div className="mb-4">
                        <label className="block text-sm font-medium text-gray-400 mb-2">Transcription Mode</label>
                        <div className="grid grid-cols-2 gap-2 flex bg-[#1a1a1e] p-1 rounded-lg border border-gray-800">
                            <button
                                onClick={() => onSettingsChange({ ...settings, transcription_mode: 'Local' })}
                                className={`flex items-center justify-center gap-2 py-2 rounded-md text-sm transition-all ${settings.transcription_mode === 'Local'
                                        ? 'bg-primary text-white shadow-lg'
                                        : 'text-gray-400 hover:text-white'
                                    }`}
                            >
                                <Cpu size={16} /> Local
                            </button>
                            <button
                                onClick={() => onSettingsChange({ ...settings, transcription_mode: 'Api' })}
                                className={`flex items-center justify-center gap-2 py-2 rounded-md text-sm transition-all ${settings.transcription_mode === 'Api'
                                        ? 'bg-primary text-white shadow-lg'
                                        : 'text-gray-400 hover:text-white'
                                    }`}
                            >
                                <Cloud size={16} /> API
                            </button>
                        </div>
                    </div>

                    <div className="mb-4">
                        <label className="block text-sm font-medium text-gray-400 mb-2">LLM Provider</label>
                        <select
                            value={settings.llm_provider}
                            onChange={(e) => onSettingsChange({ ...settings, llm_provider: e.target.value as any })}
                            className="w-full bg-[#2a2a2e] border border-gray-700 rounded-lg py-2 px-3 text-white focus:outline-none focus:border-primary"
                        >
                            <option value="OpenAI">OpenAI (GPT-4o)</option>
                            <option value="Claude">Claude (Sonnet 3.5)</option>
                            <option value="Gemini">Gemini (1.5 Pro)</option>
                        </select>
                    </div>

                    <div>
                        <label className="block text-sm font-medium text-gray-400 mb-2">
                            Frame Interval: <span className="text-white">{settings.frame_interval_seconds}s</span>
                        </label>
                        <input
                            type="range"
                            min="5"
                            max="60"
                            step="5"
                            value={settings.frame_interval_seconds}
                            onChange={(e) => onSettingsChange({ ...settings, frame_interval_seconds: parseInt(e.target.value) })}
                            className="w-full accent-primary"
                        />
                    </div>
                </section>

                {/* Output Settings */}
                <section>
                    <h3 className="text-sm uppercase tracking-wider text-gray-500 font-semibold mb-4">Output</h3>
                    <div className="flex gap-4">
                        <label className="flex items-center gap-2 cursor-pointer">
                            <input
                                type="radio"
                                checked={settings.output_format === 'Markdown'}
                                onChange={() => onSettingsChange({ ...settings, output_format: 'Markdown' })}
                                className="accent-primary"
                            />
                            <span className="text-sm text-gray-300">Markdown</span>
                        </label>
                        <label className="flex items-center gap-2 cursor-pointer">
                            <input
                                type="radio"
                                checked={settings.output_format === 'Html'}
                                onChange={() => onSettingsChange({ ...settings, output_format: 'Html' })}
                                className="accent-primary"
                            />
                            <span className="text-sm text-gray-300">HTML</span>
                        </label>
                        <label className="flex items-center gap-2 cursor-pointer">
                            <input
                                type="radio"
                                checked={settings.output_format === 'Both'}
                                onChange={() => onSettingsChange({ ...settings, output_format: 'Both' })}
                                className="accent-primary"
                            />
                            <span className="text-sm text-gray-300">Both</span>
                        </label>
                    </div>
                </section>
            </div>
        </div>
    );
};
