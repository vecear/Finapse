import React from 'react';
import { Eye, EyeOff } from 'lucide-react';

interface Props {
    value: string;
    onChange: (value: string) => void;
    label: string;
    placeholder?: string;
}

export const ApiKeyInput: React.FC<Props> = ({ value, onChange, label, placeholder }) => {
    const [show, setShow] = React.useState(false);

    return (
        <div className="mb-4">
            <label className="block text-sm font-medium text-gray-400 mb-1">{label}</label>
            <div className="relative">
                <input
                    type={show ? "text" : "password"}
                    value={value}
                    onChange={(e) => onChange(e.target.value)}
                    placeholder={placeholder}
                    className="w-full bg-[#2a2a2e] border border-gray-700 rounded-lg py-2 px-3 pr-10 text-white focus:outline-none focus:border-primary transition-colors"
                    style={{ borderColor: 'var(--border-color)' }}
                />
                <button
                    onClick={() => setShow(!show)}
                    className="absolute right-2 top-1/2 -translate-y-1/2 text-gray-400 hover:text-white"
                >
                    {show ? <EyeOff size={16} /> : <Eye size={16} />}
                </button>
            </div>
        </div>
    );
};
