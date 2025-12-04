#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use regex::Regex;
    use crate::scanner::process_file;

    #[test]
    fn test_heuristic_path_keywords() {
        let root = Path::new("/MyLibrary");
        let path = Path::new("/MyLibrary/Drums/Kicks/kick_01.wav");
        let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s])(\d{2,3})(?:bpm|[\s_]bpm|[_\-\s]|$)").unwrap();
        let generic_names = vec!["wav", "audio"];

        let sample = process_file(path, root, &bpm_regex, &generic_names);
        assert_eq!(sample.category, "Drums");
        assert_eq!(sample.sub_category, "Kick");
    }

    #[test]
    fn test_heuristic_fallback1_parent_folder() {
        let root = Path::new("/MyLibrary");
        let path = Path::new("/MyLibrary/Glitch/bleep.wav");
        let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s])(\d{2,3})(?:bpm|[\s_]bpm|[_\-\s]|$)").unwrap();
        let generic_names = vec!["wav", "audio"];

        let sample = process_file(path, root, &bpm_regex, &generic_names);
        assert_eq!(sample.category, "Glitch"); // Parent folder fallback
    }

    #[test]
    fn test_heuristic_fallback2_filename_keywords() {
        let root = Path::new("/MyLibrary");
        let path = Path::new("/MyLibrary/Unknown/kick_deep_120bpm.wav");
        let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s])(\d{2,3})(?:bpm|[\s_]bpm|[_\-\s]|$)").unwrap();
        let generic_names = vec!["wav", "audio", "unknown"]; // "unknown" is generic

        let sample = process_file(path, root, &bpm_regex, &generic_names);
        assert_eq!(sample.category, "Drums"); // Found "kick" in filename
        assert_eq!(sample.sub_category, "Kick");
        assert_eq!(sample.bpm, Some(120));
    }

    #[test]
    fn test_deep_folder_priority() {
        // Path says Kicks, filename says Snare (weird case, but testing priority)
        let root = Path::new("/MyLibrary");
        let path = Path::new("/MyLibrary/Drums/Kicks/weird_snare_file.wav");
        let bpm_regex = Regex::new(r"(?i)(?:^|[_\-\s])(\d{2,3})(?:bpm|[\s_]bpm|[_\-\s]|$)").unwrap();
        let generic_names = vec!["wav"];

        let sample = process_file(path, root, &bpm_regex, &generic_names);
        assert_eq!(sample.category, "Drums"); // Folder priority
        assert_eq!(sample.sub_category, "Kick"); // Folder priority
    }
}
