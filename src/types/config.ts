export type DownloadMode = "simultaneous" | "sequential";

export type ThemePreference = "dark" | "light" | "system";

export interface AppConfig {
  defaultDownloadDir: string;
  defaultVideoQuality: string;
  defaultAudioFormat: string;
  downloadMode: DownloadMode;
  maxConcurrentDownloads: number;
  speedLimit: string | null;
  notificationsEnabled: boolean;
  clipboardDetectionEnabled: boolean;
  theme: ThemePreference;
}

export interface UpdateCheckResult {
  currentVersion: string | null;
  latestVersion: string;
  updateAvailable: boolean;
  downloadUrl: string;
  sumsUrl: string;
  releaseUrl: string;
}

export interface UpdateResult {
  updated: boolean;
  previousVersion: string | null;
  newVersion: string;
  installedPath: string;
  message: string;
}
