//! Tweaks "a medida": los que necesitan algo más que escribir valores fijos
//! en el Registro. Todos guardan el estado previo para poder revertirse.

use super::{apply_sets, CustomOps};
use crate::backup;
use crate::error::{Result, SnappyError};
use crate::nvapi;
use crate::registry::{self, Data, Hive};
use crate::system::{self, Vendor};
use serde::{Deserialize, Serialize};

fn err(msg: impl Into<String>) -> SnappyError {
    SnappyError::Command(msg.into())
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Busca el primer GUID (xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx) en un texto.
fn first_guid(s: &str) -> Option<String> {
    s.split(|c: char| !(c.is_ascii_hexdigit() || c == '-'))
        .find(|w| {
            w.len() == 36
                && w.char_indices().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == '-' } else { c.is_ascii_hexdigit() })
        })
        .map(str::to_lowercase)
}

// ═════════════ Icono en blanco (flecha de accesos directos) ═════════════

pub const BLANK_ICON_REF: &str = r"C:\ProgramData\Snappy\blank.ico,0";

/// Genera un .ico 32x32 totalmente transparente (sin depender de archivos).
pub fn write_blank_icon() -> Result<()> {
    const S: u32 = 32;
    let pixels = (S * S * 4) as usize;
    let mask = (S * 4) as usize; // 1 bpp, filas alineadas a 32 bits
    let bmp_size = 40 + pixels + mask;
    let mut ico = Vec::with_capacity(22 + bmp_size);
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]); // ICONDIR: tipo icono, 1 imagen
    ico.extend_from_slice(&[S as u8, S as u8, 0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&(bmp_size as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    // BITMAPINFOHEADER (alto x2: imagen + máscara)
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(S as i32).to_le_bytes());
    ico.extend_from_slice(&((S * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&[0u8; 24]);
    ico.extend(std::iter::repeat(0u8).take(pixels)); // BGRA todo a 0 = transparente
    ico.extend(std::iter::repeat(0xFFu8).take(mask)); // máscara AND: transparente
    let dir = std::path::Path::new(r"C:\ProgramData\Snappy");
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("blank.ico"), ico)?;
    Ok(())
}

// ═════════════ Ratón y OneDrive (post-hooks) ═════════════

/// Aplica al momento los valores del ratón del Registro (sin cerrar sesión).
pub fn refresh_mouse(_applied: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_SETMOUSE, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE};
    let get = |n: &str, d: i32| {
        registry::read_string(Hive::HKCU, r"Control Panel\Mouse", n)
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(d)
    };
    let mut v: [i32; 3] = [get("MouseThreshold1", 6), get("MouseThreshold2", 10), get("MouseSpeed", 1)];
    // SAFETY: SPI_SETMOUSE espera un puntero a un array de 3 enteros.
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSE, 0, v.as_mut_ptr().cast(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }
}

pub fn kill_onedrive(applied: bool) {
    if applied {
        let _ = system::run("taskkill.exe", &["/F", "/IM", "OneDrive.exe"]);
    }
}

// ═════════════ Ocultar la barra de tareas ═════════════

/// La opción vive en un blob binario: el byte 8 de `StuckRects3\Settings`
/// vale 0x03 con autoocultar y 0x02 sin él.
pub const TASKBAR_AUTOHIDE: CustomOps = CustomOps { apply: autohide_apply, revert: || backup::restore(AUTOHIDE_ID).map(|_| ()), detect: autohide_detect };
const AUTOHIDE_ID: &str = "taskbar_autohide";
const STUCK: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3";

fn autohide_apply() -> Result<()> {
    let raw = registry::read_raw(Hive::HKCU, STUCK, "Settings")?
        .filter(|r| r.bytes.len() > 8)
        .ok_or_else(|| err("No se encontró la configuración de la barra de tareas"))?;
    let mut bytes = raw.bytes;
    bytes[8] = 0x03;
    let data: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    apply_sets(AUTOHIDE_ID, &[(Hive::HKCU, STUCK.to_string(), "Settings", Data::Binary(data))])
}

fn autohide_detect() -> bool {
    registry::read_raw(Hive::HKCU, STUCK, "Settings").ok().flatten().is_some_and(|r| r.bytes.get(8) == Some(&0x03))
}

// ═════════════ Modo oscuro programado (Programador de tareas) ═════════════

pub const DARK_SCHEDULE: CustomOps = CustomOps { apply: dark_apply, revert: dark_revert, detect: dark_detect };
const DARK_ID: &str = "dark_mode_schedule";

fn dark_apply() -> Result<()> {
    let dir = std::path::Path::new(r"C:\ProgramData\Snappy");
    std::fs::create_dir_all(dir)?;
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    for (file, v) in [("theme-dark.cmd", 0), ("theme-light.cmd", 1)] {
        let body = format!(
            "@echo off\r\nreg add \"{key}\" /v AppsUseLightTheme /t REG_DWORD /d {v} /f >nul\r\nreg add \"{key}\" /v SystemUsesLightTheme /t REG_DWORD /d {v} /f >nul\r\n"
        );
        std::fs::write(dir.join(file), body)?;
    }
    // conhost --headless: la tarea se ejecuta sin que aparezca ninguna ventana.
    for (name, file, time) in [("Snappy\\ModoOscuro", "theme-dark.cmd", "20:00"), ("Snappy\\ModoClaro", "theme-light.cmd", "08:00")] {
        let tr = format!(r"conhost.exe --headless C:\ProgramData\Snappy\{file}");
        system::run("schtasks.exe", &["/Create", "/TN", name, "/TR", &tr, "/SC", "DAILY", "/ST", time, "/RL", "LIMITED", "/F"])?;
    }
    backup::save_state(DARK_ID, &true)
}

fn dark_revert() -> Result<()> {
    for name in ["Snappy\\ModoOscuro", "Snappy\\ModoClaro"] {
        let _ = system::run("schtasks.exe", &["/Delete", "/TN", name, "/F"]);
    }
    backup::clear_state(DARK_ID);
    Ok(())
}

fn dark_detect() -> bool {
    backup::has_state(DARK_ID)
}

// ═════════════ Plan de energía Máximo rendimiento ═════════════

pub const POWER_MAX: CustomOps = CustomOps { apply: power_apply, revert: power_revert, detect: power_detect };
const POWER_ID: &str = "power_max_performance";
const ULTIMATE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
const HIGH_PERF: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

#[derive(Serialize, Deserialize)]
enum PowerState {
    /// Se creó un plan nuevo y se activó.
    Plan { previous: String, created: String },
    /// PCs con Modern Standby solo permiten el plan Equilibrado:
    /// ajustamos ese plan y guardamos los valores anteriores.
    Overlay { min_ac: u32, cores_ac: u32 },
}

fn active_scheme() -> Option<String> {
    system::run("powercfg.exe", &["/getactivescheme"]).ok().and_then(|o| first_guid(&o))
}

/// Valor AC actual de un ajuste: en la salida de `powercfg /qh`,
/// los dos últimos números hexadecimales son el valor AC y el DC.
fn ac_value(scheme: &str, sub: &str, setting: &str) -> Option<u32> {
    let out = system::run("powercfg.exe", &["/qh", scheme, sub, setting]).ok()?;
    let hex: Vec<u32> = out
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("0x"))
        .filter_map(|h| u32::from_str_radix(h, 16).ok())
        .collect();
    hex.len().checked_sub(2).map(|i| hex[i])
}

