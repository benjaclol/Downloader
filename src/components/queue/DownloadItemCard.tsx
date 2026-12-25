import {
  Film,
  FolderOpen,
  Pause,
  Play,
  RotateCcw,
  Trash2,
  XCircle,
} from "lucide-react";
import type { DownloadStatus, DownloadTask } from "../../types/download";
import { formatBytes, formatDuration, formatSpeed } from "../../services/tauri";

interface DownloadItemCardProps {
  task: DownloadTask;
  onPause: (taskId: string) => void;
  onResume: (taskId: string) => void;
  onCancel: (taskId: string) => void;
  onRetry: (taskId: string) => void;
  onRemove: (taskId: string) => void;
  onOpenFolder: (path: string) => void;
}

const STATUS_META: Record<
  DownloadStatus,
  { label: string; badgeClass: string; barClass: string }
> = {
  pending: {
    label: "Pendiente",
    badgeClass: "bg-zinc-800 text-zinc-300 ring-zinc-700",
    barClass: "bg-zinc-500",
  },
  analyzing: {
    label: "Analizando",
    badgeClass: "bg-sky-500/15 text-sky-300 ring-sky-500/30",
    barClass: "bg-sky-500",
  },
  downloading: {
    label: "Descargando",
    badgeClass: "bg-indigo-500/15 text-indigo-300 ring-indigo-500/30",
    barClass: "bg-indigo-500",
  },
  processing: {
    label: "Procesando",
    badgeClass: "bg-violet-500/15 text-violet-300 ring-violet-500/30",
    barClass: "bg-violet-500",
  },
  completed: {
    label: "Completada",
    badgeClass: "bg-emerald-500/15 text-emerald-300 ring-emerald-500/30",
    barClass: "bg-emerald-500",
  },
  paused: {
    label: "Pausada",
    badgeClass: "bg-amber-500/15 text-amber-300 ring-amber-500/30",
    barClass: "bg-amber-500",
  },
  cancelled: {
    label: "Cancelada",
    badgeClass: "bg-zinc-800 text-zinc-400 ring-zinc-700",
    barClass: "bg-zinc-600",
  },
  error: {
    label: "Error",
    badgeClass: "bg-rose-500/15 text-rose-300 ring-rose-500/30",
    barClass: "bg-rose-500",
  },
};

export function DownloadItemCard({
  task,
  onPause,
  onResume,
  onCancel,
  onRetry,
  onRemove,
  onOpenFolder,
}: DownloadItemCardProps) {
  const meta = STATUS_META[task.status];
  const percent =
    task.status === "completed" ? 100 : task.progress.percent ?? null;

  const canPause =
    task.status === "downloading" || task.status === "pending";
  const canResume = task.status === "paused";
  const canCancel =
    task.status === "downloading" ||
    task.status === "processing" ||
    task.status === "pending" ||
    task.status === "paused";
  const canRetry =
    task.status === "error" || task.status === "cancelled";

  return (
    <article className="rounded-xl border border-zinc-800/90 bg-zinc-900/50 p-4">
      <div className="flex flex-col gap-3.5 sm:flex-row">
        <div className="h-20 w-full shrink-0 overflow-hidden rounded-lg bg-zinc-950 sm:w-36">
          {task.thumbnail ? (
            <img
              src={task.thumbnail}
              alt={task.title}
              className="h-full w-full object-cover"
            />
          ) : (
            <div className="flex h-full w-full items-center justify-center text-zinc-600">
              <Film className="h-6 w-6" />
            </div>
          )}
        </div>

        <div className="flex min-w-0 flex-1 flex-col gap-2">
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="min-w-0 flex-1">
              <h3 className="truncate text-sm font-semibold text-zinc-100">
                {task.title}
              </h3>
              <p className="mt-0.5 text-xs text-zinc-400">
                {task.formatLabel} · {task.resolutionLabel}
              </p>
            </div>

            <span
              className={`inline-flex shrink-0 items-center rounded-full px-2.5 py-0.5 text-[11px] font-medium ring-1 ${meta.badgeClass}`}
            >
              {meta.label}
            </span>
          </div>

          <div>
            <div className="mb-1 flex items-center justify-between text-[11px] text-zinc-400">
              <span>
                {formatBytes(task.progress.downloadedBytes)}
                {task.progress.totalBytes
                  ? ` / ${formatBytes(task.progress.totalBytes)}`
                  : ""}
              </span>
              <span className="font-mono text-zinc-300">
                {percent !== null ? `${percent.toFixed(1)}%` : "No disponible"}
              </span>
            </div>

            <div className="h-1.5 w-full overflow-hidden rounded-full bg-zinc-800">
              <div
                className={`h-full transition-all duration-200 ${meta.barClass}`}
                style={{ width: `${percent ?? 0}%` }}
              />
            </div>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5">
            <div className="flex flex-wrap gap-x-4 gap-y-1 text-[11px] text-zinc-400">
              <span>Velocidad: {formatSpeed(task.progress.speedBytesPerSec)}</span>
              <span>
                Restante: {formatDuration(task.progress.etaSeconds)}
              </span>
            </div>

            <div className="flex flex-wrap items-center gap-1.5">
              {canPause && (
                <button
                  type="button"
                  onClick={() => onPause(task.id)}
                  title="Pausar"
                  className="inline-flex items-center gap-1 rounded-md bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-200 transition-colors hover:bg-zinc-700"
                >
                  <Pause className="h-3 w-3" />
                  Pausar
                </button>
              )}

              {canResume && (
                <button
                  type="button"
                  onClick={() => onResume(task.id)}
                  title="Reanudar"
                  className="inline-flex items-center gap-1 rounded-md bg-indigo-600 px-2.5 py-1 text-[11px] font-medium text-white transition-colors hover:bg-indigo-500"
                >
                  <Play className="h-3 w-3" />
                  Reanudar
                </button>
              )}

              {canCancel && (
                <button
                  type="button"
                  onClick={() => onCancel(task.id)}
                  title="Cancelar"
                  className="inline-flex items-center gap-1 rounded-md bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-rose-300 transition-colors hover:bg-rose-500/20"
                >
                  <XCircle className="h-3 w-3" />
                  Cancelar
                </button>
              )}

              {canRetry && (
                <button
                  type="button"
                  onClick={() => onRetry(task.id)}
                  title="Reintentar"
                  className="inline-flex items-center gap-1 rounded-md bg-indigo-600 px-2.5 py-1 text-[11px] font-medium text-white transition-colors hover:bg-indigo-500"
                >
                  <RotateCcw className="h-3 w-3" />
                  Reintentar
                </button>
              )}

              <button
                type="button"
                onClick={() => onOpenFolder(task.outputPath ?? task.outputDir)}
                title="Abrir carpeta de destino"
                className="inline-flex items-center gap-1 rounded-md bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-200 transition-colors hover:bg-zinc-700"
              >
                <FolderOpen className="h-3 w-3" />
                Carpeta
              </button>

              <button
                type="button"
                onClick={() => onRemove(task.id)}
                title="Eliminar de la lista"
                className="inline-flex items-center gap-1 rounded-md bg-zinc-800 px-2 py-1 text-[11px] font-medium text-zinc-400 transition-colors hover:bg-zinc-700 hover:text-zinc-100"
              >
                <Trash2 className="h-3 w-3" />
              </button>
            </div>
          </div>

          {task.error && (
            <p className="rounded-lg border border-rose-500/20 bg-rose-500/10 px-3 py-1.5 text-xs text-rose-300">
              {task.error}
            </p>
          )}
        </div>
      </div>
    </article>
  );
}
