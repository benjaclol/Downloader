pub mod analyzer;
pub mod commands;
pub mod config;
pub mod downloader;
pub mod engines;
pub mod models;
pub mod state;
pub mod validation;

use tauri::{Manager, RunEvent};

use commands::analyze_cmds::{analyze_url, validate_url};
use commands::config_cmds::{get_config, save_config};
use commands::download_cmds::{
    cancel_download, enqueue_download, get_default_download_dir, get_downloads, open_download_folder,
    pause_download, pick_download_folder, remove_download, resume_download, retry_download,
    set_queue_concurrency,
};
use commands::engine_cmds::{check_engines, check_ytdlp_update, get_app_mode, update_ytdlp};
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            check_engines,
            get_app_mode,
            check_ytdlp_update,
            update_ytdlp,
            validate_url,
            analyze_url,
            get_config,
            save_config,
            get_default_download_dir,
            pick_download_folder,
            open_download_folder,
            enqueue_download,
            get_downloads,
            pause_download,
            resume_download,
            cancel_download,
            retry_download,
            remove_download,
            set_queue_concurrency
        ])
        .build(tauri::generate_context!())
        .expect("error al construir la aplicacion Downloader");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                state.queue.cancel_all_on_exit();
            }
        }
    });
}
