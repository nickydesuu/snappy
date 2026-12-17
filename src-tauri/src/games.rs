//! Perfiles por juego: editan los archivos de configuración del juego
//! (no hace falta abrirlo) con copia de seguridad previa.
//!
//! Los juegos se definen en `games.json`: añadir uno nuevo no requiere
//! tocar código Rust. Formatos soportados:
//! - `ini`: GameUserSettings.ini de Unreal Engine (Fortnite, Valorant...).
//! - `kv`: KeyValues de Source (`"clave"  "valor"`: Apex, CS2...).

use crate::error::{Result, SnappyError};
use crate::registry;
use crate::tools;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Deserialize, Serialize, Clone)]
pub struct Choice {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing)]
    writes: Vec<[String; 3]>,
    #[serde(default, skip_serializing)]
    vars: HashMap<String, String>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct GameOption {
    pub id: String,
    pub label: String,
    pub description: String,
    pub choices: Vec<Choice>,
    #[serde(default, skip_serializing)]
    template: Vec<[String; 3]>,
}

#[derive(Deserialize)]
struct GameDef {
    id: String,
    name: String,
    format: String,
    config: Vec<String>,
    options: Vec<GameOption>,
    #[serde(default)]
    companions: Vec<Companion>,
    #[serde(default)]
    presets: Vec<Preset>,
}

/// Perfil automático (Calidad, Equilibrado, Rendimiento...): opción → elección.
/// Las opciones que no nombra se quedan como las tenga el usuario.
#[derive(Deserialize, Serialize, Clone)]
pub struct Preset {
    pub id: String,
    pub label: String,
    pub choices: HashMap<String, String>,
}

/// Programa que acompaña al juego (p. ej. Content Manager): se detecta por su carpeta.
#[derive(Deserialize)]
struct Companion {
    name: String,
    path: String,
}

fn defs() -> &'static [GameDef] {
    static DEFS: OnceLock<Vec<GameDef>> = OnceLock::new();
    DEFS.get_or_init(|| serde_json::from_str(include_str!("../data/games.json")).unwrap_or_default())
}

impl GameOption {
    /// Escrituras concretas (sección, clave, valor) de una opción elegida.
    fn writes_for(&self, choice_id: &str) -> Vec<(String, String, String)> {
        let Some(c) = self.choices.iter().find(|c| c.id == choice_id) else { return vec![] };
        if !c.writes.is_empty() {
            return c.writes.iter().map(|[s, k, v]| (s.clone(), k.clone(), v.clone())).collect();
        }
        if c.vars.is_empty() {
            return vec![]; // "Sin cambios"
        }
        self.template
            .iter()
            .map(|[s, k, v]| {
                let mut v = v.clone();
                for (name, val) in &c.vars {
                    v = v.replace(&format!("{{{name}}}"), val);
                }
                (s.clone(), k.clone(), v)
            })
            .collect()
    }
}

// ───────── Localizar archivos ─────────

fn expand_env(p: &str) -> Option<String> {
    let mut out = p.to_string();
    for var in ["LOCALAPPDATA", "APPDATA", "USERPROFILE"] {
        let token = format!("%{var}%");
        if out.contains(&token) {
            out = out.replace(&token, &std::env::var(var).ok()?);
        }
    }
    if out.contains("%DOCUMENTS%") {
        // «Documentos» puede estar movido (p. ej. a OneDrive): se pregunta a Windows.
        let docs = registry::read_string(
            registry::Hive::HKCU,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders",
            "Personal",
        )?;
        out = out.replace("%DOCUMENTS%", &docs);
    }
    if out.contains("%STEAM%") {
        let s = tools::steam_path()?;
        out = out.replace("%STEAM%", &s.to_string_lossy());
    }
    Some(out)
}

/// Expande comodines `*` (un nivel de carpeta cada uno).
fn glob(pattern: &str) -> Vec<PathBuf> {
    let mut current = vec![PathBuf::new()];
    for (i, part) in pattern.split('\\').enumerate() {
        let mut next = Vec::new();
        for base in &current {
            if part == "*" {
                if let Ok(rd) = fs::read_dir(base) {
                    next.extend(rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.path()));
                }
            } else if i == 0 {
                next.push(PathBuf::from(format!("{part}\\")));
            } else {
                next.push(base.join(part));
            }
        }
        current = next;
    }
    current.into_iter().filter(|p| p.is_file()).collect()
}

fn config_files(def: &GameDef) -> Vec<PathBuf> {
    def.config.iter().filter_map(|p| expand_env(p)).flat_map(|p| glob(&p)).collect()
}

fn backup_of(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".snappy-backup");
    PathBuf::from(s)
}