fn set_ac(scheme: &str, sub: &str, setting: &str, v: u32) -> Result<()> {
    system::run("powercfg.exe", &["/setacvalueindex", scheme, sub, setting, &v.to_string()]).map(|_| ())
}

fn power_apply() -> Result<()> {
    if backup::has_state(POWER_ID) {
        return Ok(());
    }
    let previous = active_scheme().ok_or_else(|| err("No se pudo leer el plan de energía actual"))?;

    let created = system::run("powercfg.exe", &["-duplicatescheme", ULTIMATE])
        .or_else(|_| system::run("powercfg.exe", &["-duplicatescheme", HIGH_PERF]))
        .ok()
        .and_then(|o| first_guid(&o));

    if let Some(created) = created {
        let _ = system::run("powercfg.exe", &["/changename", &created, "Snappy Máximo rendimiento"]);
        set_ac(&created, "SUB_PROCESSOR", "PROCTHROTTLEMIN", 100)?;
        let _ = set_ac(&created, "SUB_PROCESSOR", "CPMINCORES", 100);
        let ok = system::run("powercfg.exe", &["/setactive", &created]).is_ok()
            && active_scheme().as_deref() == Some(created.as_str());
        if ok {
            return backup::save_state(POWER_ID, &PowerState::Plan { previous, created });
        }
        // Modern Standby no deja activar otro plan: lo borramos y vamos al plan B.
        let _ = system::run("powercfg.exe", &["/delete", &created]);
    }

    let min_ac = ac_value("scheme_current", "SUB_PROCESSOR", "PROCTHROTTLEMIN").unwrap_or(5);
    let cores_ac = ac_value("scheme_current", "SUB_PROCESSOR", "CPMINCORES").unwrap_or(10);
    backup::save_state(POWER_ID, &PowerState::Overlay { min_ac, cores_ac })?;
    set_ac("scheme_current", "SUB_PROCESSOR", "PROCTHROTTLEMIN", 100)?;
    let _ = set_ac("scheme_current", "SUB_PROCESSOR", "CPMINCORES", 100);
    system::run("powercfg.exe", &["/setactive", "scheme_current"])?;
    Ok(())
}

