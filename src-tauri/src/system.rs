//! Utilidades del sistema: comandos ocultos, Explorer, info de hardware.

use crate::error::{Result, SnappyError};
use crate::registry::{self, Hive};
use serde::Serialize;
use std::os::windows::process::CommandExt;
use std::sync::OnceLock;
use std::time::Duration;

/// Evita que aparezca una consola negra al lanzar procesos.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Algunas herramientas (sfc) escriben en UTF-16 al redirigir su salida.
pub fn decode(bytes: &[u8]) -> String {
    let zeros = bytes.iter().skip(1).step_by(2).take(200).filter(|b| **b == 0).count();
    if bytes.len() >= 4 && zeros * 3 > bytes.len().min(400) / 2 {
        let u16s: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u16s).replace('\0', "")
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn finish(program: &str, out: std::process::Output) -> Result<String> {
    let stdout = decode(&out.stdout);
    if out.status.success() {
        Ok(stdout)
    } else {
        let err = decode(&out.stderr).trim().to_string();
        let msg = if !err.is_empty() {
            err
        } else if !stdout.trim().is_empty() {
            stdout.trim().lines().last().unwrap_or_default().to_string()
        } else {
            format!("{program} terminó con código {:?}", out.status.code())
        };
        Err(SnappyError::Command(msg))
    }
}

/// Ejecuta un programa sin ventana (asíncrono, para comandos de Tauri).
pub async fn run_hidden(program: &str, args: &[&str]) -> Result<String> {
    let out = tokio::process::Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await?;
    finish(program, out)
}

/// Igual que `run_hidden` pero bloqueante (para usar dentro de tweaks).
pub fn run(program: &str, args: &[&str]) -> Result<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    finish(program, out)
}

const PS_PRELUDE: &str = "$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.Encoding]::UTF8;$ProgressPreference='SilentlyContinue';";

