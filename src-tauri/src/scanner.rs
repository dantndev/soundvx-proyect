use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use regex::Regex;
use uuid::Uuid;
use crate::db::AudioSample; // Use the struct from db.rs

// We don't need to redefine AudioSample if we use the one from db.rs
// But db.rs is in crate::db.
// Let's make sure lib.rs exposes db module or we use crate relative path.

pub fn scan(root_path: &str) -> Vec<AudioSample> {
    let mut samples = Vec::new();
    let root = Path::new(root_path);

    // Pre-compile regex for BPM
    let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s])(\d{2,3})(?:bpm|[\s_]bpm|[_\-\s]|$)").unwrap();

    let valid_extensions = vec!["wav", "mp3", "aif", "aiff", "flac"];

    // Generic folder names to ignore for Fallback 1
    let generic_names = vec![
        "wav", "mp3", "aif", "aiff", "flac",
        "processed", "export", "bounce", "render", "audio", "samples", "unknown",
        "sound", "sounds", "sample", "loop", "loops", "one shot", "one shots"
    ];

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if let Some(ext_str) = ext.to_str() {
                    if valid_extensions.contains(&ext_str.to_lowercase().as_str()) {
                        let sample = process_file(path, root, &bpm_regex, &generic_names);
                        samples.push(sample);
                    }
                }
            }
        }
    }

    samples
}

// Made public for testing
pub fn process_file(path: &Path, root: &Path, bpm_regex: &Regex, generic_names: &[&str]) -> AudioSample {
    let file_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let lower_filename = file_name.to_lowercase();

    let mut category = "Uncategorized".to_string();
    let mut sub_category = "".to_string();
    let mut sample_type = "One Shot".to_string();
    let mut bpm = None;

    // --- Heuristics ---

    // 0. Detect Sample Type (Loop vs One Shot)
    if lower_filename.contains("loop") {
        sample_type = "Loop".to_string();
    }
    // Also check path for "loop"
    if path.to_string_lossy().to_lowercase().contains("loop") {
        sample_type = "Loop".to_string();
    }

    // 1. Analyze Full Path Hierarchy (Deepest First) - Primary Rule

    let mut components: Vec<String> = path.parent()
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();

    // We only care about components relative to the import root to avoid noise?
    // Actually user said "full folder path structure". But typically system paths like "Users/Jules/Desktop" are noise.
    // However, if we stripped prefix before, we might miss context if the user imported "Drums".
    // Let's stick to the components relative to root + root name (or just all components if root is generic?).
    // To be safe, let's look at the reversed list of ALL parent folders.
    components.reverse();

    let mut found_category = false;

    // Helper closure to match keywords
    let match_category = |name: &str| -> Option<(String, String)> {
        let n = name.to_lowercase();
        if ["kicks", "kick", "bd"].contains(&n.as_str()) { Some(("Drums".to_string(), "Kick".to_string())) }
        else if ["snares", "snare", "sd"].contains(&n.as_str()) { Some(("Drums".to_string(), "Snare".to_string())) }
        else if ["claps", "clap", "cp"].contains(&n.as_str()) { Some(("Drums".to_string(), "Clap".to_string())) }
        else if ["hats", "hat", "hihats", "hihat", "closed hat", "open hat", "hh", "oh", "ch"].contains(&n.as_str()) { Some(("Drums".to_string(), "Hat".to_string())) }
        else if ["cymbals", "cymbal", "ride", "crash", "rides", "crashes"].contains(&n.as_str()) { Some(("Drums".to_string(), "Cymbal".to_string())) }
        else if ["percs", "perc", "percussion", "bongo", "conga", "shaker"].contains(&n.as_str()) { Some(("Drums".to_string(), "Percussion".to_string())) }
        else if ["toms", "tom"].contains(&n.as_str()) { Some(("Drums".to_string(), "Tom".to_string())) }
        else if ["drums", "drum hits", "drum"].contains(&n.as_str()) { Some(("Drums".to_string(), "".to_string())) }

        else if ["vox", "vocal", "vocals", "acapella", "chops", "adlib"].contains(&n.as_str()) { Some(("Vocals".to_string(), "".to_string())) }
        else if ["bass", "basses", "808", "sub", "reese"].contains(&n.as_str()) { Some(("Bass".to_string(), "".to_string())) }
        else if ["fx", "effects", "riser", "impact", "downlifter", "sweep", "noise", "atmosphere", "ambience", "foley", "texture"].contains(&n.as_str()) { Some(("FX".to_string(), "".to_string())) }
        else if ["synth", "synths", "lead", "pluck", "pad", "chord", "melody"].contains(&n.as_str()) { Some(("Synth".to_string(), "".to_string())) }
        else { None }
    };

    // Attempt 1: Path Keywords
    for folder in &components {
        if let Some((cat, sub)) = match_category(folder) {
            category = cat;
            sub_category = sub;
            found_category = true;
            break;
        }
    }

    // Attempt 2: Fallback 1 - Immediate Parent Folder Name
    if !found_category {
        if let Some(parent) = path.parent() {
            let parent_name = parent.file_name().unwrap_or_default().to_string_lossy().to_string();
            let parent_lower = parent_name.to_lowercase();

            // If parent name is NOT generic, use it.
            if !generic_names.contains(&parent_lower.as_str()) {
                category = parent_name; // Use the actual casing for display
                found_category = true;
            }
        }
    }

    // Attempt 3: Fallback 2 - Filename Keywords
    if !found_category || category == "Uncategorized" {
        // We parse filename words (split by space, underscore, dash)
        let words: Vec<&str> = lower_filename.split(|c| c == '_' || c == '-' || c == ' ').collect();
        for word in words {
            if let Some((cat, sub)) = match_category(word) {
                 category = cat;
                 sub_category = sub;
                 found_category = true;
                 break;
            }
        }
    }

    // BPM Detection
    if let Some(captures) = bpm_regex.captures(&file_name) {
        if let Some(m) = captures.get(1) {
            if let Ok(val) = m.as_str().parse::<u32>() {
                if val >= 60 && val <= 200 {
                    bpm = Some(val);
                }
            }
        }
    }

    // Library Name (Root folder name)
    let library = root.file_name().unwrap_or_default().to_string_lossy().to_string();

    // Duration (Dummy for now, as we aren't decoding audio)
    let duration = None;

    // Key (Dummy for now)
    let key = None;

    AudioSample {
        id: Uuid::new_v4().to_string(),
        name: file_name,
        path: path.to_string_lossy().to_string(),
        category,
        sub_category,
        bpm,
        sample_type,
        library,
        key,
        duration,
    }
}
