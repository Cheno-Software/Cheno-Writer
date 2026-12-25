// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

// The editor asks for these two when you Open or Save, so it can read a file you picked
// and write straight back to it (the file chooser itself comes from the dialog plugin).
#[tauri::command]
fn read_file(path: String) -> Result<Vec<u8>, String> {
    std::fs::read(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_file(path: String, data: Vec<u8>) -> Result<(), String> {
    std::fs::write(&path, data).map_err(|e| e.to_string())
}

// When a document is double-clicked, or chosen with "Open with", Windows and Linux start the app
// with the file's path as an argument. The editor asks for it at startup and opens that file.
#[tauri::command]
fn launch_file() -> Option<String> {
    std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e.to_ascii_lowercase().as_str(), "docx" | "odt" | "txt"))
                    .unwrap_or(false)
        })
        .and_then(|p| {
            let abs = std::path::absolute(&p).unwrap_or(p);
            let out = abs.to_str().map(String::from);
            out
        })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![read_file, write_file, launch_file])
        .run(tauri::generate_context!())
        .expect("error while running Cheno-Writer");
}
