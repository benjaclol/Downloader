use std::path::PathBuf;
use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;

use crate::analyzer::metadata::classify_yt_dlp_error;
use crate::downloader::command_builder::build_yt_dlp_args;
use crate::downloader::process_guard::ProcessJobGuard;
use crate::downloader::progress_parser::{parse_yt_dlp_line, ParsedOutputLine};
use crate::engines::resolver::resolve_engine;
use crate::models::download::{DownloadProgress, DownloadRequest};
use crate::models::engine::EngineKind;
use crate::models::error::AppError;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Debug, Clone)]
pub struct DownloadExecutionResult {
    pub final_path: Option<String>,
}

pub fn default_downloads_dir() -> PathBuf {
    if let Ok(user_profile) = std::env::var("USERPROFILE") {
        let downloads = PathBuf::from(user_profile).join("Downloads");
        if downloads.is_dir() {
            return downloads;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub async fn execute_download<F>(
    request: &DownloadRequest,
    mut cancel_rx: watch::Receiver<bool>,
    mut on_progress: F,
) -> Result<DownloadExecutionResult, AppError>
where
    F: FnMut(DownloadProgress) + Send,
{
    let yt_dlp = resolve_engine(EngineKind::YtDlp)
        .ok_or_else(|| AppError::EngineNotFound("yt-dlp.exe".to_string()))?;
    let ffmpeg = resolve_engine(EngineKind::Ffmpeg)
        .ok_or_else(|| AppError::EngineNotFound("ffmpeg.exe".to_string()))?;

    let out_dir = PathBuf::from(request.output_dir.trim());
    if !out_dir.exists() {
        std::fs::create_dir_all(&out_dir)?;
    }

    let args = build_yt_dlp_args(request, &ffmpeg.path)?;

    let mut cmd = Command::new(&yt_dlp.path);
    cmd.args(&args);
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::EngineExecution(format!("No se pudo iniciar yt-dlp: {e}")))?;

    let job_guard = child.id().and_then(ProcessJobGuard::new_for_pid);

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::EngineExecution("No se pudo capturar stdout de yt-dlp.".to_string()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::EngineExecution("No se pudo capturar stderr de yt-dlp.".to_string()))?;

    let stderr_handle = tokio::spawn(async move {
        let mut reader = BufReader::new(stderr).lines();
        let mut collected = String::new();
        while let Ok(Some(line)) = reader.next_line().await {
            if !collected.is_empty() {
                collected.push('\n');
            }
            collected.push_str(&line);
        }
        collected
    });

    let mut stdout_lines = BufReader::new(stdout).lines();
    let mut final_path: Option<String> = None;
    let mut was_cancelled = false;

    loop {
        tokio::select! {
            _ = cancel_rx.changed() => {
                if *cancel_rx.borrow() {
                    was_cancelled = true;
                    if let Some(guard) = &job_guard {
                        guard.terminate_tree();
                    }
                    let _ = child.kill().await;
                    break;
                }
            }
            line_res = stdout_lines.next_line() => {
                match line_res {
                    Ok(Some(line)) => {
                        match parse_yt_dlp_line(&line) {
                            ParsedOutputLine::Progress(progress) => {
                                on_progress(progress);
                            }
                            ParsedOutputLine::PostProcessing => {
                                on_progress(DownloadProgress {
                                    percent: Some(100.0),
                                    speed_bytes_per_sec: None,
                                    downloaded_bytes: None,
                                    total_bytes: None,
                                    eta_seconds: None,
                                    phase: "processing".to_string(),
                                });
                            }
                            ParsedOutputLine::FinalPath(path) => {
                                final_path = Some(path);
                            }
                            ParsedOutputLine::Other => {}
                        }
                    }
                    Ok(None) => break,
                    Err(_) => break,
                }
            }
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::EngineExecution(format!("Error al esperar a yt-dlp: {e}")))?;

    let stderr_text = stderr_handle.await.unwrap_or_default();

    if was_cancelled {
        return Err(AppError::Cancelled);
    }

    if !status.success() {
        let classified = classify_yt_dlp_error(&stderr_text);
        return Err(match classified {
            AppError::AnalysisFailed(msg) => AppError::DownloadFailed(msg),
            other => other,
        });
    }

    Ok(DownloadExecutionResult { final_path })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::download::{AudioTarget, BestMarker, DownloadFormat, VideoQualityTarget};
    use std::path::Path;

    #[tokio::test]
    #[ignore = "requiere acceso a internet para descargar video y audio reales"]
    async fn downloads_real_video_mp4_and_audio_mp3_with_ffmpeg() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-etapa3-live-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // 1. Descarga real de video MP4
        let video_req = DownloadRequest {
            url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
            title: "Me at the zoo".to_string(),
            thumbnail: None,
            format: DownloadFormat::Video {
                quality: VideoQualityTarget::Best(BestMarker::Best),
            },
            output_dir: tmp.to_string_lossy().to_string(),
            custom_filename: Some("prueba_video".to_string()),
            download_subtitles: false,
            subtitle_lang: None,
            is_playlist: false,
            rate_limit: None,
        };

        let (_tx1, rx1) = watch::channel(false);
        let mut saw_progress = false;
        let video_res = execute_download(&video_req, rx1, |p| {
            if p.downloaded_bytes.is_some() || p.percent.is_some() {
                saw_progress = true;
            }
        })
        .await
        .expect("la descarga de video MP4 debe completarse");

        let video_path = video_res
            .final_path
            .expect("debe reportar la ruta final del video");
        assert!(Path::new(&video_path).is_file(), "archivo MP4 no existe: {video_path}");
        assert!(video_path.ends_with(".mp4"), "extension esperada .mp4: {video_path}");
        assert!(std::fs::metadata(&video_path).unwrap().len() > 10_000);
        assert!(saw_progress, "debe emitir progreso real");

        // 2. Descarga y conversion real de audio MP3 con FFmpeg
        let audio_req = DownloadRequest {
            url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
            title: "Me at the zoo".to_string(),
            thumbnail: None,
            format: DownloadFormat::Audio {
                format: AudioTarget::Mp3,
            },
            output_dir: tmp.to_string_lossy().to_string(),
            custom_filename: Some("prueba_audio".to_string()),
            download_subtitles: false,
            subtitle_lang: None,
            is_playlist: false,
            rate_limit: None,
        };

        let (_tx2, rx2) = watch::channel(false);
        let audio_res = execute_download(&audio_req, rx2, |_| {})
            .await
            .expect("la extraccion de audio MP3 con FFmpeg debe completarse");

        let audio_path = audio_res
            .final_path
            .expect("debe reportar la ruta final del audio");
        assert!(Path::new(&audio_path).is_file(), "archivo MP3 no existe: {audio_path}");
        assert!(audio_path.ends_with(".mp3"), "extension esperada .mp3: {audio_path}");
        assert!(std::fs::metadata(&audio_path).unwrap().len() > 5_000);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    #[ignore = "requiere acceso a internet para verificar cancelacion real de proceso"]
    async fn cancels_running_download_cleanly_without_orphans() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-etapa6-cancel-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let req = DownloadRequest {
            url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
            title: "Cancel test".to_string(),
            thumbnail: None,
            format: DownloadFormat::Video {
                quality: VideoQualityTarget::Best(BestMarker::Best),
            },
            output_dir: tmp.to_string_lossy().to_string(),
            custom_filename: Some("cancel_test".to_string()),
            download_subtitles: false,
            subtitle_lang: None,
            is_playlist: false,
            rate_limit: Some("50K".to_string()),
        };

        let (tx, rx) = watch::channel(false);
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(800)).await;
            let _ = tx.send(true);
        });

        let res = execute_download(&req, rx, |_| {}).await;
        assert!(
            matches!(res, Err(AppError::Cancelled)),
            "esperado AppError::Cancelled, obtenido: {res:?}"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
