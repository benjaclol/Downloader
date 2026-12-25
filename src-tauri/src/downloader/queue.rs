use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tokio::sync::watch;
use uuid::Uuid;

use crate::downloader::runner::execute_download;
use crate::models::download::{
    DownloadProgress, DownloadProgressEvent, DownloadRequest, DownloadStatus, DownloadTask,
};
use crate::models::error::AppError;
use crate::validation::filename::sanitize_windows_filename;
use crate::validation::url::validate_and_normalize_url;

fn spawn_background<F>(future: F)
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        handle.spawn(future);
    } else {
        tauri::async_runtime::spawn(future);
    }
}

pub const DEFAULT_MAX_CONCURRENT: usize = 3;
pub const MAX_ALLOWED_CONCURRENT: usize = 10;

pub trait QueueEventEmitter: Send + Sync + 'static {
    fn emit_updated(&self, task: &DownloadTask);
    fn emit_progress(&self, event: &DownloadProgressEvent);
    fn emit_removed(&self, task_id: &str);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StopIntent {
    None,
    Pause,
    Cancel,
}

struct ManagedTask {
    task: DownloadTask,
    request: DownloadRequest,
    dedup_key: String,
    cancel_tx: Option<watch::Sender<bool>>,
    stop_intent: StopIntent,
}

struct QueueInner {
    tasks: Vec<ManagedTask>,
    index_by_id: HashMap<String, usize>,
    simultaneous: bool,
    max_concurrent: usize,
}

impl QueueInner {
    fn new() -> Self {
        Self {
            tasks: Vec::new(),
            index_by_id: HashMap::new(),
            simultaneous: true,
            max_concurrent: DEFAULT_MAX_CONCURRENT,
        }
    }

    fn effective_limit(&self) -> usize {
        if self.simultaneous {
            self.max_concurrent.clamp(1, MAX_ALLOWED_CONCURRENT)
        } else {
            1
        }
    }

    fn active_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|m| {
                matches!(
                    m.task.status,
                    DownloadStatus::Downloading | DownloadStatus::Processing
                )
            })
            .count()
    }

    fn rebuild_index(&mut self) {
        self.index_by_id.clear();
        for (idx, item) in self.tasks.iter().enumerate() {
            self.index_by_id.insert(item.task.id.clone(), idx);
        }
    }
}

pub struct DownloadQueue {
    inner: Arc<Mutex<QueueInner>>,
}

