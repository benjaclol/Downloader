use std::sync::Arc;

use crate::downloader::queue::DownloadQueue;

pub struct AppState {
    pub queue: Arc<DownloadQueue>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            queue: Arc::new(DownloadQueue::new()),
        }
    }
}
