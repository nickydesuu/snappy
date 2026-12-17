//! Brave y Firefox.
//!
//! - Brave lee las directivas de Chromium y las suyas propias en
//!   HKLM\SOFTWARE\Policies\BraveSoftware\Brave (compruébalo en brave://policy).
//!   Sus flags se guardan en `Local State`, igual que en Vivaldi.
//! - Firefox lee sus directivas en HKLM\SOFTWARE\Policies\Mozilla\Firefox
//!   (about:policies). Las preferencias de rendimiento no se pueden fijar por
//!   directiva, así que van en el `user.js` de cada perfil, en un bloque
//!   marcado que Snappy añade y quita sin tocar el resto.

use super::catalog_apps::{ensure_closed, flags_apply, flags_detect, flags_revert, Chromium, PERF_FLAGS, SMOOTH_FLAGS};
use super::{dw, tw, Category::*, CustomOps, Risk, Tweak, TweakKind::*};
use crate::backup;
use crate::error::{Result, SnappyError};
use crate::registry::Hive::HKLM;
use std::fs;
use std::path::PathBuf;

const RISKY: Risk = Risk::Advanced;
const BRAVE_POL: &str = r"SOFTWARE\Policies\BraveSoftware\Brave";
const FF: &str = r"SOFTWARE\Policies\Mozilla\Firefox";
const FF_HOME: &str = r"SOFTWARE\Policies\Mozilla\Firefox\FirefoxHome";
const FF_SUGGEST: &str = r"SOFTWARE\Policies\Mozilla\Firefox\FirefoxSuggest";
const FF_MSG: &str = r"SOFTWARE\Policies\Mozilla\Firefox\UserMessaging";
const FF_AI: &str = r"SOFTWARE\Policies\Mozilla\Firefox\GenerativeAI";

const BRAVE: Chromium = Chromium { name: "Brave", exe: "brave.exe", dir: r"BraveSoftware\Brave-Browser\User Data" };

