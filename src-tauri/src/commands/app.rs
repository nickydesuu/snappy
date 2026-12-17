//! Estado de la app, ajustes, monitor/overlay y benchmark.

use super::blocking;
use crate::error::{Result, SnappyError};
use crate::settings::{self, Corner, Settings};
use crate::{backup, bench, layout, monitor, system};
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const REPO_URL: &str = "https://github.com/nickydesuu/snappy";

#[tauri::command]
pub async fn system_info() -> Result<system::SystemInfo> {
    blocking(|| Ok(system::system_info())).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub elevated: bool,
    pub backups: usize,
    pub restore_point_created: bool,
}

#[tauri::command]
pub fn app_status() -> AppStatus {
    AppStatus {
        elevated: system::is_elevated(),
        backups: backup::count(),
        restore_point_created: settings::load().restore_point_created,
    }
}

#[tauri::command]
pub async fn create_restore_point() -> Result<()> {
    system::create_restore_point().await?;
    let mut s = settings::load();
    s.restore_point_created = true;
    settings::save(&s)
}

/// Primer arranque con permisos de admin: crea el punto de restauración una sola vez.
#[tauri::command]
pub async fn ensure_restore_point() -> Result<bool> {
    if settings::load().restore_point_created || !system::is_elevated() {
        return Ok(false);
    }
    create_restore_point().await?;
    Ok(true)
}

// ───────── Ajustes ─────────

#[tauri::command]
pub fn get_settings() -> Settings {
    settings::load()
}

/// Guarda los ajustes y aplica al momento los que se ven (escala de la interfaz).
#[tauri::command]
pub fn set_settings(app: AppHandle, value: Settings) -> Result<()> {
    settings::save(&value)?;
    if let Some(w) = app.get_webview_window("main") {
        layout::apply_zoom(&w);
    }
    Ok(())
}

#[tauri::command]
pub fn open_data_folder() -> Result<()> {
    let dir = backup::snappy_dir();
    std::fs::create_dir_all(&dir)?;
    system::open_folder(&dir)
}

#[tauri::command]
pub fn open_repo() -> Result<()> {
    system::open_url(REPO_URL)
}

// ───────── Monitor y overlay ─────────

#[tauri::command]
pub async fn hw_snapshot() -> Result<monitor::Snapshot> {
    blocking(|| Ok(monitor::snapshot())).await
}

/// `async`: en Windows, crear una ventana desde un comando síncrono puede bloquear la app.
#[tauri::command]
pub async fn toggle_overlay(app: AppHandle) -> Result<bool> {
    toggle_overlay_window(&app)
}

const OVERLAY_SIZE: (f64, f64) = (236.0, 178.0);
const OVERLAY_MARGIN: f64 = 16.0;

/// Posición del overlay según la esquina elegida en Ajustes.
fn overlay_position(app: &AppHandle) -> (f64, f64) {
    let Ok(Some(m)) = app.primary_monitor() else { return (OVERLAY_MARGIN, OVERLAY_MARGIN) };
    let scale = m.scale_factor();
    let size = m.size().to_logical::<f64>(scale);
    let origin = m.position().to_logical::<f64>(scale);
    let (w, h) = OVERLAY_SIZE;
    let left = origin.x + OVERLAY_MARGIN;
    let right = origin.x + size.width - w - OVERLAY_MARGIN;
    let top = origin.y + OVERLAY_MARGIN;
    let bottom = origin.y + size.height - h - OVERLAY_MARGIN * 4.0; // por encima de la barra de tareas
    match settings::load().overlay_corner {
        Corner::TopLeft => (left, top),
        Corner::TopRight => (right, top),
        Corner::BottomLeft => (left, bottom),
        Corner::BottomRight => (right, bottom),
    }
}

/// Abre o cierra el overlay de monitorización (también con Alt+H).
pub fn toggle_overlay_window(app: &AppHandle) -> Result<bool> {
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.close();
        return Ok(false);
    }
    let (x, y) = overlay_position(app);
    let w = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
        .title("Snappy Monitor")
        .inner_size(OVERLAY_SIZE.0, OVERLAY_SIZE.1)
        .position(x, y)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .build()
        .map_err(|e| SnappyError::Command(e.to_string()))?;
    // Los clics atraviesan el overlay: no molesta al jugar.
    let _ = w.set_ignore_cursor_events(true);
    Ok(true)
}

// ───────── Benchmark ─────────

#[tauri::command]
pub async fn bench_cpu() -> Result<bench::CpuResult> {
    blocking(|| Ok(bench::cpu_bench())).await
}

#[tauri::command]
pub async fn bench_save(result: serde_json::Value) -> Result<Vec<serde_json::Value>> {
    blocking(move || bench::save(result)).await
}

#[tauri::command]
pub fn bench_history() -> Vec<serde_json::Value> {
    bench::history()
}

#[tauri::command]
pub fn bench_clear() -> Result<()> {
    bench::clear()
}

// ───────── Paletas de color ─────────

#[tauri::command]
pub fn palette_current() -> crate::palette::Current {
    crate::palette::current()
}

#[tauri::command]
pub async fn palette_apply(color: String, taskbar: bool, borders: bool) -> Result<()> {
    blocking(move || {
        crate::palette::apply(&color, taskbar, borders)?;
        system::broadcast_settings_change();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn palette_reset() -> Result<bool> {
    blocking(|| {
        let restored = crate::palette::reset()?;
        system::broadcast_settings_change();
        Ok(restored)
    })
    .await
}

#[tauri::command]
pub async fn bench_system() -> Result<bench::SystemResult> {
    blocking(bench::system_bench).await
}
