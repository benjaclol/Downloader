use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use serde_json::Value;
use tokio::process::Command;
use tokio::time::timeout;

use crate::engines::resolver::resolve_engine;
use crate::models::engine::EngineKind;
use crate::models::error::AppError;
use crate::models::media::{
    AudioFormatOption, MediaInfo, PlaylistEntry, SubtitleOption, VideoQualityOption,
};
use crate::validation::url::validate_and_normalize_url;

const ANALYZE_TIMEOUT: Duration = Duration::from_secs(45);
const SUPPORTED_HEIGHTS: &[u32] = &[360, 480, 720, 1080, 1440, 2160];

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

pub fn classify_yt_dlp_error(stderr: &str) -> AppError {
    let lower = stderr.to_ascii_lowercase();

    if lower.contains("drm") || lower.contains("widevine") || lower.contains("protected") {
        return AppError::DrmProtected;
    }

    if lower.contains("private video")
        || lower.contains("video unavailable")
        || lower.contains("members-only")
        || lower.contains("this video is private")
        || lower.contains("sign in to confirm")
        || lower.contains("account associated with this video has been terminated")
    {
        return AppError::ContentUnavailable(
            "El contenido es privado, requiere inicio de sesión o ya no está disponible."
                .to_string(),
        );
    }

    if lower.contains("unsupported url") {
        return AppError::InvalidUrl(
            "La plataforma o el formato de este enlace no es compatible con yt-dlp.".to_string(),
        );
    }

    if lower.contains("unable to download webpage")
        || lower.contains("getaddrinfo failed")
        || lower.contains("timed out")
        || lower.contains("connection reset")
        || lower.contains("network is unreachable")
    {
        return AppError::NetworkError(
            "No se pudo conectar con la plataforma. Comprueba tu conexión a internet.".to_string(),
        );
    }

    let clean_msg = stderr
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or("Error desconocido al analizar el enlace.")
        .trim_start_matches("ERROR:")
        .trim()
        .to_string();

    AppError::AnalysisFailed(clean_msg)
}

fn estimate_format_bytes(fmt: &Value, duration_seconds: Option<u64>) -> Option<u64> {
    if let Some(size) = fmt.get("filesize").and_then(Value::as_u64) {
        if size > 0 {
            return Some(size);
        }
    }
    if let Some(approx) = fmt.get("filesize_approx").and_then(Value::as_u64) {
        if approx > 0 {
            return Some(approx);
        }
    }
    if let (Some(tbr_kbps), Some(dur)) = (
        fmt.get("tbr").and_then(Value::as_f64),
        duration_seconds,
    ) {
        if tbr_kbps > 0.0 && dur > 0 {
            let bytes = ((tbr_kbps * 1000.0 / 8.0) * dur as f64) as u64;
            if bytes > 0 {
                return Some(bytes);
            }
        }
    }
    None
}

