use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use regex::Regex;
use uuid::Uuid;
use crate::db::AudioSample;
use lofty::prelude::*;
use lofty::probe::Probe;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn scan(root_path: &str, collection_name: Option<String>) -> Vec<AudioSample> {
    let mut samples = Vec::new();
    let root = Path::new(root_path);

    // Regex for BPM: "128", "128bpm", "128 bpm", "_128_", "-128-"
    // Improved to catch standalone numbers if they look like BPM (70-200), surrounded by delimiters.
    // e.g. "Kick 128.wav" -> 128
    let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s\.])(1[0-9]{2}|[7-9][0-9])(?:bpm|[\s_]bpm|[_\-\s\.]|$)").unwrap();

    // Regex for Key: "Cm", "Cmin", "C minor", "C#", "C#m", "F#min", "Gb Maj"
    // Simplified: (KeyLetter)(# or b)?(space)?(m or min or maj or major or minor)?
    let key_regex = Regex::new(r"(?i)(?:^|[_\-\s\.])([A-G][#b]?)(?:\s*)(m|min|maj|major|minor)?(?:^|[_\-\s\.])").unwrap();

    let valid_extensions = vec!["wav", "mp3", "aif", "aiff", "flac", "ogg"];
    let generic_names = vec![
        "wav", "mp3", "aif", "aiff", "flac", "ogg",
        "processed", "export", "bounce", "render", "audio", "samples", "unknown",
        "sound", "sounds", "sample", "loop", "loops", "one shot", "one shots"
    ];

    let library = collection_name.unwrap_or_else(|| {
        root.file_name().unwrap_or_default().to_string_lossy().to_string()
    });

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if let Some(ext_str) = ext.to_str() {
                    if valid_extensions.contains(&ext_str.to_lowercase().as_str()) {
                        let sample = process_file(path, root, &bpm_regex, &key_regex, &generic_names, &library);
                        samples.push(sample);
                    }
                }
            }
        }
    }

    samples
}

fn process_file(path: &Path, root: &Path, bpm_regex: &Regex, key_regex: &Regex, generic_names: &[&str], library_name: &str) -> AudioSample {
    let file_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let lower_filename = file_name.to_lowercase();

    let mut category = "Uncategorized".to_string();
    let mut sub_category = "".to_string();
    let mut sample_type = "One Shot".to_string();
    let mut bpm = None;
    let mut key = None;

    // --- Heuristics ---

    if lower_filename.contains("loop") {
        sample_type = "Loop".to_string();
    } else if path.to_string_lossy().to_lowercase().contains("loop") {
         sample_type = "Loop".to_string();
    }

    let mut components: Vec<String> = path.parent()
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    components.reverse();

    let mut found_category = false;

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

    for folder in &components {
        if let Some((cat, sub)) = match_category(folder) {
            category = cat;
            sub_category = sub;
            found_category = true;
            break;
        }
    }

    if !found_category {
        if let Some(parent) = path.parent() {
            let parent_name = parent.file_name().unwrap_or_default().to_string_lossy().to_string();
            let parent_lower = parent_name.to_lowercase();
            if !generic_names.contains(&parent_lower.as_str()) {
                category = parent_name;
                found_category = true;
            }
        }
    }

    if !found_category || category == "Uncategorized" {
        let words: Vec<&str> = lower_filename.split(|c| c == '_' || c == '-' || c == ' ' || c == '.').collect();
        for word in words {
            if let Some((cat, sub)) = match_category(word) {
                 category = cat;
                 sub_category = sub;
                 found_category = true;
                 break;
            }
        }
    }

    // BPM
    if let Some(captures) = bpm_regex.captures(&file_name) {
        if let Some(m) = captures.get(1) {
            if let Ok(val) = m.as_str().parse::<u32>() {
                if val >= 60 && val <= 200 {
                    bpm = Some(val);
                }
            }
        }
    }

    // Key
    if let Some(captures) = key_regex.captures(&file_name) {
        if let Some(note) = captures.get(1) {
            let note_str = note.as_str();
            let mut key_str = note_str.to_string();
            if let Some(scale) = captures.get(2) {
                let s = scale.as_str().to_lowercase();
                if s.contains("m") || s.contains("min") {
                    key_str.push_str("m");
                }
                // Major is default if just letter, or explicit 'maj'
            }
            key = Some(key_str);
        }
    }

    // Duration (Robust Lofty)
    let mut duration_str = None;
    if let Ok(tagged_file) = Probe::open(path).read() { // removed .and_then(|p| p.read()) redundancy or syntax issue
         let properties = tagged_file.properties();
         let duration_secs = properties.duration().as_secs();
         let mins = duration_secs / 60;
         let secs = duration_secs % 60;
         duration_str = Some(format!("{}:{:02}", mins, secs));
    }

    AudioSample {
        id: Uuid::new_v4().to_string(),
        name: file_name,
        path: path.to_string_lossy().to_string(),
        category,
        sub_category,
        bpm,
        sample_type,
        library: library_name.to_string(),
        key,
        duration: duration_str,
        is_favorite: false, // Default false
        date_added: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64,
    }
}
