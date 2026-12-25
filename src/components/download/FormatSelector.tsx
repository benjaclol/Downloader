import { Film, Music, Sparkles } from "lucide-react";
import type { MediaInfo, SelectedFormat } from "../../types/media";
import { formatBytes } from "../../services/tauri";

interface FormatSelectorProps {
  media: MediaInfo;
  selected: SelectedFormat;
  onSelect: (next: SelectedFormat) => void;
}

export function FormatSelector({
  media,
  selected,
  onSelect,
}: FormatSelectorProps) {
  const isVideo = selected.kind === "video";

  return (
    <div className="rounded-xl border border-zinc-800/90 bg-zinc-900/50 p-4">
      <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h3 className="text-sm font-semibold text-zinc-100">
            Formato y calidad
          </h3>
          <p className="text-xs text-zinc-400">
            Solo se muestran las resoluciones y formatos realmente disponibles para este enlace.
          </p>
        </div>

        <div className="inline-flex rounded-lg border border-zinc-800 bg-zinc-950 p-1">
          <button
            type="button"
            disabled={!media.hasVideo}
            onClick={() => onSelect({ kind: "video", quality: "best" })}
            className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors ${
              isVideo
                ? "bg-indigo-600 text-white"
                : "text-zinc-400 hover:text-zinc-100 disabled:opacity-40"
            }`}
          >
            <Film className="h-3.5 w-3.5" />
            Video (MP4)
          </button>
          <button
            type="button"
            disabled={!media.hasAudio}
            onClick={() => onSelect({ kind: "audio", format: "mp3" })}
            className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors ${
              !isVideo
                ? "bg-indigo-600 text-white"
                : "text-zinc-400 hover:text-zinc-100 disabled:opacity-40"
            }`}
          >
            <Music className="h-3.5 w-3.5" />
            Solo audio
          </button>
        </div>
      </div>

      {isVideo ? (
        <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-3 md:grid-cols-4">
          <button
            type="button"
            onClick={() => onSelect({ kind: "video", quality: "best" })}
            className={`flex flex-col items-start rounded-lg border p-3 text-left transition-colors ${
              selected.kind === "video" && selected.quality === "best"
                ? "border-indigo-500 bg-indigo-500/15 text-indigo-100"
                : "border-zinc-800 bg-zinc-950/60 text-zinc-300 hover:border-zinc-700"
            }`}
          >
            <span className="inline-flex items-center gap-1.5 text-xs font-semibold">
              <Sparkles className="h-3.5 w-3.5 text-indigo-400" />
              Mejor calidad
            </span>
            <span className="mt-1 text-[11px] text-zinc-400">
              {media.bestVideoEstimatedSizeBytes
                ? `~${formatBytes(media.bestVideoEstimatedSizeBytes)}`
                : "Automática"}
            </span>
          </button>

          {media.videoQualities.map((option) => {
            const active =
              selected.kind === "video" && selected.quality === option.height;
            return (
              <button
                key={option.height}
                type="button"
                onClick={() =>
                  onSelect({ kind: "video", quality: option.height })
                }
                className={`flex flex-col items-start rounded-lg border p-3 text-left transition-colors ${
                  active
                    ? "border-indigo-500 bg-indigo-500/15 text-indigo-100"
                    : "border-zinc-800 bg-zinc-950/60 text-zinc-300 hover:border-zinc-700"
                }`}
              >
                <span className="text-xs font-semibold">{option.label}</span>
                <span className="mt-1 text-[11px] text-zinc-400">
                  {option.estimatedSizeBytes
                    ? `~${formatBytes(option.estimatedSizeBytes)}`
                    : "Tamaño no disponible"}
                  {option.fps && option.fps >= 50
                    ? ` · ${Math.round(option.fps)}fps`
                    : ""}
                </span>
              </button>
            );
          })}
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
          {media.audioFormats.map((option) => {
            const fmtId = option.id as "mp3" | "m4a" | "wav" | "opus";
            const active =
              selected.kind === "audio" && selected.format === fmtId;
            return (
              <button
                key={option.id}
                type="button"
                onClick={() => onSelect({ kind: "audio", format: fmtId })}
                className={`flex flex-col items-start rounded-lg border p-3 text-left transition-colors ${
                  active
                    ? "border-indigo-500 bg-indigo-500/15 text-indigo-100"
                    : "border-zinc-800 bg-zinc-950/60 text-zinc-300 hover:border-zinc-700"
                }`}
              >
                <span className="text-xs font-semibold">{option.label}</span>
                <span className="mt-1 text-[11px] text-zinc-400">
                  {option.estimatedSizeBytes
                    ? `~${formatBytes(option.estimatedSizeBytes)}`
                    : "Según conversión"}
                </span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
