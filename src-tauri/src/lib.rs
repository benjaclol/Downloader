pub mod analyzer;
pub mod commands;
pub mod engines;
pub mod models;
pub mod validation;

use commands::analyze_cmds::{analyze_url, validate_url};
use commands::engine_cmds::{check_engines, get_app_mode};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            check_engines,
            get_app_mode,
            validate_url,
            analyze_url
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicacion Downloader");
}
