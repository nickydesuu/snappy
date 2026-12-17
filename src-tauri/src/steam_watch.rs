//! «Steam se cierra del todo al pulsar la X».
//!
//! Steam no tiene esa opción: su X solo esconde la ventana y el cliente
//! sigue en la bandeja. Lo único fiable es vigilar esa ventana, así que
//! `snappy.exe --steam-watch` es un proceso pequeño, sin interfaz, que:
//! - arranca con Windows desde una tarea programada (solo si activas el ajuste),
//! - duerme esperando eventos de ventanas (0 % CPU, nada de sondeos),
//! - y cuando la ventana principal de Steam se cierra y no estás jugando,
//!   ejecuta `steam.exe -shutdown`, igual que Steam → Salir.

use crate::error::{Result, SnappyError};
use crate::registry::{self, Hive};
use crate::system;
use crate::tweaks::CustomOps;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, RECT, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, OpenProcess, QueryFullProcessImageNameW, SetEvent, EVENT_MODIFY_STATE, INFINITE,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EnumWindows, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, KillTimer,
    MsgWaitForMultipleObjects, PeekMessageW, SetTimer, TranslateMessage, CHILDID_SELF, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_SHOW, MSG, OBJID_WINDOW, PM_REMOVE, QS_ALLINPUT, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

pub const ARG: &str = "--steam-watch";
const MUTEX: &str = "Local\\SnappySteamClose";
const STOP_EVENT: &str = "Local\\SnappySteamCloseStop";
const TASK: &str = r"\Snappy\SteamClose";
/// Espera tras cerrarse la ventana: Steam a veces la oculta un instante.
const DEBOUNCE_MS: u32 = 2000;

static STEAM_VISIBLE: AtomicBool = AtomicBool::new(false);
static TIMER: AtomicUsize = AtomicUsize::new(0);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

// ───────── El ajuste (Custom tweak) ─────────

fn task_file() -> PathBuf {
    PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join(r"System32\Tasks\Snappy\SteamClose")
}

pub const OPS: CustomOps = CustomOps { apply: install, revert: uninstall, detect: || task_file().exists() };

fn install() -> Result<()> {
    let exe = std::env::current_exe()?.to_string_lossy().replace('\'', "''");
    // Tarea al iniciar sesión, como usuario normal (sin admin: el vigilante no
    // lo necesita), sin límite de tiempo y también con batería.
    let script = format!(
        "$a=New-ScheduledTaskAction -Execute '{exe}' -Argument '{ARG}';\
         $t=New-ScheduledTaskTrigger -AtLogOn -User \"$env:USERDOMAIN\\$env:USERNAME\";\
         $s=New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew;\
         $p=New-ScheduledTaskPrincipal -UserId \"$env:USERDOMAIN\\$env:USERNAME\" -LogonType Interactive -RunLevel Limited;\
         Register-ScheduledTask -TaskPath '\\Snappy\\' -TaskName 'SteamClose' -Action $a -Trigger $t -Settings $s -Principal $p -Force | Out-Null;\
         Start-ScheduledTask -TaskPath '\\Snappy\\' -TaskName 'SteamClose'"
    );
    system::ps(&script).map(|_| ()).map_err(|e| SnappyError::Command(format!("No se pudo crear la tarea: {e}")))
}

fn uninstall() -> Result<()> {
    stop_running();
    if task_file().exists() {
        system::run("schtasks.exe", &["/Delete", "/TN", TASK, "/F"])?;
    }
    Ok(())
}

/// Al abrir Snappy (p. ej. tras actualizarse) vuelve a lanzar el vigilante
/// si el ajuste está activo. Si ya está en marcha no hace nada.
pub fn ensure_running() {
    let Ok(xml) = std::fs::read(task_file()) else { return };
    // Las tareas de la v0.5.0 se crearon con privilegios elevados: se rehacen.
    let text = String::from_utf16_lossy(&xml.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>());
    if text.contains("HighestAvailable") {
        stop_running();
        let _ = install();
    } else {
        let _ = system::run("schtasks.exe", &["/Run", "/TN", TASK]);
    }
}

fn stop_running() {
    let name = wide(STOP_EVENT);
    // SAFETY: `name` acaba en NUL y vive durante la llamada; cerramos el handle.
    unsafe {
        let ev = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
        if !ev.is_null() {
            SetEvent(ev);
            CloseHandle(ev);
        }
    }
}

// ───────── El vigilante ─────────

