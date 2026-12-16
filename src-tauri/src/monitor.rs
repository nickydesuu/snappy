//! Monitor de hardware con los contadores de rendimiento nativos de
//! Windows (PDH): los mismos que usa el Administrador de tareas.
//! Solo trabaja cuando la interfaz pide una muestra (1 vez por segundo
//! mientras el monitor está visible); con Snappy cerrado no existe.

use crate::registry::{self, Hive};
use crate::system;
use serde::Serialize;
use std::sync::Mutex;
use windows_sys::Win32::System::Performance::*;

/// No recortar valores a 100 (la GPU suma varias instancias).
const PDH_FMT_NOCAP100: u32 = 0x8000;

struct Counters {
    query: isize,
    cpu_util: Option<isize>,
    cpu_perf: Option<isize>,
    gpu: Option<isize>,
    vram: Option<isize>,
    temp: Option<isize>,
    passive: Option<isize>,
    base_mhz: f64,
}




static MON: Mutex<Option<Counters>> = Mutex::new(None);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

impl Counters {
    fn new() -> Option<Self> {
        unsafe {
            let mut query: isize = std::mem::zeroed();
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                return None;
            }
            let add = |path: &str| -> Option<isize> {
                let mut c: isize = std::mem::zeroed();
                (PdhAddEnglishCounterW(query, wide(path).as_ptr(), 0, &mut c) == 0).then_some(c)
            };
            let c = Counters {
                cpu_util: add(r"\Processor Information(_Total)\% Processor Utility"),
                cpu_perf: add(r"\Processor Information(_Total)\% Processor Performance"),
                gpu: add(r"\GPU Engine(*engtype_3D)\Utilization Percentage"),
                vram: add(r"\GPU Adapter Memory(*)\Dedicated Usage"),
                temp: add(r"\Thermal Zone Information(*)\Temperature"),
                passive: add(r"\Thermal Zone Information(*)\% Passive Limit"),
                base_mhz: registry::read_dword(Hive::HKLM, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "~MHz")
                    .unwrap_or(0) as f64,
                query,
            };
            // La primera lectura solo sirve de referencia para la siguiente.
            PdhCollectQueryData(query);
            Some(c)
        }
    }

    fn single(c: Option<isize>) -> Option<f64> {
        unsafe {
            let mut v: PDH_FMT_COUNTERVALUE = std::mem::zeroed();
            (PdhGetFormattedCounterValue(c?, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, std::ptr::null_mut(), &mut v) == 0)
                .then_some(v.Anonymous.doubleValue)
        }
    }

    /// Valores de todas las instancias de un contador con comodín.
    fn array(c: Option<isize>) -> Vec<f64> {
        let Some(c) = c else { return vec![] };
        unsafe {
            let (mut size, mut count) = (0u32, 0u32);
            PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut size, &mut count, std::ptr::null_mut());
            if size == 0 {
                return vec![];
            }
            let item = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buf: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> = Vec::with_capacity(size as usize / item + 1);
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut size, &mut count, buf.as_mut_ptr()) != 0 {
                return vec![];
            }
            buf.set_len(count as usize);
            buf.iter().map(|i| i.FmtValue.Anonymous.doubleValue).collect()
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub cpu: Option<f64>,
    pub cpu_mhz: Option<f64>,
    pub gpu: Option<f64>,
    pub vram_gb: Option<f64>,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub temp_c: Option<f64>,
    /// La CPU está siendo frenada por temperatura (thermal throttling).
    pub throttling: bool,
}

pub fn snapshot() -> Snapshot {
    let mut guard = MON.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Counters::new();
    }
    let (total, avail) = system::memory();
    let gb = |b: u64| (b as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
    let Some(c) = guard.as_ref() else {
        return Snapshot { cpu: None, cpu_mhz: None, gpu: None, vram_gb: None, ram_used_gb: gb(total - avail), ram_total_gb: gb(total), temp_c: None, throttling: false };
    };
    unsafe {
        PdhCollectQueryData(c.query);
    }
    let cpu = Counters::single(c.cpu_util).map(|v| v.clamp(0.0, 100.0));
    let perf = Counters::single(c.cpu_perf);
    let gpu_sum: f64 = Counters::array(c.gpu).iter().sum();
    let vram: f64 = Counters::array(c.vram).iter().sum();
    let temps = Counters::array(c.temp);
    let passive = Counters::array(c.passive);
    let temp_c = temps.iter().cloned().reduce(f64::max).filter(|k| *k > 200.0).map(|k| ((k - 273.15) * 10.0).round() / 10.0);
    let throttled_zone = passive.iter().any(|p| *p > 0.0 && *p < 100.0);
    let throttled_clock = matches!((cpu, perf), (Some(u), Some(p)) if u > 70.0 && p < 55.0);

    Snapshot {
        cpu: cpu.map(|v| v.round()),
        cpu_mhz: perf.filter(|_| c.base_mhz > 0.0).map(|p| (c.base_mhz * p / 100.0).round()),
        gpu: c.gpu.map(|_| gpu_sum.clamp(0.0, 100.0).round()),
        vram_gb: c.vram.map(|_| gb(vram as u64)),
        ram_used_gb: gb(total - avail),
        ram_total_gb: gb(total),
        temp_c,
        throttling: throttled_zone || throttled_clock,
    }
}
