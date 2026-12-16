//! Copias de seguridad por tweak en `%APPDATA%\Snappy\backups\<id>.json`.
//!
//! Antes de aplicar un tweak se guarda el estado ORIGINAL de cada valor
//! que va a tocar. Si el tweak se reaplica, el backup no se sobrescribe:
//! así nunca perdemos el estado de fábrica.
//!
//! Los tweaks "a medida" (planes de energía, adaptadores de red...) guardan
//! su estado previo en `<id>.state.json` con `save_state` / `load_state`.

use crate::error::Result;
use crate::registry::{self, Hive, RawValue};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
struct Entry {
    hive: Hive,
    path: String,
    name: String,
    /// `None` = el valor no existía, así que al revertir se borra.
    previous: Option<RawValue>,
}

#[derive(Serialize, Deserialize)]
pub struct Backup {
    tweak_id: String,
    created_at: u64,
    /// Claves que Snappy creó desde cero (se borran enteras al revertir).
    created_keys: Vec<(Hive, String)>,
    entries: Vec<Entry>,
}

/// Un valor que se va a tocar. `may_create` = el tweak puede crear la clave
/// (si solo borra un valor, nunca creamos ni borramos claves).
pub struct Target<'a> {
    pub hive: Hive,
    pub path: &'a str,
    pub name: &'a str,
    pub may_create: bool,
}

pub fn snappy_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Snappy")
}

fn backups_dir() -> PathBuf {
    snappy_dir().join("backups")
}

fn file_for(id: &str) -> PathBuf {
    backups_dir().join(format!("{id}.json"))
}

fn state_file(id: &str) -> PathBuf {
    backups_dir().join(format!("{id}.state.json"))
}

pub fn exists(id: &str) -> bool {
    file_for(id).exists() || state_file(id).exists()
}

pub fn count() -> usize {
    fs::read_dir(backups_dir())
        .map(|it| it.filter_map(|e| e.ok()).count())
        .unwrap_or(0)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Escritura atómica: primero a .tmp y luego renombrar,
/// para que un corte de luz no deje un backup a medias.
fn write_atomic(path: &PathBuf, bytes: &[u8]) -> Result<()> {
    fs::create_dir_all(backups_dir())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Captura el estado actual de los valores indicados y lo guarda en disco.
pub fn capture(id: &str, targets: &[Target]) -> Result<()> {
    if file_for(id).exists() {
        return Ok(());
    }
    let mut created_keys: Vec<(Hive, String)> = Vec::new();
    let mut entries = Vec::with_capacity(targets.len());

    for t in targets {
        if t.may_create {
            if let Some(k) = registry::first_missing_ancestor(t.hive, t.path) {
                if !created_keys.iter().any(|(h, p)| *h == t.hive && p.eq_ignore_ascii_case(&k)) {
                    created_keys.push((t.hive, k));
                }
            }
        }
        entries.push(Entry {
            hive: t.hive,
            path: t.path.to_string(),
            name: t.name.to_string(),
            previous: registry::read_raw(t.hive, t.path, t.name)?,
        });
    }

    let backup = Backup { tweak_id: id.to_string(), created_at: now(), created_keys, entries };
    write_atomic(&file_for(id), &serde_json::to_vec_pretty(&backup)?)
}

/// Restaura el estado original y elimina el backup. Devuelve `false` si no había.
pub fn restore(id: &str) -> Result<bool> {
    let path = file_for(id);
    let Ok(bytes) = fs::read(&path) else {
        return Ok(false);
    };
    let backup: Backup = serde_json::from_slice(&bytes)?;

    for e in backup.entries.iter().rev() {
        match &e.previous {
            Some(raw) => registry::write_raw(e.hive, &e.path, &e.name, raw)?,
            None => registry::delete_value(e.hive, &e.path, &e.name)?,
        }
    }
    for (hive, key) in &backup.created_keys {
        registry::delete_tree(*hive, key)?;
    }
    fs::remove_file(path)?;
    Ok(true)
}

// ───────── Estado libre para tweaks a medida ─────────

pub fn save_state<T: Serialize>(id: &str, value: &T) -> Result<()> {
    write_atomic(&state_file(id), &serde_json::to_vec_pretty(value)?)
}

pub fn load_state<T: DeserializeOwned>(id: &str) -> Option<T> {
    fs::read(state_file(id)).ok().and_then(|b| serde_json::from_slice(&b).ok())
}

pub fn has_state(id: &str) -> bool {
    state_file(id).exists()
}

pub fn clear_state(id: &str) {
    let _ = fs::remove_file(state_file(id));
}

/// Archivo libre dentro de %APPDATA%\Snappy (benchmarks, etc.).
pub fn data_file(name: &str) -> PathBuf {
    snappy_dir().join(name)
}
