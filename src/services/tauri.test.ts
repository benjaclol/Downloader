import { describe, expect, it } from "vitest";
import {
  formatBytes,
  formatDuration,
  formatEngineSource,
  formatSpeed,
  isLikelyHttpUrl,
  isTauriRuntime,
} from "./tauri";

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

  it("formats durations accurately", () => {
    expect(formatDuration(null)).toBe("No disponible");
    expect(formatDuration(65)).toBe("1:05");
    expect(formatDuration(3661)).toBe("1:01:01");
  });

  it("formats byte sizes accurately", () => {
    expect(formatBytes(null)).toBe("No disponible");
    expect(formatBytes(0)).toBe("No disponible");
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1024 * 1024 * 25)).toBe("25.0 MB");
  });

  it("formats speed accurately", () => {
    expect(formatSpeed(null)).toBe("No disponible");
    expect(formatSpeed(0)).toBe("No disponible");
    expect(formatSpeed(1024 * 1024 * 3.5)).toBe("3.5 MB/s");
  });

  it("validates http/https URLs and rejects unsafe strings", () => {
    expect(isLikelyHttpUrl("https://www.youtube.com/watch?v=dQw4w9WgXcQ")).toBe(
      true
    );
    expect(isLikelyHttpUrl("http://vimeo.com/12345")).toBe(true);
    expect(isLikelyHttpUrl("--exec calc.exe")).toBe(false);
    expect(isLikelyHttpUrl("javascript:alert(1)")).toBe(false);
    expect(isLikelyHttpUrl("not a url")).toBe(false);
  });
});
