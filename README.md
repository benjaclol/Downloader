# Downloader — Descargador Multimedia para Windows

Aplicación de escritorio local para Windows desarrollada con **Tauri v2**, **Rust**, **React**, **Tailwind CSS**, **yt-dlp** y **FFmpeg**.

Diseñada exclusivamente para uso personal: 100 % local, sin servidor, sin cuentas de usuario, sin base de datos, sin historial permanente y sin telemetría.

## Características principales

- **3 secciones minimalistas:** `Descargar`, `Descargas` y `Configuración` (modo oscuro predeterminado, con soporte de tema claro y sistema).
- **Análisis de enlaces:** validación estricta de URLs, arrastrar y soltar, detección opcional del portapapeles con consentimiento, vista previa completa (miniatura, título, canal, plataforma, duración, tamaño estimado, subtítulos y listas de reproducción).
- **Formatos reales:** video MP4 (`360p`–`2160p` y mejor calidad disponible, mostrando solo resoluciones existentes) y audio (`MP3`, `M4A`, `WAV`, `OPUS`) con FFmpeg integrado evitando recodificaciones innecesarias.
- **Administrador de descargas en memoria:** cola secuencial o simultánea (límite inicial de 3 descargas simultáneas), progreso real en tiempo real, pausa/reanudación (`--continue`), cancelación con limpieza de parciales y Win32 Job Objects para evitar procesos huérfanos.
- **Motores integrados:** `yt-dlp.exe` y `ffmpeg.exe` empaquetados como sidecars, con verificación de estado/versión y actualizador controlado de `yt-dlp` desde GitHub oficial con verificación SHA-256 y rollback automático.
- **Distribución dual:** instalador de Windows (NSIS `.exe`) y versión portable (`portable.flag`).

## Requisitos para compilar desde el código fuente

- Windows 10 / 11 (64 bits)
- **Rust** (`rustup`, target `x86_64-pc-windows-msvc`)
- **Visual Studio 2022 Build Tools** (carga de trabajo *Desarrollo para el escritorio con C++*)
- **Node.js LTS** (`npm`)

## Preparación del entorno

1. Instalar dependencias de frontend:

```powershell
npm install
```

2. Descargar y verificar con SHA-256 los sidecars oficiales (`yt-dlp.exe` y `ffmpeg.exe`):

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-binaries.ps1
```

## Ejecución en desarrollo

```powershell
npm run tauri dev
```

## Pruebas y verificación de calidad

```powershell
# Frontend (TypeScript + build + Vitest)
npm run build
npm run test

# Backend Rust (Clippy estricto + pruebas unitarias)
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# Pruebas de integración en vivo (requieren conexión a internet)
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

## Compilación y distribución

### A. Instalador de Windows (NSIS)

Genera el instalador `.exe` en `src-tauri/target/release/bundle/nsis/` con accesos directos en escritorio y menú inicio, desinstalador y los motores `yt-dlp.exe` y `ffmpeg.exe` incluidos:

```powershell
npm run tauri build -- --bundles nsis
```

### B. Versión portable

Genera la carpeta autónoma `portable/Downloader-Portable/` y el paquete `portable/Downloader-<version>-portable-win64.zip` (incluye `Downloader.exe`, `yt-dlp.exe`, `ffmpeg.exe` y `portable.flag`):

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-portable.ps1
```

Si ya compilaste el instalador NSIS previamente, puedes reutilizar el binario release sin recompilar:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-portable.ps1 -SkipBuild
```

test
