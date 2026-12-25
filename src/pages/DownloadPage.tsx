import { useEffect, useMemo, useState } from "react";
import { CheckCircle2, Download, FolderOpen, Loader2 } from "lucide-react";
import { ExtraOptions } from "../components/download/ExtraOptions";
import { FormatSelector } from "../components/download/FormatSelector";
import { MediaPreviewCard } from "../components/download/MediaPreviewCard";
import { UrlInputBar } from "../components/download/UrlInputBar";
import {
  analyzeUrl,
  formatBytes,
  formatDuration,
  formatSpeed,
  getDefaultDownloadDir,
  isLikelyHttpUrl,
  isTauriRuntime,
  listenDownloadProgress,
  listenDownloadUpdated,
  openDownloadFolder,
  pickDownloadFolder,
  startSingleDownload,
  validateUrl,
} from "../services/tauri";
import type { DownloadProgress, DownloadTask } from "../types/download";
import type { MediaInfo, SelectedFormat } from "../types/media";

export function DownloadPage() {
  const [url, setUrl] = useState("");
  const [analyzing, setAnalyzing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [media, setMedia] = useState<MediaInfo | null>(null);
  const [selectedFormat, setSelectedFormat] = useState<SelectedFormat>({
    kind: "video",
    quality: "best",
  });
  const [outputDir, setOutputDir] = useState("");
  const [customFilename, setCustomFilename] = useState("");
  const [downloadSubtitles, setDownloadSubtitles] = useState(false);
  const [selectedSubtitleLang, setSelectedSubtitleLang] = useState("");

  const [downloading, setDownloading] = useState(false);
  const [activeTask, setActiveTask] = useState<DownloadTask | null>(null);
  const [liveProgress, setLiveProgress] = useState<DownloadProgress | null>(null);
  const [downloadError, setDownloadError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    void getDefaultDownloadDir()
      .then((dir) => setOutputDir(dir))
      .catch(() => {});

    let unlistenProgress: (() => void) | undefined;
    let unlistenUpdated: (() => void) | undefined;

    void listenDownloadProgress((evt) => {
      setLiveProgress(evt.progress);
    }).then((fn) => {
      unlistenProgress = fn;
    });

    void listenDownloadUpdated((task) => {
      setActiveTask(task);
    }).then((fn) => {
      unlistenUpdated = fn;
    });

    return () => {
      unlistenProgress?.();
      unlistenUpdated?.();
    };
  }, []);

  const handleAnalyze = async (overrideUrl?: string) => {
    const candidate = (overrideUrl ?? url).trim();
    if (overrideUrl !== undefined) {
      setUrl(overrideUrl);
    }

    if (!candidate) {
      setError("Introduce un enlace antes de analizar.");
      return;
    }

    if (!isLikelyHttpUrl(candidate)) {
      setError(
        "El formato del enlace no es válido. Debe comenzar con http:// o https://."
      );
      return;
    }

    if (!isTauriRuntime()) {
      setError(
        "El análisis de enlaces requiere ejecutarse dentro de la aplicación de escritorio Tauri."
      );
      return;
    }

    setAnalyzing(true);
    setError(null);
    setDownloadError(null);

    try {
      const validation = await validateUrl(candidate);
      if (!validation.valid || !validation.normalizedUrl) {
        setError(validation.error ?? "Enlace no válido.");
        return;
      }

      const info = await analyzeUrl(validation.normalizedUrl);
      setMedia(info);
      setCustomFilename("");
      setDownloadSubtitles(false);
      setSelectedSubtitleLang(info.subtitles[0]?.code ?? "");
      setActiveTask(null);
      setLiveProgress(null);

      if (info.hasVideo) {
        setSelectedFormat({ kind: "video", quality: "best" });
      } else if (info.hasAudio) {
        setSelectedFormat({ kind: "audio", format: "mp3" });
      }
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : "No se pudo analizar el enlace."
      );
    } finally {
      setAnalyzing(false);
    }
  };

  const handleClear = () => {
    setUrl("");
    setError(null);
    setMedia(null);
    setCustomFilename("");
    setDownloadSubtitles(false);
    setSelectedSubtitleLang("");
    setActiveTask(null);
    setLiveProgress(null);
    setDownloadError(null);
  };

  const handlePickFolder = async () => {
    if (!isTauriRuntime()) return;
    try {
      const picked = await pickDownloadFolder();
      if (picked) {
        setOutputDir(picked);
      }
    } catch (err) {
      setDownloadError(
        typeof err === "string"
          ? err
          : "No se pudo abrir el selector de carpetas."
      );
    }
  };

  const handleStartDownload = async () => {
    if (!media || !outputDir.trim() || downloading) return;
    setDownloading(true);
    setDownloadError(null);
    setLiveProgress({
      percent: null,
      speedBytesPerSec: null,
      downloadedBytes: null,
      totalBytes: null,
      etaSeconds: null,
      phase: "downloading",
    });

    try {
      const completed = await startSingleDownload({
        url: media.url,
        title: media.title,
        thumbnail: media.thumbnail,
        format: selectedFormat,
        outputDir: outputDir.trim(),
        customFilename: customFilename.trim() || null,
        downloadSubtitles,
        subtitleLang: downloadSubtitles ? selectedSubtitleLang || null : null,
        isPlaylist: media.isPlaylist,
        rateLimit: null,
      });
      setActiveTask(completed);
    } catch (err) {
      setDownloadError(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : "La descarga falló."
      );
    } finally {
      setDownloading(false);
    }
  };

  const selectedEstimatedSize = useMemo(() => {
    if (!media) return null;
    if (selectedFormat.kind === "video") {
      if (selectedFormat.quality === "best") {
        return media.bestVideoEstimatedSizeBytes;
      }
      return (
        media.videoQualities.find((q) => q.height === selectedFormat.quality)
          ?.estimatedSizeBytes ?? null
      );
    }
    return (
      media.audioFormats.find((a) => a.id === selectedFormat.format)
        ?.estimatedSizeBytes ?? null
    );
  }, [media, selectedFormat]);

  const selectionSummary = useMemo(() => {
    if (selectedFormat.kind === "video") {
      return selectedFormat.quality === "best"
        ? "Video MP4 · Mejor calidad disponible"
        : `Video MP4 · ${selectedFormat.quality}p`;
    }
    return `Solo audio · ${selectedFormat.format.toUpperCase()}`;
  }, [selectedFormat]);

  return (
    <section className="mx-auto flex max-w-4xl flex-col gap-5 pb-6">
      <header>
        <h2 className="text-xl font-semibold tracking-tight text-zinc-100">
          Descargar
        </h2>
        <p className="mt-1 text-sm text-zinc-400">
          Pega o arrastra un enlace compatible con yt-dlp para inspeccionar sus metadatos y descargarlo.
        </p>
      </header>

      <UrlInputBar
        url={url}
        onChangeUrl={(next) => {
          setUrl(next);
          if (error) setError(null);
        }}
        onAnalyze={(target) => void handleAnalyze(target)}
        onClear={handleClear}
        analyzing={analyzing}
        error={error}
      />

      {media && (
        <>
          <MediaPreviewCard
            media={media}
            selectedEstimatedSize={selectedEstimatedSize}
            onInspectPlaylistEntry={(entryUrl) => void handleAnalyze(entryUrl)}
            analyzing={analyzing || downloading}
          />

          <FormatSelector
            media={media}
            selected={selectedFormat}
            onSelect={setSelectedFormat}
          />

          <ExtraOptions
            outputDir={outputDir}
            onPickFolder={() => void handlePickFolder()}
            customFilename={customFilename}
            onChangeFilename={setCustomFilename}
            subtitles={media.subtitles}
            downloadSubtitles={downloadSubtitles}
            onToggleSubtitles={setDownloadSubtitles}
            selectedSubtitleLang={selectedSubtitleLang}
            onChangeSubtitleLang={setSelectedSubtitleLang}
            disabled={downloading}
          />

          <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-zinc-800/80 bg-zinc-900/60 px-4 py-3.5">
            <div className="text-xs text-zinc-300">
              <span>Selección: </span>
              <strong className="text-zinc-100">{selectionSummary}</strong>
              {downloadSubtitles && selectedSubtitleLang
                ? ` · Subtítulos (${selectedSubtitleLang})`
                : ""}
            </div>

            <button
              type="button"
              disabled={downloading || !outputDir.trim()}
              onClick={() => void handleStartDownload()}
              className="inline-flex items-center gap-2 rounded-lg bg-indigo-600 px-5 py-2.5 text-xs font-semibold text-white transition-colors hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-50"
            >
              {downloading ? (
                <>
                  <Loader2 className="h-4 w-4 animate-spin" />
                  <span>
                    {liveProgress?.phase === "processing"
                      ? "Procesando con FFmpeg..."
                      : "Descargando..."}
                  </span>
                </>
              ) : (
                <>
                  <Download className="h-4 w-4" />
                  <span>Descargar ahora</span>
                </>
              )}
            </button>
          </div>

          {downloadError && (
            <p className="rounded-lg border border-rose-500/25 bg-rose-500/10 px-4 py-3 text-xs text-rose-300">
              {downloadError}
            </p>
          )}

          {(downloading || activeTask?.status === "completed") && (
            <div className="rounded-xl border border-zinc-800/90 bg-zinc-900/60 p-4">
              <div className="mb-2 flex items-center justify-between text-xs">
                <span className="inline-flex items-center gap-1.5 font-medium text-zinc-200">
                  {activeTask?.status === "completed" ? (
                    <>
                      <CheckCircle2 className="h-4 w-4 text-emerald-400" />
                      Descarga completada
                    </>
                  ) : liveProgress?.phase === "processing" ? (
                    "Procesando audio y video con FFmpeg..."
                  ) : (
                    "Descargando contenido..."
                  )}
                </span>
                <span className="font-mono text-zinc-300">
                  {activeTask?.status === "completed"
                    ? "100%"
                    : liveProgress?.percent !== null &&
                        liveProgress?.percent !== undefined
                      ? `${liveProgress.percent.toFixed(1)}%`
                      : "No disponible"}
                </span>
              </div>

              <div className="h-2 w-full overflow-hidden rounded-full bg-zinc-800">
                <div
                  className={`h-full transition-all duration-200 ${
                    activeTask?.status === "completed"
                      ? "bg-emerald-500"
                      : "bg-indigo-500"
                  }`}
                  style={{
                    width: `${
                      activeTask?.status === "completed"
                        ? 100
                        : liveProgress?.percent ?? 0
                    }%`,
                  }}
                />
              </div>

              <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2 text-[11px] text-zinc-400">
                <div className="flex flex-wrap gap-x-4 gap-y-1">
                  <span>
                    Velocidad: {formatSpeed(liveProgress?.speedBytesPerSec ?? null)}
                  </span>
                  <span>
                    Descargado: {formatBytes(liveProgress?.downloadedBytes ?? null)}
                    {liveProgress?.totalBytes
                      ? ` / ${formatBytes(liveProgress.totalBytes)}`
                      : ""}
                  </span>
                  <span>
                    Restante: {formatDuration(liveProgress?.etaSeconds ?? null)}
                  </span>
                </div>

                {activeTask?.status === "completed" && (
                  <button
                    type="button"
                    onClick={() =>
                      void openDownloadFolder(
                        activeTask.outputPath ?? activeTask.outputDir
                      )
                    }
                    className="inline-flex items-center gap-1.5 rounded-md bg-zinc-800 px-2.5 py-1.5 text-xs font-medium text-zinc-200 transition-colors hover:bg-zinc-700"
                  >
                    <FolderOpen className="h-3.5 w-3.5" />
                    Abrir carpeta
                  </button>
                )}
              </div>
            </div>
          )}
        </>
      )}
    </section>
  );
}
