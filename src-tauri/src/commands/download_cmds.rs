use std::path::Path;
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

use crate::downloader::queue::QueueEventEmitter;
use crate::downloader::runner::default_downloads_dir;
use crate::models::config::AppConfig;
use crate::models::download::{
    DownloadProgressEvent, DownloadRequest, DownloadStatus, DownloadTask,
};
use crate::models::error::AppError;
use crate::state::AppState;

struct TauriQueueEmitter {
    app: AppHandle,
    config: Arc<Mutex<AppConfig>>,
}

impl QueueEventEmitter for TauriQueueEmitter {
    fn emit_updated(&self, task: &DownloadTask) {
        let _ = self.app.emit("download://updated", task);

        let notifications_enabled = self
            .config
            .lock()
            .map(|c| c.notifications_enabled)
            .unwrap_or(false);

        if notifications_enabled {
            match task.status {
                DownloadStatus::Completed => {
                    let _ = self
                        .app
                        .notification()
                        .builder()
                        .title("Descarga completada")
                        .body(&task.title)
                        .show();
                }
                DownloadStatus::Error => {
                    let _ = self
                        .app
                        .notification()
                        .builder()
                        .title("Error en la descarga")
                        .body(&task.title)
                        .show();
                }
                _ => {}
            }
        }
    }

    fn emit_progress(&self, event: &DownloadProgressEvent) {
        let _ = self.app.emit("download://progress", event);
    }

    fn emit_removed(&self, task_id: &str) {
        let _ = self.app.emit("download://removed", task_id);
    }
}

pub fn make_emitter(
    app: AppHandle,
    config: Arc<Mutex<AppConfig>>,
) -> Arc<dyn QueueEventEmitter> {
    Arc::new(TauriQueueEmitter { app, config })
}

#[tauri::command]
pub fn get_default_download_dir() -> String {
    default_downloads_dir().to_string_lossy().to_string()
}

#[tauri::command]
pub async fn pick_download_folder(app: AppHandle) -> Result<Option<String>, AppError> {
    let picked = tokio::task::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
        .await
        .map_err(|e| {
            AppError::EngineExecution(format!("No se pudo abrir el selector de carpetas: {e}"))
        })?;

    Ok(picked.map(|fp| fp.to_string()))
}

#[tauri::command]
pub fn open_download_folder(path: String) -> Result<(), AppError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput(
            "Ruta de carpeta vacía.".to_string(),
        ));
    }

    let target = Path::new(trimmed);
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

    let canonical = std::fs::canonicalize(dir)?;
    let display_path = canonical.to_string_lossy();
    let explorer_arg = display_path
        .strip_prefix(r"\\?\")
        .unwrap_or(&display_path);

    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(explorer_arg)
            .spawn()?;
    }

    Ok(())
}

#[tauri::command]
pub async fn enqueue_download(
    app: AppHandle,
    state: State<'_, AppState>,
    mut request: DownloadRequest,
) -> Result<DownloadTask, AppError> {
    if request.rate_limit.is_none() {
        request.rate_limit = state.config.lock().unwrap().speed_limit.clone();
    }
    state
        .queue
        .enqueue(request, make_emitter(app, state.config.clone()))
}

#[tauri::command]
pub fn get_downloads(state: State<'_, AppState>) -> Vec<DownloadTask> {
    state.queue.list_tasks()
}

#[tauri::command]
pub async fn pause_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state
        .queue
        .pause(&task_id, make_emitter(app, state.config.clone()))
}

#[tauri::command]
pub async fn resume_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state
        .queue
        .resume(&task_id, make_emitter(app, state.config.clone()))
}

#[tauri::command]
pub async fn cancel_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state
        .queue
        .cancel(&task_id, make_emitter(app, state.config.clone()))
}

#[tauri::command]
pub async fn retry_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state
        .queue
        .retry(&task_id, make_emitter(app, state.config.clone()))
}

#[tauri::command]
pub async fn remove_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state
        .queue
        .remove(&task_id, make_emitter(app, state.config.clone()))
}

#[tauri::command]
pub async fn set_queue_concurrency(
    app: AppHandle,
    state: State<'_, AppState>,
    simultaneous: bool,
    max_concurrent: usize,
) -> Result<(), AppError> {
    state.queue.set_concurrency(
        simultaneous,
        max_concurrent,
        make_emitter(app, state.config.clone()),
    );
    Ok(())
}
