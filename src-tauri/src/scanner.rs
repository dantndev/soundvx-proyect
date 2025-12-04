use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use regex::Regex;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AudioSample {
    pub id: String,
    pub name: String,
    pub path: String,
    pub category: String,
    pub sub_category: String, // added for extra detail if needed
    pub bpm: Option<u32>,
    pub sample_type: String, // "One Shot" or "Loop"
    pub library: String,
}

pub fn scan(root_path: &str) -> Vec<AudioSample> {
    let mut samples = Vec::new();
    let root = Path::new(root_path);

    // Pre-compile regex for BPM
    // Matches 128bpm, 128 bpm, _128_, -128-
    // We look for numbers 60-200.
    let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s])(\d{2,3})(?:bpm|[\s_]bpm|[_\-\s]|$)").unwrap();

    let valid_extensions = vec!["wav", "mp3", "aif", "aiff", "flac"];

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if let Some(ext_str) = ext.to_str() {
                    if valid_extensions.contains(&ext_str.to_lowercase().as_str()) {
                        let sample = process_file(path, root, &bpm_regex);
                        samples.push(sample);
                    }
                }
            }
        }
    }

    samples
}

fn process_file(path: &Path, root: &Path, bpm_regex: &Regex) -> AudioSample {
    let file_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let mut category = "Uncategorized".to_string();
    let mut sub_category = "".to_string();
    let mut sample_type = "One Shot".to_string();
    let mut bpm = None;

    // --- Heuristics ---

    // 1. Analyze Folders (Bottom-up)
    // We iterate ancestors until we hit the root.
    // The closest parent gives the category/subcategory.

    let mut components: Vec<String> = path.parent()
        .unwrap_or(path)
        .strip_prefix(root.parent().unwrap_or(root)) // relative to parent of root so we keep root name in path components if we want
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();

    // Reverse to check deepest folder first
    components.reverse();

    let mut found_category = false;

    for folder in &components {
        if found_category { break; }

        // Keywords Mapping
        // Drums
        if ["kicks", "kick"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Kick".to_string(); found_category = true; }
        else if ["snares", "snare"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Snare".to_string(); found_category = true; }
        else if ["claps", "clap"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Clap".to_string(); found_category = true; }
        else if ["hats", "hat", "hihats", "hihat", "closed hat", "open hat"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Hat".to_string(); found_category = true; }
        else if ["cymbals", "cymbal", "ride", "crash"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Cymbal".to_string(); found_category = true; }
        else if ["percs", "perc", "percussion"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Percussion".to_string(); found_category = true; }
        else if ["toms", "tom"].contains(&folder.as_str()) { category = "Drums".to_string(); sub_category = "Tom".to_string(); found_category = true; }
        else if ["drums", "drum hits"].contains(&folder.as_str()) { category = "Drums".to_string(); found_category = true; }

        // Vocals
        else if ["vox", "vocal", "vocals", "acapella", "chops"].contains(&folder.as_str()) { category = "Vocals".to_string(); found_category = true; }

        // Bass
        else if ["bass", "basses", "808", "sub"].contains(&folder.as_str()) { category = "Bass".to_string(); found_category = true; }

        // FX
        else if ["fx", "effects", "riser", "impact", "downlifter", "sweep", "noise", "atmosphere", "ambience"].contains(&folder.as_str()) { category = "FX".to_string(); found_category = true; }

        // Loops
        if folder.contains("loop") {
            sample_type = "Loop".to_string();
        }
    }

    // Check filename for "loop" as well if type is not yet Loop
    if sample_type != "Loop" && file_name.to_lowercase().contains("loop") {
        sample_type = "Loop".to_string();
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

    AudioSample {
        id: uuid::Uuid::new_v4().to_string(), // Generate a unique ID
        name: file_name,
        path: path.to_string_lossy().to_string(),
        category,
        sub_category,
        bpm,
        sample_type,
        library,
    }
}
