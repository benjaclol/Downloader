use tauri::{AppHandle, State};

use crate::commands::download_cmds::make_emitter;
use crate::config::store::save_config as persist_config;
use crate::models::config::{AppConfig, DownloadMode};
use crate::models::error::AppError;
use crate::state::AppState;

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub async fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<AppConfig, AppError> {
    let saved = persist_config(&config)?;
    {
        let mut guard = state.config.lock().unwrap();
        *guard = saved.clone();
    }

    let simultaneous = saved.download_mode == DownloadMode::Simultaneous;
    state.queue.set_concurrency(
        simultaneous,
        saved.max_concurrent_downloads,
        make_emitter(app, state.config.clone()),
    );

    Ok(saved)
}