pub static TWEAKS: &[Tweak] = &[
    // ═════════════ Brave ═════════════
    tw("brave_no_background", Brave, "Brave no se queda abierto al cerrar",
        "Al cerrar la última ventana, Brave termina de verdad: cero procesos y cero RAM en segundo plano.",
        Registry(&[dw(HKLM, BRAVE_POL, "BackgroundModeEnabled", 0)])),
    tw("brave_memory_saver", Brave, "Ahorro de memoria máximo (hibernar pestañas)",
        "Las pestañas que no usas se duermen antes y liberan RAM. Las que reproducen audio o tienen formularios a medias se respetan.",
        Registry(&[dw(HKLM, BRAVE_POL, "HighEfficiencyModeEnabled", 1), dw(HKLM, BRAVE_POL, "MemorySaverModeSavings", 2)])),
    tw("brave_battery_saver", Brave, "Ahorro de energía en batería",
        "En el portátil sin cargador, Brave limita animaciones y tareas de fondo para gastar menos CPU y batería.",
        Registry(&[dw(HKLM, BRAVE_POL, "BatterySaverModeAvailability", 2)])),
    tw("brave_no_spellcheck", Brave, "Sin corrector ortográfico",
        "Apaga el corrector mientras escribes: menos RAM y CPU en cada pestaña con formularios.",
        Registry(&[dw(HKLM, BRAVE_POL, "SpellcheckEnabled", 0)])),
    tw("brave_no_crypto", Brave, "Sin Rewards, Wallet ni VPN",
        "Quita las recompensas en criptomonedas (BAT), el monedero y la VPN de pago: menos iconos, menos procesos y menos avisos.",
        Registry(&[
            dw(HKLM, BRAVE_POL, "BraveRewardsDisabled", 1),
            dw(HKLM, BRAVE_POL, "BraveWalletDisabled", 1),
            dw(HKLM, BRAVE_POL, "BraveVPNDisabled", 1),
        ])),
    tw("brave_no_ai", Brave, "Sin el asistente Leo (IA)",
        "Desactiva Leo, el chat de IA de Brave, y su botón en la barra lateral.",
        Registry(&[dw(HKLM, BRAVE_POL, "BraveAIChatEnabled", 0)])),
    tw("brave_no_news", Brave, "Sin Brave News ni Brave Talk",
        "Página de nueva pestaña limpia, sin noticias que se cargan en segundo plano, y sin las videollamadas de Brave Talk.",
        Registry(&[dw(HKLM, BRAVE_POL, "BraveNewsDisabled", 1), dw(HKLM, BRAVE_POL, "BraveTalkDisabled", 1)])),
    tw("brave_no_telemetry", Brave, "Sin estadísticas de uso",
        "Desactiva las métricas anónimas de Brave (P3A), su ping diario y los informes de Chromium.",
        Registry(&[
            dw(HKLM, BRAVE_POL, "BraveP3AEnabled", 0),
            dw(HKLM, BRAVE_POL, "BraveStatsPingEnabled", 0),
            dw(HKLM, BRAVE_POL, "MetricsReportingEnabled", 0),
        ])),
    Tweak { risk: RISKY, ..tw("brave_no_preload", Brave, "Sin precarga de páginas",
        "Brave deja de precargar enlaces y resolver DNS «por si acaso»: menos red y CPU en segundo plano. Abrir enlaces puede ser un pelín más lento.",
        Registry(&[dw(HKLM, BRAVE_POL, "NetworkPredictionOptions", 2)])) },
    tw("brave_flags", Brave, "Flags de rendimiento",
        "Activa en brave://flags la rasterización por GPU, zero-copy y las descargas en paralelo. Cierra Brave antes de aplicar.",
        Custom(BRAVE_FLAGS)),
    tw("brave_smooth_scroll", Brave, "Desplazamiento suave",
        "Fuerza el scroll suave de Chromium: las páginas se deslizan con fluidez. Cierra Brave antes de aplicar.",
        Custom(BRAVE_SMOOTH)),

    // ═════════════ Firefox ═════════════
    tw("firefox_no_background", Firefox, "Firefox sin tareas en segundo plano",
        "Quita el agente de navegador predeterminado (una tarea diaria) y el actualizador en segundo plano. Firefox se sigue actualizando al abrirlo.",
        Registry(&[dw(HKLM, FF, "DisableDefaultBrowserAgent", 1), dw(HKLM, FF, "BackgroundAppUpdate", 0)])),
    tw("firefox_no_telemetry", Firefox, "Sin telemetría ni estudios",
        "Firefox deja de enviar datos de uso y de instalar «estudios» y experimentos.",
        Registry(&[dw(HKLM, FF, "DisableTelemetry", 1), dw(HKLM, FF, "DisableFirefoxStudies", 1)])),
    tw("firefox_clean_home", Firefox, "Sin anuncios en Inicio ni en la barra",
        "Fuera los accesos y las historias patrocinadas de la nueva pestaña y las sugerencias patrocinadas al escribir.",
        Registry(&[
            dw(HKLM, FF_HOME, "SponsoredTopSites", 0),
            dw(HKLM, FF_HOME, "SponsoredPocket", 0),
            dw(HKLM, FF_HOME, "SponsoredStories", 0),
            dw(HKLM, FF_SUGGEST, "SponsoredSuggestions", 0),
        ])),
    tw("firefox_no_nags", Firefox, "Sin recomendaciones ni avisos",
        "No te recomienda extensiones ni funciones, sin pantallas de bienvenida y sin «Más de Mozilla».",
        Registry(&[
            dw(HKLM, FF_MSG, "ExtensionRecommendations", 0),
            dw(HKLM, FF_MSG, "FeatureRecommendations", 0),
            dw(HKLM, FF_MSG, "UrlbarInterventions", 0),
            dw(HKLM, FF_MSG, "SkipOnboarding", 1),
            dw(HKLM, FF_MSG, "MoreFromMozilla", 0),
        ])),
    tw("firefox_no_ai", Firefox, "Sin funciones de IA",
        "Desactiva el chatbot de la barra lateral, las vistas previas de enlaces con IA y la agrupación automática de pestañas.",
        Registry(&[
            dw(HKLM, FF_AI, "Enabled", 0),
            dw(HKLM, FF_AI, "Chatbot", 0),
            dw(HKLM, FF_AI, "LinkPreviews", 0),
            dw(HKLM, FF_AI, "TabGroups", 0),
        ])),
    Tweak { risk: RISKY, ..tw("firefox_hw_accel_off", Firefox, "Firefox sin aceleración por hardware",
        "Firefox no usa la GPU: útil si juegas con el navegador abierto. Los vídeos gastarán más CPU.",
        Registry(&[dw(HKLM, FF, "HardwareAcceleration", 0)])) },
    tw("firefox_fast", Firefox, "Firefox más rápido",
        "Pinta las páginas antes, más caché gráfica y más conexiones a la vez (ajustes del proyecto Betterfox). Cierra Firefox antes de aplicar.",
        Custom(FIREFOX_FAST)),
    tw("firefox_smooth_scroll", Firefox, "Desplazamiento suave",
        "Scroll con física suave, como en Chrome y Edge, en vez de a saltos. Cierra Firefox antes de aplicar.",
        Custom(FIREFOX_SMOOTH)),
];

