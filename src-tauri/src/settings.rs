//! Ajustes de la propia app en `%APPDATA%\Snappy\settings.json`.

use crate::backup;
use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Buscar actualizaciones al abrir Snappy.
    pub check_updates: bool,
    /// Escala de la interfaz. `0` = automática según la pantalla.
    pub ui_scale: f64,
    /// Esquina de la pantalla donde aparece el overlay (Alt+H).
    pub overlay_corner: Corner,
    /// El punto de restauración inicial ya se creó.
    pub restore_point_created: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { check_updates: true, ui_scale: 0.0, overlay_corner: Corner::TopLeft, restore_point_created: false }
    }
}

const FILE: &str = "settings.json";

pub fn load() -> Settings {
    fs::read(backup::data_file(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save(s: &Settings) -> Result<()> {
    fs::create_dir_all(backup::snappy_dir())?;
    fs::write(backup::data_file(FILE), serde_json::to_vec_pretty(s)?)?;
    Ok(())
}
