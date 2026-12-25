import { Link2 } from "lucide-react";

export function DownloadPage() {
  return (
    <section className="mx-auto flex max-w-4xl flex-col gap-6">
      <header>
        <h2 className="text-xl font-semibold tracking-tight text-zinc-100">
          Descargar
        </h2>
        <p className="mt-1 text-sm text-zinc-400">
          Pega un enlace compatible con yt-dlp para analizar sus metadatos y seleccionar calidad o formato.
        </p>
      </header>

      <div className="flex flex-col items-center justify-center rounded-xl border border-dashed border-zinc-800 bg-zinc-900/40 px-6 py-16 text-center">
        <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-xl bg-zinc-800/80 text-indigo-400">
          <Link2 className="h-6 w-6" />
        </div>
        <h3 className="text-sm font-medium text-zinc-200">
          Módulo de análisis de enlaces pendiente (Etapa 2)
        </h3>
        <p className="mt-1.5 max-w-md text-xs leading-relaxed text-zinc-400">
          La estructura base de Tauri v2, React, Tailwind CSS y los motores sidecar ya está integrada. Puedes comprobar el estado de yt-dlp y FFmpeg en la sección Configuración.
        </p>
      </div>
    </section>
  );
}
