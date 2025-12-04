mod scanner;

use tauri::{Window};
use std::path::PathBuf;

#[tauri::command]
fn scan_directory(path: String) -> Vec<scanner::AudioSample> {
    scanner::scan(&path)
}

#[tauri::command]
fn start_drag(window: Window, path: String) {
    #[cfg(target_os = "linux")]
    {
        println!("Drag started for (Linux simulation): {}", path);
    }

    #[cfg(not(target_os = "linux"))]
    {
        let item = drag::DragItem::Files(vec![PathBuf::from(path)]);
        // 1x1 transparent PNG
        let preview_icon = drag::Image::Raw(vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
            0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
            0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
            0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89,
            0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54,
            0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01,
            0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82
        ]);

        let _ = drag::start_drag(
            &window,
            item,
            preview_icon,
            |_, _| {},
            drag::Options::default()
        );
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![scan_directory, start_drag])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
