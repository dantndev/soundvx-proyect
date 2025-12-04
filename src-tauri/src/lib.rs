mod scanner;
mod db;

use tauri::{Window, State, Manager};
use std::path::PathBuf;
use std::sync::Mutex;
use db::{AppState, FilterOptions};

#[tauri::command]
fn scan_directory(app_state: State<AppState>, path: String, collection_name: Option<String>) -> Result<Vec<db::AudioSample>, String> {
    let samples = scanner::scan(&path, collection_name.clone());
    let conn = app_state.db.lock().map_err(|e| e.to_string())?;

    // Add Collection
    let root_path = std::path::Path::new(&path);
    let name_to_use = collection_name.unwrap_or_else(|| {
        root_path.file_name().unwrap_or_default().to_string_lossy().to_string()
    });

    let _ = db::insert_collection(&conn, name_to_use, path.clone());

    // Insert samples
    for sample in &samples {
        let _ = db::insert_sample(&conn, sample);
    }

    // Return updated full list (maybe filtered by this collection?)
    // User requested "automatically navigate to the new Collection view".
    // So we should probably return samples just for this collection, OR rely on frontend to request it.
    // For now, let's return all to keep consistent with previous behavior, OR let's return the samples we just scanned.
    // Actually `scan` returns the samples. We can just return those.
    Ok(samples)
}

#[tauri::command]
fn get_all_samples(app_state: State<AppState>, filter: FilterOptions) -> Result<Vec<db::AudioSample>, String> {
    let conn = app_state.db.lock().map_err(|e| e.to_string())?;
    db::get_all_samples(&conn, filter).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_favorite(app_state: State<AppState>, id: String) -> Result<(), String> {
    let conn = app_state.db.lock().map_err(|e| e.to_string())?;
    db::toggle_favorite(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_collection(app_state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = app_state.db.lock().map_err(|e| e.to_string())?;
    db::delete_collection(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_sidebar_collections(app_state: State<AppState>) -> Result<Vec<db::Collection>, String> {
    let conn = app_state.db.lock().map_err(|e| e.to_string())?;
    db::get_collections(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn notify_playback_status(id: String, playing: bool) {
    println!("Playback status: ID {} Playing: {}", id, playing);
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
        .setup(|app| {
            let app_handle = app.handle();
            let app_dir = app_handle.path().app_data_dir().expect("failed to get app dir");
            std::fs::create_dir_all(&app_dir).expect("failed to create app dir");
            let db_path = app_dir.join("samples.db");

            let conn = db::init_db(db_path).expect("failed to init db");
            app.manage(AppState { db: Mutex::new(conn) });
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            scan_directory,
            get_all_samples,
            get_sidebar_collections,
            notify_playback_status,
            start_drag,
            toggle_favorite,
            delete_collection
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
