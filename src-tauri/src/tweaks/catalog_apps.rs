//! Bloque «Apps»: Vivaldi y Steam (Brave y Firefox, en `catalog_browsers`).
//!
//! Solo se usan ajustes verificables:
//! - Vivaldi lee las directivas de Chromium en HKLM\SOFTWARE\Policies\Vivaldi
//!   (compruébalo en vivaldi://policy) y guarda sus ajustes en el JSON
//!   `Preferences` / `Local State` del perfil.
//! - Steam: arranque, prioridad de su navegador interno (steamwebhelper),
//!   descargas y cierre completo al pulsar la X.

use super::{absent, apply_sets, dw, tw, Category::*, CustomOps, Risk, Tweak, TweakKind::*};
use crate::backup;
use crate::error::{Result, SnappyError};
use crate::registry::{self, Data, Hive};
use crate::system;
use serde_json::Value;
use std::path::PathBuf;

const VIV: &str = r"SOFTWARE\Policies\Vivaldi";
const RISKY: Risk = Risk::Advanced;

pub static TWEAKS: &[Tweak] = &[
    // ═════════════ Vivaldi ═════════════
    tw("vivaldi_no_background", Vivaldi, "Vivaldi no se queda abierto al cerrar",
        "Al cerrar la última ventana, Vivaldi termina de verdad: cero procesos y cero RAM en segundo plano.",
        Registry(&[dw(Hive::HKLM, VIV, "BackgroundModeEnabled", 0)])),
    tw("vivaldi_memory_saver", Vivaldi, "Ahorro de memoria máximo (hibernar pestañas)",
        "Activa el Memory Saver de Chromium en modo máximo: las pestañas que no usas se hibernan antes y liberan RAM. Las que reproducen audio o tienen formularios a medias se respetan.",
        Registry(&[dw(Hive::HKLM, VIV, "HighEfficiencyModeEnabled", 1), dw(Hive::HKLM, VIV, "MemorySaverModeSavings", 2)])),
    tw("vivaldi_battery_saver", Vivaldi, "Ahorro de energía en batería",
        "En el portátil sin cargador, Vivaldi limita animaciones y tareas de fondo para gastar menos CPU y batería.",
        Registry(&[dw(Hive::HKLM, VIV, "BatterySaverModeAvailability", 2)])),
    tw("vivaldi_no_metrics", Vivaldi, "Sin informes de uso de Chromium",
        "Desactiva el envío de métricas y comentarios de los componentes de Chromium.",
        Registry(&[dw(Hive::HKLM, VIV, "MetricsReportingEnabled", 0), dw(Hive::HKLM, VIV, "UserFeedbackAllowed", 0)])),
    Tweak { risk: RISKY, ..tw("vivaldi_no_preload", Vivaldi, "Sin precarga de páginas",
        "Vivaldi deja de precargar enlaces y resolver DNS «por si acaso»: menos red y CPU en segundo plano. Abrir enlaces puede ser un pelín más lento.",
        Registry(&[dw(Hive::HKLM, VIV, "NetworkPredictionOptions", 2)])) },
    Tweak { risk: RISKY, ..tw("vivaldi_hw_accel_off", Vivaldi, "Vivaldi sin aceleración por hardware",
        "Vivaldi no usa la GPU: útil si juegas con el navegador abierto. Los vídeos gastarán más CPU.",
        Registry(&[dw(Hive::HKLM, VIV, "HardwareAccelerationModeEnabled", 0)])) },
    tw("vivaldi_light_ui", Vivaldi, "Interfaz de Vivaldi más ligera",
        "Desactiva las animaciones de la interfaz y carga los paneles web solo al abrirlos. Cierra Vivaldi antes de aplicar.",
        Custom(VIVALDI_UI)),
    tw("vivaldi_flags", Vivaldi, "Flags de rendimiento",
        "Activa en vivaldi://flags la rasterización por GPU, zero-copy y las descargas en paralelo. Cierra Vivaldi antes de aplicar.",
        Custom(VIVALDI_FLAGS)),
    tw("vivaldi_smooth_scroll", Vivaldi, "Desplazamiento suave",
        "Fuerza el scroll suave de Chromium: las páginas se deslizan con fluidez en vez de a saltos. Cierra Vivaldi antes de aplicar.",
        Custom(VIVALDI_SMOOTH)),
    tw("vivaldi_no_spellcheck", Vivaldi, "Sin corrector ortográfico",
        "Apaga el servicio de corrección mientras escribes: menos RAM y CPU en cada pestaña con formularios.",
        Registry(&[dw(Hive::HKLM, VIV, "SpellcheckEnabled", 0)])),
    tw("vivaldi_no_shopping", Vivaldi, "Sin funciones de compras ni promociones",
        "Desactiva las pestañas promocionales y las sugerencias de compras de Chromium.",
        Registry(&[dw(Hive::HKLM, VIV, "PromotionalTabsEnabled", 0), dw(Hive::HKLM, VIV, "ShoppingListEnabled", 0)])),
    Tweak { risk: RISKY, ..tw("vivaldi_force_gpu", Vivaldi, "Forzar aceleración por GPU",
        "Usa la GPU aunque Chromium tenga tu gráfica en su lista negra: más fluidez en vídeos y scroll. Si ves fallos gráficos, desactívalo. Cierra Vivaldi antes de aplicar.",
        Custom(VIVALDI_GPU)) },

    // ═════════════ Steam ═════════════
    tw("steam_no_autostart", Steam, "Steam no arranca con Windows",
        "Steam solo se abre cuando tú lo abres: arranque de Windows más rápido y sin el cliente consumiendo RAM todo el día.",
        Registry(&[absent(Hive::HKCU, r"Software\Microsoft\Windows\CurrentVersion\Run", "Steam")])),
    tw("steam_silent_start", Steam, "Steam arranca minimizado",
        "Si dejas que Steam arranque con Windows, lo hace directamente en la bandeja (-silent), sin abrir la ventana de la tienda.",
        Custom(STEAM_SILENT)),
    tw("steam_webhelper_low_priority", Steam, "Navegador de Steam en prioridad baja",
        "steamwebhelper (la tienda, la biblioteca y el chat) corre con prioridad de CPU y disco baja: nunca le quita recursos a tu juego. Reinicia Steam para aplicarlo.",
        Registry(&[
            dw(Hive::HKLM, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\steamwebhelper.exe\PerfOptions", "CpuPriorityClass", 5),
            dw(Hive::HKLM, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\steamwebhelper.exe\PerfOptions", "IoPriority", 1),
        ])),
    tw("steam_fast_downloads", Steam, "Descargas de Steam más rápidas",
        "Desactiva HTTP/2 en las descargas y deja que Steam abra más conexiones a la vez (archivo steam_dev.cfg). A mucha gente le multiplica la velocidad; si a ti no, quítalo. Reinicia Steam para aplicarlo.",
        Custom(STEAM_FAST_DL)),
    tw("steam_close_on_x", Steam, "Steam se cierra del todo al pulsar la X",
        "Steam no tiene esta opción: al cerrar su ventana se queda en la bandeja gastando RAM. Con esto, cerrar la ventana principal lo cierra por completo (salvo si estás jugando). Para lograrlo queda un vigilante pequeño de Snappy que arranca con Windows, no gasta CPU (solo despierta cuando se cierra una ventana) y solo hace esto.",
        Custom(crate::steam_watch::OPS)),
];

// ───────── Vivaldi: edición de Preferences / Local State ─────────

/// Navegador basado en Chromium: dónde guarda el perfil y cómo se llama su proceso.
pub(super) struct Chromium {
    pub name: &'static str,
    pub exe: &'static str,
    /// Carpeta «User Data», relativa a %LOCALAPPDATA%.
    pub dir: &'static str,
}

pub(super) const VIVALDI: Chromium = Chromium { name: "Vivaldi", exe: "vivaldi.exe", dir: r"Vivaldi\User Data" };

impl Chromium {
    fn data_dir(&self) -> PathBuf {
        PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(self.dir)
    }
}

pub(super) fn running(exe: &str) -> bool {
    system::run("tasklist.exe", &["/FI", &format!("IMAGENAME eq {exe}"), "/NH"])
        .map(|s| s.to_ascii_lowercase().contains(exe))
        .unwrap_or(false)
}

/// Los navegadores reescriben su configuración al salir: hay que cerrarlos antes.
pub(super) fn ensure_closed(name: &str, exe: &str) -> Result<()> {
    if running(exe) {
        return Err(SnappyError::Command(format!("Cierra {name} antes de aplicar este ajuste (si no, lo sobrescribe al salir)")));
    }
    Ok(())
}

fn read_json(p: &PathBuf) -> Result<Value> {
    let bytes = std::fs::read(p).map_err(|_| SnappyError::Command("No se encontró el perfil del navegador".into()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn write_json(p: &PathBuf, v: &Value) -> Result<()> {
    let tmp = p.with_extension("snappy-tmp");
    std::fs::write(&tmp, serde_json::to_vec(v)?)?;
    std::fs::rename(&tmp, p)?;
    Ok(())
}

/// Lee/escribe una ruta con puntos ("vivaldi.theme.use_animation").
fn get_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |cur, k| cur.get(k))
}

fn set_path(v: &mut Value, path: &str, new: Option<Value>) {
    let parts: Vec<&str> = path.split('.').collect();
    let mut cur = v;
    for k in &parts[..parts.len() - 1] {
        if !cur.get(*k).is_some_and(Value::is_object) {
            cur[*k] = Value::Object(Default::default());
        }
        cur = cur.get_mut(*k).expect("objeto recién creado");
    }
    let last = parts[parts.len() - 1];
    match (cur.as_object_mut(), new) {
        (Some(o), Some(n)) => {
            o.insert(last.to_string(), n);
        }
        (Some(o), None) => {
            o.remove(last);
        }
        _ => {}
    }
}

const UI_ID: &str = "vivaldi_light_ui";
const UI_SETTINGS: &[(&str, bool)] = &[("vivaldi.theme.use_animation", false), ("vivaldi.panels.lazy_load", true)];

fn prefs_path() -> PathBuf {
    VIVALDI.data_dir().join(r"Default\Preferences")
}

const VIVALDI_UI: CustomOps = CustomOps {
    apply: || {
        ensure_closed(VIVALDI.name, VIVALDI.exe)?;
        let p = prefs_path();
        let mut j = read_json(&p)?;
        if !backup::has_state(UI_ID) {
            let prev: Vec<(String, Option<Value>)> =
                UI_SETTINGS.iter().map(|(k, _)| (k.to_string(), get_path(&j, k).cloned())).collect();
            backup::save_state(UI_ID, &prev)?;
        }
        for (k, v) in UI_SETTINGS {
            set_path(&mut j, k, Some(Value::Bool(*v)));
        }
        write_json(&p, &j)
    },
    revert: || {
        ensure_closed(VIVALDI.name, VIVALDI.exe)?;
        if let Some(prev) = backup::load_state::<Vec<(String, Option<Value>)>>(UI_ID) {
            let p = prefs_path();
            let mut j = read_json(&p)?;
            for (k, v) in prev {
                set_path(&mut j, &k, v);
            }
            write_json(&p, &j)?;
        }
        backup::clear_state(UI_ID);
        Ok(())
    },
    detect: || {
        read_json(&prefs_path())
            .map(|j| UI_SETTINGS.iter().all(|(k, v)| get_path(&j, k).and_then(Value::as_bool) == Some(*v)))
            .unwrap_or(false)
    },
};

// ───────── Vivaldi: flags (vivaldi://flags, guardados en `Local State`) ─────────

pub(super) const PERF_FLAGS: &[&str] = &["enable-gpu-rasterization@1", "enable-zero-copy@1", "enable-parallel-downloading@1"];
pub(super) const SMOOTH_FLAGS: &[&str] = &["smooth-scrolling@1"];
const GPU_FLAGS: &[&str] = &["ignore-gpu-blocklist@1"];

const VIVALDI_FLAGS: CustomOps = CustomOps {
    apply: || flags_apply(&VIVALDI, "vivaldi_flags", PERF_FLAGS),
    revert: || flags_revert(&VIVALDI, "vivaldi_flags"),
    detect: || flags_detect(&VIVALDI, PERF_FLAGS),
};
const VIVALDI_SMOOTH: CustomOps = CustomOps {
    apply: || flags_apply(&VIVALDI, "vivaldi_smooth_scroll", SMOOTH_FLAGS),
    revert: || flags_revert(&VIVALDI, "vivaldi_smooth_scroll"),
    detect: || flags_detect(&VIVALDI, SMOOTH_FLAGS),
};
const VIVALDI_GPU: CustomOps = CustomOps {
    apply: || flags_apply(&VIVALDI, "vivaldi_force_gpu", GPU_FLAGS),
    revert: || flags_revert(&VIVALDI, "vivaldi_force_gpu"),
    detect: || flags_detect(&VIVALDI, GPU_FLAGS),
};

/// Lo que hay que deshacer: flags que añadimos y variantes que quitamos.
#[derive(serde::Serialize, serde::Deserialize, Default)]
struct FlagsState {
    added: Vec<String>,
    removed: Vec<String>,
}

fn local_state(b: &Chromium) -> PathBuf {
    b.data_dir().join("Local State")
}

fn flags_of(j: &Value) -> Vec<String> {
    get_path(j, "browser.enabled_labs_experiments")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

const LABS: &str = "browser.enabled_labs_experiments";

pub(super) fn flags_apply(b: &Chromium, id: &str, flags: &[&str]) -> Result<()> {
    ensure_closed(b.name, b.exe)?;
    let p = local_state(b);
    let mut j = read_json(&p)?;
    let mut list = flags_of(&j);
    let mut st = FlagsState::default();
    for f in flags {
        // Otra variante del mismo flag (p. ej. @2 = desactivado) se quita y se recuerda.
        let name = f.split('@').next().unwrap_or(f);
        list.retain(|x| {
            let other = x.split('@').next() == Some(name) && x != f;
            if other {
                st.removed.push(x.clone());
            }
            !other
        });
        if !list.iter().any(|x| x == f) {
            list.push(f.to_string());
            st.added.push(f.to_string());
        }
    }
    if !backup::has_state(id) {
        backup::save_state(id, &st)?;
    }
    set_path(&mut j, LABS, Some(Value::from(list)));
    write_json(&p, &j)
}

pub(super) fn flags_revert(b: &Chromium, id: &str) -> Result<()> {
    ensure_closed(b.name, b.exe)?;
    if let Some(st) = backup::load_state::<FlagsState>(id) {
        let p = local_state(b);
        let mut j = read_json(&p)?;
        let mut list: Vec<String> = flags_of(&j).into_iter().filter(|f| !st.added.contains(f)).collect();
        list.extend(st.removed);
        set_path(&mut j, LABS, Some(Value::from(list)));
        write_json(&p, &j)?;
    }
    backup::clear_state(id);
    Ok(())
}

pub(super) fn flags_detect(b: &Chromium, flags: &[&str]) -> bool {
    read_json(&local_state(b))
        .map(|j| {
            let l = flags_of(&j);
            flags.iter().all(|f| l.iter().any(|x| x == f))
        })
        .unwrap_or(false)
}

// ───────── Steam ─────────

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const STEAM_SILENT_ID: &str = "steam_silent_start";

pub(crate) fn steam_exe() -> Option<String> {
    registry::read_string(Hive::HKCU, r"Software\Valve\Steam", "SteamExe").map(|s| s.replace('/', "\\"))
}

const STEAM_SILENT: CustomOps = CustomOps {
    apply: || {
        let exe = steam_exe().ok_or_else(|| SnappyError::Command("Steam no está instalado".into()))?;
        // Data::Sz necesita una cadena 'static: la "filtramos" (es diminuta y se hace una vez).
        let cmd: &'static str = Box::leak(format!("\"{exe}\" -silent").into_boxed_str());
        apply_sets(STEAM_SILENT_ID, &[(Hive::HKCU, RUN.to_string(), "Steam", Data::Sz(cmd))])
    },
    revert: || backup::restore(STEAM_SILENT_ID).map(|_| ()),
    detect: || {
        registry::read_string(Hive::HKCU, RUN, "Steam").is_some_and(|v| v.to_lowercase().contains("-silent"))
    },
};

// Variables de consola de Steam que se cargan al arrancar desde `steam_dev.cfg`.
const FAST_DL_ID: &str = "steam_fast_downloads";
const FAST_DL_LINES: &[&str] = &["@nClientDownloadEnableHTTP2PlatformWindows 0", "@fDownloadRateImprovementToAddAnotherConnection 1.0"];

fn steam_dev_cfg() -> Result<PathBuf> {
    crate::tools::steam_path()
        .map(|p| p.join("steam_dev.cfg"))
        .ok_or_else(|| SnappyError::Command("Steam no está instalado".into()))
}

const STEAM_FAST_DL: CustomOps = CustomOps {
    apply: || {
        let p = steam_dev_cfg()?;
        let previous = std::fs::read_to_string(&p).ok();
        if !backup::has_state(FAST_DL_ID) {
            backup::save_state(FAST_DL_ID, &previous)?;
        }
        // Conservamos las líneas que ya tuvieras y sustituimos solo las nuestras.
        let mut lines: Vec<String> = previous
            .unwrap_or_default()
            .lines()
            .filter(|l| !FAST_DL_LINES.iter().any(|f| l.trim().starts_with(f.split(' ').next().unwrap_or(f))))
            .map(String::from)
            .collect();
        lines.extend(FAST_DL_LINES.iter().map(|s| s.to_string()));
        std::fs::write(&p, lines.join("\r\n") + "\r\n")?;
        Ok(())
    },
    revert: || {
        let p = steam_dev_cfg()?;
        match backup::load_state::<Option<String>>(FAST_DL_ID).flatten() {
            Some(original) => std::fs::write(&p, original)?,
            None => {
                let _ = std::fs::remove_file(&p);
            }
        }
        backup::clear_state(FAST_DL_ID);
        Ok(())
    },
    detect: || {
        steam_dev_cfg()
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .is_some_and(|s| FAST_DL_LINES.iter().all(|l| s.contains(l)))
    },
};

/// Reinicia solo el navegador interno de Steam: libera la RAM que haya
/// acumulado sin cerrar Steam ni los juegos.
pub fn restart_steam_webhelper() -> Result<()> {
    system::run("taskkill.exe", &["/F", "/IM", "steamwebhelper.exe"]).map(|_| ())
}

/// Cierra Steam por completo (como Steam → Salir), sin dejarlo en la bandeja.
pub fn shutdown_steam() -> Result<()> {
    let exe = steam_exe().ok_or_else(|| SnappyError::Command("Steam no está instalado".into()))?;
    std::process::Command::new(exe).arg("-shutdown").spawn()?;
    Ok(())
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn json_paths() {
        let mut j: Value = serde_json::json!({"vivaldi": {"theme": {"use_animation": true}}});
        assert_eq!(get_path(&j, "vivaldi.theme.use_animation"), Some(&Value::Bool(true)));
        set_path(&mut j, "vivaldi.theme.use_animation", Some(Value::Bool(false)));
        set_path(&mut j, "vivaldi.panels.lazy_load", Some(Value::Bool(true)));
        assert_eq!(get_path(&j, "vivaldi.panels.lazy_load"), Some(&Value::Bool(true)));
        set_path(&mut j, "vivaldi.panels.lazy_load", None);
        assert_eq!(get_path(&j, "vivaldi.panels.lazy_load"), None);
        assert_eq!(get_path(&j, "vivaldi.theme.use_animation"), Some(&Value::Bool(false)));
    }
}
