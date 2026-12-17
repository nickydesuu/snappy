//! Mantenimiento, desinstalador, DNS, juegos y Steam.

use super::blocking;
use crate::error::Result;
use crate::{games, tools, tweaks};
use std::collections::HashMap;

#[tauri::command]
pub async fn clean_scan() -> Result<Vec<tools::CleanCategory>> {
    blocking(|| Ok(tools::clean_scan())).await
}

#[tauri::command]
pub async fn clean_run(ids: Vec<String>, recycle_bin: bool) -> Result<u64> {
    blocking(move || {
        let freed = tools::clean_run(&ids);
        if recycle_bin {
            tools::empty_recycle_bin()?;
        }
        Ok(freed)
    })
    .await
}

#[tauri::command]
pub async fn optimize_drives() -> Result<Vec<tools::DriveResult>> {
    tools::optimize_drives().await
}

#[tauri::command]
pub async fn repair_system() -> Result<String> {
    tools::repair_system().await
}

#[tauri::command]
pub async fn fix_defender() -> Result<String> {
    tools::fix_defender().await
}

#[tauri::command]
pub fn open_driver_page(vendor: String) -> Result<()> {
    tools::driver_page(&vendor)
}

#[tauri::command]
pub async fn bloat_list() -> Result<Vec<tools::BloatApp>> {
    tools::bloat_list().await
}

#[tauri::command]
pub async fn bloat_remove(ids: Vec<String>) -> Result<Vec<String>> {
    tools::bloat_remove(ids).await
}

#[tauri::command]
pub async fn dns_test() -> Result<Vec<tools::DnsProvider>> {
    blocking(|| Ok(tools::dns_test())).await
}

#[tauri::command]
pub async fn dns_current() -> Result<String> {
    tools::dns_current().await
}

#[tauri::command]
pub async fn dns_set(id: String) -> Result<()> {
    tools::dns_set(id).await
}

#[tauri::command]
pub async fn games_list() -> Result<Vec<games::GameStatus>> {
    blocking(|| Ok(games::list())).await
}

#[tauri::command]
pub async fn game_apply(id: String, choices: HashMap<String, String>, read_only: bool) -> Result<usize> {
    blocking(move || games::apply(&id, &choices, read_only)).await
}

#[tauri::command]
pub async fn game_restore(id: String) -> Result<usize> {
    blocking(move || games::restore(&id)).await
}

#[tauri::command]
pub async fn steam_restart_webhelper() -> Result<()> {
    blocking(tweaks::restart_steam_webhelper).await
}

#[tauri::command]
pub fn app_installed(id: String) -> bool {
    tools::app_installed(&id)
}

#[tauri::command]
pub async fn install_app(id: String) -> Result<String> {
    tools::install_app(id).await
}

#[tauri::command]
pub async fn steam_shutdown() -> Result<()> {
    blocking(tweaks::shutdown_steam).await
}
