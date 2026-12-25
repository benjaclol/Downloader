use crate::engines::health::check_all_engines;
use crate::engines::resolver::detect_app_mode;
use crate::engines::updater::{check_yt_dlp_update, perform_yt_dlp_update};
use crate::models::config::{UpdateCheckResult, UpdateResult};
use crate::models::engine::{AppMode, EnginesHealth};
use crate::models::error::AppError;

#[tauri::command]
pub async fn check_engines() -> EnginesHealth {
    check_all_engines().await
}

#[tauri::command]
pub fn get_app_mode() -> AppMode {
    detect_app_mode()
}

#[tauri::command]
pub async fn check_ytdlp_update() -> Result<UpdateCheckResult, AppError> {
    check_yt_dlp_update().await
}

#[tauri::command]
pub async fn update_ytdlp() -> Result<UpdateResult, AppError> {
    perform_yt_dlp_update().await
}
