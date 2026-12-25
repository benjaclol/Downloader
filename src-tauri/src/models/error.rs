use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("URL no válida: {0}")]
    InvalidUrl(String),

    #[error("Parámetro no válido: {0}")]
    InvalidInput(String),

    #[error("No se encontró el motor requerido: {0}")]
    EngineNotFound(String),

    #[error("Error al ejecutar el motor: {0}")]
    EngineExecution(String),

    #[error("No se pudo analizar el enlace: {0}")]
    AnalysisFailed(String),

    #[error("La descarga falló: {0}")]
    DownloadFailed(String),

    #[error("La descarga fue cancelada.")]
    Cancelled,

    #[error("Contenido no disponible o privado: {0}")]
    ContentUnavailable(String),

    #[error("Este contenido está protegido por DRM o restricciones de acceso y no puede descargarse.")]
    DrmProtected,

    #[error("Error de conexión al consultar la plataforma: {0}")]
    NetworkError(String),

    #[error("No se pudieron interpretar los metadatos devueltos por yt-dlp: {0}")]
    ParseError(String),

    #[error("Error de entrada/salida: {0}")]
    Io(#[from] std::io::Error),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
