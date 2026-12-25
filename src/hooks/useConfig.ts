import { useCallback, useEffect, useState } from "react";
import {
  getConfig,
  isTauriRuntime,
  saveConfig as persistConfig,
} from "../services/tauri";
import type { AppConfig, ThemePreference } from "../types/config";

const FALLBACK_CONFIG: AppConfig = {
  defaultDownloadDir: "",
  defaultVideoQuality: "best",
  defaultAudioFormat: "mp3",
  downloadMode: "simultaneous",
  maxConcurrentDownloads: 3,
  speedLimit: null,
  notificationsEnabled: true,
  clipboardDetectionEnabled: false,
  theme: "dark",
};

function applyTheme(theme: ThemePreference) {
  const root = document.documentElement;
  const prefersDark =
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches;

  const useLight = theme === "light" || (theme === "system" && !prefersDark);
  root.classList.toggle("light", useLight);
  root.classList.toggle("dark", !useLight);
}

export function useConfig() {
  const [config, setConfig] = useState<AppConfig>(FALLBACK_CONFIG);
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    applyTheme(config.theme);
  }, [config.theme]);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setLoaded(true);
      return;
    }

    void getConfig()
      .then((cfg) => {
        setConfig(cfg);
        applyTheme(cfg.theme);
      })
      .catch(() => {})
      .finally(() => setLoaded(true));
  }, []);

  const updateConfig = useCallback(async (next: AppConfig) => {
    if (!isTauriRuntime()) {
      setConfig(next);
      applyTheme(next.theme);
      return next;
    }
    const saved = await persistConfig(next);
    setConfig(saved);
    applyTheme(saved.theme);
    return saved;
  }, []);

  return { config, loaded, updateConfig };
}
