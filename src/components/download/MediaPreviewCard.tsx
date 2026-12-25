import { Clock, Film, Globe, ListMusic, User } from "lucide-react";
import type { MediaInfo } from "../../types/media";
import { formatBytes, formatDuration } from "../../services/tauri";

interface MediaPreviewCardProps {
  media: MediaInfo;
  selectedEstimatedSize: number | null;
  onInspectPlaylistEntry: (entryUrl: string) => void;
  analyzing: boolean;
}

export function MediaPreviewCard({
  media,
  selectedEstimatedSize,
  onInspectPlaylistEntry,
  analyzing,
}: MediaPreviewCardProps) {
  return (
    <div className="rounded-xl border border-zinc-800/90 bg-zinc-900/50 p-4">
      <div className="flex flex-col gap-4 sm:flex-row">
        <div className="relative h-32 w-full shrink-0 overflow-hidden rounded-lg bg-zinc-950 sm:w-56">
          {media.thumbnail ? (
            <img
              src={media.thumbnail}
              alt={media.title}
              className="h-full w-full object-cover"
            />
          ) : (
            <div className="flex h-full w-full items-center justify-center text-zinc-600">
              <Film className="h-8 w-8" />
            </div>
          )}

          {media.durationSeconds !== null && (
            <span className="absolute bottom-2 right-2 rounded bg-black/80 px-1.5 py-0.5 font-mono text-[11px] font-medium text-zinc-100">
              {formatDuration(media.durationSeconds)}
            </span>
          )}
        </div>

        <div className="flex min-w-0 flex-1 flex-col justify-between gap-3">
          <div>
            <div className="mb-1.5 flex flex-wrap items-center gap-2">
              <span className="inline-flex items-center gap-1 rounded-md bg-indigo-500/15 px-2 py-0.5 text-[11px] font-medium text-indigo-300 ring-1 ring-indigo-500/25">
                <Globe className="h-3 w-3" />
                {media.platform}
              </span>
              {media.isPlaylist && (
                <span className="inline-flex items-center gap-1 rounded-md bg-amber-500/15 px-2 py-0.5 text-[11px] font-medium text-amber-300 ring-1 ring-amber-500/25">
                  <ListMusic className="h-3 w-3" />
                  Lista de reproducción ({media.playlistCount ?? media.playlistEntries.length})
                </span>
              )}
            </div>

            <h3 className="line-clamp-2 text-base font-semibold leading-snug text-zinc-100">
              {media.title}
            </h3>
          </div>

          <div className="flex flex-wrap items-center gap-x-5 gap-y-1.5 text-xs text-zinc-400">
            {media.uploader && (
              <span className="inline-flex items-center gap-1.5">
                <User className="h-3.5 w-3.5 text-zinc-500" />
                {media.uploader}
              </span>
            )}
            <span className="inline-flex items-center gap-1.5">
              <Clock className="h-3.5 w-3.5 text-zinc-500" />
              Duración: {formatDuration(media.durationSeconds)}
            </span>
            <span>
              Tamaño estimado:{" "}
              <strong className="font-medium text-zinc-200">
                {formatBytes(selectedEstimatedSize)}
              </strong>
            </span>
          </div>
        </div>
      </div>

      {media.isPlaylist && media.playlistEntries.length > 0 && (
        <div className="mt-4 border-t border-zinc-800/80 pt-3">
          <p className="mb-2 text-xs font-medium text-zinc-400">
            Elementos detectados en la lista ({media.playlistEntries.length}):
          </p>
          <div className="max-h-48 space-y-1.5 overflow-y-auto pr-1">
            {media.playlistEntries.map((entry) => (
              <div
                key={`${entry.index}-${entry.url}`}
                className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800/70 bg-zinc-950/60 px-3 py-2 text-xs"
              >
                <div className="min-w-0 flex-1">
                  <span className="mr-2 font-mono text-zinc-500">
                    #{entry.index}
                  </span>
                  <span className="truncate text-zinc-200">{entry.title}</span>
                </div>
                <div className="flex shrink-0 items-center gap-3">
                  <span className="font-mono text-zinc-500">
                    {formatDuration(entry.durationSeconds)}
                  </span>
                  <button
                    type="button"
                    disabled={analyzing}
                    onClick={() => onInspectPlaylistEntry(entry.url)}
                    className="rounded-md bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-200 transition-colors hover:bg-zinc-700 disabled:opacity-50"
                  >
                    Analizar
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
