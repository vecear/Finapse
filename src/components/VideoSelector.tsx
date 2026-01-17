import React from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { FileVideo, Upload } from 'lucide-react';
import { VideoInfo } from '../types';

interface Props {
    selectedPath: string | null;
    onSelect: (path: string) => void;
    videoInfo: VideoInfo | null;
}

export const VideoSelector: React.FC<Props> = ({ selectedPath, onSelect, videoInfo }) => {
    const handleSelect = async () => {
        try {
            const selected = await open({
                multiple: false,
                filters: [{
                    name: 'Video',
                    extensions: ['mp4', 'mkv', 'avi', 'mov', 'webm']
                }]
            });

            if (selected && typeof selected === 'string') {
                onSelect(selected);
            }
        } catch (e) {
            console.error("Failed to open dialog", e);
        }
    };

    return (
        <div
            onClick={handleSelect}
            className={`glass-panel border-dashed border-2 transition-all cursor-pointer group hover:border-primary/50 relative overflow-hidden ${selectedPath ? 'border-primary/30 bg-primary/5' : 'border-gray-700 hover:bg-white/5'
                }`}
            style={{ height: '200px' }}
        >
            <div className="absolute inset-0 flex flex-col items-center justify-center p-6 text-center">
                {selectedPath ? (
                    <>
                        <div className="w-16 h-16 rounded-full bg-primary/20 flex items-center justify-center mb-4 text-primary animate-fade-in">
                            <FileVideo size={32} />
                        </div>
                        <h3 className="text-lg font-medium text-white mb-1 truncate max-w-full px-4">
                            {selectedPath.split(/[\\/]/).pop()}
                        </h3>
                        {videoInfo && (
                            <div className="text-sm text-gray-400 flex gap-4 mt-2 animate-fade-in">
                                <span>{(videoInfo.duration_seconds / 60).toFixed(1)} mins</span>
                                <span>{videoInfo.width}x{videoInfo.height}</span>
                                <span>{videoInfo.fps.toFixed(0)} FPS</span>
                            </div>
                        )}
                        <button className="mt-4 text-xs text-primary hover:text-white transition-colors">
                            Click to change video
                        </button>
                    </>
                ) : (
                    <>
                        <div className="w-16 h-16 rounded-full bg-gray-800 flex items-center justify-center mb-4 text-gray-400 group-hover:bg-gray-700 group-hover:text-white transition-all">
                            <Upload size={32} />
                        </div>
                        <h3 className="text-lg font-medium text-gray-300 mb-2">Select a Video</h3>
                        <p className="text-sm text-gray-500 max-w-xs">
                            Drag and drop or click to choose a video file (MP4, MKV, AVI, MOV)
                        </p>
                    </>
                )}
            </div>
        </div>
    );
};
