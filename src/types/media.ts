export interface UrlValidationResult {
  valid: boolean;
  normalizedUrl: string | null;
  error: string | null;
}

export interface VideoQualityOption {
  height: number;
  label: string;
  container: string;
  estimatedSizeBytes: number | null;
  fps: number | null;
}

export interface AudioFormatOption {
  id: "mp3" | "m4a" | "wav" | "opus" | string;
  label: string;
  estimatedSizeBytes: number | null;
}

export interface SubtitleOption {
  code: string;
  name: string;
  isAuto: boolean;
}

export interface PlaylistEntry {
  index: number;
  id: string | null;
  title: string;
  url: string;
  durationSeconds: number | null;
  thumbnail: string | null;
}

export interface MediaInfo {
  url: string;
  title: string;
  platform: string;
  uploader: string | null;
  durationSeconds: number | null;
  thumbnail: string | null;
  isPlaylist: boolean;
  playlistCount: number | null;
  playlistEntries: PlaylistEntry[];
  hasVideo: boolean;
  hasAudio: boolean;
  videoQualities: VideoQualityOption[];
  bestVideoEstimatedSizeBytes: number | null;
  audioFormats: AudioFormatOption[];
  subtitles: SubtitleOption[];
}

export type SelectedFormat =
  | { kind: "video"; quality: "best" | number }
  | { kind: "audio"; format: "mp3" | "m4a" | "wav" | "opus" };
