import { FileEdit, FolderOpen, Subtitles } from "lucide-react";
import type { SubtitleOption } from "../../types/media";

interface ExtraOptionsProps {
  outputDir: string;
  onPickFolder: () => void;
  customFilename: string;
  onChangeFilename: (name: string) => void;
  subtitles: SubtitleOption[];
  downloadSubtitles: boolean;
  onToggleSubtitles: (enabled: boolean) => void;
  selectedSubtitleLang: string;
  onChangeSubtitleLang: (code: string) => void;
  disabled?: boolean;
}

export function ExtraOptions({
  outputDir,
  onPickFolder,
  customFilename,
  onChangeFilename,
  subtitles,
  downloadSubtitles,
  onToggleSubtitles,
  selectedSubtitleLang,
  onChangeSubtitleLang,
  disabled = false,
}: ExtraOptionsProps) {
  const hasSubtitles = subtitles.length > 0;

  return (
    <div className="rounded-xl border border-zinc-800/90 bg-zinc-900/50 p-4">
      <h3 className="mb-3 text-sm font-semibold text-zinc-100">
        Opciones adicionales
      </h3>

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <div className="md:col-span-2">
          <label className="mb-1.5 flex items-center gap-1.5 text-xs font-medium text-zinc-300">
            <FolderOpen className="h-3.5 w-3.5 text-zinc-400" />
            Carpeta de destino
          </label>
          <div className="flex gap-2">
            <input
              type="text"
              value={outputDir}
              readOnly
              placeholder="Selecciona una carpeta de destino"
              className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-200 placeholder:text-zinc-500 focus:outline-none"
            />
            <button
              type="button"
              disabled={disabled}
              onClick={onPickFolder}
              className="shrink-0 rounded-lg border border-zinc-700/80 bg-zinc-800/80 px-3.5 py-2 text-xs font-medium text-zinc-200 transition-colors hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
            >
              Elegir carpeta
            </button>
          </div>
        </div>

        <div>
          <label
            htmlFor="custom-filename"
            className="mb-1.5 flex items-center gap-1.5 text-xs font-medium text-zinc-300"
          >
            <FileEdit className="h-3.5 w-3.5 text-zinc-400" />
            Nombre de archivo personalizado (opcional)
          </label>
          <input
            id="custom-filename"
            type="text"
            value={customFilename}
            disabled={disabled}
            onChange={(e) => onChangeFilename(e.target.value)}
            placeholder="Dejar vacío para usar el título original"
            className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 disabled:opacity-50"
          />
        </div>

        <div>
          <div className="mb-1.5 flex items-center justify-between">
            <label
              htmlFor="subtitle-lang"
              className="flex items-center gap-1.5 text-xs font-medium text-zinc-300"
            >
              <Subtitles className="h-3.5 w-3.5 text-zinc-400" />
              Subtítulos
            </label>
            <label className="inline-flex cursor-pointer items-center gap-2 text-xs text-zinc-400">
              <input
                type="checkbox"
                checked={downloadSubtitles && hasSubtitles}
                disabled={disabled || !hasSubtitles}
                onChange={(e) => onToggleSubtitles(e.target.checked)}
                className="h-3.5 w-3.5 rounded border-zinc-700 bg-zinc-900 text-indigo-500 focus:ring-indigo-500/30 disabled:opacity-40"
              />
              <span>{hasSubtitles ? "Incluir subtítulos" : "No disponibles"}</span>
            </label>
          </div>

          <select
            id="subtitle-lang"
            value={selectedSubtitleLang}
            disabled={disabled || !hasSubtitles || !downloadSubtitles}
            onChange={(e) => onChangeSubtitleLang(e.target.value)}
            className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {hasSubtitles ? (
              subtitles.map((sub) => (
                <option key={sub.code} value={sub.code}>
                  {sub.name} ({sub.code}){sub.isAuto ? " · Automático" : ""}
                </option>
              ))
            ) : (
              <option value="">Sin subtítulos disponibles</option>
            )}
          </select>
        </div>
      </div>
    </div>
  );
}
