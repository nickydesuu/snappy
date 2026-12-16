//! Tipo de error único de Snappy.
//!
//! Todo lo que puede fallar (Registro, archivos, comandos del sistema)
//! acaba aquí. Se serializa como texto para que el frontend lo muestre
//! directamente en un aviso.

use std::io;

#[derive(Debug, thiserror::Error)]
pub enum SnappyError {
    #[error("Se necesitan permisos de administrador para este cambio")]
    NeedsAdmin,

    #[error("Error de E/S: {0}")]
    Io(io::Error),

    #[error("Copia de seguridad dañada: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Tweak desconocido: {0}")]
    UnknownTweak(String),

    #[error("{0}")]
    Command(String),
}

// Implementación manual (en vez de #[from]) para convertir
// "acceso denegado" en un mensaje claro de permisos.
impl From<io::Error> for SnappyError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::PermissionDenied {
            SnappyError::NeedsAdmin
        } else {
            SnappyError::Io(e)
        }
    }
}

impl serde::Serialize for SnappyError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, SnappyError>;
