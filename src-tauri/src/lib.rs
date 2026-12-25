pub mod analyzer;
pub mod commands;
pub mod downloader;
pub mod engines;
pub mod models;
pub mod validation;

use commands::analyze_cmds::{analyze_url, validate_url};
use commands::download_cmds::{
    get_default_download_dir, open_download_folder, pick_download_folder, start_single_download,
};
use commands::engine_cmds::{check_engines, get_app_mode};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            check_engines,
            get_app_mode,
            validate_url,
            analyze_url,
            get_default_download_dir,
            pick_download_folder,
            open_download_folder,
            start_single_download
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicacion Downloader");
}
