use std::path::Path;

use tauri::{AppHandle, Emitter};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::watch;
use uuid::Uuid;

use crate::downloader::runner::{default_downloads_dir, execute_download};
use crate::models::download::{
    DownloadProgress, DownloadProgressEvent, DownloadRequest, DownloadStatus, DownloadTask,
};
use crate::models::error::AppError;

#[tauri::command]
pub fn get_default_download_dir() -> String {
    default_downloads_dir().to_string_lossy().to_string()
}

#[tauri::command]
pub async fn pick_download_folder(app: AppHandle) -> Result<Option<String>, AppError> {
    let picked = tokio::task::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
        .await
        .map_err(|e| AppError::EngineExecution(format!("No se pudo abrir el selector de carpetas: {e}")))?;

    Ok(picked.map(|fp| fp.to_string()))
}

#[tauri::command]
pub fn open_download_folder(path: String) -> Result<(), AppError> {
    let target = Path::new(path.trim());
    let dir = if target.is_file() {
        target.parent().unwrap_or(target)
    } else {
        target
    };

    if !dir.is_dir() {
        return Err(AppError::InvalidInput(
            "La carpeta de destino no existe.".to_string(),
        ));
    }

    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(dir)
            .spawn()?;
    }

    Ok(())
}

#[tauri::command]
pub async fn start_single_download(
    app: AppHandle,
    request: DownloadRequest,
) -> Result<DownloadTask, AppError> {
    let task_id = Uuid::new_v4().to_string();
    let mut task = DownloadTask {
        id: task_id.clone(),
        url: request.url.clone(),
        title: request.title.clone(),
        thumbnail: request.thumbnail.clone(),
        format_label: request.format.format_label(),
        resolution_label: request.format.resolution_label(),
        output_dir: request.output_dir.clone(),
        output_path: None,
        status: DownloadStatus::Downloading,
        progress: DownloadProgress {
            phase: "downloading".to_string(),
            ..Default::default()
        },
        error: None,
    };

    let _ = app.emit("download://updated", &task);

    let (_cancel_tx, cancel_rx) = watch::channel(false);
    let app_for_progress = app.clone();
    let task_id_for_progress = task_id.clone();

    let result = execute_download(&request, cancel_rx, move |progress| {
        let _ = app_for_progress.emit(
            "download://progress",
            DownloadProgressEvent {
                task_id: task_id_for_progress.clone(),
                progress,
            },
        );
    })
    .await;

    match result {
        Ok(exec_res) => {
            task.status = DownloadStatus::Completed;
            task.output_path = exec_res.final_path;
            task.progress.percent = Some(100.0);
            task.progress.phase = "completed".to_string();
            let _ = app.emit("download://updated", &task);
            Ok(task)
        }
        Err(err) => {
            task.status = if matches!(err, AppError::Cancelled) {
                DownloadStatus::Cancelled
            } else {
                DownloadStatus::Error
            };
            task.error = Some(err.to_string());
            let _ = app.emit("download://updated", &task);
            Err(err)
        }
    }
}
