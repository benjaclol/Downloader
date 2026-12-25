use serde::{Deserialize, Serialize};

use crate::downloader::queue::DEFAULT_MAX_CONCURRENT;
use crate::downloader::runner::default_downloads_dir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadMode {
    Simultaneous,
    Sequential,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub default_download_dir: String,
    pub default_video_quality: String,
    pub default_audio_format: String,
    pub download_mode: DownloadMode,
    pub max_concurrent_downloads: usize,
    pub speed_limit: Option<String>,
    pub notifications_enabled: bool,
    pub clipboard_detection_enabled: bool,
    pub theme: ThemePreference,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            default_download_dir: default_downloads_dir().to_string_lossy().to_string(),
            default_video_quality: "best".to_string(),
            default_audio_format: "mp3".to_string(),
            download_mode: DownloadMode::Simultaneous,
            max_concurrent_downloads: DEFAULT_MAX_CONCURRENT,
            speed_limit: None,
            notifications_enabled: true,
            clipboard_detection_enabled: false,
            theme: ThemePreference::Dark,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: Option<String>,
    pub latest_version: String,
    pub update_available: bool,
    pub download_url: String,
    pub sums_url: String,
    pub release_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateResult {
    pub updated: bool,
    pub previous_version: Option<String>,
    pub new_version: String,
    pub installed_path: String,
    pub message: String,
}
