use std::path::Path;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use crate::downloader::queue::QueueEventEmitter;
use crate::downloader::runner::default_downloads_dir;
use crate::models::download::{DownloadProgressEvent, DownloadRequest, DownloadTask};
use crate::models::error::AppError;
use crate::state::AppState;

struct TauriQueueEmitter {
    app: AppHandle,
}

impl QueueEventEmitter for TauriQueueEmitter {
    fn emit_updated(&self, task: &DownloadTask) {
        let _ = self.app.emit("download://updated", task);
    }

    fn emit_progress(&self, event: &DownloadProgressEvent) {
        let _ = self.app.emit("download://progress", event);
    }

    fn emit_removed(&self, task_id: &str) {
        let _ = self.app.emit("download://removed", task_id);
    }
}

fn make_emitter(app: AppHandle) -> Arc<dyn QueueEventEmitter> {
    Arc::new(TauriQueueEmitter { app })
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
pub fn enqueue_download(
    app: AppHandle,
    state: State<'_, AppState>,
    request: DownloadRequest,
) -> Result<DownloadTask, AppError> {
    state.queue.enqueue(request, make_emitter(app))
}

#[tauri::command]
pub fn get_downloads(state: State<'_, AppState>) -> Vec<DownloadTask> {
    state.queue.list_tasks()
}

#[tauri::command]
pub fn pause_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state.queue.pause(&task_id, make_emitter(app))
}

#[tauri::command]
pub fn resume_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state.queue.resume(&task_id, make_emitter(app))
}

#[tauri::command]
pub fn cancel_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state.queue.cancel(&task_id, make_emitter(app))
}

#[tauri::command]
pub fn retry_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state.queue.retry(&task_id, make_emitter(app))
}

#[tauri::command]
pub fn remove_download(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), AppError> {
    state.queue.remove(&task_id, make_emitter(app))
}

#[tauri::command]
pub fn set_queue_concurrency(
    app: AppHandle,
    state: State<'_, AppState>,
    simultaneous: bool,
    max_concurrent: usize,
) {
    state
        .queue
        .set_concurrency(simultaneous, max_concurrent, make_emitter(app));
}