impl Default for DownloadQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl DownloadQueue {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(QueueInner::new())),
        }
    }

    fn build_dedup_key(normalized_url: &str, request: &DownloadRequest) -> String {
        format!(
            "{}|{}|{}|{}",
            normalized_url,
            request.format.format_label(),
            request.format.resolution_label(),
            request.is_playlist
        )
    }

    pub fn list_tasks(&self) -> Vec<DownloadTask> {
        let guard = self.inner.lock().unwrap();
        guard.tasks.iter().map(|m| m.task.clone()).collect()
    }

    pub fn configure_initial_concurrency(&self, simultaneous: bool, max_concurrent: usize) {
        let mut guard = self.inner.lock().unwrap();
        guard.simultaneous = simultaneous;
        guard.max_concurrent = max_concurrent.clamp(1, MAX_ALLOWED_CONCURRENT);
    }

    pub fn set_concurrency(
        &self,
        simultaneous: bool,
        max_concurrent: usize,
        emitter: Arc<dyn QueueEventEmitter>,
    ) {
        {
            let mut guard = self.inner.lock().unwrap();
            guard.simultaneous = simultaneous;
            guard.max_concurrent = max_concurrent.clamp(1, MAX_ALLOWED_CONCURRENT);
        }
        self.schedule_next(emitter);
    }

    pub fn enqueue(
        &self,
        mut request: DownloadRequest,
        emitter: Arc<dyn QueueEventEmitter>,
    ) -> Result<DownloadTask, AppError> {
        let normalized_url = validate_and_normalize_url(&request.url)?;
        if request.output_dir.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "Debes seleccionar una carpeta de destino válida.".to_string(),
            ));
        }
        request.url = normalized_url.clone();

        let dedup_key = Self::build_dedup_key(&normalized_url, &request);

        let task = {
            let mut guard = self.inner.lock().unwrap();

            let duplicate_exists = guard.tasks.iter().any(|m| {
                m.dedup_key == dedup_key
                    && matches!(
                        m.task.status,
                        DownloadStatus::Pending
                            | DownloadStatus::Analyzing
                            | DownloadStatus::Downloading
                            | DownloadStatus::Processing
                            | DownloadStatus::Paused
                    )
            });

            if duplicate_exists {
                return Err(AppError::InvalidInput(
                    "Esta descarga ya está en la cola o en progreso durante esta sesión."
                        .to_string(),
                ));
            }

            let id = Uuid::new_v4().to_string();
            let task = DownloadTask {
                id: id.clone(),
                url: normalized_url,
                title: request.title.clone(),
                thumbnail: request.thumbnail.clone(),
                format_label: request.format.format_label(),
                resolution_label: request.format.resolution_label(),
                output_dir: request.output_dir.clone(),
                output_path: None,
                status: DownloadStatus::Pending,
                progress: DownloadProgress {
                    phase: "pending".to_string(),
                    ..Default::default()
                },
                error: None,
            };

            let idx = guard.tasks.len();
            guard.tasks.push(ManagedTask {
                task: task.clone(),
                request,
                dedup_key,
                cancel_tx: None,
                stop_intent: StopIntent::None,
            });
            guard.index_by_id.insert(id, idx);
            task
        };

        emitter.emit_updated(&task);
        self.schedule_next(emitter);
        Ok(task)
    }

    pub fn pause(
        &self,
        task_id: &str,
        emitter: Arc<dyn QueueEventEmitter>,
    ) -> Result<(), AppError> {
        let updated = {
            let mut guard = self.inner.lock().unwrap();
            let Some(&idx) = guard.index_by_id.get(task_id) else {
                return Err(AppError::InvalidInput("Tarea no encontrada.".to_string()));
            };
            let entry = &mut guard.tasks[idx];
            match entry.task.status {
                DownloadStatus::Downloading | DownloadStatus::Processing => {
                    entry.stop_intent = StopIntent::Pause;
                    if let Some(tx) = &entry.cancel_tx {
                        let _ = tx.send(true);
                    }
                    entry.task.status = DownloadStatus::Paused;
                    entry.task.progress.speed_bytes_per_sec = None;
                    entry.task.progress.eta_seconds = None;
                    entry.task.progress.phase = "paused".to_string();
                    Some(entry.task.clone())
                }
                DownloadStatus::Pending => {
                    entry.task.status = DownloadStatus::Paused;
                    entry.task.progress.phase = "paused".to_string();
                    Some(entry.task.clone())
                }
                _ => None,
            }
        };

        if let Some(task) = updated {
            emitter.emit_updated(&task);
            self.schedule_next(emitter);
        }
        Ok(())
    }

    pub fn resume(
        &self,
        task_id: &str,
        emitter: Arc<dyn QueueEventEmitter>,
    ) -> Result<(), AppError> {
        let updated = {
            let mut guard = self.inner.lock().unwrap();
            let Some(&idx) = guard.index_by_id.get(task_id) else {
                return Err(AppError::InvalidInput("Tarea no encontrada.".to_string()));
            };
            let entry = &mut guard.tasks[idx];
            if entry.task.status == DownloadStatus::Paused {
                entry.stop_intent = StopIntent::None;
                entry.task.status = DownloadStatus::Pending;
                entry.task.error = None;
                entry.task.progress.phase = "pending".to_string();
                Some(entry.task.clone())
            } else {
                None
            }
        };

        if let Some(task) = updated {
            emitter.emit_updated(&task);
            self.schedule_next(emitter);
        }
        Ok(())
    }

    pub fn cancel(
        &self,
        task_id: &str,
        emitter: Arc<dyn QueueEventEmitter>,
    ) -> Result<(), AppError> {
        let (updated, cleanup_info) = {
            let mut guard = self.inner.lock().unwrap();
            let Some(&idx) = guard.index_by_id.get(task_id) else {
                return Err(AppError::InvalidInput("Tarea no encontrada.".to_string()));
            };
            let entry = &mut guard.tasks[idx];
            match entry.task.status {
                DownloadStatus::Downloading | DownloadStatus::Processing => {
                    entry.stop_intent = StopIntent::Cancel;
                    if let Some(tx) = &entry.cancel_tx {
                        let _ = tx.send(true);
                    }
                    entry.task.status = DownloadStatus::Cancelled;
                    entry.task.progress.speed_bytes_per_sec = None;
                    entry.task.progress.eta_seconds = None;
                    entry.task.progress.phase = "cancelled".to_string();
                    (Some(entry.task.clone()), None)
                }
                DownloadStatus::Pending | DownloadStatus::Paused => {
                    entry.stop_intent = StopIntent::Cancel;
                    entry.task.status = DownloadStatus::Cancelled;
                    entry.task.progress.phase = "cancelled".to_string();
                    let info = (
                        entry.request.output_dir.clone(),
                        entry
                            .request
                            .custom_filename
                            .clone()
                            .unwrap_or_else(|| entry.request.title.clone()),
                    );
                    (Some(entry.task.clone()), Some(info))
                }
                _ => (None, None),
            }
        };

        if let Some((out_dir, name_hint)) = cleanup_info {
            cleanup_partial_files(Path::new(&out_dir), &name_hint);
        }

        if let Some(task) = updated {
            emitter.emit_updated(&task);
            self.schedule_next(emitter);
        }
        Ok(())
    }

    pub fn retry(
        &self,
        task_id: &str,
        emitter: Arc<dyn QueueEventEmitter>,
    ) -> Result<(), AppError> {
        let updated = {
            let mut guard = self.inner.lock().unwrap();
            let Some(&idx) = guard.index_by_id.get(task_id) else {
                return Err(AppError::InvalidInput("Tarea no encontrada.".to_string()));
            };
            let entry = &mut guard.tasks[idx];
            if matches!(
                entry.task.status,
                DownloadStatus::Error | DownloadStatus::Cancelled
            ) {
                entry.stop_intent = StopIntent::None;
                entry.task.status = DownloadStatus::Pending;
                entry.task.error = None;
                entry.task.output_path = None;
                entry.task.progress = DownloadProgress {
                    phase: "pending".to_string(),
                    ..Default::default()
                };
                Some(entry.task.clone())
            } else {
                None
            }
        };

        if let Some(task) = updated {
            emitter.emit_updated(&task);
            self.schedule_next(emitter);
        }
        Ok(())
    }

    pub fn remove(
        &self,
        task_id: &str,
        emitter: Arc<dyn QueueEventEmitter>,
    ) -> Result<(), AppError> {
        let removed = {
            let mut guard = self.inner.lock().unwrap();
            let Some(&idx) = guard.index_by_id.get(task_id) else {
                return Err(AppError::InvalidInput("Tarea no encontrada.".to_string()));
            };

            let entry = &mut guard.tasks[idx];
            if let Some(tx) = entry.cancel_tx.take() {
                entry.stop_intent = StopIntent::Cancel;
                let _ = tx.send(true);
            }

            guard.tasks.remove(idx);
            guard.rebuild_index();
            true
        };

        if removed {
            emitter.emit_removed(task_id);
            self.schedule_next(emitter);
        }
        Ok(())
    }

    pub fn cancel_all_on_exit(&self) {
        let mut guard = self.inner.lock().unwrap();
        for entry in &mut guard.tasks {
            entry.stop_intent = StopIntent::Cancel;
            if let Some(tx) = &entry.cancel_tx {
                let _ = tx.send(true);
            }
        }
    }

    pub fn schedule_next(&self, emitter: Arc<dyn QueueEventEmitter>) {
        let to_spawn: Vec<(String, DownloadRequest, watch::Receiver<bool>, DownloadTask)> = {
            let mut guard = self.inner.lock().unwrap();
            let limit = guard.effective_limit();
            let mut active = guard.active_count();
            let mut spawned = Vec::new();

            for entry in &mut guard.tasks {
                if active >= limit {
                    break;
                }
                if entry.task.status == DownloadStatus::Pending {
                    let (tx, rx) = watch::channel(false);
                    entry.cancel_tx = Some(tx);
                    entry.stop_intent = StopIntent::None;
                    entry.task.status = DownloadStatus::Downloading;
                    entry.task.error = None;
                    entry.task.progress.phase = "downloading".to_string();
                    active += 1;
                    spawned.push((
                        entry.task.id.clone(),
                        entry.request.clone(),
                        rx,
                        entry.task.clone(),
                    ));
                }
            }
            spawned
        };

        for (task_id, request, cancel_rx, started_task) in to_spawn {
            emitter.emit_updated(&started_task);

            let inner_ref = Arc::clone(&self.inner);
            let emitter_ref = Arc::clone(&emitter);
            let queue_clone = DownloadQueue {
                inner: Arc::clone(&self.inner),
            };

            spawn_background(async move {
                let progress_inner = Arc::clone(&inner_ref);
                let progress_emitter = Arc::clone(&emitter_ref);
                let progress_task_id = task_id.clone();

                let exec_result = execute_download(&request, cancel_rx, move |progress| {
                    let status_changed = {
                        let mut guard = progress_inner.lock().unwrap();
                        if let Some(&idx) = guard.index_by_id.get(&progress_task_id) {
                            let entry = &mut guard.tasks[idx];
                            if entry.stop_intent == StopIntent::None {
                                entry.task.progress = progress.clone();
                                if progress.phase == "processing"
                                    && entry.task.status != DownloadStatus::Processing
                                {
                                    entry.task.status = DownloadStatus::Processing;
                                    Some(entry.task.clone())
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    };

                    if let Some(task_snapshot) = status_changed {
                        progress_emitter.emit_updated(&task_snapshot);
                    }

                    progress_emitter.emit_progress(&DownloadProgressEvent {
                        task_id: progress_task_id.clone(),
                        progress,
                    });
                })
                .await;

                let (final_snapshot, should_cleanup) = {
                    let mut guard = inner_ref.lock().unwrap();
                    if let Some(&idx) = guard.index_by_id.get(&task_id) {
                        let entry = &mut guard.tasks[idx];
                        entry.cancel_tx = None;
                        let intent = entry.stop_intent;
                        entry.stop_intent = StopIntent::None;

                        match exec_result {
                            Ok(res) => {
                                entry.task.status = DownloadStatus::Completed;
                                entry.task.output_path = res.final_path;
                                entry.task.progress.percent = Some(100.0);
                                entry.task.progress.speed_bytes_per_sec = None;
                                entry.task.progress.eta_seconds = Some(0);
                                entry.task.progress.phase = "completed".to_string();
                                entry.task.error = None;
                                (Some(entry.task.clone()), false)
                            }
                            Err(AppError::Cancelled) => match intent {
                                StopIntent::Pause => {
                                    entry.task.status = DownloadStatus::Paused;
                                    entry.task.progress.speed_bytes_per_sec = None;
                                    entry.task.progress.eta_seconds = None;
                                    entry.task.progress.phase = "paused".to_string();
                                    (Some(entry.task.clone()), false)
                                }
                                _ => {
                                    entry.task.status = DownloadStatus::Cancelled;
                                    entry.task.progress.speed_bytes_per_sec = None;
                                    entry.task.progress.eta_seconds = None;
                                    entry.task.progress.phase = "cancelled".to_string();
                                    (Some(entry.task.clone()), true)
                                }
                            },
                            Err(err) => {
                                entry.task.status = DownloadStatus::Error;
                                entry.task.progress.speed_bytes_per_sec = None;
                                entry.task.progress.eta_seconds = None;
                                entry.task.progress.phase = "error".to_string();
                                entry.task.error = Some(err.to_string());
                                (Some(entry.task.clone()), false)
                            }
                        }
                    } else {
                        (None, false)
                    }
                };

                if should_cleanup {
                    let name_hint = request
                        .custom_filename
                        .clone()
                        .unwrap_or_else(|| request.title.clone());
                    cleanup_partial_files(Path::new(&request.output_dir), &name_hint);
                }

                if let Some(snapshot) = final_snapshot {
                    emitter_ref.emit_updated(&snapshot);
                }

                queue_clone.schedule_next(emitter_ref);
            });
        }
    }
}

pub fn cleanup_partial_files(output_dir: &Path, name_hint: &str) {
    let safe_prefix = sanitize_windows_filename(name_hint).to_ascii_lowercase();
    if safe_prefix.is_empty() {
        return;
    }

    let Ok(entries) = std::fs::read_dir(output_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = fname.to_ascii_lowercase();
        let is_partial = lower.ends_with(".part") || lower.ends_with(".ytdl");
        if is_partial && lower.starts_with(&safe_prefix) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::download::{BestMarker, DownloadFormat, VideoQualityTarget};

    struct NoopEmitter;
    impl QueueEventEmitter for NoopEmitter {
        fn emit_updated(&self, _task: &DownloadTask) {}
        fn emit_progress(&self, _event: &DownloadProgressEvent) {}
        fn emit_removed(&self, _task_id: &str) {}
    }

    fn dummy_request(url: &str, out_dir: &str) -> DownloadRequest {
        DownloadRequest {
            url: url.to_string(),
            title: "Video Prueba".to_string(),
            thumbnail: None,
            format: DownloadFormat::Video {
                quality: VideoQualityTarget::Best(BestMarker::Best),
            },
            output_dir: out_dir.to_string(),
            custom_filename: Some("video_prueba".to_string()),
            download_subtitles: false,
            subtitle_lang: None,
            is_playlist: false,
            rate_limit: None,
        }
    }

    #[test]
    fn cleans_up_only_matching_partial_files() {
        let tmp = std::env::temp_dir().join(format!(
            "downloader-test-partials-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let part1 = tmp.join("video_prueba.f137.mp4.part");
        let ytdl1 = tmp.join("video_prueba.mp4.ytdl");
        let completed = tmp.join("video_prueba.mp4");
        let other_part = tmp.join("otro_video.mp4.part");

        std::fs::write(&part1, b"partial").unwrap();
        std::fs::write(&ytdl1, b"meta").unwrap();
        std::fs::write(&completed, b"done").unwrap();
        std::fs::write(&other_part, b"other").unwrap();

        cleanup_partial_files(&tmp, "video_prueba");

        assert!(!part1.exists());
        assert!(!ytdl1.exists());
        assert!(completed.exists());
        assert!(other_part.exists());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn enforces_default_concurrency_and_sequential_mode() {
        let queue = DownloadQueue::new();
        {
            let guard = queue.inner.lock().unwrap();
            assert_eq!(guard.effective_limit(), DEFAULT_MAX_CONCURRENT);
        }
        let emitter = Arc::new(NoopEmitter);
        queue.set_concurrency(false, 5, Arc::clone(&emitter) as Arc<dyn QueueEventEmitter>);
        {
            let guard = queue.inner.lock().unwrap();
            assert_eq!(guard.effective_limit(), 1);
        }
        queue.set_concurrency(true, 4, emitter);
        {
            let guard = queue.inner.lock().unwrap();
            assert_eq!(guard.effective_limit(), 4);
        }
    }

    #[tokio::test]
    async fn prevents_duplicate_active_or_paused_downloads_in_same_session() {
        let queue = DownloadQueue::new();
        let emitter: Arc<dyn QueueEventEmitter> = Arc::new(NoopEmitter);

        // Insertamos directamente una tarea pausada para verificar deduplicación sin lanzar red
        let req = dummy_request("https://www.youtube.com/watch?v=jNQXAC9IVRw", r"C:\Temp");
        let dedup_key = DownloadQueue::build_dedup_key(&req.url, &req);
        {
            let mut guard = queue.inner.lock().unwrap();
            let task = DownloadTask {
                id: "task-1".to_string(),
                url: req.url.clone(),
                title: req.title.clone(),
                thumbnail: None,
                format_label: "MP4".to_string(),
                resolution_label: "Mejor calidad".to_string(),
                output_dir: req.output_dir.clone(),
                output_path: None,
                status: DownloadStatus::Paused,
                progress: DownloadProgress::default(),
                error: None,
            };
            guard.tasks.push(ManagedTask {
                task,
                request: req.clone(),
                dedup_key,
                cancel_tx: None,
                stop_intent: StopIntent::None,
            });
            guard.rebuild_index();
        }

        let dup = queue.enqueue(req, Arc::clone(&emitter));
        assert!(dup.is_err());

        // Cancelar y luego eliminar la tarea
        queue.cancel("task-1", Arc::clone(&emitter)).unwrap();
        assert_eq!(queue.list_tasks()[0].status, DownloadStatus::Cancelled);

        queue.remove("task-1", emitter).unwrap();
        assert!(queue.list_tasks().is_empty());
    }

    #[tokio::test]
    async fn cancel_all_on_exit_signals_every_active_task() {
        let queue = DownloadQueue::new();
        let (tx1, rx1) = watch::channel(false);
        let (tx2, rx2) = watch::channel(false);

        {
            let mut guard = queue.inner.lock().unwrap();
            for (id, tx) in [("t1", tx1), ("t2", tx2)] {
                let req = dummy_request("https://www.youtube.com/watch?v=jNQXAC9IVRw", r"C:\Temp");
                guard.tasks.push(ManagedTask {
                    task: DownloadTask {
                        id: id.to_string(),
                        url: req.url.clone(),
                        title: req.title.clone(),
                        thumbnail: None,
                        format_label: "MP4".to_string(),
                        resolution_label: "Mejor calidad".to_string(),
                        output_dir: req.output_dir.clone(),
                        output_path: None,
                        status: DownloadStatus::Downloading,
                        progress: DownloadProgress::default(),
                        error: None,
                    },
                    request: req,
                    dedup_key: id.to_string(),
                    cancel_tx: Some(tx),
                    stop_intent: StopIntent::None,
                });
            }
            guard.rebuild_index();
        }

        queue.cancel_all_on_exit();
        assert!(*rx1.borrow());
        assert!(*rx2.borrow());
    }

    #[test]
    fn enqueue_from_non_tokio_thread_does_not_panic() {
        let queue = DownloadQueue::new();
        let emitter: Arc<dyn QueueEventEmitter> = Arc::new(NoopEmitter);
        let req = dummy_request("https://www.youtube.com/watch?v=jNQXAC9IVRw", r"C:\Temp");

        let task = queue
            .enqueue(req, Arc::clone(&emitter))
            .expect("encolar desde un hilo sin runtime Tokio no debe fallar ni hacer panic");

        // Cancelamos inmediatamente para no dejar tarea activa
        let _ = queue.cancel(&task.id, emitter);
        queue.cancel_all_on_exit();
    }
}
