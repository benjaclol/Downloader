export type AppMode = "installed" | "portable";

export type EngineStatus = "ready" | "missing" | "error";

export interface EngineInfo {
  name: string;
  status: EngineStatus;
  version: string | null;
  path: string | null;
  source: string | null;
  error: string | null;
}

export interface EnginesHealth {
  ytDlp: EngineInfo;
  ffmpeg: EngineInfo;
  appMode: AppMode;
}

export type AppSection = "download" | "downloads" | "settings";
