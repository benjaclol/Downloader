import { useCallback, useEffect, useState } from "react";
import { Sidebar } from "./components/layout/Sidebar";
import { useConfig } from "./hooks/useConfig";
import { useDownloads } from "./hooks/useDownloads";
import { DownloadPage } from "./pages/DownloadPage";
import { DownloadsPage } from "./pages/DownloadsPage";
import { SettingsPage } from "./pages/SettingsPage";
import { checkEngines, isTauriRuntime } from "./services/tauri";
import type { AppSection, EnginesHealth } from "./types/engine";

export function App() {
  const [activeSection, setActiveSection] = useState<AppSection>("download");
  const [enginesHealth, setEnginesHealth] = useState<EnginesHealth | null>(null);
  const [checkingEngines, setCheckingEngines] = useState(false);
  const [engineCheckError, setEngineCheckError] = useState<string | null>(null);

  const { config, updateConfig } = useConfig();
  const downloads = useDownloads();

  const runEngineCheck = useCallback(async () => {
    if (!isTauriRuntime()) {
      setEngineCheckError(
        "La comprobación de motores requiere ejecutarse dentro de la aplicación de escritorio Tauri."
      );
      return;
    }

    setCheckingEngines(true);
    setEngineCheckError(null);
    try {
      const result = await checkEngines();
      setEnginesHealth(result);
    } catch (err) {
      setEngineCheckError(
        err instanceof Error
          ? err.message
          : "No se pudo comprobar el estado de los motores."
      );
    } finally {
      setCheckingEngines(false);
    }
  }, []);

  useEffect(() => {
    void runEngineCheck();
  }, [runEngineCheck]);

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-zinc-950 text-zinc-100">
      <Sidebar
        activeSection={activeSection}
        onSelectSection={setActiveSection}
        enginesHealth={enginesHealth}
        checkingEngines={checkingEngines}
        activeDownloadsCount={downloads.activeCount}
      />

      <main className="flex-1 overflow-y-auto px-8 py-7">
        {activeSection === "download" && (
          <DownloadPage
            config={config}
            onEnqueueDownload={downloads.enqueue}
            onGoToDownloads={() => setActiveSection("downloads")}
          />
        )}
        {activeSection === "downloads" && (
          <DownloadsPage
            tasks={downloads.tasks}
            actionError={downloads.actionError}
            onPause={(id) => void downloads.pause(id)}
            onResume={(id) => void downloads.resume(id)}
            onCancel={(id) => void downloads.cancel(id)}
            onRetry={(id) => void downloads.retry(id)}
            onRemove={(id) => void downloads.remove(id)}
            onOpenFolder={(path) => void downloads.openFolder(path)}
          />
        )}
        {activeSection === "settings" && (
          <SettingsPage
            config={config}
            onSaveConfig={updateConfig}
            enginesHealth={enginesHealth}
            checkingEngines={checkingEngines}
            engineCheckError={engineCheckError}
            onRecheckEngines={() => void runEngineCheck()}
          />
        )}
      </main>
    </div>
  );
}

export default App;
