//! Autoajuste de la ventana principal a la pantalla.
//!
//! Se trabaja en píxeles *lógicos* (los que ve el usuario tras el escalado
//! de Windows): un portátil 1080p al 150 % tiene 1280×720 lógicos y la
//! ventana de diseño (1180×760) no cabría.

use crate::settings;
use tauri::{LogicalSize, Runtime, WebviewWindow};

/// Tamaño de diseño de la ventana a escala 100 %.
const DESIGN: (f64, f64) = (1180.0, 760.0);

/// Área útil del monitor de la ventana (sin barra de tareas), en lógicos.
fn work_area<R: Runtime>(w: &WebviewWindow<R>) -> Option<(f64, f64)> {
    let m = w.current_monitor().ok().flatten().or_else(|| w.primary_monitor().ok().flatten())?;
    let area = m.work_area().size.to_logical::<f64>(m.scale_factor());
    Some((area.width, area.height))
}

/// Escala automática: más pequeña en pantallas bajas, más grande en las enormes.
fn auto_scale(height: f64) -> f64 {
    match height {
        h if h < 700.0 => 0.8,
        h if h < 780.0 => 0.86,
        h if h < 900.0 => 0.93,
        h if h > 1350.0 => 1.12,
        _ => 1.0,
    }
}

/// Escala efectiva: la elegida en Ajustes o la automática.
pub fn scale<R: Runtime>(w: &WebviewWindow<R>) -> f64 {
    let manual = settings::load().ui_scale;
    if manual > 0.0 {
        return manual.clamp(0.7, 1.5);
    }
    work_area(w).map(|(_, h)| auto_scale(h)).unwrap_or(1.0)
}

/// Aplica el zoom de la interfaz.
pub fn apply_zoom<R: Runtime>(w: &WebviewWindow<R>) {
    let _ = w.set_zoom(scale(w));
}

/// Al arrancar: zoom + tamaño de ventana que quepa siempre en la pantalla.
pub fn fit_on_start<R: Runtime>(w: &WebviewWindow<R>) {
    let z = scale(w);
    let _ = w.set_zoom(z);
    if let Some((aw, ah)) = work_area(w) {
        let width = (DESIGN.0 * z).min(aw * 0.94);
        let height = (DESIGN.1 * z).min(ah * 0.92);
        let _ = w.set_size(LogicalSize::new(width, height));
        let _ = w.center();
    }
}

#[cfg(test)]
mod t {
    #[test]
    fn scale_by_screen_height() {
        assert_eq!(super::auto_scale(672.0), 0.8); // 1080p al 150 % con barra de tareas
        assert_eq!(super::auto_scale(1032.0), 1.0); // 1080p al 100 %
        assert_eq!(super::auto_scale(1400.0), 1.12); // 1440p al 100 %
    }
}
