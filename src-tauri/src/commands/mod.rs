//! Comandos que el frontend llama con `invoke()`.
//!
//! Todo lo que toca el sistema corre en `spawn_blocking`: la ventana
//! nunca se congela mientras Rust trabaja.

pub mod app;
pub mod tools;
pub mod tweaks;

use crate::error::{Result, SnappyError};

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| SnappyError::Command(e.to_string()))?
}