fn power_revert() -> Result<()> {
    match backup::load_state::<PowerState>(POWER_ID) {
        Some(PowerState::Plan { previous, created }) => {
            system::run("powercfg.exe", &["/setactive", &previous])?;
            let _ = system::run("powercfg.exe", &["/delete", &created]);
        }
        Some(PowerState::Overlay { min_ac, cores_ac }) => {
            set_ac("scheme_current", "SUB_PROCESSOR", "PROCTHROTTLEMIN", min_ac)?;
            let _ = set_ac("scheme_current", "SUB_PROCESSOR", "CPMINCORES", cores_ac);
            system::run("powercfg.exe", &["/setactive", "scheme_current"])?;
        }
        None => {}
    }
    backup::clear_state(POWER_ID);
    Ok(())
}

fn power_detect() -> bool {
    match backup::load_state::<PowerState>(POWER_ID) {
        Some(PowerState::Plan { created, .. }) => active_scheme().as_deref() == Some(created.as_str()),
        Some(PowerState::Overlay { .. }) => true,
        None => false,
    }
}

// ═════════════ GPU: MSI y afinidad de interrupciones ═════════════

const DISPLAY_GUID: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}";

/// Rutas `Enum\PCI\<dispositivo>\<instancia>` de las GPUs físicas.
fn gpu_pci_paths() -> Vec<String> {
    let base = r"SYSTEM\CurrentControlSet\Enum\PCI";
    let mut out = Vec::new();
    for dev in registry::subkeys(Hive::HKLM, base) {
        let dev_path = format!(r"{base}\{dev}");
        for inst in registry::subkeys(Hive::HKLM, &dev_path) {
            let p = format!(r"{dev_path}\{inst}");
            let class = registry::read_string(Hive::HKLM, &p, "ClassGUID").unwrap_or_default();
            if class.eq_ignore_ascii_case(DISPLAY_GUID) {
                out.push(p);
            }
        }
    }
    out
}

pub const MSI_MODE: CustomOps = CustomOps { apply: msi_apply, revert: msi_revert, detect: msi_detect };
const MSI_ID: &str = "msi_mode_gpu";
const MSI_SUB: &str = r"Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";

fn msi_apply() -> Result<()> {
    let sets: Vec<_> = gpu_pci_paths()
        .into_iter()
        .map(|p| (Hive::HKLM, format!(r"{p}\{MSI_SUB}"), "MSISupported", Data::Dword(1)))
        .collect();
    if sets.is_empty() {
        return Err(err("No se encontró ninguna GPU PCI"));
    }
    apply_sets(MSI_ID, &sets)
}
fn msi_revert() -> Result<()> {
    backup::restore(MSI_ID).map(|_| ())
}
fn msi_detect() -> bool {
    let p = gpu_pci_paths();
    !p.is_empty() && p.iter().all(|p| registry::read_dword(Hive::HKLM, &format!(r"{p}\{MSI_SUB}"), "MSISupported") == Some(1))
}

