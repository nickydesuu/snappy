//! Acceso mínimo a NVAPI (nvapi64.dll, la instala el driver de NVIDIA)
//! para cambiar el perfil GLOBAL del Panel de control de NVIDIA, igual
//! que hace NVIDIA Profile Inspector. Se carga en tiempo de ejecución:
//! en PCs sin NVIDIA este código nunca se ejecuta.

use crate::error::{Result, SnappyError};
use std::ffi::c_void;

type Handle = *mut c_void;
type QueryInterface = unsafe extern "C" fn(u32) -> *const c_void;

const NVAPI_OK: i32 = 0;
const NVAPI_SETTING_NOT_FOUND: i32 = -160;
const NVDRS_DWORD_TYPE: u32 = 0;

// IDs públicos de nvapi_interface.h
const ID_INITIALIZE: u32 = 0x0150_E828;
const ID_CREATE_SESSION: u32 = 0x0694_D52E;
const ID_DESTROY_SESSION: u32 = 0xDAD9_CFF8;
const ID_LOAD_SETTINGS: u32 = 0x375D_BD6B;
const ID_SAVE_SETTINGS: u32 = 0xFCBC_7E14;
const ID_GET_BASE_PROFILE: u32 = 0xDA84_66A0;
const ID_GET_SETTING: u32 = 0x73BF_8338;
const ID_SET_SETTING: u32 = 0x577D_D202;
const ID_DELETE_SETTING: u32 = 0xE4A2_6362;

/// NVDRS_SETTING (versión 1): 12 320 bytes.
#[repr(C)]
struct Setting {
    version: u32,
    name: [u16; 2048],
    id: u32,
    kind: u32,
    location: u32,
    is_current_predefined: u32,
    is_predefined_valid: u32,
    predefined: [u8; 4100],
    current: [u8; 4100],
}

impl Setting {
    fn new() -> Box<Self> {
        // SAFETY: la estructura es solo enteros y arrays de bytes: el patrón de ceros es válido.
        let mut s: Box<Self> = unsafe { Box::new(std::mem::zeroed()) };
        s.version = std::mem::size_of::<Setting>() as u32 | (1 << 16);
        s
    }
    fn current_u32(&self) -> u32 {
        u32::from_le_bytes([self.current[0], self.current[1], self.current[2], self.current[3]])
    }
}

const _: () = assert!(std::mem::size_of::<Setting>() == 12320);

struct Api {
    qi: QueryInterface,
}

fn fail(what: &str, code: i32) -> SnappyError {
    SnappyError::Command(format!("NVAPI: {what} falló (código {code})"))
}

impl Api {
    fn load() -> Result<Self> {
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        let name: Vec<u16> = "nvapi64.dll\0".encode_utf16().collect();
        // SAFETY: nombre terminado en NUL; si la DLL no existe devuelve null.
        unsafe {
            let lib = LoadLibraryW(name.as_ptr());
            if lib.is_null() {
                return Err(SnappyError::Command("No se encontró el driver de NVIDIA (nvapi64.dll)".into()));
            }
            let f = GetProcAddress(lib, c"nvapi_QueryInterface".as_ptr().cast())
                .ok_or_else(|| SnappyError::Command("nvapi64.dll no válida".into()))?;
            Ok(Api { qi: std::mem::transmute::<unsafe extern "system" fn() -> isize, QueryInterface>(f) })
        }
    }

    /// Devuelve el puntero a la función con ese ID, o error si el driver no la tiene.
    unsafe fn func<T: Copy>(&self, id: u32) -> Result<T> {
        let p = (self.qi)(id);
        if p.is_null() {
            return Err(SnappyError::Command(format!("NVAPI: función 0x{id:08X} no disponible")));
        }
        Ok(std::mem::transmute_copy::<*const c_void, T>(&p))
    }
}

/// Sesión DRS abierta con la configuración cargada y el perfil base.
struct Session {
    api: Api,
    h: Handle,
    base: Handle,
}

