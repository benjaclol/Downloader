param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$Version = (Get-Content (Join-Path $RepoRoot "package.json") -Raw | ConvertFrom-Json).version
$TargetTriple = "x86_64-pc-windows-msvc"

$ReleaseExe = Join-Path $RepoRoot "src-tauri\target\release\downloader.exe"
$YtDlpSrc = Join-Path $RepoRoot "src-tauri\binaries\yt-dlp-$TargetTriple.exe"
$FfmpegSrc = Join-Path $RepoRoot "src-tauri\binaries\ffmpeg-$TargetTriple.exe"

if (-not (Test-Path $YtDlpSrc) -or -not (Test-Path $FfmpegSrc)) {
    throw "No se encontraron los sidecars en src-tauri\binaries\. Ejecuta .\scripts\fetch-binaries.ps1 primero."
}

if (-not $SkipBuild) {
    Write-Host "[portable] Compilando ejecutable de produccion (Tauri release sin instalador)..."
    Push-Location $RepoRoot
    try {
        npm.cmd run tauri build -- --no-bundle
        if ($LASTEXITCODE -ne 0) {
            throw "Fallo la compilacion release de Tauri."
        }
    }
    finally {
        Pop-Location
    }
}

if (-not (Test-Path $ReleaseExe)) {
    throw "No se encontro $ReleaseExe. Compila en modo release antes de empaquetar."
}

$PortableRoot = Join-Path $RepoRoot "portable"
$PortableDir = Join-Path $PortableRoot "Downloader-Portable"
$ZipPath = Join-Path $PortableRoot "Downloader-$Version-portable-win64.zip"

if (Test-Path $PortableDir) {
    Remove-Item -Path $PortableDir -Recurse -Force
}
if (Test-Path $ZipPath) {
    Remove-Item -Path $ZipPath -Force
}

New-Item -ItemType Directory -Path $PortableDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $PortableDir "data") -Force | Out-Null

Copy-Item -Path $ReleaseExe -Destination (Join-Path $PortableDir "Downloader.exe") -Force
Copy-Item -Path $YtDlpSrc -Destination (Join-Path $PortableDir "yt-dlp.exe") -Force
Copy-Item -Path $FfmpegSrc -Destination (Join-Path $PortableDir "ffmpeg.exe") -Force

Set-Content -Path (Join-Path $PortableDir "portable.flag") -Value "portable=true" -Encoding Ascii

$ReadmePortable = @"
Downloader $Version - Version Portable para Windows (x64)
=========================================================

Uso:
1. Copia esta carpeta completa a cualquier ubicacion o unidad USB.
2. Ejecuta Downloader.exe (no requiere instalacion ni permisos de administrador).
3. La configuracion (config.json) y las actualizaciones de yt-dlp.exe se guardan
   localmente dentro de la subcarpeta .\data\.

Requisitos del sistema:
- Windows 10 / 11 (64 bits) con Microsoft Edge WebView2 Runtime (incluido en Windows 10/11).
- No requiere Python, yt-dlp ni FFmpeg instalados previamente.
"@
Set-Content -Path (Join-Path $PortableDir "LEEME-PORTABLE.txt") -Value $ReadmePortable -Encoding UTF8

Write-Host "[portable] Generando paquete ZIP en $ZipPath..."
Compress-Archive -Path "$PortableDir\*" -DestinationPath $ZipPath -Force

Write-Host "[portable] Version portable generada correctamente:"
Write-Host "  Carpeta: $PortableDir"
Write-Host "  ZIP:     $ZipPath"
