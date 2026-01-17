import React from 'react';
import { Loader2, Play, CheckCircle, XCircle } from 'lucide-react';
import { JobStatus } from '../types';

interface Props {
    status: JobStatus;
    progress: number;
    currentStep: string;
    onClick: () => void;
    disabled?: boolean;
}

export const ProgressButton: React.FC<Props> = ({
    status,
    progress,
    currentStep,
    onClick,
    disabled
}) => {
    const isProcessing = status !== 'Idle' && status !== 'Completed' && status !== 'Error' && status !== 'Cancelled';
    const isCompleted = status === 'Completed';
    const isError = status === 'Error';

    return (
        <div className="w-full">
            {isProcessing && (
                <div className="mb-2 flex justify-between text-xs text-gray-400">
                    <span>{currentStep}</span>
                    <span>{Math.round(progress * 100)}%</span>
                </div>
            )}

            <button
                onClick={onClick}
                disabled={disabled || isProcessing}
                className={`w-full relative overflow-hidden h-12 rounded-xl font-medium transition-all ${isProcessing ? 'cursor-default' :
                        isCompleted ? 'bg-green-600/20 text-green-400 border border-green-600/50' :
                            isError ? 'bg-red-600/20 text-red-400 border border-red-600/50' :
                                disabled ? 'bg-gray-800 text-gray-500 cursor-not-allowed' :
                                    'bg-primary hover:bg-primary-hover text-white shadow-lg hover:shadow-primary/20'
                    }`}
            >
                {/* Progress Bar Background */}
                {isProcessing && (
                    <div
                        className="absolute left-0 top-0 bottom-0 bg-white/10 transition-all duration-300 ease-out"
                        style={{ width: `${progress * 100}%` }}
                    />
                )}

                {/* Content */}
                <div className="relative flex items-center justify-center gap-2">
                    {isProcessing ? (
                        <>
                            <Loader2 className="animate-spin" size={20} />
                            <span>Processing...</span>
                        </>
                    ) : isCompleted ? (
                        <>
                            <CheckCircle size={20} />
                            <span>Done! Process Another</span>
                        </>
                    ) : isError ? (
                        <>
                            <XCircle size={20} />
                            <span>Failed - Try Again</span>
                        </>
                    ) : (
                        <>
                            <Play size={20} fill="currentColor" />
                            <span>Start Processing</span>
                        </>
                    )}
                </div>
            </button>
        </div>
    );
};
