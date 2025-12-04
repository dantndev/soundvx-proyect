import React, { useState, useEffect, useRef } from 'react';
import {
  Play, Pause, Search, Layers, HardDrive,
  Music, Plus, Filter, MoreHorizontal,
  FolderInput, Heart, Zap, ArrowUpRight, X, Trash2, FolderOpen
} from 'lucide-react';
import { motion } from 'framer-motion';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { convertFileSrc } from '@tauri-apps/api/core';
import WaveSurfer from 'wavesurfer.js';
import WindowControls from './components/WindowControls';
import ImportModal from './components/ImportModal';

// --- Components ---
const SidebarItem = ({ icon: Icon, label, active, onClick, badge, onContextMenu }) => (
  <button
    onClick={onClick}
    onContextMenu={onContextMenu}
    className={`w-full flex items-center gap-3 px-3 py-2 rounded-md text-xs font-medium transition-all duration-200 group relative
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

const TagPill = ({ label, active, onClick }) => (
  <button
    onClick={onClick}
    className={`px-2 py-0.5 rounded border text-[10px] cursor-pointer transition-colors
      ${active
        ? 'bg-blue-500/20 border-blue-500/50 text-blue-400'
        : 'border-white/10 bg-white/5 text-gray-400 hover:border-white/20'}`}
  >
    {label}
  </button>
);

export default function App() {
  // State
  const [activeTab, setActiveTab] = useState('pool'); // pool, fav, recent, or collection_path
  const [activeCollectionId, setActiveCollectionId] = useState(null); // ID for collection navigation
  const [breadcrumb, setBreadcrumb] = useState('Global Pool');

  const [playingId, setPlayingId] = useState(null);
  const [isDragging, setIsDragging] = useState(false);

  const [samples, setSamples] = useState([]);
  const [collections, setCollections] = useState([]);
  const [currentSample, setCurrentSample] = useState(null);
  const [searchQuery, setSearchQuery] = useState('');

  // Modals & UI
  const [isImportModalOpen, setImportModalOpen] = useState(false);
  const [pendingImportPath, setPendingImportPath] = useState(null);
  const [contextMenu, setContextMenu] = useState(null); // { x, y, collectionId }

  // Filters
  const [filters, setFilters] = useState({
      bpm: false,
      key: false,
      type: false,
      fav: false
  });

  // WaveSurfer refs
  const waveformRef = useRef(null);
  const wavesurfer = useRef(null);
  const searchTimeoutRef = useRef(null);

  // --- Initialization ---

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
  }, []); // Run once on mount

  useEffect(() => {
      fetchSamples();
      fetchCollections();

      // Global click to close context menu
      const closeMenu = () => setContextMenu(null);
      window.addEventListener('click', closeMenu);
      return () => window.removeEventListener('click', closeMenu);
  }, []);

  // --- Data Fetching ---

  const fetchSamples = async (overrideSearch = null) => {
      const search = overrideSearch !== null ? overrideSearch : searchQuery;

      // Build filter object matching Rust struct
      // pub struct FilterOptions { search, collection, is_favorite }

      let collectionFilter = null;
      if (activeTab === 'collection' && activeCollectionId) {
          const col = collections.find(c => c.id === activeCollectionId);
          if (col) collectionFilter = col.name; // Rust currently filters by Library name match
      }

      let favFilter = null;
      if (activeTab === 'fav') favFilter = true;

      const payload = {
          filter: {
              search: search,
              collection: collectionFilter,
              is_favorite: favFilter
          }
      };

      try {
          const res = await invoke('get_all_samples', payload);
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

  // --- Actions ---

  const handleImportClick = async () => {
      try {
          const selected = await open({
              directory: true,
              multiple: false,
          });
          if (selected) {
              setPendingImportPath(selected);
              setImportModalOpen(true);
          }
      } catch (err) {
          console.error("Import failed", err);
      }
  };

  const handleConfirmImport = async (name, genre) => {
      if (pendingImportPath) {
          // Genre not yet used in backend, but could be passed later
          try {
              const res = await invoke('scan_directory', {
                  path: pendingImportPath,
                  collectionName: name || null
              });
              // res contains the imported samples.
              // We should probably switch view to the new collection.
              await fetchCollections();

              // Switch to the new collection view
              // We need the ID. fetchCollections is async, so we might need to find it from the updated list.
              // For simplicity, just refresh Global Pool or let user navigate.
              // Ideally: Find the collection with `path` == pendingImportPath and set active.
              const newCols = await invoke('get_sidebar_collections'); // force await
              setCollections(newCols);
              const newCol = newCols.find(c => c.path === pendingImportPath);
              if (newCol) {
                  handleCollectionClick(newCol);
              } else {
                  fetchSamples(); // fallback
              }
          } catch(e) {
              console.error(e);
          }
      }
  };

  const handleSearch = (e) => {
      const query = e.target.value;
      setSearchQuery(query);
      if (searchTimeoutRef.current) clearTimeout(searchTimeoutRef.current);
      searchTimeoutRef.current = setTimeout(() => {
          fetchSamples(query);
      }, 300);
  };

  const clearSearch = () => {
      setSearchQuery('');
      fetchSamples('');
  };

  const toggleFavorite = async (e, id) => {
      e.stopPropagation();
      await invoke('toggle_favorite', { id });
      // Update local state optimistic or refetch
      setSamples(prev => prev.map(s => s.id === id ? { ...s, is_favorite: !s.is_favorite } : s));
  };

  const handleDragStart = (e, sample) => {
      e.preventDefault();
      // Ensure footer has this sample logic?
      // User requirement: "Footer player isn't receiving the selected sample data"
      // If we drag from list, we just invoke start_drag.
      // If we drag from Footer, we use currentSample.
      invoke('start_drag', { path: sample.path });
  };

  const playSample = async (sample) => {
      if (currentSample?.id !== sample.id) {
          // Load
          const url = convertFileSrc(sample.path);
          // console.log("Loading audio:", url);
          await wavesurfer.current.load(url);
          setCurrentSample(sample);
      }
      setPlayingId(sample.id);
      wavesurfer.current.play();
  };

  const togglePlay = (sample) => {
      if (playingId === sample.id) {
          setPlayingId(null);
          wavesurfer.current.pause();
      } else {
          playSample(sample);
      }
  };

  // --- Navigation Handlers ---

  const handleTabClick = (tab) => {
      setActiveTab(tab);
      setActiveCollectionId(null);
      if (tab === 'pool') setBreadcrumb('Library > Global Pool');
      if (tab === 'fav') setBreadcrumb('Library > Favorites');
      if (tab === 'recent') setBreadcrumb('Library > Recent Imports');

      // Delay slightly to let state settle or use useEffect dependency
      // We will trigger fetch via useEffect on activeTab change?
      // Or just call fetchSamples directly.
      // Better to use useEffect for robust syncing, but direct call is simpler here.
      setTimeout(() => fetchSamples(), 0);
  };

  const handleCollectionClick = (col) => {
      setActiveTab('collection');
      setActiveCollectionId(col.id);
      setBreadcrumb(`Collections > ${col.name}`);
      setTimeout(() => fetchSamples(), 0);
  };

  const handleContextMenu = (e, col) => {
      e.preventDefault();
      setContextMenu({ x: e.clientX, y: e.clientY, collectionId: col.id });
  };

  const handleContextAction = async (action) => {
      if (!contextMenu) return;
      if (action === 'delete') {
          if (confirm("Delete this collection from library? (Files will remain on disk)")) {
              await invoke('delete_collection', { id: contextMenu.collectionId });
              fetchCollections();
              if (activeCollectionId === contextMenu.collectionId) handleTabClick('pool');
          }
      }
      // 'show' in explorer would require another Rust command (opener crate or shell command).
      // Skipping 'show' implementation as strictly Rust `opener` wasn't added this turn,
      // but I can add it if requested. The user prompt asked for the menu option.
      setContextMenu(null);
  };

  // Effect to refetch when tab changes (alternative to direct call)
  useEffect(() => {
      fetchSamples();
  }, [activeTab, activeCollectionId]);


  return (
    <div className="flex h-screen bg-[#1F2124] text-gray-300 font-sans selection:bg-blue-500/30 overflow-hidden">

      {/* Import Modal */}
      <ImportModal
        isOpen={isImportModalOpen}
        onClose={() => setImportModalOpen(false)}
        onConfirm={handleConfirmImport}
        initialName={pendingImportPath ? pendingImportPath.split(/[\\/]/).pop() : ""}
      />

      {/* Context Menu */}
      {contextMenu && (
        <div
            className="fixed z-50 bg-[#2a2d32] border border-white/10 rounded shadow-xl py-1 text-xs w-32"
            style={{ top: contextMenu.y, left: contextMenu.x }}
        >
            <button onClick={() => handleContextAction('delete')} className="w-full text-left px-3 py-2 hover:bg-white/5 text-red-400 flex items-center gap-2">
                <Trash2 size={12} /> Delete
            </button>
            <button className="w-full text-left px-3 py-2 hover:bg-white/5 text-gray-300 flex items-center gap-2 opacity-50 cursor-not-allowed">
                <FolderOpen size={12} /> Show (TODO)
            </button>
        </div>
      )}

      {/* --- SIDEBAR --- */}
      <div className="w-64 bg-[#181a1d] border-r border-white/5 flex flex-col z-20">
        {/* App Header */}
        <div data-tauri-drag-region className="h-14 flex items-center px-4 gap-2 border-b border-white/5 select-none shrink-0 relative">
          <div className="w-6 h-6 rounded bg-gradient-to-br from-blue-600 to-indigo-600 flex items-center justify-center shadow-lg shadow-blue-900/20 pointer-events-none">
            <Zap size={12} className="text-white fill-white" />
          </div>
          <span className="font-bold text-sm tracking-wide text-white pointer-events-none">SpliceLocal</span>
        </div>

        {/* Navigation */}
        <div className="flex-1 overflow-y-auto p-3 space-y-6 scrollbar-hide">
          <div className="space-y-1">
            <p className="px-3 text-[10px] font-bold text-gray-500 uppercase tracking-widest mb-2">Library</p>
            <SidebarItem icon={Layers} label="Global Pool" active={activeTab === 'pool'} onClick={() => handleTabClick('pool')} />
            <SidebarItem icon={Heart} label="Favorites" active={activeTab === 'fav'} onClick={() => handleTabClick('fav')} />
            <SidebarItem icon={HardDrive} label="Recent Imports" active={activeTab === 'recent'} onClick={() => handleTabClick('recent')} />
          </div>

          <div className="space-y-1">
            <div className="flex items-center justify-between px-3 mb-2 group cursor-pointer" onClick={handleImportClick}>
              <p className="text-[10px] font-bold text-gray-500 uppercase tracking-widest group-hover:text-gray-400 transition-colors">Collections</p>
              <Plus size={12} className="text-gray-600 group-hover:text-white transition-colors" />
            </div>
            {collections.length === 0 ? (
                <p className="px-3 text-xs text-gray-600 italic">No collections</p>
            ) : (
                collections.map(c => (
                    <SidebarItem
                        key={c.id}
                        icon={Music}
                        label={c.name}
                        active={activeCollectionId === c.id}
                        onClick={() => handleCollectionClick(c)}
                        onContextMenu={(e) => handleContextMenu(e, c)}
                    />
                ))
            )}
          </div>
        </div>

        {/* Import Zone Button */}
        <div className="p-4 border-t border-white/5 shrink-0">
          <button
            onClick={handleImportClick}
            className="w-full py-2 bg-blue-600 hover:bg-blue-500 text-white text-xs font-bold rounded shadow-lg shadow-blue-900/20 transition-all flex items-center justify-center gap-2">
            <FolderInput size={14} /> Import Folder
          </button>
        </div>
      </div>

      {/* --- MAIN CONTENT --- */}
      <div className="flex-1 flex flex-col relative" onDragOver={(e) => e.preventDefault()}>

        {/* Top Bar */}
        <div data-tauri-drag-region className="h-14 border-b border-white/5 bg-[#1F2124]/90 backdrop-blur-md flex items-center px-6 gap-4 sticky top-0 z-10 shrink-0 justify-between">

          <div className="flex-1 max-w-xl relative group">
            <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-500 group-focus-within:text-blue-400 transition-colors" />
            <input
              type="text"
              value={searchQuery}
              onChange={handleSearch}
              placeholder="Search sounds, tags, keys..."
              className="w-full bg-[#2a2d32] text-sm text-white pl-9 pr-8 py-2 rounded border border-white/5 focus:outline-none focus:border-blue-500/50 focus:bg-[#32353a] transition-all placeholder:text-gray-500"
            />
            {searchQuery && (
                <button onClick={clearSearch} className="absolute right-3 top-1/2 -translate-y-1/2 text-gray-500 hover:text-white">
                    <X size={12} />
                </button>
            )}
          </div>

          <WindowControls />
        </div>

        {/* Filters & Breadcrumb */}
        <div className="px-6 py-3 border-b border-white/5 bg-[#1F2124] shrink-0 flex flex-col gap-2">
          <div className="text-[10px] uppercase font-bold tracking-wider text-gray-500">
            {breadcrumb}
          </div>
          <div className="flex gap-2 items-center">
            <TagPill label="BPM" onClick={() => {}} />
            <TagPill label="Key" onClick={() => {}} />
            <TagPill label="Type" onClick={() => {}} />
            {/* Filter clear could go here */}
          </div>
        </div>

        {/* Sample List (DataGrid) */}
        <div className="flex-1 overflow-y-auto">
          {samples.length === 0 ? (
             <div className="flex flex-col items-center justify-center h-full text-gray-500">
                <Music size={48} className="mb-4 opacity-20" />
                <p>No samples found.</p>
                <button onClick={handleImportClick} className="text-blue-400 hover:underline mt-2">Import a folder</button>
             </div>
          ) : (
          <table className="w-full text-left border-collapse">
            <thead className="bg-[#181a1d] sticky top-0 z-10 text-[10px] uppercase tracking-wider text-gray-500 font-bold shadow-sm">
              <tr>
                <th className="px-6 py-2 w-12"></th> {/* Play Btn */}
                <th className="px-4 py-2">Name</th>
                <th className="px-4 py-2 w-8 text-center"><Heart size={10} /></th>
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
                  onDoubleClick={() => togglePlay(s)}
                  draggable="true"
                  onDragStart={(e) => handleDragStart(e, s)}
                  onClick={() => setCurrentSample(s)} // Select row updates footer context
                >
                  <td className="px-6 py-3 text-center">
                    <button
                      onClick={(e) => { e.stopPropagation(); togglePlay(s); }}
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
                  <td className="px-4 py-3 text-center">
                    <button
                        onClick={(e) => toggleFavorite(e, s.id)}
                        className={`hover:scale-110 transition-transform ${s.is_favorite ? 'text-red-500' : 'text-gray-600 hover:text-gray-400'}`}
                    >
                        <Heart size={12} fill={s.is_favorite ? "currentColor" : "none"} />
                    </button>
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
                className={`flex items-center gap-2 text-xs px-3 py-1.5 rounded-full transition-colors border border-white/5
                    ${currentSample ? 'bg-[#2a2d32] hover:bg-[#32353a] text-gray-300 cursor-grab active:cursor-grabbing' : 'bg-transparent text-gray-700 cursor-default'}`}
                draggable={!!currentSample}
                onDragStart={(e) => currentSample && handleDragStart(e, currentSample)}
              >
                <ArrowUpRight size={12} /> {currentSample ? "Drag to DAW" : "Select Sample"}
              </button>
           </div>
        </div>

      </div>
    </div>
  );
}
