param(
    [switch]$Force
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$RepoRoot = Split-Path -Parent $PSScriptRoot
$BinariesDir = Join-Path $RepoRoot "src-tauri\binaries"
$TargetTriple = "x86_64-pc-windows-msvc"

$YtDlpDest = Join-Path $BinariesDir "yt-dlp-$TargetTriple.exe"
$FfmpegDest = Join-Path $BinariesDir "ffmpeg-$TargetTriple.exe"

if (-not (Test-Path $BinariesDir)) {
    New-Item -ItemType Directory -Path $BinariesDir -Force | Out-Null
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("downloader-binaries-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
    # 1. Descargar y verificar yt-dlp.exe oficial
    if ($Force -or -not (Test-Path $YtDlpDest)) {
        Write-Host "[yt-dlp] Descargando ultima version oficial y SHA2-256SUMS..."
        $ytDlpTmp = Join-Path $TempDir "yt-dlp.exe"
        $sumsTmp = Join-Path $TempDir "SHA2-256SUMS"

        Invoke-WebRequest -Uri "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" -OutFile $ytDlpTmp -UseBasicParsing
        Invoke-WebRequest -Uri "https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS" -OutFile $sumsTmp -UseBasicParsing

        $expectedLine = Get-Content $sumsTmp | Where-Object { $_ -match "\syt-dlp\.exe$" } | Select-Object -First 1
        if (-not $expectedLine) {
            throw "No se encontro el hash de yt-dlp.exe en SHA2-256SUMS."
        }
        $expectedHash = ($expectedLine -split "\s+")[0].Trim().ToUpperInvariant()
        $actualHash = (Get-FileHash -Path $ytDlpTmp -Algorithm SHA256).Hash.ToUpperInvariant()

        if ($actualHash -ne $expectedHash) {
            throw "Verificacion SHA-256 fallida para yt-dlp.exe. Esperado: $expectedHash, Obtenido: $actualHash"
        }

        Copy-Item -Path $ytDlpTmp -Destination $YtDlpDest -Force
        Write-Host "[yt-dlp] Verificado OK (SHA-256: $actualHash)"
    } else {
        Write-Host "[yt-dlp] Ya existe en $YtDlpDest (usa -Force para reinstalar)."
    }

    # 2. Descargar y verificar ffmpeg.exe oficial (gyan.dev, recomendado en ffmpeg.org)
    if ($Force -or -not (Test-Path $FfmpegDest)) {
        Write-Host "[ffmpeg] Descargando compilacion oficial Windows essentials y SHA-256..."
        $ffmpegZip = Join-Path $TempDir "ffmpeg-release-essentials.zip"
        $ffmpegSha = Join-Path $TempDir "ffmpeg-release-essentials.zip.sha256"

        Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip" -OutFile $ffmpegZip -UseBasicParsing
        Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256" -OutFile $ffmpegSha -UseBasicParsing

        $expectedFfmpegHash = (Get-Content $ffmpegSha -Raw).Trim().Split()[0].ToUpperInvariant()
        $actualFfmpegHash = (Get-FileHash -Path $ffmpegZip -Algorithm SHA256).Hash.ToUpperInvariant()

        if ($actualFfmpegHash -ne $expectedFfmpegHash) {
            throw "Verificacion SHA-256 fallida para ffmpeg. Esperado: $expectedFfmpegHash, Obtenido: $actualFfmpegHash"
        }

        Write-Host "[ffmpeg] SHA-256 verificado OK. Extrayendo ffmpeg.exe..."
        $extractDir = Join-Path $TempDir "ffmpeg-extracted"
        Expand-Archive -Path $ffmpegZip -DestinationPath $extractDir -Force

        $ffmpegExe = Get-ChildItem -Path $extractDir -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
        if (-not $ffmpegExe) {
            throw "No se encontro ffmpeg.exe dentro del archivo descargado."
        }

        Copy-Item -Path $ffmpegExe.FullName -Destination $FfmpegDest -Force
        Write-Host "[ffmpeg] Instalado correctamente en $FfmpegDest"
    } else {
        Write-Host "[ffmpeg] Ya existe en $FfmpegDest (usa -Force para reinstalar)."
    }
}
finally {
    if (Test-Path $TempDir) {
        Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}

Write-Host "Sidecars listos."
