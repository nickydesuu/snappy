//! Paletas de color de Windows: un color base pinta el acento, el menú
//! Inicio, la barra de tareas y los bordes/títulos de todas las ventanas.
//!
//! Windows guarda el acento en varios sitios a la vez (Accent, DWM y
//! Personalize); Configuración solo deja elegirlo con sus combinaciones.
//! Aquí se escriben todos de forma coherente, con copia del original.

use crate::backup;
use crate::error::{Result, SnappyError};
use crate::registry::{self, Data, Hive};
use crate::tweaks::apply_sets;
use serde::Serialize;

const ID: &str = "palette";
const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const DWM: &str = r"Software\Microsoft\Windows\DWM";
const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

fn parse_hex(hex: &str) -> Result<[u8; 3]> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return Err(SnappyError::Command("Color no válido".into()));
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|_| SnappyError::Command("Color no válido".into()));
    Ok([byte(0)?, byte(2)?, byte(4)?])
}

/// Mezcla con blanco (`t > 0`) o negro (`t < 0`).
fn shade([r, g, b]: [u8; 3], t: f64) -> [u8; 3] {
    let f = |c: u8| {
        let c = c as f64;
        (if t >= 0.0 { c + (255.0 - c) * t } else { c * (1.0 + t) }).round() as u8
    };
    [f(r), f(g), f(b)]
}

/// Las 8 tonalidades de `AccentPalette` (de más clara a más oscura), RGBA.
fn accent_palette(base: [u8; 3]) -> Vec<u8> {
    [0.55, 0.35, 0.15, 0.0, -0.25, -0.45, -0.65, -0.35]
        .iter()
        .flat_map(|t| {
            let [r, g, b] = shade(base, *t);
            [r, g, b, 0]
        })
        .collect()
}

/// Formato ABGR que usan las claves de color de Windows.
fn abgr([r, g, b]: [u8; 3]) -> u32 {
    0xFF00_0000 | (b as u32) << 16 | (g as u32) << 8 | r as u32
}

/// Aplica la paleta. `taskbar`: teñir Inicio y barra de tareas.
/// `borders`: color en bordes y barras de título de las ventanas.
pub fn apply(hex: &str, taskbar: bool, borders: bool) -> Result<()> {
    let base = parse_hex(hex)?;
    let [r, g, b] = base;
    // Data::Binary necesita datos 'static: se reservan una vez (32 bytes).
    let palette: &'static [u8] = Box::leak(accent_palette(base).into_boxed_slice());
    let argb = 0xC400_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32;
    let sets = [
        (Hive::HKCU, ACCENT.to_string(), "AccentPalette", Data::Binary(palette)),
        (Hive::HKCU, ACCENT.to_string(), "AccentColorMenu", Data::Dword(abgr(base))),
        (Hive::HKCU, ACCENT.to_string(), "StartColorMenu", Data::Dword(abgr(shade(base, -0.45)))),
        (Hive::HKCU, DWM.to_string(), "AccentColor", Data::Dword(abgr(base))),
        (Hive::HKCU, DWM.to_string(), "ColorizationColor", Data::Dword(argb)),
        (Hive::HKCU, DWM.to_string(), "ColorizationAfterglow", Data::Dword(argb)),
        (Hive::HKCU, DWM.to_string(), "ColorPrevalence", Data::Dword(borders as u32)),
        (Hive::HKCU, PERSONALIZE.to_string(), "ColorPrevalence", Data::Dword(taskbar as u32)),
    ];
    // El backup se toma solo la primera vez: «Restaurar» vuelve siempre a tus colores originales.
    apply_sets(ID, &sets)
}

pub fn reset() -> Result<bool> {
    backup::restore(ID)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Current {
    /// Color de acento actual en #RRGGBB.
    pub color: Option<String>,
    pub taskbar: bool,
    pub borders: bool,
    /// Hay una paleta de Snappy aplicada (se puede restaurar).
    pub custom: bool,
}

pub fn current() -> Current {
    let color = registry::read_dword(Hive::HKCU, DWM, "AccentColor")
        .map(|c| format!("#{:02X}{:02X}{:02X}", c & 0xFF, (c >> 8) & 0xFF, (c >> 16) & 0xFF));
    Current {
        color,
        taskbar: registry::read_dword(Hive::HKCU, PERSONALIZE, "ColorPrevalence") == Some(1),
        borders: registry::read_dword(Hive::HKCU, DWM, "ColorPrevalence") == Some(1),
        custom: backup::exists(ID),
    }
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn colors() {
        assert_eq!(parse_hex("#2CE6D8").unwrap(), [0x2C, 0xE6, 0xD8]);
        assert_eq!(abgr([0x2C, 0xE6, 0xD8]), 0xFFD8E62C);
        let p = accent_palette([0x2C, 0xE6, 0xD8]);
        assert_eq!(p.len(), 32);
        assert_eq!(&p[12..15], &[0x2C, 0xE6, 0xD8]); // la 4.ª tonalidad es el color base
        assert!(parse_hex("xyz").is_err());
    }
}
