use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("No se encontró el motor requerido: {0}")]
    EngineNotFound(String),

    #[error("Error al ejecutar el motor: {0}")]
    EngineExecution(String),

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
