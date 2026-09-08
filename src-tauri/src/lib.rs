mod comic;

use comic::{info, open_path, page_bytes, ComicState};
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
fn open_comic(path: String, state: State<'_, ComicState>) -> Result<comic::ComicInfo, String> {
    let session = open_path(PathBuf::from(path))?;
    let comic_info = info(&session);
    *state.lock().map_err(|_| "State lock poisoned")? = Some(session);
    Ok(comic_info)
}

#[tauri::command]
fn get_page(index: usize, state: State<'_, ComicState>) -> Result<Vec<u8>, String> {
    let mut guard = state.lock().map_err(|_| "State lock poisoned")?;
    let session = guard.as_mut().ok_or("No comic open")?;
    page_bytes(session, index)
}

#[tauri::command]
fn close_comic(state: State<'_, ComicState>) -> Result<(), String> {
    *state.lock().map_err(|_| "State lock poisoned")? = None;
    Ok(())
}

#[tauri::command]
fn read_file_bytes(path: String) -> Result<Vec<u8>, String> {
    let path = PathBuf::from(&path);
    if !path.is_file() {
        return Err("File not found".into());
    }
    std::fs::read(&path).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_haptics::init())
        .manage(ComicState::new(None))
        .invoke_handler(tauri::generate_handler![
            open_comic,
            get_page,
            close_comic,
            read_file_bytes
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
