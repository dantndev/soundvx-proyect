import React, { useState, useEffect, useRef } from 'react';
import {
  Play, Pause, Search, Layers, HardDrive,
  Music, Plus, Filter, MoreHorizontal,
  FolderInput, Heart, Zap, ArrowUpRight
} from 'lucide-react';
import { motion } from 'framer-motion';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { convertFileSrc } from '@tauri-apps/api/core';
import WaveSurfer from 'wavesurfer.js';

// --- Components ---
const SidebarItem = ({ icon: Icon, label, active, onClick, badge }) => (
  <button
    onClick={onClick}
    className={`w-full flex items-center gap-3 px-3 py-2 rounded-md text-xs font-medium transition-all duration-200 group
      ${active
        ? 'bg-blue-600/10 text-blue-400 border border-blue-600/20 shadow-[0_0_15px_rgba(59,130,246,0.15)]'
        : 'text-gray-400 hover:text-white hover:bg-white/5'
      }`}
  >
    <Icon size={14} className={active ? 'text-blue-400' : 'text-gray-500 group-hover:text-white'} />
    <span className="flex-1 text-left truncate">{label}</span>
    {badge && <span className="text-[9px] bg-white/10 px-1.5 py-0.5 rounded text-gray-400">{badge}</span>}
  </button>
);

const TagPill = ({ label }) => (
  <span className="px-2 py-0.5 rounded border border-white/10 bg-white/5 text-[10px] text-gray-400 hover:border-white/20 cursor-default">
    {label}
  </span>
);

