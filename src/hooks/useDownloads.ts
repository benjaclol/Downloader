import { useCallback, useEffect, useMemo, useState } from "react";
import {
  cancelDownload,
  enqueueDownload,
  getDownloads,
  isTauriRuntime,
  listenDownloadProgress,
  listenDownloadRemoved,
  listenDownloadUpdated,
  openDownloadFolder,
  pauseDownload,
  removeDownload,
  resumeDownload,
  retryDownload,
} from "../services/tauri";
import type { DownloadRequest, DownloadTask } from "../types/download";

export function useDownloads() {
  const [tasks, setTasks] = useState<DownloadTask[]>([]);
  const [actionError, setActionError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    void getDownloads()
      .then((initial) => setTasks(initial))
      .catch(() => {});

    let unlistenUpdated: (() => void) | undefined;
    let unlistenProgress: (() => void) | undefined;
    let unlistenRemoved: (() => void) | undefined;

    void listenDownloadUpdated((updated) => {
      setTasks((prev) => {
        const idx = prev.findIndex((t) => t.id === updated.id);
        if (idx === -1) {
          return [updated, ...prev];
        }
        const next = [...prev];
        next[idx] = updated;
        return next;
      });
    }).then((fn) => {
      unlistenUpdated = fn;
    });

    void listenDownloadProgress((evt) => {
      setTasks((prev) =>
        prev.map((task) =>
          task.id === evt.taskId ? { ...task, progress: evt.progress } : task
        )
      );
    }).then((fn) => {
      unlistenProgress = fn;
    });

    void listenDownloadRemoved((removedId) => {
      setTasks((prev) => prev.filter((t) => t.id !== removedId));
    }).then((fn) => {
      unlistenRemoved = fn;
    });

    return () => {
      unlistenUpdated?.();
      unlistenProgress?.();
      unlistenRemoved?.();
    };
  }, []);

  const enqueue = useCallback(async (request: DownloadRequest) => {
    setActionError(null);
    return enqueueDownload(request);
  }, []);

  const pause = useCallback(async (taskId: string) => {
    setActionError(null);
    try {
      await pauseDownload(taskId);
    } catch (err) {
      setActionError(typeof err === "string" ? err : "No se pudo pausar la descarga.");
    }
  }, []);

  const resume = useCallback(async (taskId: string) => {
    setActionError(null);
    try {
      await resumeDownload(taskId);
    } catch (err) {
      setActionError(typeof err === "string" ? err : "No se pudo reanudar la descarga.");
    }
  }, []);

  const cancel = useCallback(async (taskId: string) => {
    setActionError(null);
    try {
      await cancelDownload(taskId);
    } catch (err) {
      setActionError(typeof err === "string" ? err : "No se pudo cancelar la descarga.");
    }
  }, []);

  const retry = useCallback(async (taskId: string) => {
    setActionError(null);
    try {
      await retryDownload(taskId);
    } catch (err) {
      setActionError(typeof err === "string" ? err : "No se pudo reintentar la descarga.");
    }
  }, []);

  const remove = useCallback(async (taskId: string) => {
    setActionError(null);
    try {
      await removeDownload(taskId);
    } catch (err) {
      setActionError(typeof err === "string" ? err : "No se pudo eliminar la tarea.");
    }
  }, []);

  const openFolder = useCallback(async (path: string) => {
    setActionError(null);
    try {
      await openDownloadFolder(path);
    } catch (err) {
      setActionError(typeof err === "string" ? err : "No se pudo abrir la carpeta.");
    }
  }, []);

  const activeCount = useMemo(
    () =>
      tasks.filter(
        (t) =>
          t.status === "downloading" ||
          t.status === "processing" ||
          t.status === "pending"
      ).length,
    [tasks]
  );

  return {
    tasks,
    activeCount,
    actionError,
    enqueue,
    pause,
    resume,
    cancel,
    retry,
    remove,
    openFolder,
  };
}
