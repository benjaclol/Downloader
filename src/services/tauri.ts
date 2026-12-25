import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppConfig,
  UpdateCheckResult,
  UpdateResult,
} from "../types/config";
import type {
  DownloadProgressEvent,
  DownloadRequest,
  DownloadTask,
} from "../types/download";
import type { AppMode, EnginesHealth } from "../types/engine";
import type { MediaInfo, UrlValidationResult } from "../types/media";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function checkEngines(): Promise<EnginesHealth> {
  return invoke<EnginesHealth>("check_engines");
}

export async function getAppMode(): Promise<AppMode> {
  return invoke<AppMode>("get_app_mode");
}

export async function checkYtDlpUpdate(): Promise<UpdateCheckResult> {
  return invoke<UpdateCheckResult>("check_ytdlp_update");
}

export async function updateYtDlp(): Promise<UpdateResult> {
  return invoke<UpdateResult>("update_ytdlp");
}

export async function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>("get_config");
}

export async function saveConfig(config: AppConfig): Promise<AppConfig> {
  return invoke<AppConfig>("save_config", { config });
}

export async function validateUrl(url: string): Promise<UrlValidationResult> {
  return invoke<UrlValidationResult>("validate_url", { url });
}

export async function analyzeUrl(url: string): Promise<MediaInfo> {
  return invoke<MediaInfo>("analyze_url", { url });
}

export async function getDefaultDownloadDir(): Promise<string> {
  return invoke<string>("get_default_download_dir");
}

export async function pickDownloadFolder(): Promise<string | null> {
  return invoke<string | null>("pick_download_folder");
}

export async function openDownloadFolder(path: string): Promise<void> {
  return invoke<void>("open_download_folder", { path });
}

export async function enqueueDownload(
  request: DownloadRequest
): Promise<DownloadTask> {
  return invoke<DownloadTask>("enqueue_download", { request });
}

export async function getDownloads(): Promise<DownloadTask[]> {
  return invoke<DownloadTask[]>("get_downloads");
}

export async function pauseDownload(taskId: string): Promise<void> {
  return invoke<void>("pause_download", { taskId });
}

export async function resumeDownload(taskId: string): Promise<void> {
  return invoke<void>("resume_download", { taskId });
}

export async function cancelDownload(taskId: string): Promise<void> {
  return invoke<void>("cancel_download", { taskId });
}

export async function retryDownload(taskId: string): Promise<void> {
  return invoke<void>("retry_download", { taskId });
}

export async function removeDownload(taskId: string): Promise<void> {
  return invoke<void>("remove_download", { taskId });
}

export async function setQueueConcurrency(
  simultaneous: boolean,
  maxConcurrent: number
): Promise<void> {
  return invoke<void>("set_queue_concurrency", { simultaneous, maxConcurrent });
}

export async function listenDownloadProgress(
  handler: (event: DownloadProgressEvent) => void
): Promise<UnlistenFn> {
  return listen<DownloadProgressEvent>("download://progress", (event) => {
    handler(event.payload);
  });
}

export async function listenDownloadUpdated(
  handler: (task: DownloadTask) => void
): Promise<UnlistenFn> {
  return listen<DownloadTask>("download://updated", (event) => {
    handler(event.payload);
  });
}

export async function listenDownloadRemoved(
  handler: (taskId: string) => void
): Promise<UnlistenFn> {
  return listen<string>("download://removed", (event) => {
    handler(event.payload);
  });
}

export function formatEngineSource(source: string | null): string {
  switch (source) {
    case "updated":
      return "Actualizado localmente";
    case "bundled":
      return "Incluido en la aplicación";
    case "dev-sidecar":
      return "Sidecar de desarrollo";
    default:
      return "No disponible";
  }
}

export function formatDuration(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) {
    return "No disponible";
  }
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;

  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }
  return `${minutes}:${String(secs).padStart(2, "0")}`;
}

export function formatBytes(bytes: number | null): string {
  if (bytes === null || !Number.isFinite(bytes) || bytes <= 0) {
    return "No disponible";
  }
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unitIdx = 0;
  while (value >= 1024 && unitIdx < units.length - 1) {
    value /= 1024;
    unitIdx += 1;
  }
  return `${value.toFixed(unitIdx === 0 ? 0 : 1)} ${units[unitIdx]}`;
}

export function formatSpeed(bytesPerSec: number | null): string {
  if (
    bytesPerSec === null ||
    !Number.isFinite(bytesPerSec) ||
    bytesPerSec <= 0
  ) {
    return "No disponible";
  }
  return `${formatBytes(bytesPerSec)}/s`;
}

export function isLikelyHttpUrl(raw: string): boolean {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.startsWith("-")) return false;
  try {
    const parsed = new URL(trimmed);
    return (
      (parsed.protocol === "http:" || parsed.protocol === "https:") &&
      (parsed.hostname.includes(".") || parsed.hostname === "localhost")
    );
  } catch {
    return false;
  }
}
