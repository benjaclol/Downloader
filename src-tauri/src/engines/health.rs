use std::path::Path;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

use crate::engines::resolver::{detect_app_mode, resolve_engine};
use crate::models::engine::{EngineInfo, EngineKind, EngineStatus, EnginesHealth};

const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

pub fn parse_yt_dlp_version(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(ToOwned::to_owned)
}

pub fn parse_ffmpeg_version(stdout: &str) -> Option<String> {
    let first_line = stdout.lines().map(str::trim).find(|l| !l.is_empty())?;
    let mut parts = first_line.split_whitespace();
    match (parts.next(), parts.next(), parts.next()) {
        (Some("ffmpeg"), Some("version"), Some(ver)) => Some(ver.to_owned()),
        _ => Some(first_line.to_owned()),
    }
}

async fn run_version_command(binary_path: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(binary_path);
    cmd.args(args);
    cmd.stdin(std::process::Stdio::null());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = timeout(CHECK_TIMEOUT, cmd.output())
        .await
        .map_err(|_| "Tiempo de espera agotado al comprobar el motor.".to_string())?
        .map_err(|e| format!("No se pudo ejecutar el binario: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("El motor terminó con código {}.", output.status)
        } else {
            format!("El motor devolvió un error: {stderr}")
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub async fn check_engine(kind: EngineKind) -> EngineInfo {
    let (name, args): (&str, &[&str]) = match kind {
        EngineKind::YtDlp => ("yt-dlp", &["--version"]),
        EngineKind::Ffmpeg => ("FFmpeg", &["-version"]),
    };

    let Some(resolved) = resolve_engine(kind) else {
        return EngineInfo {
            name: name.to_string(),
            status: EngineStatus::Missing,
            version: None,
            path: None,
            source: None,
            error: Some(format!(
                "No se encontró el ejecutable de {name}. Verifica que los motores sidecar estén instalados."
            )),
        };
    };

    match run_version_command(&resolved.path, args).await {
        Ok(stdout) => {
            let version = match kind {
                EngineKind::YtDlp => parse_yt_dlp_version(&stdout),
                EngineKind::Ffmpeg => parse_ffmpeg_version(&stdout),
            };

            match version {
                Some(ver) => EngineInfo {
                    name: name.to_string(),
                    status: EngineStatus::Ready,
                    version: Some(ver),
                    path: Some(resolved.path.to_string_lossy().to_string()),
                    source: Some(resolved.source.to_string()),
                    error: None,
                },
                None => EngineInfo {
                    name: name.to_string(),
                    status: EngineStatus::Error,
                    version: None,
                    path: Some(resolved.path.to_string_lossy().to_string()),
                    source: Some(resolved.source.to_string()),
                    error: Some(format!("No se pudo leer la versión de {name}.")),
                },
            }
        }
        Err(err) => EngineInfo {
            name: name.to_string(),
            status: EngineStatus::Error,
            version: None,
            path: Some(resolved.path.to_string_lossy().to_string()),
            source: Some(resolved.source.to_string()),
            error: Some(err),
        },
    }
}

pub async fn check_all_engines() -> EnginesHealth {
    let (yt_dlp, ffmpeg) = tokio::join!(
        check_engine(EngineKind::YtDlp),
        check_engine(EngineKind::Ffmpeg)
    );

    EnginesHealth {
        yt_dlp,
        ffmpeg,
        app_mode: detect_app_mode(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_yt_dlp_version_output() {
        assert_eq!(
            parse_yt_dlp_version("2026.03.17\r\n"),
            Some("2026.03.17".to_string())
        );
        assert_eq!(parse_yt_dlp_version("   \n  "), None);
    }

    #[test]
    fn parses_ffmpeg_version_output() {
        let sample = "ffmpeg version 7.1.1-essentials_build-www.gyan.dev Copyright (c) 2000-2025\ncompiled with gcc";
        assert_eq!(
            parse_ffmpeg_version(sample),
            Some("7.1.1-essentials_build-www.gyan.dev".to_string())
        );
    }

    #[tokio::test]
    async fn verifies_real_sidecars_are_ready() {
        let health = check_all_engines().await;
        assert_eq!(
            health.yt_dlp.status,
            EngineStatus::Ready,
            "yt-dlp fallo: {:?}",
            health.yt_dlp.error
        );
        assert!(health.yt_dlp.version.is_some());

        assert_eq!(
            health.ffmpeg.status,
            EngineStatus::Ready,
            "ffmpeg fallo: {:?}",
            health.ffmpeg.error
        );
        assert!(health.ffmpeg.version.is_some());
    }
}