/// Ejecuta un script de PowerShell 5.1 con salida en UTF-8 (bloqueante).
pub fn ps(script: &str) -> Result<String> {
    let full = format!("{PS_PRELUDE}{script}");
    run("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full])
}

pub async fn ps_async(script: &str) -> Result<String> {
    let full = format!("{PS_PRELUDE}{script}");
    run_hidden("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full]).await
}

/// Abre una URL en el navegador por defecto SIN permisos de admin:
/// se la pasamos a explorer.exe, que ya corre como usuario normal.
pub fn open_url(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(SnappyError::Command("URL no permitida".into()));
    }
    std::process::Command::new("explorer.exe")
        .arg(url)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(())
}

/// Abre una carpeta en el Explorador.
pub fn open_folder(path: &std::path::Path) -> Result<()> {
    std::process::Command::new("explorer.exe").arg(path).creation_flags(CREATE_NO_WINDOW).spawn()?;
    Ok(())
}

/// Avisa a Explorer y al resto de apps de que cambió la configuración.
/// Muchos ajustes de la barra de tareas se aplican al momento con esto,
/// sin tener que reiniciar Explorer.
pub fn broadcast_settings_change() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };
    for area in ["TraySettings", "ImmersiveColorSet", "Policy", "WindowsThemeElement"] {
        let wide: Vec<u16> = area.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` vive hasta que termina la llamada y acaba en NUL.
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                wide.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                150,
                std::ptr::null_mut(),
            );
        }
    }
}

async fn explorer_running() -> bool {
    run_hidden("tasklist", &["/FI", "IMAGENAME eq explorer.exe", "/NH"])
        .await
        .map(|s| s.to_ascii_lowercase().contains("explorer.exe"))
        .unwrap_or(false)
}

/// Reinicia Explorer. Winlogon lo relanza solo (AutoRestartShell),
/// y si no lo hace en ~2 s lo arrancamos nosotros.
pub async fn restart_explorer() -> Result<()> {
    let _ = run_hidden("taskkill", &["/F", "/IM", "explorer.exe"]).await;
    for _ in 0..8 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if explorer_running().await {
            return Ok(());
        }
    }
    tokio::process::Command::new("explorer.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(())
}

/// Comprobación barata de privilegios: sin admin, HKLM\SOFTWARE no se
/// puede abrir con permiso de escritura.
pub fn is_elevated() -> bool {
    use winreg::{enums::*, RegKey};
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags("SOFTWARE", KEY_WRITE)
        .is_ok()
}

// Solo se usa en release (en desarrollo Snappy no se relanza).
#[cfg_attr(debug_assertions, allow(dead_code))]
pub enum Relaunch {
    Started,
    Cancelled,
    Failed,
}

/// Marca que lleva la copia relanzada como administrador (evita bucles).
#[cfg_attr(debug_assertions, allow(dead_code))]
pub const ELEVATED_ARG: &str = "--elevated";

/// Vuelve a abrir Snappy como administrador: sale el aviso de UAC de siempre.
/// Va aquí y no en el manifiesto para que `snappy.exe --steam-watch` pueda
/// arrancar sin privilegios.
#[cfg_attr(debug_assertions, allow(dead_code))]
pub fn relaunch_elevated() -> Relaunch {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_CANCELLED};
    use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let Ok(exe) = std::env::current_exe() else { return Relaunch::Failed };
    let mut args: Vec<String> = std::env::args().skip(1).map(|a| format!("\"{}\"", a.replace('"', ""))).collect();
    args.push(ELEVATED_ARG.into());
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (verb, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(&args.join(" ")));
    // SAFETY: estructura inicializada a cero con su tamaño; las cadenas viven
    // hasta que ShellExecuteExW vuelve (SEE_MASK_NOASYNC espera a lanzarlo).
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOASYNC;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        if ShellExecuteExW(&mut info) != 0 {
            Relaunch::Started
        } else if GetLastError() == ERROR_CANCELLED {
            Relaunch::Cancelled
        } else {
            Relaunch::Failed
        }
    }
}

// ───────── GPU ─────────

pub const DISPLAY_CLASS: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    pub vendor: Vendor,
    pub driver_version: String,
    pub driver_date: String,
    /// Subclave de la clase Display (0000, 0001...).
    #[serde(skip)]
    pub class_key: String,
}

/// GPUs físicas (se ignoran adaptadores virtuales como Parsec o el básico de Microsoft).
pub fn gpus() -> &'static [Gpu] {
    static CACHE: OnceLock<Vec<Gpu>> = OnceLock::new();
    CACHE.get_or_init(|| {
        registry::subkeys(Hive::HKLM, DISPLAY_CLASS)
            .into_iter()
            .filter(|k| k.len() == 4 && k.chars().all(|c| c.is_ascii_digit()))
            .filter_map(|k| {
                let path = format!(r"{DISPLAY_CLASS}\{k}");
                let name = registry::read_string(Hive::HKLM, &path, "DriverDesc")?;
                let provider = registry::read_string(Hive::HKLM, &path, "ProviderName").unwrap_or_default();
                let all = format!("{name} {provider}").to_lowercase();
                let vendor = if all.contains("nvidia") {
                    Vendor::Nvidia
                } else if all.contains("amd") || all.contains("radeon") || all.contains("advanced micro") {
                    Vendor::Amd
                } else if all.contains("intel") {
                    Vendor::Intel
                } else {
                    Vendor::Other
                };
                let virtual_ = ["virtual", "basic display", "parsec", "remote", "indirect"]
                    .iter()
                    .any(|v| all.contains(v));
                if virtual_ || vendor == Vendor::Other {
                    return None;
                }
                Some(Gpu {
                    name,
                    vendor,
                    driver_version: registry::read_string(Hive::HKLM, &path, "DriverVersion").unwrap_or_default(),
                    driver_date: registry::read_string(Hive::HKLM, &path, "DriverDate").unwrap_or_default(),
                    class_key: path,
                })
            })
            .collect()
    })
}

pub fn has_vendor(v: Vendor) -> bool {
    gpus().iter().any(|g| g.vendor == v)
}

// ───────── Información del sistema ─────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os_name: String,
    pub display_version: String,
    pub build: String,
    pub cpu: String,
    pub cores: usize,
    pub ram_gb: f64,
    pub gpus: Vec<Gpu>,
}

pub fn system_info() -> SystemInfo {
    const NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = registry::read_string(Hive::HKLM, NT, "CurrentBuild").unwrap_or_default();
    let ubr = registry::read_dword(Hive::HKLM, NT, "UBR").unwrap_or(0);
    let mut os_name = registry::read_string(Hive::HKLM, NT, "ProductName").unwrap_or_default();
    // ProductName sigue diciendo "Windows 10" en Windows 11: se corrige por build.
    if build.parse::<u32>().unwrap_or(0) >= 22000 {
        os_name = os_name.replace("Windows 10", "Windows 11");
    }

    SystemInfo {
        os_name,
        display_version: registry::read_string(Hive::HKLM, NT, "DisplayVersion").unwrap_or_default(),
        build: format!("{build}.{ubr}"),
        cpu: cpu_name(),
        cores: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        ram_gb: total_ram_gb(),
        gpus: gpus().to_vec(),
    }
}

pub fn cpu_name() -> String {
    registry::read_string(Hive::HKLM, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub fn total_ram_gb() -> f64 {
    let (total, _) = memory();
    (total as f64 / 1_073_741_824.0 * 10.0).round() / 10.0
}

/// (total, disponible) en bytes.
pub fn memory() -> (u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: estructura inicializada a cero con dwLength rellenado, como pide la API.
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            (m.ullTotalPhys, m.ullAvailPhys)
        } else {
            (0, 0)
        }
    }
}

/// Crea un punto de restauración del sistema con PowerShell 5.1.
pub async fn create_restore_point() -> Result<()> {
    ps_async("Checkpoint-Computer -Description 'Snappy' -RestorePointType 'MODIFY_SETTINGS'")
        .await
        .map(|_| ())
        .map_err(|e| {
            SnappyError::Command(format!(
                "No se pudo crear el punto de restauración. ¿Está activada la Protección del sistema en C:? ({e})"
            ))
        })
}

/// Antes de tocar la configuración de arranque (bcdedit), BitLocker puede
/// pedir la clave de recuperación. Lo suspendemos SOLO durante el siguiente
/// reinicio, igual que hace Windows Update.
pub fn suspend_bitlocker_once() {
    let _ = ps(
        "$v=Get-BitLockerVolume -MountPoint $env:SystemDrive -ErrorAction SilentlyContinue;\
         if($v -and $v.ProtectionStatus -eq 'On'){Suspend-BitLocker -MountPoint $env:SystemDrive -RebootCount 1|Out-Null}",
    );
}
