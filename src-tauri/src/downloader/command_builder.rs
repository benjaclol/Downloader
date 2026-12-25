use std::path::Path;

use crate::models::download::{DownloadFormat, DownloadRequest, VideoQualityTarget};
use crate::models::error::AppError;
use crate::validation::filename::sanitize_windows_filename;
use crate::validation::url::validate_and_normalize_url;

const ALLOWED_HEIGHTS: &[u32] = &[360, 480, 720, 1080, 1440, 2160];

pub const DOWNLOAD_PROGRESS_TEMPLATE: &str =
    "download:DLPROG|%(progress._percent_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s";
pub const POSTPROCESS_PROGRESS_TEMPLATE: &str = "postprocess:PPPROG|%(progress.status)s";
pub const FINAL_PATH_PRINT_TEMPLATE: &str = "after_move:FINALPATH|%(filepath)s";

fn validate_subtitle_lang(lang: &str) -> Result<String, AppError> {
    let trimmed = lang.trim();
    if trimmed.is_empty() || trimmed.len() > 24 {
        return Err(AppError::InvalidInput(
            "Código de idioma de subtítulos no válido.".to_string(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::InvalidInput(
            "El idioma de subtítulos contiene caracteres no permitidos.".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn validate_rate_limit(rate: &str) -> Result<String, AppError> {
    let trimmed = rate.trim();
    if trimmed.is_empty() || trimmed.len() > 16 {
        return Err(AppError::InvalidInput(
            "Límite de velocidad no válido.".to_string(),
        ));
    }
    let bytes = trimmed.as_bytes();
    let last = *bytes.last().unwrap();
    let (digits, suffix_ok) = if matches!(last, b'K' | b'k' | b'M' | b'm' | b'G' | b'g') {
        (&trimmed[..trimmed.len() - 1], true)
    } else {
        (trimmed, true)
    };
    if !suffix_ok || digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Err(AppError::InvalidInput(
            "El límite de velocidad debe tener formato numérico (ej. 500K o 2M).".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn build_yt_dlp_args(
    request: &DownloadRequest,
    ffmpeg_path: &Path,
) -> Result<Vec<String>, AppError> {
    let normalized_url = validate_and_normalize_url(&request.url)?;

    let out_dir = Path::new(request.output_dir.trim());
    if request.output_dir.trim().is_empty() {
        return Err(AppError::InvalidInput(
            "Debes seleccionar una carpeta de destino válida.".to_string(),
        ));
    }

    let ffmpeg_location = ffmpeg_path.to_string_lossy().to_string();

    let output_template = match request
        .custom_filename
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(custom) => {
            let safe = sanitize_windows_filename(custom);
            if request.is_playlist {
                format!("%(playlist_index)02d - {safe} - %(title)s.%(ext)s")
            } else {
                format!("{safe}.%(ext)s")
            }
        }
        None => {
            if request.is_playlist {
                "%(playlist_index)02d - %(title)s.%(ext)s".to_string()
            } else {
                "%(title)s.%(ext)s".to_string()
            }
        }
    };

    let full_output_template = out_dir.join(output_template).to_string_lossy().to_string();

    let mut args: Vec<String> = vec![
        "--newline".to_string(),
        "--no-color".to_string(),
        "--no-warnings".to_string(),
        "--no-simulate".to_string(),
        "--progress".to_string(),
        "--continue".to_string(),
        "--windows-filenames".to_string(),
        "--ffmpeg-location".to_string(),
        ffmpeg_location,
        "--progress-template".to_string(),
        DOWNLOAD_PROGRESS_TEMPLATE.to_string(),
        "--progress-template".to_string(),
        POSTPROCESS_PROGRESS_TEMPLATE.to_string(),
        "--print".to_string(),
        FINAL_PATH_PRINT_TEMPLATE.to_string(),
        "-o".to_string(),
        full_output_template,
    ];

    if request.is_playlist {
        args.push("--yes-playlist".to_string());
    } else {
        args.push("--no-playlist".to_string());
    }

    match &request.format {
        DownloadFormat::Video { quality } => {
            let selector = match quality {
                VideoQualityTarget::Best(_) => {
                    "bestvideo[ext=mp4]+bestaudio[ext=m4a]/bestvideo+bestaudio/best".to_string()
                }
                VideoQualityTarget::Height(h) => {
                    if !ALLOWED_HEIGHTS.contains(h) {
                        return Err(AppError::InvalidInput(format!(
                            "Resolución {h}p no admitida."
                        )));
                    }
                    format!(
                        "bestvideo[height<={h}][ext=mp4]+bestaudio[ext=m4a]/bestvideo[height<={h}]+bestaudio/best[height<={h}]/best"
                    )
                }
            };
            args.push("-f".to_string());
            args.push(selector);
            args.push("--merge-output-format".to_string());
            args.push("mp4".to_string());
        }
        DownloadFormat::Audio { format } => {
            args.push("-f".to_string());
            args.push("bestaudio/best".to_string());
            args.push("-x".to_string());
            args.push("--audio-format".to_string());
            args.push(format.as_yt_dlp_format().to_string());
            args.push("--audio-quality".to_string());
            args.push("0".to_string());
        }
    }

    if request.download_subtitles {
        if let Some(lang) = request.subtitle_lang.as_deref() {
            let safe_lang = validate_subtitle_lang(lang)?;
            args.push("--write-subs".to_string());
            args.push("--write-auto-subs".to_string());
            args.push("--sub-langs".to_string());
            args.push(safe_lang);
            args.push("--convert-subs".to_string());
            args.push("srt".to_string());
        }
    }

    if let Some(rate) = request
        .rate_limit
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let safe_rate = validate_rate_limit(rate)?;
        args.push("--limit-rate".to_string());
        args.push(safe_rate);
    }

    args.push("--".to_string());
    args.push(normalized_url);

    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::download::{AudioTarget, BestMarker};
    use std::path::PathBuf;

    fn sample_request(format: DownloadFormat) -> DownloadRequest {
        DownloadRequest {
            url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
            title: "Me at the zoo".to_string(),
            thumbnail: None,
            format,
            output_dir: r"C:\Users\test\Downloads".to_string(),
            custom_filename: Some("Mi:Video*Prueba".to_string()),
            download_subtitles: false,
            subtitle_lang: None,
            is_playlist: false,
            rate_limit: None,
        }
    }

    #[test]
    fn builds_video_mp4_args_with_sanitized_filename_and_ffmpeg_location() {
        let req = sample_request(DownloadFormat::Video {
            quality: VideoQualityTarget::Height(1080),
        });
        let ffmpeg = PathBuf::from(r"C:\app\binaries\ffmpeg.exe");
        let args = build_yt_dlp_args(&req, &ffmpeg).unwrap();

        assert!(args.contains(&"--no-simulate".to_string()));
        assert!(args.contains(&"--progress".to_string()));
        assert!(args.contains(&"--ffmpeg-location".to_string()));
        assert!(args.contains(&r"C:\app\binaries\ffmpeg.exe".to_string()));
        assert!(args.contains(&"--merge-output-format".to_string()));
        assert!(args.contains(&"mp4".to_string()));
        assert!(args.contains(&r"C:\Users\test\Downloads\Mi Video Prueba.%(ext)s".to_string()));
        assert_eq!(args[args.len() - 2], "--");
        assert_eq!(args[args.len() - 1], "https://www.youtube.com/watch?v=jNQXAC9IVRw");
    }

    #[test]
    fn builds_audio_mp3_args_with_subtitles_and_rate_limit() {
        let mut req = sample_request(DownloadFormat::Audio {
            format: AudioTarget::Mp3,
        });
        req.download_subtitles = true;
        req.subtitle_lang = Some("es".to_string());
        req.rate_limit = Some("2M".to_string());

        let ffmpeg = PathBuf::from(r"C:\app\binaries\ffmpeg.exe");
        let args = build_yt_dlp_args(&req, &ffmpeg).unwrap();

        assert!(args.contains(&"-x".to_string()));
        assert!(args.contains(&"--audio-format".to_string()));
        assert!(args.contains(&"mp3".to_string()));
        assert!(args.contains(&"--sub-langs".to_string()));
        assert!(args.contains(&"es".to_string()));
        assert!(args.contains(&"--limit-rate".to_string()));
        assert!(args.contains(&"2M".to_string()));
    }

    #[test]
    fn rejects_invalid_subtitle_lang_or_rate_limit() {
        let mut req = sample_request(DownloadFormat::Video {
            quality: VideoQualityTarget::Best(BestMarker::Best),
        });
        req.download_subtitles = true;
        req.subtitle_lang = Some("es --exec calc".to_string());
        assert!(build_yt_dlp_args(&req, Path::new("ffmpeg.exe")).is_err());

        req.download_subtitles = false;
        req.rate_limit = Some("2M;rm -rf".to_string());
        assert!(build_yt_dlp_args(&req, Path::new("ffmpeg.exe")).is_err());

        req.rate_limit = None;
        req.format = DownloadFormat::Video {
            quality: VideoQualityTarget::Height(999),
        };
        assert!(build_yt_dlp_args(&req, Path::new("ffmpeg.exe")).is_err());
    }

    #[test]
    fn builds_m4a_wav_opus_and_playlist_arguments() {
        let ffmpeg = PathBuf::from(r"C:\app\binaries\ffmpeg.exe");
        for (target, expected) in [
            (AudioTarget::M4a, "m4a"),
            (AudioTarget::Wav, "wav"),
            (AudioTarget::Opus, "opus"),
        ] {
            let mut req = sample_request(DownloadFormat::Audio { format: target });
            req.is_playlist = true;
            let args = build_yt_dlp_args(&req, &ffmpeg).unwrap();
            assert!(args.contains(&expected.to_string()));
            assert!(args.contains(&"--yes-playlist".to_string()));
        }
    }
}
