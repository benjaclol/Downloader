import { useMemo, useState } from "react";
import { Info } from "lucide-react";
import { ExtraOptions } from "../components/download/ExtraOptions";
import { FormatSelector } from "../components/download/FormatSelector";
import { MediaPreviewCard } from "../components/download/MediaPreviewCard";
import { UrlInputBar } from "../components/download/UrlInputBar";
import {
  analyzeUrl,
  isLikelyHttpUrl,
  isTauriRuntime,
  validateUrl,
} from "../services/tauri";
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
  const [customFilename, setCustomFilename] = useState("");
  const [downloadSubtitles, setDownloadSubtitles] = useState(false);
  const [selectedSubtitleLang, setSelectedSubtitleLang] = useState("");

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
          Pega o arrastra un enlace compatible con yt-dlp para inspeccionar sus metadatos y formatos disponibles.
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
            analyzing={analyzing}
          />

          <FormatSelector
            media={media}
            selected={selectedFormat}
            onSelect={setSelectedFormat}
          />

          <ExtraOptions
            customFilename={customFilename}
            onChangeFilename={setCustomFilename}
            subtitles={media.subtitles}
            downloadSubtitles={downloadSubtitles}
            onToggleSubtitles={setDownloadSubtitles}
            selectedSubtitleLang={selectedSubtitleLang}
            onChangeSubtitleLang={setSelectedSubtitleLang}
          />

          <div className="flex items-center justify-between gap-4 rounded-xl border border-zinc-800/80 bg-zinc-900/60 px-4 py-3 text-xs text-zinc-300">
            <div className="flex items-center gap-2">
              <Info className="h-4 w-4 shrink-0 text-indigo-400" />
              <span>
                Selección lista: <strong className="text-zinc-100">{selectionSummary}</strong>
                {downloadSubtitles && selectedSubtitleLang
                  ? ` · Subtítulos (${selectedSubtitleLang})`
                  : ""}
              </span>
            </div>
            <span className="shrink-0 text-zinc-500">
              Ejecución de descarga disponible en Etapa 3
            </span>
          </div>
        </>
      )}
    </section>
  );
}
