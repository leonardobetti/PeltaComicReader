//! Tauri app library: registers commands, plugins, and manages comic session state.

mod comic;
mod downscale;

use comic::{info, open_path, page_bytes, pages_bytes, ComicSession, ComicState, PageBytes};
use std::path::PathBuf;
use tauri::State;

fn session_snapshot(state: &State<'_, ComicState>) -> Result<ComicSession, String> {
    let guard = state.lock().map_err(|_| "State lock poisoned")?;
    guard
        .as_ref()
        .cloned()
        .ok_or_else(|| "No comic open".into())
}

#[tauri::command]
fn open_comic(path: String, state: State<'_, ComicState>) -> Result<comic::ComicInfo, String> {
    let session = open_path(PathBuf::from(path))?;
    let comic_info = info(&session);
    *state.lock().map_err(|_| "State lock poisoned")? = Some(session);
    Ok(comic_info)
}

#[tauri::command]
fn get_page(index: usize, state: State<'_, ComicState>) -> Result<Vec<u8>, String> {
    let session = session_snapshot(&state)?;
    page_bytes(&session, index)
}

#[tauri::command]
fn get_pages(indices: Vec<usize>, state: State<'_, ComicState>) -> Result<Vec<PageBytes>, String> {
    let session = session_snapshot(&state)?;
    pages_bytes(&session, &indices)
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
        .plugin(tauri_plugin_os::init())
        .manage(ComicState::new(None))
        .invoke_handler(tauri::generate_handler![
            open_comic,
            get_page,
            get_pages,
            close_comic,
            read_file_bytes
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
