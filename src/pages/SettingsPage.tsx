import { useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  DownloadCloud,
  FolderOpen,
  Loader2,
  RefreshCw,
  Save,
  ShieldCheck,
} from "lucide-react";
import type {
  AppConfig,
  DownloadMode,
  ThemePreference,
  UpdateCheckResult,
} from "../types/config";
import type { EngineInfo, EnginesHealth } from "../types/engine";
import {
  checkYtDlpUpdate,
  formatEngineSource,
  isTauriRuntime,
  pickDownloadFolder,
  updateYtDlp,
} from "../services/tauri";

interface SettingsPageProps {
  config: AppConfig;
  onSaveConfig: (next: AppConfig) => Promise<AppConfig>;
  enginesHealth: EnginesHealth | null;
  checkingEngines: boolean;
  engineCheckError: string | null;
  onRecheckEngines: () => void;
}

function EngineCard({ engine }: { engine: EngineInfo }) {
  const ready = engine.status === "ready";
  return (
    <div className="rounded-xl border border-zinc-800 bg-zinc-900/60 p-4">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h4 className="text-sm font-semibold text-zinc-100">{engine.name}</h4>
          <p className="mt-1 text-xs text-zinc-400">
            Versión:{" "}
            <span className="font-mono text-zinc-200">
              {engine.version ?? "No disponible"}
            </span>
          </p>
          <p className="mt-0.5 text-xs text-zinc-500">
            Origen: {formatEngineSource(engine.source)}
          </p>
        </div>

        <span
          className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${
            ready
              ? "bg-emerald-500/10 text-emerald-400 ring-1 ring-emerald-500/20"
              : "bg-rose-500/10 text-rose-400 ring-1 ring-rose-500/20"
          }`}
        >
          {ready ? (
            <CheckCircle2 className="h-3.5 w-3.5" />
          ) : (
            <AlertCircle className="h-3.5 w-3.5" />
          )}
          {ready
            ? "Operativo"
            : engine.status === "missing"
              ? "No encontrado"
              : "Error"}
        </span>
      </div>

      {engine.error && (
        <p className="mt-3 rounded-lg border border-rose-500/20 bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
          {engine.error}
        </p>
      )}
    </div>
  );
}

export function SettingsPage({
  config,
  onSaveConfig,
  enginesHealth,
  checkingEngines,
  engineCheckError,
  onRecheckEngines,
}: SettingsPageProps) {
  const [draft, setDraft] = useState<AppConfig>(config);
  const [saving, setSaving] = useState(false);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);

  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updatingEngine, setUpdatingEngine] = useState(false);
  const [pendingUpdate, setPendingUpdate] = useState<UpdateCheckResult | null>(
    null
  );
  const [updateMessage, setUpdateMessage] = useState<string | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);

  useEffect(() => {
    setDraft(config);
  }, [config]);

  const handlePickDefaultFolder = async () => {
    if (!isTauriRuntime()) return;
    try {
      const picked = await pickDownloadFolder();
      if (picked) {
        setDraft((prev) => ({ ...prev, defaultDownloadDir: picked }));
      }
    } catch {
      setSaveError("No se pudo abrir el selector de carpetas.");
    }
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    setSaveMessage(null);
    setSaveError(null);
    try {
      await onSaveConfig(draft);
      setSaveMessage("Preferencias guardadas correctamente en config.json.");
    } catch (err) {
      setSaveError(
        typeof err === "string"
          ? err
          : "No se pudieron guardar las preferencias."
      );
    } finally {
      setSaving(false);
    }
  };

  const handleCheckUpdate = async () => {
    if (!isTauriRuntime()) {
      setUpdateError(
        "La actualización del motor requiere ejecutarse dentro de la aplicación Tauri."
      );
      return;
    }
    setCheckingUpdate(true);
    setUpdateError(null);
    setUpdateMessage(null);
    setPendingUpdate(null);
    try {
      const check = await checkYtDlpUpdate();
      if (!check.updateAvailable) {
        setUpdateMessage(
          `yt-dlp ya está actualizado (versión ${check.currentVersion ?? check.latestVersion}).`
        );
      } else {
        setPendingUpdate(check);
      }
    } catch (err) {
      setUpdateError(
        typeof err === "string"
          ? err
          : "No se pudo consultar actualizaciones de yt-dlp."
      );
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleConfirmUpdate = async () => {
    setUpdatingEngine(true);
    setUpdateError(null);
    setUpdateMessage(null);
    try {
      const res = await updateYtDlp();
      setPendingUpdate(null);
      setUpdateMessage(res.message);
      onRecheckEngines();
    } catch (err) {
      setUpdateError(
        typeof err === "string"
          ? err
          : "La actualización de yt-dlp falló. Se conservó la versión anterior."
      );
    } finally {
      setUpdatingEngine(false);
    }
  };

  return (
    <section className="mx-auto flex max-w-4xl flex-col gap-6 pb-8">
      <header>
        <h2 className="text-xl font-semibold tracking-tight text-zinc-100">
          Configuración
        </h2>
        <p className="mt-1 text-sm text-zinc-400">
          Administra tus preferencias locales y los motores multimedia integrados.
        </p>
      </header>

      <form
        onSubmit={(e) => void handleSave(e)}
        className="flex flex-col gap-5 rounded-xl border border-zinc-800/80 bg-zinc-900/40 p-5"
      >
        <div className="flex items-center justify-between gap-3">
          <div>
            <h3 className="text-base font-semibold text-zinc-100">
              Preferencias generales
            </h3>
            <p className="text-xs text-zinc-400">
              Se guardan localmente en un archivo JSON sin bases de datos.
            </p>
          </div>
          <button
            type="submit"
            disabled={saving}
            className="inline-flex items-center gap-2 rounded-lg bg-indigo-600 px-4 py-2 text-xs font-semibold text-white transition-colors hover:bg-indigo-500 disabled:opacity-50"
          >
            <Save className="h-3.5 w-3.5" />
            {saving ? "Guardando..." : "Guardar cambios"}
          </button>
        </div>

        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <div className="md:col-span-2">
            <label className="mb-1.5 block text-xs font-medium text-zinc-300">
              Carpeta predeterminada de descarga
            </label>
            <div className="flex gap-2">
              <input
                type="text"
                value={draft.defaultDownloadDir}
                readOnly
                className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-200 focus:outline-none"
              />
              <button
                type="button"
                onClick={() => void handlePickDefaultFolder()}
                className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-zinc-700/80 bg-zinc-800 px-3 py-2 text-xs font-medium text-zinc-200 transition-colors hover:bg-zinc-700"
              >
                <FolderOpen className="h-3.5 w-3.5" />
                Elegir
              </button>
            </div>
          </div>

          <div>
            <label
              htmlFor="default-video-quality"
              className="mb-1.5 block text-xs font-medium text-zinc-300"
            >
              Calidad de video predeterminada
            </label>
            <select
              id="default-video-quality"
              value={draft.defaultVideoQuality}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  defaultVideoQuality: e.target.value,
                }))
              }
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
            >
              <option value="best">Mejor calidad disponible</option>
              <option value="2160">MP4 2160p (4K)</option>
              <option value="1440">MP4 1440p (2K)</option>
              <option value="1080">MP4 1080p (Full HD)</option>
              <option value="720">MP4 720p (HD)</option>
              <option value="480">MP4 480p</option>
              <option value="360">MP4 360p</option>
            </select>
          </div>

          <div>
            <label
              htmlFor="default-audio-format"
              className="mb-1.5 block text-xs font-medium text-zinc-300"
            >
              Formato de audio predeterminado
            </label>
            <select
              id="default-audio-format"
              value={draft.defaultAudioFormat}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  defaultAudioFormat: e.target.value,
                }))
              }
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
            >
              <option value="mp3">MP3</option>
              <option value="m4a">M4A</option>
              <option value="wav">WAV</option>
              <option value="opus">OPUS</option>
            </select>
          </div>

          <div>
            <label
              htmlFor="download-mode"
              className="mb-1.5 block text-xs font-medium text-zinc-300"
            >
              Modo de cola de descargas
            </label>
            <select
              id="download-mode"
              value={draft.downloadMode}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  downloadMode: e.target.value as DownloadMode,
                }))
              }
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
            >
              <option value="simultaneous">Simultáneo</option>
              <option value="sequential">Secuencial (una por vez)</option>
            </select>
          </div>

          <div>
            <label
              htmlFor="max-concurrent"
              className="mb-1.5 block text-xs font-medium text-zinc-300"
            >
              Máximo de descargas simultáneas (1–10)
            </label>
            <input
              id="max-concurrent"
              type="number"
              min={1}
              max={10}
              disabled={draft.downloadMode === "sequential"}
              value={draft.maxConcurrentDownloads}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  maxConcurrentDownloads: Math.max(
                    1,
                    Math.min(10, Number(e.target.value) || 1)
                  ),
                }))
              }
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none disabled:opacity-50"
            />
          </div>

          <div>
            <label
              htmlFor="speed-limit"
              className="mb-1.5 block text-xs font-medium text-zinc-300"
            >
              Límite de velocidad (opcional, ej. 500K o 5M)
            </label>
            <input
              id="speed-limit"
              type="text"
              value={draft.speedLimit ?? ""}
              placeholder="Sin límite"
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  speedLimit: e.target.value.trim() || null,
                }))
              }
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-indigo-500 focus:outline-none"
            />
          </div>

          <div>
            <label
              htmlFor="theme-select"
              className="mb-1.5 block text-xs font-medium text-zinc-300"
            >
              Tema visual
            </label>
            <select
              id="theme-select"
              value={draft.theme}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  theme: e.target.value as ThemePreference,
                }))
              }
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
            >
              <option value="dark">Oscuro (predeterminado)</option>
              <option value="light">Claro</option>
              <option value="system">Sistema</option>
            </select>
          </div>
        </div>

        <div className="space-y-3 border-t border-zinc-800/80 pt-4">
          <label className="flex cursor-pointer items-start gap-3 text-xs">
            <input
              type="checkbox"
              checked={draft.notificationsEnabled}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  notificationsEnabled: e.target.checked,
                }))
              }
              className="mt-0.5 h-4 w-4 rounded border-zinc-700 bg-zinc-900 text-indigo-500"
            />
            <div>
              <span className="font-medium text-zinc-200">
                Notificaciones de Windows
              </span>
              <p className="text-zinc-400">
                Mostrar una notificación local cuando una descarga finalice o presente un error.
              </p>
            </div>
          </label>

          <label className="flex cursor-pointer items-start gap-3 text-xs">
            <input
              type="checkbox"
              checked={draft.clipboardDetectionEnabled}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  clipboardDetectionEnabled: e.target.checked,
                }))
              }
              className="mt-0.5 h-4 w-4 rounded border-zinc-700 bg-zinc-900 text-indigo-500"
            />
            <div>
              <span className="font-medium text-zinc-200">
                Detección de enlaces en el portapapeles (con consentimiento)
              </span>
              <p className="text-zinc-400">
                Al volver a la ventana, sugiere enlaces HTTP/HTTPS copiados sin sobrescribir tu campo automáticamente.
              </p>
            </div>
          </label>
        </div>

        {saveMessage && (
          <p className="rounded-lg border border-emerald-500/20 bg-emerald-500/10 px-3.5 py-2 text-xs text-emerald-300">
            {saveMessage}
          </p>
        )}
        {saveError && (
          <p className="rounded-lg border border-rose-500/20 bg-rose-500/10 px-3.5 py-2 text-xs text-rose-300">
            {saveError}
          </p>
        )}
      </form>

      <div className="flex flex-col gap-4 rounded-xl border border-zinc-800/80 bg-zinc-900/40 p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-base font-semibold text-zinc-100">Motores</h3>
            <p className="text-xs text-zinc-400">
              Estado de yt-dlp.exe y FFmpeg.exe y actualización controlada con verificación SHA-256.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={onRecheckEngines}
              disabled={checkingEngines || updatingEngine}
              className="inline-flex items-center gap-2 rounded-lg bg-zinc-800 px-3.5 py-2 text-xs font-medium text-zinc-100 transition-colors hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <RefreshCw
                className={`h-3.5 w-3.5 ${checkingEngines ? "animate-spin" : ""}`}
              />
              {checkingEngines ? "Comprobando..." : "Comprobar motores"}
            </button>

            <button
              type="button"
              onClick={() => void handleCheckUpdate()}
              disabled={checkingUpdate || updatingEngine}
              className="inline-flex items-center gap-2 rounded-lg bg-indigo-600 px-3.5 py-2 text-xs font-semibold text-white transition-colors hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-50"
            >
              {checkingUpdate || updatingEngine ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <DownloadCloud className="h-3.5 w-3.5" />
              )}
              {checkingUpdate
                ? "Consultando..."
                : updatingEngine
                  ? "Actualizando yt-dlp..."
                  : "Actualizar motor"}
            </button>
          </div>
        </div>

        {pendingUpdate && (
          <div className="rounded-xl border border-indigo-500/30 bg-indigo-500/10 p-4 text-xs">
            <div className="flex items-start gap-2.5">
              <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-indigo-400" />
              <div className="flex-1">
                <p className="font-semibold text-indigo-100">
                  Nueva versión oficial de yt-dlp disponible
                </p>
                <p className="mt-1 text-indigo-200/80">
                  Versión actual:{" "}
                  <strong className="font-mono">
                    {pendingUpdate.currentVersion ?? "Desconocida"}
                  </strong>{" "}
                  → Versión disponible:{" "}
                  <strong className="font-mono">
                    {pendingUpdate.latestVersion}
                  </strong>
                </p>
                <p className="mt-1 text-[11px] text-indigo-200/70">
                  Se descargará desde GitHub oficial, se verificará su SHA-256 y se conservará copia de recuperación hasta confirmar que funciona.
                </p>
                <div className="mt-3 flex items-center gap-2">
                  <button
                    type="button"
                    disabled={updatingEngine}
                    onClick={() => void handleConfirmUpdate()}
                    className="rounded-lg bg-indigo-600 px-3.5 py-1.5 font-semibold text-white transition-colors hover:bg-indigo-500 disabled:opacity-50"
                  >
                    {updatingEngine ? "Instalando..." : "Confirmar actualización"}
                  </button>
                  <button
                    type="button"
                    disabled={updatingEngine}
                    onClick={() => setPendingUpdate(null)}
                    className="rounded-lg bg-zinc-800 px-3 py-1.5 font-medium text-zinc-300 transition-colors hover:bg-zinc-700 disabled:opacity-50"
                  >
                    Cancelar
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}

        {updateMessage && (
          <div className="rounded-lg border border-emerald-500/20 bg-emerald-500/10 px-3.5 py-2.5 text-xs text-emerald-300">
            {updateMessage}
          </div>
        )}

        {(updateError || engineCheckError) && (
          <div className="rounded-lg border border-rose-500/20 bg-rose-500/10 px-3.5 py-2.5 text-xs text-rose-300">
            {updateError ?? engineCheckError}
          </div>
        )}

        {enginesHealth ? (
          <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
            <EngineCard engine={enginesHealth.ytDlp} />
            <EngineCard engine={enginesHealth.ffmpeg} />
          </div>
        ) : (
          <p className="text-xs text-zinc-400">
            {checkingEngines
              ? "Verificando motores instalados..."
              : "Sin datos de motores todavía."}
          </p>
        )}
      </div>
    </section>
  );
}
