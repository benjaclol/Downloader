import { invoke } from "@tauri-apps/api/core";
import type { AppMode, EnginesHealth } from "../types/engine";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function checkEngines(): Promise<EnginesHealth> {
  return invoke<EnginesHealth>("check_engines");
}

export async function getAppMode(): Promise<AppMode> {
  return invoke<AppMode>("get_app_mode");
}

export function formatEngineSource(source: string | null): string {
  switch (source) {
    case "updated":
      return "Actualizado localmente";
    case "bundled":
      return "Incluido en la aplicación";
    case "dev-sidecar":
      return "Sidecar de desarrollo";
    default:
      return "No disponible";
  }
}
