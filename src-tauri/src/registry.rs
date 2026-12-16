//! Acceso seguro al Registro de Windows.
//!
//! Regla de oro: una clave o valor que no existe NO es un error
//! (cambia entre builds de Windows 11), así que las lecturas devuelven
//! `Option` y los borrados de algo inexistente se ignoran.

use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

// Nombres oficiales de las colmenas del Registro de Windows.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hive {
    HKCU,
    HKLM,
}

impl Hive {
    fn root(self) -> RegKey {
        RegKey::predef(match self {
            Hive::HKCU => HKEY_CURRENT_USER,
            Hive::HKLM => HKEY_LOCAL_MACHINE,
        })
    }
}

/// Valor que un tweak quiere escribir (definido en código, por eso `'static`).
#[derive(Clone, Copy, Debug)]
pub enum Data {
    Dword(u32),
    Sz(&'static str),
    Binary(&'static [u8]),
    /// El tweak consiste en BORRAR el valor (p. ej. quitar OneDrive del arranque).
    Absent,
}

/// Copia exacta de un valor tal y como estaba (tipo + bytes crudos).
/// Así el backup restaura incluso tipos que Snappy no conoce.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RawValue {
    pub vtype: u32,
    pub bytes: Vec<u8>,
}

fn not_found(e: &std::io::Error) -> bool {
    e.kind() == ErrorKind::NotFound
}

fn type_to_u32(t: &RegType) -> u32 {
    match t {
        REG_SZ => 1,
        REG_EXPAND_SZ => 2,
        REG_BINARY => 3,
        REG_DWORD => 4,
        REG_MULTI_SZ => 7,
        REG_QWORD => 11,
        _ => 3,
    }
}

fn u32_to_type(n: u32) -> RegType {
    match n {
        1 => REG_SZ,
        2 => REG_EXPAND_SZ,
        4 => REG_DWORD,
        7 => REG_MULTI_SZ,
        11 => REG_QWORD,
        _ => REG_BINARY,
    }
}

pub fn key_exists(hive: Hive, path: &str) -> bool {
    hive.root().open_subkey_with_flags(path, KEY_READ).is_ok()
}

/// Devuelve la clave más alta de `path` que todavía no existe.
/// Sirve para que el revert borre solo lo que Snappy creó.
pub fn first_missing_ancestor(hive: Hive, path: &str) -> Option<String> {
    let mut current = String::new();
    for part in path.split('\\') {
        if !current.is_empty() {
            current.push('\\');
        }
        current.push_str(part);
        if !key_exists(hive, &current) {
            return Some(current);
        }
    }
    None
}

pub fn read_raw(hive: Hive, path: &str, name: &str) -> Result<Option<RawValue>> {
    let key = match hive.root().open_subkey_with_flags(path, KEY_READ) {
        Ok(k) => k,
        Err(e) if not_found(&e) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    match key.get_raw_value(name) {
        Ok(v) => Ok(Some(RawValue {
            vtype: type_to_u32(&v.vtype),
            bytes: v.bytes.to_vec(),
        })),
        Err(e) if not_found(&e) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn read_dword(hive: Hive, path: &str, name: &str) -> Option<u32> {
    hive.root()
        .open_subkey_with_flags(path, KEY_READ)
        .ok()?
        .get_value::<u32, _>(name)
        .ok()
}

pub fn read_string(hive: Hive, path: &str, name: &str) -> Option<String> {
    hive.root()
        .open_subkey_with_flags(path, KEY_READ)
        .ok()?
        .get_value::<String, _>(name)
        .ok()
}

/// ¿El valor actual coincide con el que quiere el tweak?
pub fn matches(hive: Hive, path: &str, name: &str, data: &Data) -> bool {
    match data {
        Data::Dword(want) => read_dword(hive, path, name) == Some(*want),
        Data::Sz(want) => read_string(hive, path, name).as_deref() == Some(*want),
        Data::Binary(want) => matches!(read_raw(hive, path, name), Ok(Some(r)) if r.bytes == *want),
        Data::Absent => matches!(read_raw(hive, path, name), Ok(None)),
    }
}

pub fn write(hive: Hive, path: &str, name: &str, data: &Data) -> Result<()> {
    if let Data::Absent = data {
        return delete_value(hive, path, name);
    }
    let (key, _) = hive.root().create_subkey(path)?;
    match data {
        Data::Dword(v) => key.set_value(name, v)?,
        Data::Sz(s) => key.set_value(name, &s.to_string())?,
        Data::Binary(b) => key.set_raw_value(
            name,
            &RegValue { bytes: b.to_vec(), vtype: REG_BINARY },
        )?,
        Data::Absent => {}
    }
    Ok(())
}

/// Nombres de las subclaves directas (vacío si la clave no existe).
pub fn subkeys(hive: Hive, path: &str) -> Vec<String> {
    hive.root()
        .open_subkey_with_flags(path, KEY_READ)
        .map(|k| k.enum_keys().filter_map(|r| r.ok()).collect())
        .unwrap_or_default()
}

pub fn write_raw(hive: Hive, path: &str, name: &str, raw: &RawValue) -> Result<()> {
    let (key, _) = hive.root().create_subkey(path)?;
    let value = RegValue {
        bytes: raw.bytes.clone(),
        vtype: u32_to_type(raw.vtype),
    };
    key.set_raw_value(name, &value)?;
    Ok(())
}

pub fn delete_value(hive: Hive, path: &str, name: &str) -> Result<()> {
    let key = match hive.root().open_subkey_with_flags(path, KEY_SET_VALUE) {
        Ok(k) => k,
        Err(e) if not_found(&e) => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    match key.delete_value(name) {
        Ok(()) => Ok(()),
        Err(e) if not_found(&e) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn delete_tree(hive: Hive, path: &str) -> Result<()> {
    match hive.root().delete_subkey_all(path) {
        Ok(()) => Ok(()),
        Err(e) if not_found(&e) => Ok(()),
        Err(e) => Err(e.into()),
    }
}