const BRAVE_FLAGS: CustomOps = CustomOps {
    apply: || flags_apply(&BRAVE, "brave_flags", PERF_FLAGS),
    revert: || flags_revert(&BRAVE, "brave_flags"),
    detect: || flags_detect(&BRAVE, PERF_FLAGS),
};
const BRAVE_SMOOTH: CustomOps = CustomOps {
    apply: || flags_apply(&BRAVE, "brave_smooth_scroll", SMOOTH_FLAGS),
    revert: || flags_revert(&BRAVE, "brave_smooth_scroll"),
    detect: || flags_detect(&BRAVE, SMOOTH_FLAGS),
};

// ───────── Firefox: bloques en user.js ─────────

/// (preferencia, valor en sintaxis de JavaScript)
type Prefs = &'static [(&'static str, &'static str)];

const FAST_PREFS: Prefs = &[
    ("content.notify.interval", "100000"),
    ("gfx.canvas.accelerated.cache-size", "512"),
    ("gfx.content.skia-font-cache-size", "20"),
    ("network.http.max-connections", "1800"),
    ("network.http.max-persistent-connections-per-server", "10"),
    ("browser.sessionstore.interval", "60000"),
];
const SMOOTH_PREFS: Prefs = &[("general.smoothScroll", "true"), ("general.smoothScroll.msdPhysics.enabled", "true")];

const FIREFOX_FAST: CustomOps = CustomOps {
    apply: || userjs_apply("firefox_fast", FAST_PREFS),
    revert: || userjs_revert("firefox_fast", FAST_PREFS),
    detect: || userjs_detect("firefox_fast"),
};
const FIREFOX_SMOOTH: CustomOps = CustomOps {
    apply: || userjs_apply("firefox_smooth_scroll", SMOOTH_PREFS),
    revert: || userjs_revert("firefox_smooth_scroll", SMOOTH_PREFS),
    detect: || userjs_detect("firefox_smooth_scroll"),
};

fn profiles() -> Vec<PathBuf> {
    let base = PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Mozilla\Firefox\Profiles");
    fs::read_dir(base)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.join("prefs.js").exists()).collect())
        .unwrap_or_default()
}

fn begin(id: &str) -> String {
    format!("// >>> Snappy: {id}")
}
fn end(id: &str) -> String {
    format!("// <<< Snappy: {id}")
}

