use std::sync::{Arc, Mutex};

use crate::config::store::load_config;
use crate::downloader::queue::DownloadQueue;
use crate::models::config::{AppConfig, DownloadMode};

pub struct AppState {
    pub queue: Arc<DownloadQueue>,
    pub config: Arc<Mutex<AppConfig>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        let initial_config = load_config();
        let queue = Arc::new(DownloadQueue::new());

        // Aplicar preferencias iniciales de concurrencia al arrancar
        let simultaneous = initial_config.download_mode == DownloadMode::Simultaneous;
        queue.configure_initial_concurrency(simultaneous, initial_config.max_concurrent_downloads);

        Self {
            queue,
            config: Arc::new(Mutex::new(initial_config)),
        }
    }
}
