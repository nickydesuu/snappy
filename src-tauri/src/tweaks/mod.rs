//! Modelo declarativo de tweaks.
//!
//! Cada tweak es un dato (`Tweak`), no una función suelta: así el
//! frontend puede listarlos, buscarlos y mostrar su riesgo sin
//! ejecutar nada, y el motor aplica/revierte todos igual.
//!
//! Tres tipos:
//! - `Registry`: lista fija de valores del Registro (el 80 % de los tweaks).
//! - `Services`: tipo de inicio de servicios de Windows (también es Registro).
//! - `Custom`: lógica propia (powercfg, adaptadores de red, bcdedit, NVAPI...).

mod catalog_apps;
mod catalog_browsers;
mod catalog_optimize;
mod catalog_personalize;
pub mod custom;
#[cfg(test)]
mod tests;

use crate::backup::{self, Target};
use crate::error::{Result, SnappyError};
use crate::registry::{self, Data, Hive};
use crate::system::{self, Vendor};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    // Bloque A: Personalización
    Taskbar,
    Explorer,
    Desktop,
    Appearance,
    Declutter,
    // Bloque B: Optimización
    Latency,
    Network,
    System,
    Privacy,
    Advanced,
    // Bloque C
    Gaming,
    // Apps
    Vivaldi,
    Brave,
    Firefox,
    Steam,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    Safe,
    Advanced,
}

/// Hardware necesario para que el tweak tenga sentido.
#[derive(Clone, Copy, Debug)]
pub enum Requires {
    Nothing,
    Gpu(Vendor),
    /// RAM mínima en GB.
    Ram(u32),
}

/// Un valor del Registro que el tweak fija.
pub struct RegSet {
    pub hive: Hive,
    pub path: &'static str,
    pub name: &'static str,
    pub value: Data,
    /// Valor de fábrica de Windows. `None` = el valor no existe por defecto.
    /// Solo se usa si no hay backup (p. ej. el cambio lo hizo otra herramienta).
    pub default: Option<Data>,
}

pub const fn dw(hive: Hive, path: &'static str, name: &'static str, v: u32) -> RegSet {
    RegSet { hive, path, name, value: Data::Dword(v), default: None }
}
pub const fn dwd(hive: Hive, path: &'static str, name: &'static str, v: u32, def: u32) -> RegSet {
    RegSet { hive, path, name, value: Data::Dword(v), default: Some(Data::Dword(def)) }
}
pub const fn sz(hive: Hive, path: &'static str, name: &'static str, v: &'static str) -> RegSet {
    RegSet { hive, path, name, value: Data::Sz(v), default: None }
}
pub const fn szd(hive: Hive, path: &'static str, name: &'static str, v: &'static str, def: &'static str) -> RegSet {
    RegSet { hive, path, name, value: Data::Sz(v), default: Some(Data::Sz(def)) }
}
pub const fn absent(hive: Hive, path: &'static str, name: &'static str) -> RegSet {
    RegSet { hive, path, name, value: Data::Absent, default: None }
}

/// Servicio de Windows y el tipo de inicio que queremos (3 = manual, 4 = deshabilitado).
pub struct Svc {
    pub name: &'static str,
    pub start: u32,
}
pub const fn svc(name: &'static str, start: u32) -> Svc {
    Svc { name, start }
}
pub const MANUAL: u32 = 3;
pub const DISABLED: u32 = 4;

pub struct CustomOps {
    pub apply: fn() -> Result<()>,
    pub revert: fn() -> Result<()>,
    /// Debe ser barata: se llama al abrir la app para cada tweak.
    pub detect: fn() -> bool,
}