// ───────── Formato INI ─────────

fn nl(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

fn is_section(line: &str) -> Option<&str> {
    let t = line.trim();
    t.strip_prefix('[').and_then(|r| r.strip_suffix(']'))
}

fn ini_key(line: &str) -> Option<&str> {
    let t = line.trim_start();
    if t.starts_with(';') || t.starts_with('#') {
        return None;
    }
    t.split_once('=').map(|(k, _)| k.trim())
}

pub fn ini_get(text: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        if let Some(s) = is_section(line) {
            inside = s.eq_ignore_ascii_case(section);
        } else if inside && ini_key(line).is_some_and(|k| k.eq_ignore_ascii_case(key)) {
            return line.split_once('=').map(|(_, v)| v.trim().to_string());
        }
    }
    None
}

pub fn ini_set(text: &str, section: &str, key: &str, value: &str) -> String {
    let eol = nl(text);
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut sec_start = None;
    let mut sec_end = lines.len();
    for (i, line) in lines.iter().enumerate() {
        if let Some(s) = is_section(line) {
            if sec_start.is_some() {
                sec_end = i;
                break;
            }
            if s.eq_ignore_ascii_case(section) {
                sec_start = Some(i);
            }
        }
    }
    let new_line = format!("{key}={value}");
    match sec_start {
        Some(start) => {
            if let Some(i) = (start + 1..sec_end).find(|&i| ini_key(&lines[i]).is_some_and(|k| k.eq_ignore_ascii_case(key))) {
                lines[i] = new_line;
            } else {
                // Insertamos tras la última línea no vacía de la sección.
                let mut at = sec_end;
                while at > start + 1 && lines[at - 1].trim().is_empty() {
                    at -= 1;
                }
                lines.insert(at, new_line);
            }
        }
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(format!("[{section}]"));
            lines.push(new_line);
        }
    }
    let mut out = lines.join(eol);
    out.push_str(eol);
    out
}

// ───────── Formato KeyValues (Source) ─────────

fn kv_tokens(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

pub fn kv_get(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let t = kv_tokens(l);
        (t.len() >= 2 && t[0].eq_ignore_ascii_case(key)).then(|| t[1].to_string())
    })
}

pub fn kv_set(text: &str, key: &str, value: &str) -> String {
    let eol = nl(text);
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let new_line = format!("\t\"{key}\"\t\t\"{value}\"");
    if let Some(i) = lines.iter().position(|l| {
        let t = kv_tokens(l);
        t.len() >= 2 && t[0].eq_ignore_ascii_case(key)
    }) {
        lines[i] = new_line;
    } else if let Some(i) = lines.iter().rposition(|l| l.trim() == "}") {
        lines.insert(i, new_line);
    } else {
        lines.push(new_line);
    }
    let mut out = lines.join(eol);
    out.push_str(eol);
    out
}

// ───────── API ─────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStatus {
    pub id: String,
    pub name: String,
    pub detected: bool,
    pub files: Vec<String>,
    pub options: Vec<GameOption>,
    /// Opción → elección que coincide ahora mismo con el archivo.
    pub current: HashMap<String, String>,
    pub presets: Vec<Preset>,
    pub has_backup: bool,
    pub read_only: bool,
    /// Programas asociados que tienes instalados.
    pub companions: Vec<String>,
}

fn get_value(format: &str, text: &str, section: &str, key: &str) -> Option<String> {
    if format == "kv" { kv_get(text, key) } else { ini_get(text, section, key) }
}

pub fn list() -> Vec<GameStatus> {
    defs()
        .iter()
        .map(|d| {
            let files = config_files(d);
            let text = files.first().and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default();
            let mut current = HashMap::new();
            if !text.is_empty() {
                for o in &d.options {
                    let hit = o.choices.iter().find(|c| {
                        let w = o.writes_for(&c.id);
                        !w.is_empty()
                            && w.iter().all(|(s, k, v)| {
                                get_value(&d.format, &text, s, k).is_some_and(|cur| cur.eq_ignore_ascii_case(v))
                            })
                    });
                    current.insert(o.id.clone(), hit.map(|c| c.id.clone()).unwrap_or_else(|| "keep".into()));
                }
            }
            GameStatus {
                id: d.id.clone(),
                name: d.name.clone(),
                detected: !files.is_empty(),
                has_backup: files.iter().any(|f| backup_of(f).exists()),
                read_only: files.first().and_then(|f| fs::metadata(f).ok()).is_some_and(|m| m.permissions().readonly()),
                files: files.iter().map(|f| f.to_string_lossy().into_owned()).collect(),
                options: d.options.clone(),
                current,
                presets: d.presets.clone(),
                companions: d
                    .companions
                    .iter()
                    .filter(|c| expand_env(&c.path).is_some_and(|p| Path::new(&p).exists()))
                    .map(|c| c.name.clone())
                    .collect(),
            }
        })
        .collect()
}

