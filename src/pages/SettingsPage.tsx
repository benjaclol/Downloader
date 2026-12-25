import { AlertCircle, CheckCircle2, RefreshCw } from "lucide-react";
import type { EngineInfo, EnginesHealth } from "../types/engine";
import { formatEngineSource } from "../services/tauri";

interface SettingsPageProps {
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
            Versión: <span className="font-mono text-zinc-200">{engine.version ?? "No disponible"}</span>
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
  enginesHealth,
  checkingEngines,
  engineCheckError,
  onRecheckEngines,
}: SettingsPageProps) {
  return (
    <section className="mx-auto flex max-w-4xl flex-col gap-6">
      <header>
        <h2 className="text-xl font-semibold tracking-tight text-zinc-100">
          Configuración
        </h2>
        <p className="mt-1 text-sm text-zinc-400">
          Administra los motores locales y las preferencias de la aplicación.
        </p>
      </header>

      <div className="flex flex-col gap-4 rounded-xl border border-zinc-800/80 bg-zinc-900/40 p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-base font-semibold text-zinc-100">Motores</h3>
            <p className="text-xs text-zinc-400">
              Comprobación automática de yt-dlp.exe y FFmpeg.exe integrados como sidecars.
            </p>
          </div>

          <button
            type="button"
            onClick={onRecheckEngines}
            disabled={checkingEngines}
            className="inline-flex items-center gap-2 rounded-lg bg-zinc-800 px-3.5 py-2 text-xs font-medium text-zinc-100 transition-colors hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <RefreshCw
              className={`h-3.5 w-3.5 ${checkingEngines ? "animate-spin" : ""}`}
            />
            {checkingEngines ? "Comprobando..." : "Comprobar motores"}
          </button>
        </div>

        {engineCheckError && (
          <div className="rounded-lg border border-rose-500/20 bg-rose-500/10 px-3.5 py-2.5 text-xs text-rose-300">
            {engineCheckError}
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