pub const GPU_AFFINITY: CustomOps = CustomOps { apply: aff_apply, revert: aff_revert, detect: aff_detect };
const AFF_ID: &str = "gpu_interrupt_affinity";
const AFF_SUB: &str = r"Device Parameters\Interrupt Management\Affinity Policy";
/// KAFFINITY de 64 bits con solo el bit 2 (núcleo lógico 2).
const CORE2_MASK: &[u8] = &[0x04, 0, 0, 0, 0, 0, 0, 0];

fn aff_apply() -> Result<()> {
    let mut sets = Vec::new();
    for p in gpu_pci_paths() {
        let k = format!(r"{p}\{AFF_SUB}");
        sets.push((Hive::HKLM, k.clone(), "DevicePolicy", Data::Dword(4)));
        sets.push((Hive::HKLM, k, "AssignmentSetOverride", Data::Binary(CORE2_MASK)));
    }
    if sets.is_empty() {
        return Err(err("No se encontró ninguna GPU PCI"));
    }
    apply_sets(AFF_ID, &sets)
}
fn aff_revert() -> Result<()> {
    backup::restore(AFF_ID).map(|_| ())
}
fn aff_detect() -> bool {
    let p = gpu_pci_paths();
    !p.is_empty()
        && p.iter().all(|p| registry::read_dword(Hive::HKLM, &format!(r"{p}\{AFF_SUB}"), "DevicePolicy") == Some(4))
}

// ═════════════ Red: Nagle ═════════════

pub const NAGLE: CustomOps = CustomOps { apply: nagle_apply, revert: nagle_revert, detect: nagle_detect };
const NAGLE_ID: &str = "nagle_off";
const TCPIP_IF: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";

/// Interfaces TCP/IP con una IP asignada (las que de verdad usas).
fn active_interfaces() -> Vec<String> {
    registry::subkeys(Hive::HKLM, TCPIP_IF)
        .into_iter()
        .map(|g| format!(r"{TCPIP_IF}\{g}"))
        .filter(|p| {
            let dhcp = registry::read_string(Hive::HKLM, p, "DhcpIPAddress").unwrap_or_default();
            let fixed = registry::read_raw(Hive::HKLM, p, "IPAddress").ok().flatten().map(|r| r.bytes.len() > 4).unwrap_or(false);
            (!dhcp.is_empty() && dhcp != "0.0.0.0") || fixed
        })
        .collect()
}

fn nagle_apply() -> Result<()> {
    let mut sets = Vec::new();
    for p in active_interfaces() {
        sets.push((Hive::HKLM, p.clone(), "TcpAckFrequency", Data::Dword(1)));
        sets.push((Hive::HKLM, p.clone(), "TCPNoDelay", Data::Dword(1)));
        sets.push((Hive::HKLM, p, "TcpDelAckTicks", Data::Dword(0)));
    }
    if sets.is_empty() {
        return Err(err("No hay ningún adaptador de red conectado"));
    }
    apply_sets(NAGLE_ID, &sets)
}
fn nagle_revert() -> Result<()> {
    backup::restore(NAGLE_ID).map(|_| ())
}
fn nagle_detect() -> bool {
    let ifs = active_interfaces();
    !ifs.is_empty() && ifs.iter().all(|p| registry::read_dword(Hive::HKLM, p, "TcpAckFrequency") == Some(1))
}

// ═════════════ Red: propiedades avanzadas del adaptador ═════════════

#[derive(Serialize, Deserialize)]
struct NicProp {
    adapter: String,
    keyword: String,
    value: String,
}

fn nic_apply(id: &str, keywords: &[&str]) -> Result<()> {
    if backup::has_state(id) {
        return Ok(());
    }
    let kw = keywords.iter().map(|k| ps_quote(k)).collect::<Vec<_>>().join(",");
    let script = format!(
        "$r=@();Get-NetAdapter -Physical|Where-Object{{$_.Status -eq 'Up'}}|ForEach-Object{{$a=$_.Name;foreach($k in @({kw})){{\
         $p=Get-NetAdapterAdvancedProperty -Name $a -RegistryKeyword $k -ErrorAction SilentlyContinue;\
         if($p){{$r+=[pscustomobject]@{{adapter=$a;keyword=$k;value=[string]$p.RegistryValue[0]}}}}}}}};\
         ConvertTo-Json -InputObject @($r) -Compress"
    );
    let props: Vec<NicProp> = serde_json::from_str(system::ps(&script)?.trim())?;
    if props.is_empty() {
        return Err(err("Tu adaptador de red no expone estas opciones (depende del driver)"));
    }
    backup::save_state(id, &props)?;
    let cmds: String = props
        .iter()
        .map(|p| format!("Set-NetAdapterAdvancedProperty -Name {} -RegistryKeyword {} -RegistryValue 0;", ps_quote(&p.adapter), ps_quote(&p.keyword)))
        .collect();
    system::ps(&cmds).map(|_| ())
}

