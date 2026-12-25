import { useEffect, useMemo, useState } from "react";
import { ArrowRight, CheckCircle2, ClipboardCheck, Download, X } from "lucide-react";
import { ExtraOptions } from "../components/download/ExtraOptions";
import { FormatSelector } from "../components/download/FormatSelector";
import { MediaPreviewCard } from "../components/download/MediaPreviewCard";
import { UrlInputBar } from "../components/download/UrlInputBar";
import {
  analyzeUrl,
  isLikelyHttpUrl,
  isTauriRuntime,
  pickDownloadFolder,
  validateUrl,
} from "../services/tauri";
import type { AppConfig } from "../types/config";
import type { DownloadRequest, DownloadTask } from "../types/download";
import type { MediaInfo, SelectedFormat } from "../types/media";

interface DownloadPageProps {
  config: AppConfig;
  onEnqueueDownload: (request: DownloadRequest) => Promise<DownloadTask>;
  onGoToDownloads: () => void;
}

export function DownloadPage({
  config,
  onEnqueueDownload,
  onGoToDownloads,
}: DownloadPageProps) {
  const [url, setUrl] = useState("");
  const [analyzing, setAnalyzing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [media, setMedia] = useState<MediaInfo | null>(null);
  const [selectedFormat, setSelectedFormat] = useState<SelectedFormat>({
    kind: "video",
    quality: "best",
  });
  const [outputDir, setOutputDir] = useState(config.defaultDownloadDir);
  const [customFilename, setCustomFilename] = useState("");
  const [downloadSubtitles, setDownloadSubtitles] = useState(false);
  const [selectedSubtitleLang, setSelectedSubtitleLang] = useState("");

  const [enqueuing, setEnqueuing] = useState(false);
  const [enqueuedTitle, setEnqueuedTitle] = useState<string | null>(null);
  const [enqueueError, setEnqueueError] = useState<string | null>(null);
  const [clipboardSuggestion, setClipboardSuggestion] = useState<string | null>(
    null
  );

  useEffect(() => {
    if (config.defaultDownloadDir) {
      setOutputDir(config.defaultDownloadDir);
    }
  }, [config.defaultDownloadDir]);

  // Detección opcional del portapapeles solo si el usuario dio consentimiento explícito
  useEffect(() => {
    if (!config.clipboardDetectionEnabled) {
      setClipboardSuggestion(null);
      return;
    }

    const inspectClipboard = async () => {
      try {
        const text = (await navigator.clipboard.readText()).trim();
        if (text && isLikelyHttpUrl(text) && text !== url.trim()) {
          setClipboardSuggestion(text);
        }
      } catch {
        // Ignorar si el foco o permisos no permiten leer el portapapeles
      }
    };

    const handleFocus = () => {
      void inspectClipboard();
    };

    window.addEventListener("focus", handleFocus);
    return () => window.removeEventListener("focus", handleFocus);
  }, [config.clipboardDetectionEnabled, url]);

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
    setEnqueueError(null);
    setEnqueuedTitle(null);
    setClipboardSuggestion(null);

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

      if (info.hasVideo) {
        const preferredHeight = Number(config.defaultVideoQuality);
        const hasPreferred =
          Number.isFinite(preferredHeight) &&
          info.videoQualities.some((q) => q.height === preferredHeight);
        setSelectedFormat({
          kind: "video",
          quality: hasPreferred ? preferredHeight : "best",
        });
      } else if (info.hasAudio) {
        const audioFmt = (["mp3", "m4a", "wav", "opus"].includes(
          config.defaultAudioFormat
        )
          ? config.defaultAudioFormat
          : "mp3") as "mp3" | "m4a" | "wav" | "opus";
        setSelectedFormat({ kind: "audio", format: audioFmt });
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
    setEnqueueError(null);
    setEnqueuedTitle(null);
  };

  const handlePickFolder = async () => {
    if (!isTauriRuntime()) return;
    try {
      const picked = await pickDownloadFolder();
      if (picked) {
        setOutputDir(picked);
      }
    } catch (err) {
      setEnqueueError(
        typeof err === "string"
          ? err
          : "No se pudo abrir el selector de carpetas."
      );
    }
  };

  const handleAddToQueue = async () => {
    if (!media || !outputDir.trim() || enqueuing) return;
    setEnqueuing(true);
    setEnqueueError(null);
    setEnqueuedTitle(null);

    try {
      const task = await onEnqueueDownload({
        url: media.url,
        title: media.title,
        thumbnail: media.thumbnail,
        format: selectedFormat,
        outputDir: outputDir.trim(),
        customFilename: customFilename.trim() || null,
        downloadSubtitles,
        subtitleLang: downloadSubtitles ? selectedSubtitleLang || null : null,
        isPlaylist: media.isPlaylist,
        rateLimit: config.speedLimit,
      });
      setEnqueuedTitle(task.title);
    } catch (err) {
      setEnqueueError(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : "No se pudo agregar la descarga a la cola."
      );
    } finally {
      setEnqueuing(false);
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
          Pega o arrastra un enlace compatible con yt-dlp para analizarlo y enviarlo a la cola de descargas.
        </p>
      </header>

      {clipboardSuggestion && (
        <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-indigo-500/30 bg-indigo-500/10 px-4 py-2.5 text-xs text-indigo-200">
          <div className="flex min-w-0 flex-1 items-center gap-2">
            <ClipboardCheck className="h-4 w-4 shrink-0 text-indigo-400" />
            <span className="truncate">
              Enlace detectado en el portapapeles:{" "}
              <strong className="font-mono text-indigo-100">
                {clipboardSuggestion}
              </strong>
            </span>
          </div>
          <div className="flex shrink-0 items-center gap-2">
            <button
              type="button"
              onClick={() => {
                const chosen = clipboardSuggestion;
                setClipboardSuggestion(null);
                void handleAnalyze(chosen);
              }}
              className="rounded-md bg-indigo-600 px-3 py-1 font-medium text-white transition-colors hover:bg-indigo-500"
            >
              Usar y analizar
            </button>
            <button
              type="button"
              onClick={() => setClipboardSuggestion(null)}
              aria-label="Descartar sugerencia"
              className="rounded-md p-1 text-indigo-300 hover:bg-indigo-500/20"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      )}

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
            analyzing={analyzing}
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
            disabled={enqueuing}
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
              disabled={enqueuing || !outputDir.trim()}
              onClick={() => void handleAddToQueue()}
              className="inline-flex items-center gap-2 rounded-lg bg-indigo-600 px-5 py-2.5 text-xs font-semibold text-white transition-colors hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <Download className="h-4 w-4" />
              <span>{enqueuing ? "Agregando..." : "Iniciar descarga"}</span>
            </button>
          </div>

          {enqueueError && (
            <p className="rounded-lg border border-rose-500/25 bg-rose-500/10 px-4 py-3 text-xs text-rose-300">
              {enqueueError}
            </p>
          )}

          {enqueuedTitle && (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-emerald-500/25 bg-emerald-500/10 px-4 py-3 text-xs text-emerald-200">
              <span className="inline-flex items-center gap-2">
                <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-400" />
                Agregada a la cola:{" "}
                <strong className="truncate">{enqueuedTitle}</strong>
              </span>
              <button
                type="button"
                onClick={onGoToDownloads}
                className="inline-flex items-center gap-1.5 rounded-md bg-emerald-500/20 px-3 py-1.5 font-medium text-emerald-100 transition-colors hover:bg-emerald-500/30"
              >
                Ver en Descargas
                <ArrowRight className="h-3.5 w-3.5" />
              </button>
            </div>
          )}
        </>
      )}
    </section>
  );
}