pub fn run() {
    let (mutex_name, stop_name) = (wide(MUTEX), wide(STOP_EVENT));
    // SAFETY: llamadas Win32 con cadenas terminadas en NUL que viven toda la
    // función; los handles se cierran al salir del bucle.
    unsafe {
        let mutex = CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr());
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            return; // Ya hay uno vigilando.
        }
        let stop = CreateEventW(std::ptr::null(), 1, 0, stop_name.as_ptr());
        STEAM_VISIBLE.store(steam_window_visible(), SeqCst);
        let hook = SetWinEventHook(
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_HIDE,
            std::ptr::null_mut(),
            Some(on_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let mut msg: MSG = std::mem::zeroed();
        while !stop.is_null() && MsgWaitForMultipleObjects(1, &stop, 0, INFINITE, QS_ALLINPUT) == WAIT_OBJECT_0 + 1 {
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        UnhookWinEvent(hook);
        CloseHandle(stop);
        CloseHandle(mutex);
    }
}

unsafe extern "system" fn on_event(_: HWINEVENTHOOK, event: u32, hwnd: HWND, id_object: i32, id_child: i32, _: u32, _: u32) {
    if hwnd.is_null() || id_object != OBJID_WINDOW || id_child != CHILDID_SELF as i32 {
        return;
    }
    if event == EVENT_OBJECT_SHOW {
        if !STEAM_VISIBLE.load(SeqCst) && is_steam_main(hwnd) {
            STEAM_VISIBLE.store(true, SeqCst);
        }
    } else if STEAM_VISIBLE.load(SeqCst) {
        // Se ocultó o destruyó alguna ventana: comprobamos en un momento.
        let id = SetTimer(std::ptr::null_mut(), TIMER.load(SeqCst), DEBOUNCE_MS, Some(on_timer));
        TIMER.store(id, SeqCst);
    }
}

unsafe extern "system" fn on_timer(_: HWND, _: u32, id: usize, _: u32) {
    KillTimer(std::ptr::null_mut(), id);
    TIMER.store(0, SeqCst);
    let now = steam_window_visible();
    if STEAM_VISIBLE.swap(now, SeqCst) && !now && !playing() && steam_alive() {
        let _ = crate::tweaks::shutdown_steam();
    }
}

/// La ventana principal: visible, titulada «Steam», grande (no una
/// notificación) y de un proceso de Steam.
fn is_steam_main(hwnd: HWND) -> bool {
    // SAFETY: búferes locales del tamaño indicado; `hwnd` puede no existir ya,
    // en cuyo caso las funciones fallan sin más.
    unsafe {
        if IsWindowVisible(hwnd) == 0 {
            return false;
        }
        let mut title = [0u16; 16];
        let n = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
        if String::from_utf16_lossy(&title[..n.max(0) as usize]) != "Steam" {
            return false;
        }
        let mut r: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut r) == 0 || r.right - r.left < 500 || r.bottom - r.top < 300 {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        matches!(process_name(pid).as_deref(), Some("steam.exe" | "steamwebhelper.exe"))
    }
}

fn steam_window_visible() -> bool {
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> i32 {
        if is_steam_main(hwnd) {
            // SAFETY: `found` apunta al bool de `steam_window_visible`, vivo durante EnumWindows.
            unsafe { *(found as *mut bool) = true };
            return 0;
        }
        1
    }
    let mut found = false;
    // SAFETY: el callback solo escribe en `found`, que sobrevive a la llamada.
    unsafe { EnumWindows(Some(each), &mut found as *mut bool as LPARAM) };
    found
}

fn process_name(pid: u32) -> Option<String> {
    // SAFETY: handle de solo consulta, cerrado antes de salir; búfer local.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        ok.then(|| {
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            path.rsplit('\\').next().unwrap_or_default().to_ascii_lowercase()
        })
    }
}

/// Con un juego abierto Steam tiene que seguir vivo.
fn playing() -> bool {
    registry::read_dword(Hive::HKCU, r"Software\Valve\Steam", "RunningAppID").unwrap_or(0) != 0
}

/// Si Steam ya se está cerrando solo, no lo tocamos (lanzar `-shutdown`
/// sin Steam abierto podría arrancarlo).
fn steam_alive() -> bool {
    system::run("tasklist.exe", &["/FI", "IMAGENAME eq steam.exe", "/NH"])
        .map(|s| s.to_ascii_lowercase().contains("steam.exe"))
        .unwrap_or(false)
}
