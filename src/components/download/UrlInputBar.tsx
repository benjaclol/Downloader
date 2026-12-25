import { useState } from "react";
import { ClipboardPaste, Loader2, Search, X } from "lucide-react";

interface UrlInputBarProps {
  url: string;
  onChangeUrl: (next: string) => void;
  onAnalyze: (targetUrl?: string) => void;
  onClear: () => void;
  analyzing: boolean;
  error: string | null;
}

export function UrlInputBar({
  url,
  onChangeUrl,
  onAnalyze,
  onClear,
  analyzing,
  error,
}: UrlInputBarProps) {
  const [dragActive, setDragActive] = useState(false);

  const handlePaste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text.trim()) {
        onChangeUrl(text.trim());
      }
    } catch {
      // El usuario puede pegar manualmente con Ctrl+V si el navegador restringe el portapapeles
    }
  };

  const handleDrop = (e: React.DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setDragActive(false);
    const dropped =
      e.dataTransfer.getData("text/uri-list") ||
      e.dataTransfer.getData("text/plain");
    const firstUrl = dropped
      .split(/\r?\n/)
      .map((line) => line.trim())
      .find((line) => line.length > 0 && !line.startsWith("#"));
    if (firstUrl) {
      onChangeUrl(firstUrl);
    }
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!analyzing) {
      onAnalyze();
    }
  };

  return (
    <div
      onDragOver={(e) => {
        e.preventDefault();
        setDragActive(true);
      }}
      onDragLeave={() => setDragActive(false)}
      onDrop={handleDrop}
      className={`rounded-xl border p-4 transition-colors ${
        dragActive
          ? "border-indigo-400 bg-indigo-500/10"
          : "border-zinc-800/90 bg-zinc-900/50"
      }`}
    >
      <form onSubmit={handleSubmit} className="flex flex-col gap-3 sm:flex-row">
        <div className="relative flex-1">
          <input
            type="url"
            value={url}
            onChange={(e) => onChangeUrl(e.target.value)}
            placeholder="Pega o arrastra aquí un enlace de YouTube u otra plataforma compatible..."
            disabled={analyzing}
            aria-label="Enlace multimedia"
            className="w-full rounded-lg border border-zinc-700/80 bg-zinc-950/80 py-2.5 pl-3.5 pr-10 text-sm text-zinc-100 placeholder:text-zinc-500 focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 disabled:opacity-60"
          />
          {url && !analyzing && (
            <button
              type="button"
              onClick={onClear}
              title="Limpiar enlace"
              aria-label="Limpiar enlace"
              className="absolute right-2.5 top-1/2 -translate-y-1/2 rounded-md p-1 text-zinc-400 transition-colors hover:bg-zinc-800 hover:text-zinc-200"
            >
              <X className="h-4 w-4" />
            </button>
          )}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => void handlePaste()}
            disabled={analyzing}
            title="Pegar desde el portapapeles"
            className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-700/80 bg-zinc-800/80 px-3 py-2.5 text-xs font-medium text-zinc-200 transition-colors hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <ClipboardPaste className="h-4 w-4" />
            <span>Pegar</span>
          </button>

          <button
            type="submit"
            disabled={analyzing || !url.trim()}
            className="inline-flex items-center gap-2 rounded-lg bg-indigo-600 px-4 py-2.5 text-xs font-semibold text-white transition-colors hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {analyzing ? (
              <>
                <Loader2 className="h-4 w-4 animate-spin" />
                <span>Analizando...</span>
              </>
            ) : (
              <>
                <Search className="h-4 w-4" />
                <span>Analizar</span>
              </>
            )}
          </button>
        </div>
      </form>

      {dragActive && (
        <p className="mt-2 text-xs text-indigo-300">
          Suelta el enlace para cargarlo en el campo de análisis.
        </p>
      )}

      {error && (
        <p className="mt-3 rounded-lg border border-rose-500/25 bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
          {error}
        </p>
      )}
    </div>
  );
}