fn set_readonly(p: &Path, ro: bool) -> Result<()> {
    let mut perm = fs::metadata(p)?.permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(ro);
    fs::set_permissions(p, perm)?;
    Ok(())
}

/// Aplica las elecciones a todos los archivos del juego (p. ej. varias cuentas).
pub fn apply(id: &str, choices: &HashMap<String, String>, read_only: bool) -> Result<usize> {
    let d = defs().iter().find(|d| d.id == id).ok_or_else(|| SnappyError::Command("Juego desconocido".into()))?;
    let files = config_files(d);
    if files.is_empty() {
        return Err(SnappyError::Command(format!("No se encontró la configuración de {}. Abre el juego una vez.", d.name)));
    }
    let writes: Vec<_> = d
        .options
        .iter()
        .flat_map(|o| choices.get(&o.id).map(|c| o.writes_for(c)).unwrap_or_default())
        .collect();
    for f in &files {
        set_readonly(f, false)?;
        let mut text = fs::read_to_string(f)?;
        let bak = backup_of(f);
        if !bak.exists() {
            fs::write(&bak, &text)?;
        }
        for (s, k, v) in &writes {
            text = if d.format == "kv" { kv_set(&text, k, v) } else { ini_set(&text, s, k, v) };
        }
        fs::write(f, text)?;
        // Solo lectura: el juego no puede sobrescribir tus ajustes al actualizarse.
        if read_only {
            set_readonly(f, true)?;
        }
    }
    Ok(files.len())
}

pub fn restore(id: &str) -> Result<usize> {
    let d = defs().iter().find(|d| d.id == id).ok_or_else(|| SnappyError::Command("Juego desconocido".into()))?;
    let mut n = 0;
    for f in config_files(d) {
        let bak = backup_of(&f);
        if bak.exists() {
            set_readonly(&f, false)?;
            fs::copy(&bak, &f)?;
            fs::remove_file(&bak)?;
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn ini_edit_preserves_and_inserts() {
        let src = "[/Script/FortniteGame.FortGameUserSettings]\r\nFrameRateLimit=60.000000\r\nbShowGrass=True\r\n\r\n[ScalabilityGroups]\r\nsg.ShadowQuality=3\r\n";
        let a = ini_set(src, "/Script/FortniteGame.FortGameUserSettings", "FrameRateLimit", "240.000000");
        let b = ini_set(&a, "ScalabilityGroups", "sg.EffectsQuality", "0");
        let c = ini_set(&b, "D3DRHIPreference", "PreferredRHI", "dx12");
        assert_eq!(ini_get(&c, "/Script/FortniteGame.FortGameUserSettings", "FrameRateLimit").as_deref(), Some("240.000000"));
        assert_eq!(ini_get(&c, "ScalabilityGroups", "sg.ShadowQuality").as_deref(), Some("3"));
        assert_eq!(ini_get(&c, "ScalabilityGroups", "sg.EffectsQuality").as_deref(), Some("0"));
        assert_eq!(ini_get(&c, "D3DRHIPreference", "PreferredRHI").as_deref(), Some("dx12"));
        assert!(c.contains("\r\n") && !c.contains("\n\n\n"));
    }

    #[test]
    fn kv_edit() {
        let src = "\"VideoConfig\"\n{\n\t\"setting.mat_vsync_mode\"\t\t\"1\"\n}\n";
        let a = kv_set(src, "setting.mat_vsync_mode", "0");
        let b = kv_set(&a, "setting.csm_enabled", "0");
        assert_eq!(kv_get(&b, "setting.mat_vsync_mode").as_deref(), Some("0"));
        assert_eq!(kv_get(&b, "setting.csm_enabled").as_deref(), Some("0"));
        assert!(b.trim_end().ends_with('}'));
    }

    #[test]
    fn games_json_parses() {
        assert!(defs().len() >= 6);
        for d in defs() {
            assert!(d.presets.len() >= 3, "{} sin perfiles", d.id);
            for p in &d.presets {
                for (o, c) in &p.choices {
                    let opt = d.options.iter().find(|x| &x.id == o).unwrap_or_else(|| panic!("{}/{}: {o}", d.id, p.id));
                    assert!(opt.choices.iter().any(|x| &x.id == c), "{}/{}: {o}={c}", d.id, p.id);
                }
            }
        }
    }
}