/// `text` sin el bloque de Snappy `id`.
fn strip_block(text: &str, id: &str) -> String {
    let (b, e) = (begin(id), end(id));
    let mut inside = false;
    let mut out = String::new();
    for line in text.lines() {
        if line.trim() == b {
            inside = true;
        } else if line.trim() == e {
            inside = false;
        } else if !inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn is_pref_line(line: &str, prefs: Prefs) -> bool {
    prefs.iter().any(|(name, _)| line.trim_start().starts_with(&format!("user_pref(\"{name}\",")))
}

/// Por perfil, las líneas que había en prefs.js para estas preferencias.
type UserJsBackup = Vec<(PathBuf, Vec<String>)>;

fn open_profiles() -> Result<Vec<PathBuf>> {
    ensure_closed("Firefox", "firefox.exe")?;
    let p = profiles();
    if p.is_empty() {
        return Err(SnappyError::Command("No se encontró ningún perfil de Firefox: ábrelo una vez antes".into()));
    }
    Ok(p)
}

fn userjs_apply(id: &str, prefs: Prefs) -> Result<()> {
    let profiles = open_profiles()?;
    if !backup::has_state(id) {
        let prev: UserJsBackup = profiles
            .iter()
            .map(|p| {
                let lines = fs::read_to_string(p.join("prefs.js")).unwrap_or_default();
                (p.clone(), lines.lines().filter(|l| is_pref_line(l, prefs)).map(String::from).collect())
            })
            .collect();
        backup::save_state(id, &prev)?;
    }
    for p in &profiles {
        let file = p.join("user.js");
        let mut text = strip_block(&fs::read_to_string(&file).unwrap_or_default(), id);
        text.push_str(&begin(id));
        text.push('\n');
        for (name, value) in prefs {
            text.push_str(&format!("user_pref(\"{name}\", {value});\n"));
        }
        text.push_str(&end(id));
        text.push('\n');
        fs::write(&file, text)?;
    }
    Ok(())
}

fn userjs_revert(id: &str, prefs: Prefs) -> Result<()> {
    let profiles = open_profiles()?;
    let prev = backup::load_state::<UserJsBackup>(id).unwrap_or_default();
    for p in &profiles {
        let file = p.join("user.js");
        if let Ok(text) = fs::read_to_string(&file) {
            let rest = strip_block(&text, id);
            if rest.trim().is_empty() {
                fs::remove_file(&file)?;
            } else {
                fs::write(&file, rest)?;
            }
        }
        // Firefox ya copió los valores a prefs.js: los quitamos y devolvemos
        // los que tuvieras antes, para volver exactamente a como estaba.
        let prefs_js = p.join("prefs.js");
        if let Ok(text) = fs::read_to_string(&prefs_js) {
            let mut out: Vec<String> = text.lines().filter(|l| !is_pref_line(l, prefs)).map(String::from).collect();
            if let Some((_, lines)) = prev.iter().find(|(dir, _)| dir == p) {
                out.extend(lines.iter().cloned());
            }
            fs::write(&prefs_js, out.join("\n") + "\n")?;
        }
    }
    backup::clear_state(id);
    Ok(())
}

fn userjs_detect(id: &str) -> bool {
    let profiles = profiles();
    !profiles.is_empty()
        && profiles
            .iter()
            .all(|p| fs::read_to_string(p.join("user.js")).is_ok_and(|t| t.lines().any(|l| l.trim() == begin(id))))
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn user_js_block() {
        let text = "user_pref(\"a\", 1);\n// >>> Snappy: x\nuser_pref(\"b\", 2);\n// <<< Snappy: x\nuser_pref(\"c\", 3);\n";
        assert_eq!(strip_block(text, "x"), "user_pref(\"a\", 1);\nuser_pref(\"c\", 3);\n");
        assert!(is_pref_line("user_pref(\"general.smoothScroll\", true);", SMOOTH_PREFS));
        assert!(!is_pref_line("user_pref(\"general.smoothScroll.other\", true);", &[("general.smoothScroll", "true")]));
    }
}