impl Session {
    fn open() -> Result<Self> {
        let api = Api::load()?;
        // SAFETY: firmas tomadas de nvapi.h; todas devuelven NvAPI_Status (i32).
        unsafe {
            let init: unsafe extern "C" fn() -> i32 = api.func(ID_INITIALIZE)?;
            let r = init();
            if r != NVAPI_OK {
                return Err(fail("Initialize", r));
            }
            let create: unsafe extern "C" fn(*mut Handle) -> i32 = api.func(ID_CREATE_SESSION)?;
            let mut h: Handle = std::ptr::null_mut();
            let r = create(&mut h);
            if r != NVAPI_OK {
                return Err(fail("CreateSession", r));
            }
            let mut s = Session { api, h, base: std::ptr::null_mut() };
            let load: unsafe extern "C" fn(Handle) -> i32 = s.api.func(ID_LOAD_SETTINGS)?;
            let r = load(s.h);
            if r != NVAPI_OK {
                return Err(fail("LoadSettings", r));
            }
            let get_base: unsafe extern "C" fn(Handle, *mut Handle) -> i32 = s.api.func(ID_GET_BASE_PROFILE)?;
            let r = get_base(s.h, &mut s.base);
            if r != NVAPI_OK {
                return Err(fail("GetBaseProfile", r));
            }
            Ok(s)
        }
    }

    fn get(&self, id: u32) -> Result<Option<u32>> {
        unsafe {
            let f: unsafe extern "C" fn(Handle, Handle, u32, *mut Setting) -> i32 = self.api.func(ID_GET_SETTING)?;
            let mut s = Setting::new();
            match f(self.h, self.base, id, &mut *s) {
                NVAPI_OK if s.is_current_predefined == 0 => Ok(Some(s.current_u32())),
                NVAPI_OK | NVAPI_SETTING_NOT_FOUND => Ok(None),
                r => Err(fail("GetSetting", r)),
            }
        }
    }

    fn set(&self, id: u32, value: u32) -> Result<()> {
        unsafe {
            let f: unsafe extern "C" fn(Handle, Handle, *mut Setting) -> i32 = self.api.func(ID_SET_SETTING)?;
            let mut s = Setting::new();
            s.id = id;
            s.kind = NVDRS_DWORD_TYPE;
            s.current[..4].copy_from_slice(&value.to_le_bytes());
            let r = f(self.h, self.base, &mut *s);
            if r != NVAPI_OK {
                return Err(fail("SetSetting", r));
            }
            Ok(())
        }
    }

    fn delete(&self, id: u32) -> Result<()> {
        unsafe {
            let f: unsafe extern "C" fn(Handle, Handle, u32) -> i32 = self.api.func(ID_DELETE_SETTING)?;
            match f(self.h, self.base, id) {
                NVAPI_OK | NVAPI_SETTING_NOT_FOUND => Ok(()),
                r => Err(fail("DeleteProfileSetting", r)),
            }
        }
    }

    fn save(&self) -> Result<()> {
        unsafe {
            let f: unsafe extern "C" fn(Handle) -> i32 = self.api.func(ID_SAVE_SETTINGS)?;
            let r = f(self.h);
            if r != NVAPI_OK {
                return Err(fail("SaveSettings", r));
            }
            Ok(())
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            if let Ok(f) = self.api.func::<unsafe extern "C" fn(Handle) -> i32>(ID_DESTROY_SESSION) {
                f(self.h);
            }
        }
    }
}

/// Aplica los ajustes al perfil global y devuelve los valores anteriores
/// (`None` = no estaba fijado por el usuario, se usaba el del driver).
pub fn apply_base_profile(settings: &[(u32, u32)]) -> Result<Vec<(u32, Option<u32>)>> {
    let s = Session::open()?;
    let mut previous = Vec::with_capacity(settings.len());
    for &(id, _) in settings {
        previous.push((id, s.get(id)?));
    }
    for &(id, v) in settings {
        s.set(id, v)?;
    }
    s.save()?;
    Ok(previous)
}

pub fn restore_base_profile(previous: &[(u32, Option<u32>)]) -> Result<()> {
    let s = Session::open()?;
    for &(id, v) in previous {
        match v {
            Some(v) => s.set(id, v)?,
            None => s.delete(id)?,
        }
    }
    s.save()
}
