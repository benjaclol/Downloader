import { useMemo, useState } from "react";
import { ListVideo, Trash2 } from "lucide-react";
import { DownloadItemCard } from "../components/queue/DownloadItemCard";
import type { DownloadTask } from "../types/download";

type QueueFilter = "all" | "active" | "pending" | "completed";

interface DownloadsPageProps {
  tasks: DownloadTask[];
  actionError: string | null;
  onPause: (taskId: string) => void;
  onResume: (taskId: string) => void;
  onCancel: (taskId: string) => void;
  onRetry: (taskId: string) => void;
  onRemove: (taskId: string) => void;
  onOpenFolder: (path: string) => void;
}

export function DownloadsPage({
  tasks,
  actionError,
  onPause,
  onResume,
  onCancel,
  onRetry,
  onRemove,
  onOpenFolder,
}: DownloadsPageProps) {
  const [filter, setFilter] = useState<QueueFilter>("all");

  const filteredTasks = useMemo(() => {
    switch (filter) {
      case "active":
        return tasks.filter(
          (t) =>
            t.status === "downloading" ||
            t.status === "processing" ||
            t.status === "paused"
        );
      case "pending":
        return tasks.filter((t) => t.status === "pending");
      case "completed":
        return tasks.filter((t) => t.status === "completed");
      default:
        return tasks;
    }
  }, [tasks, filter]);

  const finishedTasks = useMemo(
    () =>
      tasks.filter(
        (t) =>
          t.status === "completed" ||
          t.status === "cancelled" ||
          t.status === "error"
      ),
    [tasks]
  );

  const handleClearFinished = () => {
    for (const task of finishedTasks) {
      onRemove(task.id);
    }
  };

  return (
    <section className="mx-auto flex max-w-4xl flex-col gap-5 pb-6">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold tracking-tight text-zinc-100">
            Descargas
          </h2>
          <p className="mt-1 text-sm text-zinc-400">
            Cola de descargas en memoria durante la sesión actual.
          </p>
        </div>

        {finishedTasks.length > 0 && (
          <button
            type="button"
            onClick={handleClearFinished}
            className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-xs font-medium text-zinc-300 transition-colors hover:bg-zinc-800"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Limpiar finalizadas ({finishedTasks.length})
          </button>
        )}
      </header>

      <div className="flex flex-wrap gap-1.5">
        {(
          [
            { id: "all", label: `Todas (${tasks.length})` },
            {
              id: "active",
              label: `Activas (${
                tasks.filter(
                  (t) =>
                    t.status === "downloading" ||
                    t.status === "processing" ||
                    t.status === "paused"
                ).length
              })`,
            },
            {
              id: "pending",
              label: `Pendientes (${tasks.filter((t) => t.status === "pending").length})`,
            },
            {
              id: "completed",
              label: `Completadas (${tasks.filter((t) => t.status === "completed").length})`,
            },
          ] as { id: QueueFilter; label: string }[]
        ).map((tab) => (
          <button
            key={tab.id}
            type="button"
            onClick={() => setFilter(tab.id)}
            className={`rounded-lg px-3 py-1.5 text-xs font-medium transition-colors ${
              filter === tab.id
                ? "bg-indigo-500/15 text-indigo-300 ring-1 ring-indigo-500/30"
                : "bg-zinc-900/60 text-zinc-400 hover:bg-zinc-800/70 hover:text-zinc-200"
            }`}
          >
            {tab.label}
          </button>
        ))}
      </div>

      {actionError && (
        <p className="rounded-lg border border-rose-500/25 bg-rose-500/10 px-4 py-2.5 text-xs text-rose-300">
          {actionError}
        </p>
      )}

      {filteredTasks.length === 0 ? (
        <div className="flex flex-col items-center justify-center rounded-xl border border-dashed border-zinc-800 bg-zinc-900/40 px-6 py-16 text-center">
          <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-xl bg-zinc-800/80 text-zinc-400">
            <ListVideo className="h-6 w-6" />
          </div>
          <h3 className="text-sm font-medium text-zinc-200">
            {tasks.length === 0
              ? "No hay descargas en esta sesión"
              : "No hay descargas en esta categoría"}
          </h3>
          <p className="mt-1.5 max-w-md text-xs leading-relaxed text-zinc-400">
            Analiza un enlace en la sección Descargar y agrégalo a la cola para ver el progreso en tiempo real aquí.
          </p>
        </div>
      ) : (
        <div className="flex flex-col gap-3">
          {filteredTasks.map((task) => (
            <DownloadItemCard
              key={task.id}
              task={task}
              onPause={onPause}
              onResume={onResume}
              onCancel={onCancel}
              onRetry={onRetry}
              onRemove={onRemove}
              onOpenFolder={onOpenFolder}
            />
          ))}
        </div>
      )}
    </section>
  );
}
