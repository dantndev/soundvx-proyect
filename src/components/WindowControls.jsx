import React from 'react';
import { Minus, Square, X } from 'lucide-react';
import { getCurrentWindow } from '@tauri-apps/api/window';

export default function WindowControls() {
  const appWindow = getCurrentWindow();

  return (
    <div className="flex items-center gap-1 z-50">
      <button
        onClick={() => appWindow.minimize()}
        className="p-2 text-gray-400 hover:text-white hover:bg-white/10 rounded-md transition-colors"
      >
        <Minus size={14} />
      </button>
      <button
        onClick={() => appWindow.toggleMaximize()}
        className="p-2 text-gray-400 hover:text-white hover:bg-white/10 rounded-md transition-colors"
      >
        <Square size={12} />
      </button>
      <button
        onClick={() => appWindow.close()}
        className="p-2 text-gray-400 hover:text-white hover:bg-red-500 rounded-md transition-colors"
      >
        <X size={14} />
      </button>
    </div>
  );
}
