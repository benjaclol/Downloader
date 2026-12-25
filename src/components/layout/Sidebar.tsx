import { Download, ListVideo, Settings } from "lucide-react";
import type { AppSection, EnginesHealth } from "../../types/engine";

interface SidebarProps {
  activeSection: AppSection;
  onSelectSection: (section: AppSection) => void;
  enginesHealth: EnginesHealth | null;
  checkingEngines: boolean;
  activeDownloadsCount: number;
}

const NAV_ITEMS: { id: AppSection; label: string; icon: typeof Download }[] = [
  { id: "download", label: "Descargar", icon: Download },
  { id: "downloads", label: "Descargas", icon: ListVideo },
  { id: "settings", label: "Configuración", icon: Settings },
];

export function Sidebar({
  activeSection,
  onSelectSection,
  enginesHealth,
  checkingEngines,
  activeDownloadsCount,
}: SidebarProps) {
  const allReady =
    enginesHealth !== null &&
    enginesHealth.ytDlp.status === "ready" &&
    enginesHealth.ffmpeg.status === "ready";

  return (
    <aside className="flex h-full w-60 shrink-0 flex-col border-r border-zinc-800/80 bg-zinc-900/60 px-3 py-5">
      <div className="mb-6 flex items-center gap-3 px-3">
        <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-indigo-500/20 text-indigo-400 ring-1 ring-indigo-500/30">
          <Download className="h-5 w-5" />
        </div>
        <div>
          <h1 className="text-sm font-semibold tracking-tight text-zinc-100">
            Downloader
          </h1>
          <p className="text-xs text-zinc-400">
            {enginesHealth?.appMode === "portable"
              ? "Modo portable"
              : "Local · Windows"}
          </p>
        </div>
      </div>

      <nav className="flex flex-1 flex-col gap-1" aria-label="Navegación principal">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activeSection === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onSelectSection(item.id)}
              className={`flex items-center justify-between rounded-lg px-3 py-2.5 text-sm font-medium transition-colors ${
                active
                  ? "bg-indigo-500/15 text-indigo-300 ring-1 ring-indigo-500/30"
                  : "text-zinc-400 hover:bg-zinc-800/70 hover:text-zinc-100"
              }`}
            >
              <span className="flex items-center gap-3">
                <Icon className="h-4 w-4 shrink-0" />
                <span>{item.label}</span>
              </span>

              {item.id === "downloads" && activeDownloadsCount > 0 && (
                <span className="rounded-full bg-indigo-500/20 px-2 py-0.5 font-mono text-[11px] font-semibold text-indigo-300">
                  {activeDownloadsCount}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="mt-4 rounded-lg border border-zinc-800/80 bg-zinc-950/60 p-3">
        <div className="flex items-center justify-between text-xs">
          <span className="font-medium text-zinc-400">Motores</span>
          <span
            className={`inline-flex items-center gap-1.5 font-medium ${
              checkingEngines
                ? "text-amber-400"
                : allReady
                  ? "text-emerald-400"
                  : "text-rose-400"
            }`}
          >
            <span
              className={`h-2 w-2 rounded-full ${
                checkingEngines
                  ? "animate-pulse bg-amber-400"
                  : allReady
                    ? "bg-emerald-400"
                    : "bg-rose-400"
              }`}
            />
            {checkingEngines
              ? "Comprobando..."
              : allReady
                ? "Operativos"
                : "Requiere atención"}
          </span>
        </div>
      </div>
    </aside>
  );
}
