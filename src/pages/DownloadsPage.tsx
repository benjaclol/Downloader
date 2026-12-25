import { ListVideo } from "lucide-react";

export function DownloadsPage() {
  return (
    <section className="mx-auto flex max-w-4xl flex-col gap-6">
      <header>
        <h2 className="text-xl font-semibold tracking-tight text-zinc-100">
          Descargas
        </h2>
        <p className="mt-1 text-sm text-zinc-400">
          Cola de descargas activas, pendientes y completadas durante la sesión actual.
        </p>
      </header>

      <div className="flex flex-col items-center justify-center rounded-xl border border-dashed border-zinc-800 bg-zinc-900/40 px-6 py-16 text-center">
        <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-xl bg-zinc-800/80 text-zinc-400">
          <ListVideo className="h-6 w-6" />
        </div>
        <h3 className="text-sm font-medium text-zinc-200">
          No hay descargas en esta sesión
        </h3>
        <p className="mt-1.5 max-w-md text-xs leading-relaxed text-zinc-400">
          El motor de descargas y la administración de cola en tiempo real se implementarán en las Etapas 3 y 4.
        </p>
      </div>
    </section>
  );
}
