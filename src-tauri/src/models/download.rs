use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DownloadFormat {
    Video {
        quality: VideoQualityTarget,
    },
    Audio {
        format: AudioTarget,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum VideoQualityTarget {
    Height(u32),
    Best(BestMarker),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BestMarker {
    Best,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioTarget {
    Mp3,
    M4a,
    Wav,
    Opus,
}

impl AudioTarget {
    pub fn as_yt_dlp_format(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Wav => "wav",
            Self::Opus => "opus",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mp3 => "MP3",
            Self::M4a => "M4A",
            Self::Wav => "WAV",
            Self::Opus => "OPUS",
        }
    }
}

impl DownloadFormat {
    pub fn format_label(&self) -> String {
        match self {
            Self::Video { .. } => "MP4".to_string(),
            Self::Audio { format } => format.label().to_string(),
        }
    }

    pub fn resolution_label(&self) -> String {
        match self {
            Self::Video {
                quality: VideoQualityTarget::Best(_),
            } => "Mejor calidad".to_string(),
            Self::Video {
                quality: VideoQualityTarget::Height(h),
            } => format!("{h}p"),
            Self::Audio { .. } => "Audio".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Pending,
    Analyzing,
    Downloading,
    Processing,
    Completed,
    Paused,
    Cancelled,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub format: DownloadFormat,
    pub output_dir: String,
    pub custom_filename: Option<String>,
    pub download_subtitles: bool,
    pub subtitle_lang: Option<String>,
    pub is_playlist: bool,
    pub rate_limit: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub percent: Option<f64>,
    pub speed_bytes_per_sec: Option<f64>,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub eta_seconds: Option<u64>,
    pub phase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub task_id: String,
    pub progress: DownloadProgress,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadTask {
    pub id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub format_label: String,
    pub resolution_label: String,
    pub output_dir: String,
    pub output_path: Option<String>,
    pub status: DownloadStatus,
    pub progress: DownloadProgress,
    pub error: Option<String>,
}