fn nic_revert(id: &str) -> Result<()> {
    if let Some(props) = backup::load_state::<Vec<NicProp>>(id) {
        let cmds: String = props
            .iter()
            .map(|p| format!(
                "Set-NetAdapterAdvancedProperty -Name {} -RegistryKeyword {} -RegistryValue {} -ErrorAction SilentlyContinue;",
                ps_quote(&p.adapter), ps_quote(&p.keyword), ps_quote(&p.value)
            ))
            .collect();
        system::ps(&cmds)?;
    }
    backup::clear_state(id);
    Ok(())
}

const NIC_ID: &str = "nic_low_latency";
const NIC_KEYWORDS: &[&str] = &["*EEE", "EEELinkAdvertisement", "AdvancedEEE", "EnableGreenEthernet", "GreenEthernet", "*InterruptModeration", "PowerSavingMode"];
pub const NIC_LATENCY: CustomOps = CustomOps { apply: || nic_apply(NIC_ID, NIC_KEYWORDS), revert: || nic_revert(NIC_ID), detect: || backup::has_state(NIC_ID) };

const LSO_ID: &str = "lso_off";
pub const LSO: CustomOps = CustomOps {
    apply: || nic_apply(LSO_ID, &["*LsoV2IPv4", "*LsoV2IPv6", "*LsoV1IPv4"]),
    revert: || nic_revert(LSO_ID),
    detect: || backup::has_state(LSO_ID),
};

// ═════════════ Memoria e hibernación ═════════════

const MEMC_ID: &str = "memory_compression_off";
pub const MEM_COMPRESSION: CustomOps = CustomOps {
    apply: || {
        let was = system::ps("(Get-MMAgent).MemoryCompression")?.trim().eq_ignore_ascii_case("true");
        backup::save_state(MEMC_ID, &was)?;
        system::ps("Disable-MMAgent -MemoryCompression").map(|_| ())
    },
    revert: || {
        if backup::load_state::<bool>(MEMC_ID).unwrap_or(true) {
            system::ps("Enable-MMAgent -MemoryCompression")?;
        }
        backup::clear_state(MEMC_ID);
        Ok(())
    },
    detect: || backup::has_state(MEMC_ID),
};

pub const HIBERNATION: CustomOps = CustomOps {
    apply: || system::run("powercfg.exe", &["/hibernate", "off"]).map(|_| ()),
    revert: || system::run("powercfg.exe", &["/hibernate", "on"]).map(|_| ()),
    detect: || registry::read_dword(Hive::HKLM, r"SYSTEM\CurrentControlSet\Control\Power", "HibernateEnabled") == Some(0),
};

// ═════════════ Arranque: dynamic tick y VBS/Hyper-V ═════════════

const TICK_ID: &str = "dynamic_tick_off";
pub const DYNAMIC_TICK: CustomOps = CustomOps {
    apply: || {
        system::suspend_bitlocker_once();
        system::run("bcdedit.exe", &["/set", "disabledynamictick", "yes"])?;
        backup::save_state(TICK_ID, &true)
    },
    revert: || {
        system::suspend_bitlocker_once();
        let _ = system::run("bcdedit.exe", &["/deletevalue", "disabledynamictick"]);
        backup::clear_state(TICK_ID);
        Ok(())
    },
    detect: || backup::has_state(TICK_ID),
};

