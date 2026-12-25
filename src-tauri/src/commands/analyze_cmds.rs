use crate::analyzer::metadata::analyze_media_url;
use crate::models::error::AppError;
use crate::models::media::{MediaInfo, UrlValidationResult};
use crate::validation::url::check_url;

#[tauri::command]
pub fn validate_url(url: String) -> UrlValidationResult {
    check_url(&url)
}

#[tauri::command]
pub async fn analyze_url(url: String) -> Result<MediaInfo, AppError> {
    analyze_media_url(&url).await
}
