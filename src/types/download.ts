import type { SelectedFormat } from "./media";

export type DownloadStatus =
  | "pending"
  | "analyzing"
  | "downloading"
  | "processing"
  | "completed"
  | "paused"
  | "cancelled"
  | "error";

export interface DownloadRequest {
  url: string;
  title: string;
  thumbnail: string | null;
  format: SelectedFormat;
  outputDir: string;
  customFilename: string | null;
  downloadSubtitles: boolean;
  subtitleLang: string | null;
  isPlaylist: boolean;
  rateLimit: string | null;
}

export interface DownloadProgress {
  percent: number | null;
  speedBytesPerSec: number | null;
  downloadedBytes: number | null;
  totalBytes: number | null;
  etaSeconds: number | null;
  phase: string;
}

export interface DownloadProgressEvent {
  taskId: string;
  progress: DownloadProgress;
}

export interface DownloadTask {
  id: string;
  url: string;
  title: string;
  thumbnail: string | null;
  formatLabel: string;
  resolutionLabel: string;
  outputDir: string;
  outputPath: string | null;
  status: DownloadStatus;
  progress: DownloadProgress;
  error: string | null;
}