const VBS_ID: &str = "vbs_hyperv_off";
pub const VBS: CustomOps = CustomOps {
    apply: || {
        apply_sets(VBS_ID, &[
            (Hive::HKLM, r"SYSTEM\CurrentControlSet\Control\DeviceGuard".into(), "EnableVirtualizationBasedSecurity", Data::Dword(0)),
            (Hive::HKLM, r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity".into(), "Enabled", Data::Dword(0)),
        ])?;
        system::suspend_bitlocker_once();
        system::run("bcdedit.exe", &["/set", "hypervisorlaunchtype", "off"]).map(|_| ())
    },
    revert: || {
        backup::restore(VBS_ID)?;
        system::suspend_bitlocker_once();
        system::run("bcdedit.exe", &["/set", "hypervisorlaunchtype", "auto"]).map(|_| ())
    },
    detect: || backup::exists(VBS_ID),
};

// ═════════════ GPUs por fabricante ═════════════

const NV_ID: &str = "nvidia_optimize";
/// (ID del ajuste en el driver, valor): PREFERRED_PSTATE = Preferir rendimiento máximo,
/// PRERENDERLIMIT = 1 (modo baja latencia «Activado»), QUALITY_ENHANCEMENTS = Alto rendimiento,
/// CUDA Force P2 = desactivado.
const NV_SETTINGS: &[(u32, u32)] = &[(0x1057_EB71, 1), (0x007B_A09E, 1), (0x00CE_2691, 20), (0x5016_6C5E, 0)];

pub const NVIDIA: CustomOps = CustomOps {
    apply: || {
        if backup::has_state(NV_ID) {
            return Ok(());
        }
        let previous = nvapi::apply_base_profile(NV_SETTINGS)?;
        backup::save_state(NV_ID, &previous)
    },
    revert: || {
        if let Some(prev) = backup::load_state::<Vec<(u32, Option<u32>)>>(NV_ID) {
            nvapi::restore_base_profile(&prev)?;
        }
        backup::clear_state(NV_ID);
        Ok(())
    },
    detect: || backup::has_state(NV_ID),
};

const AMD_ID: &str = "amd_optimize";
pub const AMD_ULPS: CustomOps = CustomOps {
    apply: || {
        let sets: Vec<_> = system::gpus()
            .iter()
            .filter(|g| g.vendor == Vendor::Amd)
            .map(|g| (Hive::HKLM, g.class_key.clone(), "EnableUlps", Data::Dword(0)))
            .collect();
        apply_sets(AMD_ID, &sets)
    },
    revert: || backup::restore(AMD_ID).map(|_| ()),
    detect: || {
        let amd: Vec<_> = system::gpus().iter().filter(|g| g.vendor == Vendor::Amd).collect();
        !amd.is_empty() && amd.iter().all(|g| registry::read_dword(Hive::HKLM, &g.class_key, "EnableUlps") == Some(0))
    },
};

const INTEL_ID: &str = "intel_gpu_performance";
const INTEL_SUB: &str = "44f3beca-a7c0-460e-9df2-bb8b99e0cba6";
const INTEL_SET: &str = "3619c3f2-afb2-4afc-b0e9-e7fef372de36";
pub const INTEL_GPU: CustomOps = CustomOps {
    apply: || {
        let prev = ac_value("scheme_current", INTEL_SUB, INTEL_SET)
            .ok_or_else(|| err("El driver de Intel no expone su plan de energía en este PC"))?;
        backup::save_state(INTEL_ID, &prev)?;
        set_ac("scheme_current", INTEL_SUB, INTEL_SET, 2)?;
        system::run("powercfg.exe", &["/setactive", "scheme_current"]).map(|_| ())
    },
    revert: || {
        if let Some(prev) = backup::load_state::<u32>(INTEL_ID) {
            set_ac("scheme_current", INTEL_SUB, INTEL_SET, prev)?;
            system::run("powercfg.exe", &["/setactive", "scheme_current"])?;
        }
        backup::clear_state(INTEL_ID);
        Ok(())
    },
    detect: || backup::has_state(INTEL_ID),
};

#[cfg(test)]
mod t {
    #[test]
    fn guid_parsing() {
        let s = "GUID del plan de energía: 381b4222-f694-41f0-9685-ff5bb260df2e  (Equilibrado)";
        assert_eq!(super::first_guid(s).as_deref(), Some("381b4222-f694-41f0-9685-ff5bb260df2e"));
        assert_eq!(super::first_guid("nada"), None);
    }
}