export default function App() {
  const [activeTab, setActiveTab] = useState('pool');
  const [playingId, setPlayingId] = useState(null);
  const [isDragging, setIsDragging] = useState(false);

  const [samples, setSamples] = useState([]);
  const [collections, setCollections] = useState([]);
  const [currentSample, setCurrentSample] = useState(null);
  const [searchQuery, setSearchQuery] = useState('');

  // WaveSurfer refs
  const waveformRef = useRef(null);
  const wavesurfer = useRef(null);
  const searchTimeoutRef = useRef(null);

  // --- Initialization ---

  // Initialize WaveSurfer
  useEffect(() => {
    if (waveformRef.current) {
        wavesurfer.current = WaveSurfer.create({
            container: waveformRef.current,
            waveColor: '#4b5563',
            progressColor: '#3b82f6',
            cursorColor: '#60a5fa',
            barWidth: 2,
            barGap: 1,
            barRadius: 2,
            height: 40,
            normalize: true,
        });

        wavesurfer.current.on('finish', () => {
             setPlayingId(null);
             notifyPlayback(currentSample?.id, false);
        });

        wavesurfer.current.on('play', () => {
             if (currentSample) notifyPlayback(currentSample.id, true);
        });

        wavesurfer.current.on('pause', () => {
             if (currentSample) notifyPlayback(currentSample.id, false);
        });

        return () => wavesurfer.current.destroy();
    }
  }, [currentSample]); // Re-bind listener if currentSample changes? No, wavesurfer instance is stable.

  // Fetch initial data
  useEffect(() => {
      fetchSamples();
      fetchCollections();
  }, []);

  const fetchSamples = async (search = "") => {
      try {
          const res = await invoke('get_all_samples', { search });
          setSamples(res);
      } catch (err) {
          console.error("Failed to fetch samples:", err);
      }
  };

  const fetchCollections = async () => {
      try {
          const res = await invoke('get_sidebar_collections');
          setCollections(res);
      } catch (err) {
          console.error("Failed to fetch collections:", err);
      }
  };

  const notifyPlayback = (id, playing) => {
      if (id) {
          invoke('notify_playback_status', { id, playing });
      }
  };

  // --- Logic ---

  // Handle Play/Pause & Load
  useEffect(() => {
      if (playingId) {
          const sample = samples.find(s => s.id === playingId);
          if (sample) {
              if (currentSample?.id !== sample.id) {
                  // Load new file
                  const url = convertFileSrc(sample.path);
                  wavesurfer.current.load(url);
                  wavesurfer.current.on('ready', () => {
                      wavesurfer.current.play();
                  });
                  setCurrentSample(sample);
              } else {
                  // Resume
                  wavesurfer.current.play();
              }
          }
      } else {
          wavesurfer.current?.pause();
      }
  }, [playingId]);

  const togglePlay = (id) => {
      if (playingId === id) {
          setPlayingId(null);
      } else {
          setPlayingId(id);
      }
  };

  const handleImport = async () => {
      try {
          const selected = await open({
              directory: true,
              multiple: false,
          });
          if (selected) {
              // Wait for scan to complete and return new list
              const result = await invoke('scan_directory', { path: selected });
              // result contains the full list of samples (or at least the newly scanned ones?
              // The backend implementation returns *updated full list* or *scanned samples*?
              // My backend impl returns `db::get_all_samples` at the end of `scan_directory`.
              // So it is the full list.)
              setSamples(result);
              fetchCollections(); // Refresh collections
          }
      } catch (err) {
          console.error("Import failed", err);
      }
  };

  const handleSearch = (e) => {
      const query = e.target.value;
      setSearchQuery(query);

      // Debounce
      if (searchTimeoutRef.current) clearTimeout(searchTimeoutRef.current);
      searchTimeoutRef.current = setTimeout(() => {
          fetchSamples(query);
      }, 300);
  };

  // Drag & Drop to DAW
  const handleDragStart = (e, sample) => {
      e.preventDefault();
      invoke('start_drag', { path: sample.path });
  };

  // Drag & Drop Import (Folder drop)
  const handleDragEnter = (e) => { e.preventDefault(); setIsDragging(true); };
  const handleDragLeave = (e) => { e.preventDefault(); setIsDragging(false); };
  const handleDrop = (e) => {
      e.preventDefault();
      setIsDragging(false);
      alert("Please use the 'Import Folder' button for now.");
  };

  return (
    // Background Color: Charcoal #1F2124 (approximate tailwind custom or hex)
    <div className="flex h-screen bg-[#1F2124] text-gray-300 font-sans selection:bg-blue-500/30 overflow-hidden">

      {/* --- SIDEBAR --- */}
      {/* Sidebar slightly darker: #181a1d */}
      <div className="w-64 bg-[#181a1d] border-r border-white/5 flex flex-col z-20">
        {/* App Header (Draggable Region) */}
        <div data-tauri-drag-region className="h-14 flex items-center px-4 gap-2 border-b border-white/5 select-none shrink-0">
          <div className="w-6 h-6 rounded bg-gradient-to-br from-blue-600 to-indigo-600 flex items-center justify-center shadow-lg shadow-blue-900/20 pointer-events-none">
            <Zap size={12} className="text-white fill-white" />
          </div>
          <span className="font-bold text-sm tracking-wide text-white pointer-events-none">SpliceLocal</span>
        </div>

        {/* Navigation */}
        <div className="flex-1 overflow-y-auto p-3 space-y-6 scrollbar-hide">
          <div className="space-y-1">
            <p className="px-3 text-[10px] font-bold text-gray-500 uppercase tracking-widest mb-2">Library</p>
            <SidebarItem icon={Layers} label="Global Pool" active={activeTab === 'pool'} onClick={() => setActiveTab('pool')} badge={samples.length} />
            <SidebarItem icon={Heart} label="Favorites" active={activeTab === 'fav'} onClick={() => setActiveTab('fav')} />
            <SidebarItem icon={HardDrive} label="Recent Imports" active={activeTab === 'recent'} onClick={() => setActiveTab('recent')} />
          </div>

          <div className="space-y-1">
            <div className="flex items-center justify-between px-3 mb-2 group cursor-pointer">
              <p className="text-[10px] font-bold text-gray-500 uppercase tracking-widest group-hover:text-gray-400 transition-colors">Collections</p>
              <Plus size={12} className="text-gray-600 group-hover:text-white transition-colors" />
            </div>
            {/* Dynamic Collections */}
            {collections.length === 0 ? (
                <p className="px-3 text-xs text-gray-600 italic">No collections</p>
            ) : (
                collections.map(c => (
                    <SidebarItem key={c.id} icon={Music} label={c.name} />
                ))
            )}
          </div>
        </div>

        {/* Import Zone Button */}
        <div className="p-4 border-t border-white/5 shrink-0">
          <button
            onClick={handleImport}
            className="w-full py-2 bg-blue-600 hover:bg-blue-500 text-white text-xs font-bold rounded shadow-lg shadow-blue-900/20 transition-all flex items-center justify-center gap-2">
            <FolderInput size={14} /> Import Folder
          </button>
        </div>
      </div>

      {/* --- MAIN CONTENT --- */}
      <div className="flex-1 flex flex-col relative" onDragOver={(e) => e.preventDefault()} onDragEnter={handleDragEnter}>

        {/* Overlay for Drag & Drop */}
        {isDragging && (
          <div
            className="absolute inset-0 z-50 bg-blue-600/20 backdrop-blur-sm border-2 border-blue-500 border-dashed m-4 rounded-xl flex items-center justify-center"
            onDragLeave={handleDragLeave}
            onDrop={handleDrop}
          >
            <div className="text-center animate-bounce">
              <FolderInput size={48} className="text-white mx-auto mb-2" />
              <h2 className="text-2xl font-bold text-white">Drop to Import</h2>
              <p className="text-blue-200">Smart analysis will auto-tag your samples</p>
            </div>
          </div>
        )}

        {/* Top Bar - Header Area fully draggable */}
        <div data-tauri-drag-region className="h-14 border-b border-white/5 bg-[#1F2124]/90 backdrop-blur-md flex items-center px-6 gap-4 sticky top-0 z-10 shrink-0">
          <div className="flex-1 relative group">
            <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-500 group-focus-within:text-blue-400 transition-colors" />
            <input
              type="text"
              value={searchQuery}
              onChange={handleSearch}
              placeholder="Search sounds, tags, keys..."
              className="w-full bg-[#2a2d32] text-sm text-white pl-9 pr-4 py-2 rounded border border-white/5 focus:outline-none focus:border-blue-500/50 focus:bg-[#32353a] transition-all placeholder:text-gray-500"
            />
          </div>
          <div className="flex gap-2">
            <button className="p-2 hover:bg-white/5 rounded text-gray-400 hover:text-white"><Filter size={16} /></button>
          </div>
        </div>

        {/* Filters / Chips */}
        <div className="px-6 py-3 flex gap-2 border-b border-white/5 bg-[#1F2124] shrink-0">
          <TagPill label="BPM: 120-130" />
          <TagPill label="Key: Fm" />
          <TagPill label="Type: Loop" />
          <span className="text-[10px] text-blue-500 hover:underline cursor-pointer flex items-center ml-auto">Clear All</span>
        </div>

        {/* Sample List (DataGrid) */}
        <div className="flex-1 overflow-y-auto">
          {samples.length === 0 ? (
             <div className="flex flex-col items-center justify-center h-full text-gray-500">
                <Music size={48} className="mb-4 opacity-20" />
                <p>No samples found.</p>
                <button onClick={handleImport} className="text-blue-400 hover:underline mt-2">Import a folder</button>
             </div>
          ) : (
          <table className="w-full text-left border-collapse">
            <thead className="bg-[#181a1d] sticky top-0 z-10 text-[10px] uppercase tracking-wider text-gray-500 font-bold shadow-sm">
              <tr>
                <th className="px-6 py-2 w-12"></th> {/* Play Btn */}
                <th className="px-4 py-2">Name</th>
                <th className="px-4 py-2 w-32">Tags</th>
                <th className="px-4 py-2 w-16 text-center">BPM</th>
                <th className="px-4 py-2 w-16 text-center">Key</th>
                <th className="px-4 py-2 w-16 text-right">Time</th>
                <th className="px-4 py-2 w-10"></th> {/* Actions */}
              </tr>
            </thead>
            <tbody className="divide-y divide-white/5">
              {samples.map((s) => (
                <tr
                  key={s.id}
                  className={`group hover:bg-white/[0.04] transition-colors cursor-default ${playingId === s.id ? 'bg-blue-900/10' : ''}`}
                  onDoubleClick={() => togglePlay(s.id)}
                  draggable="true"
                  onDragStart={(e) => handleDragStart(e, s)}
                >
                  <td className="px-6 py-3 text-center">
                    <button
                      onClick={() => togglePlay(s.id)}
                      className={`w-8 h-8 rounded-full flex items-center justify-center transition-all
                        ${playingId === s.id
                          ? 'bg-blue-600 text-white shadow-lg shadow-blue-900/40'
                          : 'bg-[#2a2d32] text-gray-500 group-hover:text-white group-hover:bg-[#32353a]'
                        }`}
                    >
                      {playingId === s.id ? <Pause size={12} fill="currentColor" /> : <Play size={12} fill="currentColor" />}
                    </button>
                  </td>
                  <td className="px-4 py-3">
                    <div className={`text-sm font-medium ${playingId === s.id ? 'text-blue-400' : 'text-gray-200'}`}>
                      {s.name}
                    </div>
                    <div className="text-[10px] text-gray-500">{s.library}</div>
                  </td>
                  <td className="px-4 py-3 flex gap-1 flex-wrap">
                    <TagPill label={s.category} />
                    {s.sub_category && <TagPill label={s.sub_category} />}
                    <TagPill label={s.sample_type} />
                  </td>
                  <td className="px-4 py-3 text-center text-xs text-gray-500 font-mono">{s.bpm || '-'}</td>
                  <td className="px-4 py-3 text-center text-xs text-blue-400 font-mono font-bold bg-blue-900/10 rounded px-1">{s.key || '-'}</td>
                  <td className="px-4 py-3 text-right text-xs text-gray-500 font-mono">{s.duration || '-'}</td>
                  <td className="px-4 py-3 text-right">
                    <button
                      className="text-gray-500 hover:text-white transition-opacity cursor-grab active:cursor-grabbing"
                      title="Drag to DAW"
                      onDragStart={(e) => handleDragStart(e, s)}
                      draggable="true"
                    >
                      <ArrowUpRight size={14} />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          )}
        </div>

        {/* Footer Player */}
        <div className="h-20 bg-[#181a1d] border-t border-white/5 flex items-center px-6 gap-6 z-20 shadow-2xl shrink-0">
           {/* Cover Art */}
           <div className="w-12 h-12 bg-[#2a2d32] rounded flex items-center justify-center text-gray-600">
             <Music size={20} />
           </div>

           {/* Controls */}
           <div className="flex flex-col items-center gap-1">
              <div className="flex items-center gap-4">
                <button onClick={() => wavesurfer.current?.playPause()}>
                  {playingId ? <Pause size={20} className="fill-white text-white cursor-pointer hover:scale-110 transition-transform" /> : <Play size={20} className="fill-white text-white cursor-pointer hover:scale-110 transition-transform" />}
                </button>
              </div>
           </div>

           {/* Waveform Visualization */}
           <div className="flex-1 h-10 bg-[#1F2124] rounded overflow-hidden relative group cursor-pointer">
              <div ref={waveformRef} className="w-full h-full" />
           </div>

           {/* Drag Handle for DAW */}
           <div className="w-32 flex flex-col items-end">
              <button
                className="flex items-center gap-2 bg-[#2a2d32] hover:bg-[#32353a] text-xs text-gray-300 px-3 py-1.5 rounded-full transition-colors border border-white/5 cursor-grab active:cursor-grabbing"
                draggable="true"
                onDragStart={(e) => currentSample && handleDragStart(e, currentSample)}
              >
                <ArrowUpRight size={12} /> Drag to DAW
              </button>
           </div>
        </div>

      </div>
    </div>
  );
}
