use std::path::{Path, PathBuf};

use crate::downloader::command_builder::validate_rate_limit;
use crate::downloader::queue::MAX_ALLOWED_CONCURRENT;
use crate::engines::resolver::app_data_dir;
use crate::models::config::AppConfig;
use crate::models::error::AppError;

const CONFIG_FILENAME: &str = "config.json";
const ALLOWED_VIDEO_QUALITIES: &[&str] = &["best", "2160", "1440", "1080", "720", "480", "360"];
const ALLOWED_AUDIO_FORMATS: &[&str] = &["mp3", "m4a", "wav", "opus"];

pub fn config_file_path() -> PathBuf {
    app_data_dir().join(CONFIG_FILENAME)
}

pub fn normalize_config(mut config: AppConfig) -> AppConfig {
    if config.default_download_dir.trim().is_empty() {
        config.default_download_dir = AppConfig::default().default_download_dir;
    }
    if !ALLOWED_VIDEO_QUALITIES.contains(&config.default_video_quality.as_str()) {
        config.default_video_quality = "best".to_string();
    }
    if !ALLOWED_AUDIO_FORMATS.contains(&config.default_audio_format.as_str()) {
        config.default_audio_format = "mp3".to_string();
    }
    config.max_concurrent_downloads = config
        .max_concurrent_downloads
        .clamp(1, MAX_ALLOWED_CONCURRENT);

    config.speed_limit = config
        .speed_limit
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    config
}

pub fn load_config_from(path: &Path) -> AppConfig {
    let Ok(contents) = std::fs::read_to_string(path) else {
        return AppConfig::default();
    };
    match serde_json::from_str::<AppConfig>(&contents) {
        Ok(parsed) => normalize_config(parsed),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config_to(path: &Path, config: &AppConfig) -> Result<AppConfig, AppError> {
    let normalized = normalize_config(config.clone());

    if let Some(rate) = normalized.speed_limit.as_deref() {
        validate_rate_limit(rate)?;
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&normalized)
        .map_err(|e| AppError::ParseError(format!("No se pudo serializar la configuración: {e}")))?;

    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, json)?;
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    std::fs::rename(&tmp_path, path)?;

    Ok(normalized)
}

pub fn load_config() -> AppConfig {
    load_config_from(&config_file_path())
}

pub fn save_config(config: &AppConfig) -> Result<AppConfig, AppError> {
    save_config_to(&config_file_path(), config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::config::{DownloadMode, ThemePreference};

    #[test]
    fn saves_and_loads_config_atomically() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-test-config-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let cfg_path = tmp.join("config.json");

        let custom = AppConfig {
            default_download_dir: r"D:\Videos".to_string(),
            default_video_quality: "1080".to_string(),
            default_audio_format: "opus".to_string(),
            download_mode: DownloadMode::Sequential,
            max_concurrent_downloads: 5,
            speed_limit: Some("4M".to_string()),
            notifications_enabled: false,
            clipboard_detection_enabled: true,
            theme: ThemePreference::Light,
        };

        let saved = save_config_to(&cfg_path, &custom).unwrap();
        assert_eq!(saved, custom);

        let loaded = load_config_from(&cfg_path);
        assert_eq!(loaded, custom);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn normalizes_invalid_config_values_safely() {
        let bad = AppConfig {
            default_download_dir: "   ".to_string(),
            default_video_quality: "9999".to_string(),
            default_audio_format: "exe".to_string(),
            download_mode: DownloadMode::Simultaneous,
            max_concurrent_downloads: 999,
            speed_limit: Some("   ".to_string()),
            notifications_enabled: true,
            clipboard_detection_enabled: false,
            theme: ThemePreference::Dark,
        };

        let norm = normalize_config(bad);
        assert!(!norm.default_download_dir.is_empty());
        assert_eq!(norm.default_video_quality, "best");
        assert_eq!(norm.default_audio_format, "mp3");
        assert_eq!(norm.max_concurrent_downloads, MAX_ALLOWED_CONCURRENT);
        assert_eq!(norm.speed_limit, None);
    }

    #[test]
    fn rejects_malicious_speed_limit_on_save() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-test-bad-rate-{}",
            std::process::id()
        ));
        let cfg_path = tmp.join("config.json");
        let cfg = AppConfig {
            speed_limit: Some("5M && calc.exe".to_string()),
            ..Default::default()
        };
        assert!(save_config_to(&cfg_path, &cfg).is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
