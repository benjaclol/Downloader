use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::process::Command;
use tokio::time::timeout;
use url::Url;

use crate::engines::health::{check_engine, parse_yt_dlp_version};
use crate::engines::resolver::app_data_dir;
use crate::models::config::{UpdateCheckResult, UpdateResult};
use crate::models::engine::EngineKind;
use crate::models::error::AppError;

const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const USER_AGENT: &str = "Downloader-Windows-App/0.1.0";
const VERIFY_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

fn validate_official_github_url(raw: &str) -> Result<(), AppError> {
    let parsed = Url::parse(raw)
        .map_err(|_| AppError::InvalidUrl("URL de actualización no válida.".to_string()))?;
    if parsed.scheme() != "https" {
        return Err(AppError::InvalidUrl(
            "La actualización debe descargarse únicamente mediante HTTPS.".to_string(),
        ));
    }
    let host = parsed.host_str().unwrap_or("");
    let allowed = host == "github.com"
        || host == "api.github.com"
        || host.ends_with(".githubusercontent.com");
    if !allowed {
        return Err(AppError::InvalidUrl(format!(
            "Origen no autorizado para actualización de yt-dlp: {host}"
        )));
    }
    Ok(())
}

pub fn extract_expected_sha256(sums_content: &str, filename: &str) -> Option<String> {
    for line in sums_content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?;
        if name.eq_ignore_ascii_case(filename)
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> bool {
    compute_sha256_hex(bytes).eq_ignore_ascii_case(expected_hex.trim())
}

pub fn updated_yt_dlp_target_path() -> PathBuf {
    app_data_dir().join("engines").join("yt-dlp.exe")
}

async fn verify_binary_runs(binary_path: &Path) -> Result<String, AppError> {
    let mut cmd = Command::new(binary_path);
    cmd.arg("--version");
    cmd.stdin(std::process::Stdio::null());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = timeout(VERIFY_TIMEOUT, cmd.output())
        .await
        .map_err(|_| {
            AppError::EngineExecution(
                "Tiempo de espera agotado al verificar el nuevo binario de yt-dlp.".to_string(),
            )
        })?
        .map_err(|e| {
            AppError::EngineExecution(format!("No se pudo ejecutar el nuevo yt-dlp.exe: {e}"))
        })?;

    if !output.status.success() {
        return Err(AppError::EngineExecution(
            "El nuevo ejecutable de yt-dlp falló la verificación de arranque.".to_string(),
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_yt_dlp_version(&stdout).ok_or_else(|| {
        AppError::EngineExecution("El nuevo ejecutable no devolvió una versión válida.".to_string())
    })
}

pub fn replace_with_backup_and_verify<F>(
    target_path: &Path,
    new_bytes: &[u8],
    verify_fn: F,
) -> Result<String, AppError>
where
    F: FnOnce(&Path) -> Result<String, AppError>,
{
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let new_path = target_path.with_extension("exe.new");
    let bak_path = target_path.with_extension("exe.bak");

    std::fs::write(&new_path, new_bytes)?;

    let had_previous = target_path.exists();
    if had_previous {
        if bak_path.exists() {
            let _ = std::fs::remove_file(&bak_path);
        }
        std::fs::rename(target_path, &bak_path)?;
    }

    if let Err(err) = std::fs::rename(&new_path, target_path) {
        if had_previous && bak_path.exists() {
            let _ = std::fs::rename(&bak_path, target_path);
        }
        let _ = std::fs::remove_file(&new_path);
        return Err(AppError::Io(err));
    }

    match verify_fn(target_path) {
        Ok(version) => {
            if bak_path.exists() {
                let _ = std::fs::remove_file(&bak_path);
            }
            Ok(version)
        }
        Err(verify_err) => {
            // Rollback automático a la copia de recuperación
            let _ = std::fs::remove_file(target_path);
            if had_previous && bak_path.exists() {
                let _ = std::fs::rename(&bak_path, target_path);
            }
            Err(verify_err)
        }
    }
}

pub async fn check_yt_dlp_update() -> Result<UpdateCheckResult, AppError> {
    let current = check_engine(EngineKind::YtDlp).await;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| AppError::NetworkError(format!("No se pudo inicializar cliente HTTP: {e}")))?;

    let release: GitHubRelease = client
        .get(GITHUB_LATEST_RELEASE_API)
        .send()
        .await
        .map_err(|e| {
            AppError::NetworkError(format!(
                "No se pudo consultar la última versión de yt-dlp: {e}"
            ))
        })?
        .error_for_status()
        .map_err(|e| {
            AppError::NetworkError(format!("GitHub devolvió un error al consultar releases: {e}"))
        })?
        .json()
        .await
        .map_err(|e| AppError::ParseError(format!("Respuesta de GitHub no válida: {e}")))?;

    let exe_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("yt-dlp.exe"))
        .ok_or_else(|| {
            AppError::AnalysisFailed(
                "La release oficial de yt-dlp no contiene yt-dlp.exe.".to_string(),
            )
        })?;

    let sums_asset = release
        .assets
        .iter()
        .find(|a| a.name == "SHA2-256SUMS")
        .ok_or_else(|| {
            AppError::AnalysisFailed(
                "La release oficial de yt-dlp no contiene SHA2-256SUMS para verificación."
                    .to_string(),
            )
        })?;

    validate_official_github_url(&exe_asset.browser_download_url)?;
    validate_official_github_url(&sums_asset.browser_download_url)?;

    let latest_version = release.tag_name.trim().to_string();
    let update_available = match &current.version {
        Some(cur) => cur.trim() != latest_version,
        None => true,
    };

    Ok(UpdateCheckResult {
        current_version: current.version,
        latest_version,
        update_available,
        download_url: exe_asset.browser_download_url.clone(),
        sums_url: sums_asset.browser_download_url.clone(),
        release_url: release.html_url,
    })
}

pub async fn perform_yt_dlp_update() -> Result<UpdateResult, AppError> {
    let check = check_yt_dlp_update().await?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| AppError::NetworkError(format!("No se pudo inicializar cliente HTTP: {e}")))?;

    let sums_text = client
        .get(&check.sums_url)
        .send()
        .await
        .map_err(|e| AppError::NetworkError(format!("No se pudo descargar SHA2-256SUMS: {e}")))?
        .error_for_status()
        .map_err(|e| AppError::NetworkError(format!("Error HTTP al descargar SHA2-256SUMS: {e}")))?
        .text()
        .await
        .map_err(|e| AppError::NetworkError(format!("No se pudo leer SHA2-256SUMS: {e}")))?;

    let expected_hash = extract_expected_sha256(&sums_text, "yt-dlp.exe").ok_or_else(|| {
        AppError::ParseError(
            "No se encontró el hash SHA-256 de yt-dlp.exe en SHA2-256SUMS.".to_string(),
        )
    })?;

    let binary_bytes = client
        .get(&check.download_url)
        .send()
        .await
        .map_err(|e| AppError::NetworkError(format!("No se pudo descargar yt-dlp.exe: {e}")))?
        .error_for_status()
        .map_err(|e| AppError::NetworkError(format!("Error HTTP al descargar yt-dlp.exe: {e}")))?
        .bytes()
        .await
        .map_err(|e| AppError::NetworkError(format!("Error al leer yt-dlp.exe: {e}")))?;

    if !verify_sha256(&binary_bytes, &expected_hash) {
        return Err(AppError::EngineExecution(
            "La verificación de integridad SHA-256 de yt-dlp.exe falló. Actualización cancelada."
                .to_string(),
        ));
    }

    let target_path = updated_yt_dlp_target_path();
    let target_clone = target_path.clone();

    // Sustituimos con copia .bak y verificamos de forma asíncrona
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let new_path = target_path.with_extension("exe.new");
    let bak_path = target_path.with_extension("exe.bak");
    std::fs::write(&new_path, &binary_bytes)?;

    let had_previous = target_path.exists();
    if had_previous {
        if bak_path.exists() {
            let _ = std::fs::remove_file(&bak_path);
        }
        std::fs::rename(&target_path, &bak_path)?;
    }

    if let Err(err) = std::fs::rename(&new_path, &target_path) {
        if had_previous && bak_path.exists() {
            let _ = std::fs::rename(&bak_path, &target_path);
        }
        let _ = std::fs::remove_file(&new_path);
        return Err(AppError::Io(err));
    }

    match verify_binary_runs(&target_clone).await {
        Ok(verified_version) => {
            if bak_path.exists() {
                let _ = std::fs::remove_file(&bak_path);
            }
            Ok(UpdateResult {
                updated: true,
                previous_version: check.current_version,
                new_version: verified_version.clone(),
                installed_path: target_path.to_string_lossy().to_string(),
                message: format!(
                    "yt-dlp actualizado y verificado correctamente (versión {verified_version})."
                ),
            })
        }
        Err(err) => {
            let _ = std::fs::remove_file(&target_path);
            if had_previous && bak_path.exists() {
                let _ = std::fs::rename(&bak_path, &target_path);
            }
            Err(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_verifies_sha256_correctly() {
        let payload = b"yt-dlp-test-binary";
        let hash = compute_sha256_hex(payload);
        let sums = format!(
            "0000000000000000000000000000000000000000000000000000000000000000  yt-dlp_linux\n{hash}  yt-dlp.exe\n"
        );

        let extracted = extract_expected_sha256(&sums, "yt-dlp.exe").unwrap();
        assert_eq!(extracted, hash);
        assert!(verify_sha256(payload, &extracted));
        assert!(!verify_sha256(b"tampered", &extracted));
    }

    #[test]
    fn rolls_back_to_backup_when_verification_fails() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-test-rollback-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let target = tmp.join("yt-dlp.exe");
        std::fs::write(&target, b"old-working-binary").unwrap();

        let res = replace_with_backup_and_verify(&target, b"broken-new-binary", |_| {
            Err(AppError::EngineExecution("fallo simulado".to_string()))
        });
        assert!(res.is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"old-working-binary");
        assert!(!target.with_extension("exe.bak").exists());

        // Ahora verificamos reemplazo exitoso
        let ok_res = replace_with_backup_and_verify(&target, b"good-new-binary", |_| {
            Ok("2026.12.25".to_string())
        })
        .unwrap();
        assert_eq!(ok_res, "2026.12.25");
        assert_eq!(std::fs::read(&target).unwrap(), b"good-new-binary");
        assert!(!target.with_extension("exe.bak").exists());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn rejects_untrusted_update_urls() {
        assert!(validate_official_github_url(
            "https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe"
        )
        .is_ok());
        assert!(validate_official_github_url("http://github.com/yt-dlp/yt-dlp.exe").is_err());
        assert!(validate_official_github_url("https://evil.example.com/yt-dlp.exe").is_err());
    }

    #[tokio::test]
    #[ignore = "requiere acceso a internet para consultar la release oficial de yt-dlp en GitHub"]
    async fn checks_official_github_release_live() {
        let check = check_yt_dlp_update()
            .await
            .expect("la consulta a GitHub Releases debe responder correctamente");
        assert!(!check.latest_version.is_empty());
        assert!(check.download_url.starts_with("https://github.com/yt-dlp/yt-dlp/"));
        assert!(check.sums_url.ends_with("SHA2-256SUMS"));
    }
}
