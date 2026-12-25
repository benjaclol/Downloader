use std::path::{Path, PathBuf};

use crate::models::engine::{AppMode, EngineKind};

const TARGET_TRIPLE: &str = "x86_64-pc-windows-msvc";
const PORTABLE_FLAG_NAME: &str = "portable.flag";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEngine {
    pub path: PathBuf,
    pub source: &'static str,
}

pub fn executable_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
}

pub fn detect_app_mode_from_dir(exe_dir: &Path) -> AppMode {
    if exe_dir.join(PORTABLE_FLAG_NAME).exists() {
        AppMode::Portable
    } else {
        AppMode::Installed
    }
}

pub fn detect_app_mode() -> AppMode {
    executable_dir()
        .map(|dir| detect_app_mode_from_dir(&dir))
        .unwrap_or(AppMode::Installed)
}

pub fn app_data_dir_for(mode: AppMode, exe_dir: Option<&Path>) -> PathBuf {
    match mode {
        AppMode::Portable => exe_dir
            .map(|d| d.join("data"))
            .unwrap_or_else(|| PathBuf::from("data")),
        AppMode::Installed => {
            if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
                if !local_app_data.trim().is_empty() {
                    return PathBuf::from(local_app_data).join("Downloader");
                }
            }
            exe_dir
                .map(|d| d.join("data"))
                .unwrap_or_else(|| PathBuf::from("data"))
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    let exe_dir = executable_dir();
    let mode = exe_dir
        .as_deref()
        .map(detect_app_mode_from_dir)
        .unwrap_or(AppMode::Installed);
    app_data_dir_for(mode, exe_dir.as_deref())
}

pub fn resolve_engine_from_candidates(candidates: &[(PathBuf, &'static str)]) -> Option<ResolvedEngine> {
    for (path, source) in candidates {
        if path.is_file() {
            return Some(ResolvedEngine {
                path: path.clone(),
                source,
            });
        }
    }
    None
}

pub fn resolve_engine(kind: EngineKind) -> Option<ResolvedEngine> {
    let exe_dir = executable_dir();
    let data_dir = app_data_dir();
    let base_name = match kind {
        EngineKind::YtDlp => "yt-dlp",
        EngineKind::Ffmpeg => "ffmpeg",
    };

    let mut candidates: Vec<(PathBuf, &'static str)> = Vec::new();

    if kind == EngineKind::YtDlp {
        candidates.push((
            data_dir.join("engines").join(format!("{base_name}.exe")),
            "updated",
        ));
    }

    if let Some(dir) = &exe_dir {
        candidates.push((dir.join(format!("{base_name}.exe")), "bundled"));
        candidates.push((
            dir.join(format!("{base_name}-{TARGET_TRIPLE}.exe")),
            "bundled",
        ));
    }

    #[cfg(debug_assertions)]
    {
        let dev_binaries = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
        candidates.push((
            dev_binaries.join(format!("{base_name}-{TARGET_TRIPLE}.exe")),
            "dev-sidecar",
        ));
        candidates.push((dev_binaries.join(format!("{base_name}.exe")), "dev-sidecar"));
    }

    resolve_engine_from_candidates(&candidates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn detects_portable_mode_when_flag_exists() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-test-mode-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        assert_eq!(detect_app_mode_from_dir(&tmp), AppMode::Installed);

        fs::write(tmp.join(PORTABLE_FLAG_NAME), "").unwrap();
        assert_eq!(detect_app_mode_from_dir(&tmp), AppMode::Portable);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolves_first_existing_candidate_by_priority() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-test-resolve-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let updated = tmp.join("updated.exe");
        let bundled = tmp.join("bundled.exe");
        fs::write(&bundled, b"bin").unwrap();

        let first = resolve_engine_from_candidates(&[
            (updated.clone(), "updated"),
            (bundled.clone(), "bundled"),
        ])
        .unwrap();
        assert_eq!(first.source, "bundled");
        assert_eq!(first.path, bundled);

        fs::write(&updated, b"new").unwrap();
        let second = resolve_engine_from_candidates(&[
            (updated.clone(), "updated"),
            (bundled.clone(), "bundled"),
        ])
        .unwrap();
        assert_eq!(second.source, "updated");
        assert_eq!(second.path, updated);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn portable_data_dir_is_relative_to_exe_dir() {
        let fake_exe_dir = PathBuf::from(r"E:\PortableApps\Downloader");
        let data_dir = app_data_dir_for(AppMode::Portable, Some(&fake_exe_dir));
        assert_eq!(data_dir, PathBuf::from(r"E:\PortableApps\Downloader\data"));
    }
}
