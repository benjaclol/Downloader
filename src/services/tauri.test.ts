import { describe, expect, it } from "vitest";
import { formatEngineSource, isTauriRuntime } from "./tauri";

describe("tauri service helpers", () => {
  it("formats engine sources in Spanish", () => {
    expect(formatEngineSource("updated")).toBe("Actualizado localmente");
    expect(formatEngineSource("bundled")).toBe("Incluido en la aplicación");
    expect(formatEngineSource("dev-sidecar")).toBe("Sidecar de desarrollo");
    expect(formatEngineSource(null)).toBe("No disponible");
  });

  it("returns false for isTauriRuntime in Node test environment", () => {
    expect(isTauriRuntime()).toBe(false);
  });
});
