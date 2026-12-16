//! Tweaks y perfiles de 1 clic.

use super::blocking;
use crate::error::Result;
use crate::profiles;
use crate::system;
use crate::tweaks::{self, TweakInfo};
use serde::Serialize;
use std::collections::HashMap;

#[tauri::command]
pub fn list_tweaks() -> Vec<TweakInfo> {
    tweaks::all().map(|t| t.info()).collect()
}

/// Estado real (aplicado o no) de cada tweak, leído del sistema.
#[tauri::command]
pub async fn get_states() -> Result<HashMap<&'static str, bool>> {
    blocking(|| Ok(tweaks::all().map(|t| (t.id, t.is_applied())).collect())).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetResult {
    pub enabled: bool,
    pub restart_explorer: bool,
    pub restart_pc: bool,
}

#[tauri::command]
pub async fn set_tweak(id: String, enabled: bool) -> Result<SetResult> {
    blocking(move || {
        let t = tweaks::find(&id)?;
        if enabled {
            t.apply()?;
        } else {
            t.revert()?;
        }
        system::broadcast_settings_change();
        Ok(SetResult { enabled: t.is_applied(), restart_explorer: t.restart_explorer, restart_pc: t.restart_pc })
    })
    .await
}

/// Revierte todos los tweaks con copia de seguridad. Devuelve cuántos.
#[tauri::command]
pub async fn revert_all() -> Result<usize> {
    blocking(|| {
        let mut n = 0;
        for t in tweaks::all().filter(|t| t.has_backup()) {
            t.revert()?;
            n += 1;
        }
        system::broadcast_settings_change();
        Ok(n)
    })
    .await
}

/// Perfil → ids de sus tweaks (la interfaz los aplica uno a uno y lo anima).
#[tauri::command]
pub fn list_profiles() -> HashMap<&'static str, &'static [&'static str]> {
    profiles::PROFILES.iter().map(|p| (p.id, p.tweaks)).collect()
}

#[tauri::command]
pub async fn restart_explorer() -> Result<()> {
    system::restart_explorer().await
}