pub enum TweakKind {
    Registry(&'static [RegSet]),
    Services(&'static [Svc]),
    Custom(CustomOps),
}

pub struct Tweak {
    pub id: &'static str,
    pub category: Category,
    pub name: &'static str,
    pub description: &'static str,
    pub risk: Risk,
    pub restart_explorer: bool,
    pub restart_pc: bool,
    pub kind: TweakKind,
    pub requires: Requires,
    /// Se ejecuta antes de aplicar (p. ej. crear el icono en blanco).
    pub pre: Option<fn() -> Result<()>>,
    /// Se ejecuta tras aplicar (`true`) o revertir (`false`), p. ej. refrescar el ratón.
    pub post: Option<fn(bool)>,
}

/// Constructor con valores por defecto; el resto se cambia con `..tw(...)`.
pub const fn tw(
    id: &'static str,
    category: Category,
    name: &'static str,
    description: &'static str,
    kind: TweakKind,
) -> Tweak {
    Tweak {
        id,
        category,
        name,
        description,
        risk: Risk::Safe,
        restart_explorer: false,
        restart_pc: false,
        kind,
        requires: Requires::Nothing,
        pre: None,
        post: None,
    }
}

/// Lo que ve el frontend (sin punteros a funciones).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakInfo {
    pub id: &'static str,
    pub category: Category,
    pub name: &'static str,
    pub description: &'static str,
    pub risk: Risk,
    pub restart_explorer: bool,
    pub restart_pc: bool,
    pub needs_admin: bool,
    pub available: bool,
    pub unavailable_reason: Option<String>,
}

const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";

fn svc_path(name: &str) -> String {
    format!(r"{SERVICES}\{name}")
}

fn svc_exists(name: &str) -> bool {
    registry::key_exists(Hive::HKLM, &svc_path(name))
}

/// Cambia el tipo de inicio de un servicio. Primero por el Registro; si
/// Windows protege la clave (pasa con varios servicios en 24H2+, incluso
/// siendo administrador), se lo pedimos al Administrador de servicios,
/// que sí tiene permiso.
fn set_service_start(name: &str, start: u32) -> Result<()> {
    if registry::write(Hive::HKLM, &svc_path(name), "Start", &Data::Dword(start)).is_ok() {
        return Ok(());
    }
    let mode = match start {
        2 => "auto",
        4 => "disabled",
        _ => "demand",
    };
    system::run("sc.exe", &["config", name, "start=", mode])
        .map(|_| ())
        .map_err(|_| SnappyError::Command(format!("Windows no deja cambiar el servicio {name}")))
}

type ServiceBackup = Vec<(String, u32)>;

/// Aplica una lista de valores calculada en tiempo de ejecución
/// (rutas que dependen del PC: adaptadores de red, GPU...) con backup.
pub fn apply_sets(id: &str, sets: &[(Hive, String, &'static str, Data)]) -> Result<()> {
    let targets: Vec<Target> = sets
        .iter()
        .map(|(h, p, n, d)| Target { hive: *h, path: p, name: n, may_create: !matches!(d, Data::Absent) })
        .collect();
    backup::capture(id, &targets)?;
    for (h, p, n, d) in sets {
        if let Err(e) = registry::write(*h, p, n, d) {
            let _ = backup::restore(id);
            return Err(e);
        }
    }
    Ok(())
}

impl Tweak {
    pub fn availability(&self) -> (bool, Option<String>) {
        match self.requires {
            Requires::Nothing => {}
            Requires::Gpu(v) => {
                if !system::has_vendor(v) {
                    let n = match v {
                        Vendor::Nvidia => "NVIDIA",
                        Vendor::Amd => "AMD Radeon",
                        Vendor::Intel => "Intel",
                        Vendor::Other => "compatible",
                    };
                    return (false, Some(format!("No se ha detectado una GPU {n}")));
                }
            }
            Requires::Ram(gb) => {
                // 16 GB de RAM se reportan como ~15,7 GB útiles.
                if system::total_ram_gb() < gb as f64 - 1.0 {
                    return (false, Some(format!("Recomendado solo con {gb} GB de RAM o más")));
                }
            }
        }
        if let TweakKind::Services(list) = &self.kind {
            if !list.iter().any(|s| svc_exists(s.name)) {
                return (false, Some("Ninguno de estos servicios existe en tu Windows".into()));
            }
        }
        (true, None)
    }

    pub fn info(&self) -> TweakInfo {
        let needs_admin = match &self.kind {
            TweakKind::Registry(sets) => sets.iter().any(|s| s.hive == Hive::HKLM),
            _ => true,
        };
        let (available, unavailable_reason) = self.availability();
        TweakInfo {
            id: self.id,
            category: self.category,
            name: self.name,
            description: self.description,
            risk: self.risk,
            restart_explorer: self.restart_explorer,
            restart_pc: self.restart_pc,
            needs_admin,
            available,
            unavailable_reason,
        }
    }

    pub fn is_applied(&self) -> bool {
        match &self.kind {
            TweakKind::Registry(sets) => sets
                .iter()
                .all(|s| registry::matches(s.hive, s.path, s.name, &s.value)),
            TweakKind::Services(list) => {
                let mut any = false;
                for s in list.iter().filter(|s| svc_exists(s.name)) {
                    any = true;
                    if registry::read_dword(Hive::HKLM, &svc_path(s.name), "Start") != Some(s.start) {
                        return false;
                    }
                }
                any
            }
            TweakKind::Custom(ops) => (ops.detect)(),
        }
    }

    pub fn apply(&self) -> Result<()> {
        if let (false, Some(reason)) = self.availability() {
            return Err(SnappyError::Command(reason));
        }
        if let Some(pre) = self.pre {
            pre()?;
        }
        match &self.kind {
            TweakKind::Registry(sets) => {
                let owned: Vec<_> = sets.iter().map(|s| (s.hive, s.path.to_string(), s.name, s.value)).collect();
                apply_sets(self.id, &owned)?;
            }
            TweakKind::Services(list) => {
                let present: Vec<_> = list.iter().filter(|s| svc_exists(s.name)).collect();
                if !backup::has_state(self.id) && !backup::exists(self.id) {
                    let prev: ServiceBackup = present
                        .iter()
                        .map(|s| (s.name.to_string(), registry::read_dword(Hive::HKLM, &svc_path(s.name), "Start").unwrap_or(MANUAL)))
                        .collect();
                    backup::save_state(self.id, &prev)?;
                }
                for s in &present {
                    set_service_start(s.name, s.start)?;
                }
                // Paramos ya los deshabilitados para liberar RAM sin reiniciar.
                for s in list.iter().filter(|s| s.start == DISABLED && svc_exists(s.name)) {
                    let _ = system::run("sc.exe", &["stop", s.name]);
                }
            }
            TweakKind::Custom(ops) => (ops.apply)()?,
        }
        if let Some(post) = self.post {
            post(true);
        }
        Ok(())
    }

    pub fn revert(&self) -> Result<()> {
        match &self.kind {
            TweakKind::Registry(sets) => {
                if !backup::restore(self.id)? {
                    // Sin backup: volvemos a los valores de fábrica conocidos.
                    for s in sets.iter() {
                        match &s.default {
                            Some(d) => registry::write(s.hive, s.path, s.name, d)?,
                            None if matches!(s.value, Data::Absent) => {}
                            None => registry::delete_value(s.hive, s.path, s.name)?,
                        }
                    }
                }
            }
            TweakKind::Services(list) => {
                if let Some(prev) = backup::load_state::<ServiceBackup>(self.id) {
                    for (name, start) in prev {
                        set_service_start(&name, start)?;
                    }
                    backup::clear_state(self.id);
                } else if !backup::restore(self.id).unwrap_or(false) {
                    // Sin copia (o de versiones anteriores y protegida): "manual" es lo seguro.
                    for s in list.iter().filter(|s| svc_exists(s.name)) {
                        set_service_start(s.name, MANUAL)?;
                    }
                }
            }
            TweakKind::Custom(ops) => (ops.revert)()?,
        }
        if let Some(post) = self.post {
            post(false);
        }
        Ok(())
    }

    pub fn has_backup(&self) -> bool {
        backup::exists(self.id) || backup::has_state(self.id)
    }
}

pub fn all() -> impl Iterator<Item = &'static Tweak> {
    catalog_personalize::TWEAKS
        .iter()
        .chain(catalog_optimize::TWEAKS.iter())
        .chain(catalog_apps::TWEAKS.iter())
        .chain(catalog_browsers::TWEAKS.iter())
}

pub use catalog_apps::{restart_steam_webhelper, shutdown_steam};

pub fn find(id: &str) -> Result<&'static Tweak> {
    all()
        .find(|t| t.id == id)
        .ok_or_else(|| SnappyError::UnknownTweak(id.to_string()))
}
