use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UrlValidationResult {
    pub valid: bool,
    pub normalized_url: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoQualityOption {
    pub height: u32,
    pub label: String,
    pub container: String,
    pub estimated_size_bytes: Option<u64>,
    pub fps: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioFormatOption {
    pub id: String,
    pub label: String,
    pub estimated_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleOption {
    pub code: String,
    pub name: String,
    pub is_auto: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub index: usize,
    pub id: Option<String>,
    pub title: String,
    pub url: String,
    pub duration_seconds: Option<u64>,
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub url: String,
    pub title: String,
    pub platform: String,
    pub uploader: Option<String>,
    pub duration_seconds: Option<u64>,
    pub thumbnail: Option<String>,
    pub is_playlist: bool,
    pub playlist_count: Option<usize>,
    pub playlist_entries: Vec<PlaylistEntry>,
    pub has_video: bool,
    pub has_audio: bool,
    pub video_qualities: Vec<VideoQualityOption>,
    pub best_video_estimated_size_bytes: Option<u64>,
    pub audio_formats: Vec<AudioFormatOption>,
    pub subtitles: Vec<SubtitleOption>,
}
