//! Snappy Benchmark (parte de CPU) + historial de resultados.
//! La parte de GPU (frametimes, 1 % / 0,1 % lows) se mide en el frontend
//! con WebGL2 y se guarda aquí junto con la de CPU.

use crate::backup;
use crate::error::Result;
use serde::Serialize;
use std::hint::black_box;
use std::time::{Duration, Instant};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuResult {
    /// Puntos en un núcleo (más es mejor).
    pub single: f64,
    /// Puntos usando todos los hilos.
    pub multi: f64,
    pub threads: usize,
}

/// Carga de trabajo mixta: coma flotante (fractal) + enteros (hash).
/// Devuelve cuántos bloques completó en el tiempo dado.
fn work(duration: Duration) -> u64 {
    let start = Instant::now();
    let mut blocks = 0u64;
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    while start.elapsed() < duration {
        let mut acc = 0u32;
        for i in 0..2_000u32 {
            // Mandelbrot: un punto distinto en cada vuelta
            let cx = -2.0 + (i % 64) as f64 * 0.04;
            let cy = -1.2 + (i / 64) as f64 * 0.08;
            let (mut x, mut y) = (0.0f64, 0.0f64);
            let mut n = 0;
            while n < 32 && x * x + y * y < 4.0 {
                let t = x * x - y * y + cx;
                y = 2.0 * x * y + cy;
                x = t;
                n += 1;
            }
            acc = acc.wrapping_add(n);
            // xorshift
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
        }
        black_box((acc, seed));
        blocks += 1;
    }
    blocks
}

pub fn cpu_bench() -> CpuResult {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let d = Duration::from_millis(2500);
    // Calentamiento corto para que la CPU suba de frecuencia.
    work(Duration::from_millis(300));
    let single = work(d) as f64 / d.as_secs_f64();
    let multi: u64 = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|_| s.spawn(move || work(d))).collect();
        hs.into_iter().filter_map(|h| h.join().ok()).sum()
    });
    let multi = multi as f64 / d.as_secs_f64();
    CpuResult { single: (single / 10.0).round(), multi: (multi / 10.0).round(), threads }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemResult {
    /// Copia de memoria en GB/s.
    pub mem_gbps: f64,
    pub disk_write_mbps: f64,
    pub disk_read_mbps: f64,
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// Ancho de banda de RAM: copia un bloque de 256 MB una y otra vez.
fn memory_bandwidth() -> f64 {
    const N: usize = 256 << 20;
    let src = vec![1u8; N];
    let mut dst = vec![0u8; N];
    dst.copy_from_slice(&src); // calentamiento: se tocan todas las páginas
    let start = Instant::now();
    let mut copies = 0u64;
    while start.elapsed() < Duration::from_millis(900) {
        dst.copy_from_slice(black_box(&src));
        black_box(&dst);
        copies += 1;
    }
    copies as f64 * N as f64 / start.elapsed().as_secs_f64() / 1e9
}

/// Velocidad real del disco: 512 MB sin pasar por la caché de Windows
/// (FILE_FLAG_NO_BUFFERING), así no salen cifras infladas por la RAM.
fn disk_speed() -> Result<(f64, f64)> {
    use std::alloc::{alloc_zeroed, dealloc, Layout};
    use std::io::{Read, Write};
    use std::os::windows::fs::OpenOptionsExt;
    const NO_BUFFERING: u32 = 0x2000_0000;
    const WRITE_THROUGH: u32 = 0x8000_0000;
    const CHUNK: usize = 4 << 20;
    const CHUNKS: usize = 128;

    // Sin caché, el búfer tiene que estar alineado al tamaño de sector.
    let layout = Layout::from_size_align(CHUNK, 4096).expect("layout válido");
    // SAFETY: tamaño > 0; se libera al final con el mismo layout.
    let ptr = unsafe { alloc_zeroed(layout) };
    if ptr.is_null() {
        return Err(crate::error::SnappyError::Command("Sin memoria para la prueba de disco".into()));
    }
    // SAFETY: `ptr` apunta a CHUNK bytes válidos durante toda la función.
    let buf = unsafe { std::slice::from_raw_parts_mut(ptr, CHUNK) };
    buf.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);

    let path = std::env::temp_dir().join("snappy-bench.tmp");
    let result = (|| -> Result<(f64, f64)> {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .custom_flags(NO_BUFFERING | WRITE_THROUGH)
            .open(&path)?;
        let t = Instant::now();
        for _ in 0..CHUNKS {
            f.write_all(buf)?;
        }
        let write = (CHUNK * CHUNKS) as f64 / t.elapsed().as_secs_f64() / 1e6;
        drop(f);

        let mut f = std::fs::OpenOptions::new().read(true).custom_flags(NO_BUFFERING).open(&path)?;
        let t = Instant::now();
        for _ in 0..CHUNKS {
            f.read_exact(buf)?;
        }
        let read = (CHUNK * CHUNKS) as f64 / t.elapsed().as_secs_f64() / 1e6;
        Ok((write, read))
    })();
    let _ = std::fs::remove_file(&path);
    // SAFETY: mismo puntero y layout que en la reserva.
    unsafe { dealloc(ptr, layout) };
    result
}

pub fn system_bench() -> Result<SystemResult> {
    let mem = memory_bandwidth();
    let (write, read) = disk_speed()?;
    Ok(SystemResult { mem_gbps: round1(mem), disk_write_mbps: write.round(), disk_read_mbps: read.round() })
}

const FILE: &str = "benchmarks.json";

/// Guarda un resultado completo (CPU + GPU) y devuelve el historial.
pub fn save(result: serde_json::Value) -> Result<Vec<serde_json::Value>> {
    let mut list = history();
    list.push(result);
    let keep = list.len().saturating_sub(30);
    list.drain(..keep);
    let path = backup::data_file(FILE);
    std::fs::create_dir_all(backup::snappy_dir())?;
    std::fs::write(path, serde_json::to_vec_pretty(&list)?)?;
    Ok(list)
}

pub fn history() -> Vec<serde_json::Value> {
    std::fs::read(backup::data_file(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn clear() -> Result<()> {
    let _ = std::fs::remove_file(backup::data_file(FILE));
    Ok(())
}


