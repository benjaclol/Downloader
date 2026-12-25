use crate::engines::health::check_all_engines;
use crate::engines::resolver::detect_app_mode;
use crate::models::engine::{AppMode, EnginesHealth};

#[tauri::command]
pub async fn check_engines() -> EnginesHealth {
    check_all_engines().await
}

#[tauri::command]
pub fn get_app_mode() -> AppMode {
    detect_app_mode()
}
