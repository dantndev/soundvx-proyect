import React, { useState } from 'react';
import { FolderInput, X, Loader2 } from 'lucide-react';

export default function ImportModal({ isOpen, onClose, onConfirm, initialName = "" }) {
  const [name, setName] = useState(initialName);
  const [genre, setGenre] = useState('');
  const [isLoading, setIsLoading] = useState(false);

  if (!isOpen) return null;

  const handleConfirm = async () => {
    setIsLoading(true);
    await onConfirm(name, genre); // Parent handles the actual import logic
    setIsLoading(false);
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
      <div className="bg-[#181a1d] border border-white/10 rounded-lg shadow-2xl w-96 p-6">
        <div className="flex justify-between items-center mb-6">
          <h2 className="text-lg font-bold text-white flex items-center gap-2">
            <FolderInput size={20} className="text-blue-500" />
            Import Collection
          </h2>
          <button onClick={onClose} className="text-gray-500 hover:text-white"><X size={16} /></button>
        </div>

        <div className="space-y-4">
          <div>
            <label className="block text-xs font-medium text-gray-400 mb-1">Collection Name</label>
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="w-full bg-[#2a2d32] border border-white/10 rounded px-3 py-2 text-sm text-white focus:border-blue-500 outline-none"
              placeholder="e.g. KSHMR Vol. 1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-gray-400 mb-1">Genre (Optional)</label>
            <input
              type="text"
              value={genre}
              onChange={(e) => setGenre(e.target.value)}
              className="w-full bg-[#2a2d32] border border-white/10 rounded px-3 py-2 text-sm text-white focus:border-blue-500 outline-none"
              placeholder="e.g. House, Techno"
            />
          </div>
        </div>

        <div className="mt-6 flex justify-end gap-3">
          <button onClick={onClose} className="px-4 py-2 text-xs font-medium text-gray-400 hover:text-white">Cancel</button>
          <button
            onClick={handleConfirm}
            disabled={isLoading}
            className="px-4 py-2 bg-blue-600 hover:bg-blue-500 text-white text-xs font-bold rounded flex items-center gap-2 disabled:opacity-50"
          >
            {isLoading && <Loader2 size={12} className="animate-spin" />}
            {isLoading ? 'Importing...' : 'Import Folder'}
          </button>
        </div>
      </div>
    </div>
  );
}