fn pick_best_thumbnail(value: &Value) -> Option<String> {
    if let Some(thumb) = value.get("thumbnail").and_then(Value::as_str) {
        if !thumb.trim().is_empty() {
            return Some(thumb.to_string());
        }
    }
    value
        .get("thumbnails")
        .and_then(Value::as_array)
        .and_then(|arr| arr.last())
        .and_then(|item| item.get("url"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn parse_subtitles(value: &Value) -> Vec<SubtitleOption> {
    let mut map: BTreeMap<String, SubtitleOption> = BTreeMap::new();

    if let Some(subs) = value.get("subtitles").and_then(Value::as_object) {
        for (code, entries) in subs {
            if code == "live_chat" {
                continue;
            }
            let name = entries
                .as_array()
                .and_then(|a| a.first())
                .and_then(|e| e.get("name"))
                .and_then(Value::as_str)
                .unwrap_or(code)
                .to_string();
            map.insert(
                code.clone(),
                SubtitleOption {
                    code: code.clone(),
                    name,
                    is_auto: false,
                },
            );
        }
    }

    if let Some(auto_subs) = value.get("automatic_captions").and_then(Value::as_object) {
        for (code, entries) in auto_subs {
            if code == "live_chat" || map.contains_key(code) {
                continue;
            }
            let name = entries
                .as_array()
                .and_then(|a| a.first())
                .and_then(|e| e.get("name"))
                .and_then(Value::as_str)
                .unwrap_or(code)
                .to_string();
            map.insert(
                code.clone(),
                SubtitleOption {
                    code: code.clone(),
                    name,
                    is_auto: true,
                },
            );
        }
    }

    let mut list: Vec<SubtitleOption> = map.into_values().collect();
    list.sort_by(|a, b| {
        let priority = |s: &SubtitleOption| -> u8 {
            let base = if s.code.starts_with("es") {
                0
            } else if s.code.starts_with("en") {
                1
            } else {
                2
            };
            base * 2 + u8::from(s.is_auto)
        };
        priority(a)
            .cmp(&priority(b))
            .then_with(|| a.code.cmp(&b.code))
    });

    list
}

fn build_audio_options(best_audio_bytes: Option<u64>) -> Vec<AudioFormatOption> {
    vec![
        AudioFormatOption {
            id: "mp3".to_string(),
            label: "MP3".to_string(),
            estimated_size_bytes: best_audio_bytes,
        },
        AudioFormatOption {
            id: "m4a".to_string(),
            label: "M4A".to_string(),
            estimated_size_bytes: best_audio_bytes,
        },
        AudioFormatOption {
            id: "wav".to_string(),
            label: "WAV".to_string(),
            estimated_size_bytes: None,
        },
        AudioFormatOption {
            id: "opus".to_string(),
            label: "OPUS".to_string(),
            estimated_size_bytes: best_audio_bytes,
        },
    ]
}

pub fn parse_metadata_json(raw_json: &str, requested_url: &str) -> Result<MediaInfo, AppError> {
    let value: Value = serde_json::from_str(raw_json)
        .map_err(|e| AppError::ParseError(format!("JSON inválido: {e}")))?;

    let title = value
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Sin título")
        .to_string();

    let platform = value
        .get("extractor_key")
        .or_else(|| value.get("extractor"))
        .and_then(Value::as_str)
        .unwrap_or("Desconocida")
        .to_string();

    let uploader = value
        .get("channel")
        .or_else(|| value.get("uploader"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    let duration_seconds = value
        .get("duration")
        .and_then(Value::as_f64)
        .filter(|d| *d >= 0.0)
        .map(|d| d.round() as u64);

    let thumbnail = pick_best_thumbnail(&value);
    let is_playlist = value.get("_type").and_then(Value::as_str) == Some("playlist");

    if is_playlist {
        let entries_json = value
            .get("entries")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let playlist_entries: Vec<PlaylistEntry> = entries_json
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                let entry_url = entry
                    .get("webpage_url")
                    .or_else(|| entry.get("url"))
                    .and_then(Value::as_str)?;
                let entry_title = entry
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Elemento sin título")
                    .to_string();
                let entry_duration = entry
                    .get("duration")
                    .and_then(Value::as_f64)
                    .filter(|d| *d >= 0.0)
                    .map(|d| d.round() as u64);
                Some(PlaylistEntry {
                    index: idx + 1,
                    id: entry
                        .get("id")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned),
                    title: entry_title,
                    url: entry_url.to_string(),
                    duration_seconds: entry_duration,
                    thumbnail: pick_best_thumbnail(entry),
                })
            })
            .collect();

        let playlist_thumb = thumbnail
            .or_else(|| playlist_entries.first().and_then(|e| e.thumbnail.clone()));

        let video_qualities: Vec<VideoQualityOption> = SUPPORTED_HEIGHTS
            .iter()
            .rev()
            .map(|&h| VideoQualityOption {
                height: h,
                label: format!("MP4 {h}p"),
                container: "mp4".to_string(),
                estimated_size_bytes: None,
                fps: None,
            })
            .collect();

        return Ok(MediaInfo {
            url: value
                .get("webpage_url")
                .and_then(Value::as_str)
                .unwrap_or(requested_url)
                .to_string(),
            title,
            platform,
            uploader,
            duration_seconds,
            thumbnail: playlist_thumb,
            is_playlist: true,
            playlist_count: Some(playlist_entries.len()),
            playlist_entries,
            has_video: true,
            has_audio: true,
            video_qualities,
            best_video_estimated_size_bytes: None,
            audio_formats: build_audio_options(None),
            subtitles: Vec::new(),
        });
    }

    let formats = value
        .get("formats")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut has_video = false;
    let mut has_audio = false;
    let mut best_audio_bytes: Option<u64> = None;
    let mut best_audio_abr: f64 = 0.0;

    // Primera pasada: encontrar la mejor pista de audio para estimar tamaño combinado
    for fmt in &formats {
        let acodec = fmt.get("acodec").and_then(Value::as_str).unwrap_or("none");
        let vcodec = fmt.get("vcodec").and_then(Value::as_str).unwrap_or("none");
        if acodec != "none" {
            has_audio = true;
            if vcodec == "none" {
                let abr = fmt
                    .get("abr")
                    .or_else(|| fmt.get("tbr"))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                let bytes = estimate_format_bytes(fmt, duration_seconds);
                if abr >= best_audio_abr && bytes.is_some() {
                    best_audio_abr = abr;
                    best_audio_bytes = bytes;
                }
            }
        }
    }

    // Segunda pasada: mapear resoluciones de video realmente disponibles
    let mut by_height: HashMap<u32, (f64, VideoQualityOption)> = HashMap::new();
    let mut best_overall_height: u32 = 0;
    let mut best_overall_size: Option<u64> = None;

    for fmt in &formats {
        let vcodec = fmt.get("vcodec").and_then(Value::as_str).unwrap_or("none");
        if vcodec == "none" {
            continue;
        }
        has_video = true;

        let Some(height) = fmt.get("height").and_then(Value::as_u64).map(|h| h as u32) else {
            continue;
        };

        let acodec = fmt.get("acodec").and_then(Value::as_str).unwrap_or("none");
        let video_bytes = estimate_format_bytes(fmt, duration_seconds);
        let combined_bytes = match (video_bytes, acodec == "none", best_audio_bytes) {
            (Some(v), true, Some(a)) => Some(v.saturating_add(a)),
            (Some(v), _, _) => Some(v),
            _ => None,
        };

        if height > best_overall_height {
            best_overall_height = height;
            best_overall_size = combined_bytes;
        }

        if !SUPPORTED_HEIGHTS.contains(&height) {
            continue;
        }

        let ext = fmt.get("ext").and_then(Value::as_str).unwrap_or("");
        let tbr = fmt
            .get("vbr")
            .or_else(|| fmt.get("tbr"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let fps = fmt.get("fps").and_then(Value::as_f64);
        // Priorizar mp4/h264 cuando exista a la misma altura para estimación más fiel
        let score = tbr + if ext == "mp4" { 10_000.0 } else { 0.0 };

        let option = VideoQualityOption {
            height,
            label: format!("MP4 {height}p"),
            container: "mp4".to_string(),
            estimated_size_bytes: combined_bytes,
            fps,
        };

        match by_height.get(&height) {
            Some((existing_score, _)) if *existing_score >= score => {}
            _ => {
                by_height.insert(height, (score, option));
            }
        }
    }

    let mut video_qualities: Vec<VideoQualityOption> = by_height
        .into_values()
        .map(|(_, opt)| opt)
        .collect();
    video_qualities.sort_by_key(|a| std::cmp::Reverse(a.height));

    let audio_formats = if has_audio {
        build_audio_options(best_audio_bytes)
    } else {
        Vec::new()
    };

    let subtitles = parse_subtitles(&value);

    Ok(MediaInfo {
        url: value
            .get("webpage_url")
            .and_then(Value::as_str)
            .unwrap_or(requested_url)
            .to_string(),
        title,
        platform,
        uploader,
        duration_seconds,
        thumbnail,
        is_playlist: false,
        playlist_count: None,
        playlist_entries: Vec::new(),
        has_video,
        has_audio,
        video_qualities,
        best_video_estimated_size_bytes: best_overall_size,
        audio_formats,
        subtitles,
    })
}

pub async fn analyze_media_url(raw_url: &str) -> Result<MediaInfo, AppError> {
    let normalized = validate_and_normalize_url(raw_url)?;

    let resolved = resolve_engine(EngineKind::YtDlp)
        .ok_or_else(|| AppError::EngineNotFound("yt-dlp.exe".to_string()))?;

    let mut cmd = Command::new(&resolved.path);
    cmd.args([
        "--dump-single-json",
        "--no-warnings",
        "--skip-download",
        "--flat-playlist",
        "--",
        &normalized,
    ]);
    cmd.stdin(std::process::Stdio::null());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = timeout(ANALYZE_TIMEOUT, cmd.output())
        .await
        .map_err(|_| {
            AppError::NetworkError(
                "Tiempo de espera agotado al consultar metadatos del enlace.".to_string(),
            )
        })?
        .map_err(|e| AppError::EngineExecution(format!("No se pudo iniciar yt-dlp: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(classify_yt_dlp_error(&stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_metadata_json(&stdout, &normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_video_and_filters_only_available_resolutions() {
        let sample = r#"{
            "webpage_url": "https://www.youtube.com/watch?v=test123",
            "title": "Video de prueba",
            "extractor_key": "Youtube",
            "channel": "Canal Ejemplo",
            "duration": 125.4,
            "thumbnail": "https://i.ytimg.com/vi/test123/maxresdefault.jpg",
            "formats": [
                {"format_id": "140", "vcodec": "none", "acodec": "mp4a.40.2", "abr": 128.0, "filesize": 2000000},
                {"format_id": "134", "vcodec": "avc1", "acodec": "none", "height": 360, "ext": "mp4", "vbr": 400.0, "filesize": 5000000},
                {"format_id": "136", "vcodec": "avc1", "acodec": "none", "height": 720, "ext": "mp4", "vbr": 1500.0, "fps": 30.0, "filesize": 15000000},
                {"format_id": "299", "vcodec": "avc1", "acodec": "none", "height": 1080, "ext": "mp4", "vbr": 3000.0, "fps": 60.0, "filesize": 30000000}
            ],
            "subtitles": {
                "es": [{"name": "Spanish"}],
                "en": [{"name": "English"}]
            },
            "automatic_captions": {
                "fr": [{"name": "French (auto)"}]
            }
        }"#;

        let info = parse_metadata_json(sample, "https://www.youtube.com/watch?v=test123").unwrap();
        assert_eq!(info.title, "Video de prueba");
        assert_eq!(info.platform, "Youtube");
        assert_eq!(info.uploader.as_deref(), Some("Canal Ejemplo"));
        assert_eq!(info.duration_seconds, Some(125));
        assert!(!info.is_playlist);
        assert!(info.has_video);
        assert!(info.has_audio);

        // Solo 1080, 720 y 360 existen (no debe aparecer 480, 1440 ni 2160)
        let heights: Vec<u32> = info.video_qualities.iter().map(|q| q.height).collect();
        assert_eq!(heights, vec![1080, 720, 360]);
        assert_eq!(info.video_qualities[0].estimated_size_bytes, Some(32_000_000));
        assert_eq!(info.audio_formats.len(), 4);
        assert_eq!(info.subtitles.len(), 3);
        assert_eq!(info.subtitles[0].code, "es");
        assert!(!info.subtitles[0].is_auto);
    }

    #[test]
    fn parses_playlist_metadata() {
        let sample = r#"{
            "_type": "playlist",
            "webpage_url": "https://www.youtube.com/playlist?list=PL123",
            "title": "Mi Lista",
            "extractor_key": "YoutubeTab",
            "uploader": "Autor Lista",
            "entries": [
                {"id": "a1", "title": "Tema 1", "url": "https://www.youtube.com/watch?v=a1", "duration": 60},
                {"id": "b2", "title": "Tema 2", "url": "https://www.youtube.com/watch?v=b2", "duration": 180}
            ]
        }"#;

        let info = parse_metadata_json(sample, "https://www.youtube.com/playlist?list=PL123").unwrap();
        assert!(info.is_playlist);
        assert_eq!(info.playlist_count, Some(2));
        assert_eq!(info.playlist_entries.len(), 2);
        assert_eq!(info.playlist_entries[0].index, 1);
        assert_eq!(info.playlist_entries[1].title, "Tema 2");
    }

    #[test]
    fn classifies_common_yt_dlp_errors_in_spanish() {
        assert!(matches!(
            classify_yt_dlp_error("ERROR: [youtube] Private video. Sign in if you've been granted access"),
            AppError::ContentUnavailable(_)
        ));
        assert!(matches!(
            classify_yt_dlp_error("ERROR: This video is DRM protected"),
            AppError::DrmProtected
        ));
        assert!(matches!(
            classify_yt_dlp_error("ERROR: Unsupported URL: https://example.com/foo"),
            AppError::InvalidUrl(_)
        ));
        assert!(matches!(
            classify_yt_dlp_error("ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>"),
            AppError::NetworkError(_)
        ));
    }

    #[test]
    fn parses_audio_only_media_without_inventing_video_qualities() {
        let sample = r#"{
            "webpage_url": "https://soundcloud.com/artist/track",
            "title": "Pista de Audio",
            "extractor_key": "Soundcloud",
            "uploader": "Artista",
            "duration": 210,
            "formats": [
                {"format_id": "opus", "vcodec": "none", "acodec": "opus", "abr": 160.0}
            ]
        }"#;

        let info = parse_metadata_json(sample, "https://soundcloud.com/artist/track").unwrap();
        assert!(!info.has_video);
        assert!(info.has_audio);
        assert!(info.video_qualities.is_empty());
        assert_eq!(info.audio_formats.len(), 4);
    }
}
