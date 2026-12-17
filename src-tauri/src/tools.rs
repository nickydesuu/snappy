//! Herramientas bajo demanda (página «Mantenimiento»): no son tweaks
//! on/off sino acciones que se ejecutan una vez.

use crate::error::{Result, SnappyError};
use crate::registry::{self, Hive};
use crate::system;
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn env_path(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

// ═════════════ Limpiador ═════════════

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CleanCategory {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// «windows» o «apps» (las dos columnas de la página Limpieza).
    pub group: &'static str,
    pub bytes: u64,
    pub files: u64,
    /// Marcada por defecto en la interfaz.
    pub default_on: bool,
}

/// Subcarpetas cuyo nombre empieza por `prefix` (p. ej. `webcache_4147`).
fn dirs_starting(base: &Path, prefix: &str) -> Vec<(PathBuf, Option<&'static str>)> {
    fs::read_dir(base)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_string_lossy().to_lowercase().starts_with(prefix))
                .map(|e| (e.path(), None))
                .collect()
        })
        .unwrap_or_default()
}

/// Carpetas (y patrones de archivo) de cada categoría.
fn category_paths(id: &str) -> Vec<(PathBuf, Option<&'static str>)> {
    let local = env_path("LOCALAPPDATA").unwrap_or_default();
    let roaming = env_path("APPDATA").unwrap_or_default();
    let windir = env_path("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    match id {
        "user_temp" => vec![(env_path("TEMP").unwrap_or_else(|| local.join("Temp")), None)],
        "windows_temp" => vec![(windir.join("Temp"), None)],
        "update_cache" => vec![(windir.join(r"SoftwareDistribution\Download"), None)],
        "thumbnails" => vec![
            (local.join(r"Microsoft\Windows\Explorer"), Some("thumbcache_")),
            (local.join(r"Microsoft\Windows\Explorer"), Some("iconcache_")),
        ],
        "font_cache" => vec![(windir.join(r"ServiceProfiles\LocalService\AppData\Local\FontCache"), Some("~fontcache"))],
        "crash_dumps" => vec![(local.join("CrashDumps"), None), (windir.join("Minidump"), None), (windir.join(r"LiveKernelReports"), Some(".dmp"))],
        "error_reports" => vec![(PathBuf::from(r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive"), None), (PathBuf::from(r"C:\ProgramData\Microsoft\Windows\WER\ReportQueue"), None)],
        "delivery_cache" => vec![(windir.join(r"ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache"), None)],
        "windows_logs" => vec![(windir.join(r"Logs\CBS"), Some(".log")), (windir.join(r"Logs\DISM"), Some(".log")), (windir.join(r"Logs\WindowsUpdate"), None)],
        "inet_cache" => vec![(local.join(r"Microsoft\Windows\INetCache"), None)],
        "spotify" => vec![(local.join(r"Spotify\Storage"), None), (local.join(r"Spotify\Data"), None)],
        "epic" => dirs_starting(&local.join(r"EpicGamesLauncher\Saved"), "webcache"),
        "vscode" => ["Cache", "CachedData", "Code Cache", "GPUCache", "logs"].iter().map(|d| (roaming.join("Code").join(d), None)).collect(),
        "discord" => ["discord", "discordptb", "discordcanary"]
            .iter()
            .flat_map(|d| ["Cache", "Code Cache", "GPUCache", r"Service Worker\CacheStorage"].map(|c| (roaming.join(d).join(c), None)))
            .collect(),
        "steam" => steam_path()
            .map(|s| {
                let mut v = vec![(s.join(r"appcache\httpcache"), None), (s.join("logs"), None), (s.join("dumps"), None), (s.join(r"config\htmlcache"), None)];
                for lib in steam_libraries(&s) {
                    v.push((lib.join(r"steamapps\common\Steamworks Shared\_CommonRedist"), None));
                    v.push((lib.join(r"steamapps\downloading"), None));
                    v.push((lib.join(r"steamapps\temp"), None));
                }
                v
            })
            .unwrap_or_default(),
        "steam_orphans" => steam_path().map(|s| steam_orphans(&s)).unwrap_or_default(),
        "vivaldi_gpu" => ["Default\\GPUCache", "GrShaderCache", "ShaderCache", "GraphiteDawnCache"]
            .iter()
            .map(|d| (local.join(r"Vivaldi\User Data").join(d), None))
            .collect(),
        "vivaldi" => vec![
            (local.join(r"Vivaldi\User Data\Default\Cache"), None),
            (local.join(r"Vivaldi\User Data\Default\Code Cache"), None),
            (local.join(r"Vivaldi\User Data\Default\Service Worker\CacheStorage"), None),
        ],
        "browser_cache" => vec![
            (local.join(r"Google\Chrome\User Data\Default\Cache"), None),
            (local.join(r"Microsoft\Edge\User Data\Default\Cache"), None),
            (local.join(r"BraveSoftware\Brave-Browser\User Data\Default\Cache"), None),
            (local.join(r"Vivaldi\User Data\Default\Cache"), None),
        ],
        _ => vec![],
    }
}

/// (id, grupo, nombre, descripción, marcada por defecto)
const CATEGORIES: &[(&str, &str, &str, &str, bool)] = &[
    ("user_temp", "windows", "Temporales", "Restos de instaladores y programas (%TEMP%).", true),
    ("windows_temp", "windows", "Temporales del sistema", r"C:\Windows\Temp.", true),
    ("update_cache", "windows", "Windows Update", "Instaladores de actualizaciones ya aplicadas.", true),
    ("delivery_cache", "windows", "Optimización de entrega", "Copias de actualizaciones guardadas para compartir con otros PCs.", true),
    ("thumbnails", "windows", "Miniaturas e iconos", "Se regeneran solas al abrir carpetas.", true),
    ("inet_cache", "windows", "Caché de Internet", "Archivos temporales de componentes web de Windows.", true),
    ("windows_logs", "windows", "Registros de Windows", "Logs de mantenimiento (CBS, DISM, Windows Update).", true),
    ("crash_dumps", "windows", "Volcados de errores", "Archivos .dmp de cuelgues antiguos.", true),
    ("error_reports", "windows", "Informes de errores", "Informes ya enviados o en cola.", true),
    ("font_cache", "windows", "Caché de fuentes", "Arregla fuentes que se ven mal. Se regenera al reiniciar.", false),
    ("steam", "apps", "Steam", "Caché web, logs, redistribuibles sobrantes y descargas a medias.", true),
    ("steam_orphans", "apps", "Juegos desinstalados", "Shaders y mods de Workshop de juegos que ya no tienes.", true),
    ("discord", "apps", "Discord", "Imágenes y vídeos cacheados. Cierra Discord antes.", true),
    ("spotify", "apps", "Spotify", "Canciones en caché (no borra tus descargas offline del móvil).", true),
    ("epic", "apps", "Epic Games", "Caché web del launcher.", true),
    ("vscode", "apps", "VS Code", "Cachés y logs del editor.", true),
    ("vivaldi", "apps", "Vivaldi", "Caché web. Cierra Vivaldi antes. No borra historial ni contraseñas.", false),
    ("vivaldi_gpu", "apps", "Vivaldi (GPU)", "Shaders gráficos: arregla parpadeos; se regeneran solos.", false),
    ("browser_cache", "apps", "Otros navegadores", "Chrome, Edge y Brave (perfil principal). No borra contraseñas.", false),
];

fn walk(dir: &Path, prefix: Option<&str>, f: &mut dyn FnMut(&Path, u64)) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(md) = e.metadata() else { continue };
        if md.is_dir() {
            if prefix.is_none() {
                walk(&p, None, f);
            }
        } else {
            let name = e.file_name().to_string_lossy().to_lowercase();
            let ok = match prefix {
                None => true,
                Some(px) if px.starts_with('.') => name.ends_with(px),
                Some(px) => name.starts_with(px),
            };
            if ok {
                f(&p, md.len());
            }
        }
    }
}

pub fn clean_scan() -> Vec<CleanCategory> {
    CATEGORIES
        .iter()
        .map(|&(id, group, name, description, default_on)| {
            let (mut bytes, mut files) = (0, 0);
            for (dir, px) in category_paths(id) {
                walk(&dir, px, &mut |_, len| {
                    bytes += len;
                    files += 1;
                });
            }
            CleanCategory { id, name, description, group, bytes, files, default_on }
        })
        .collect()
}

/// Borra los archivos que se puedan (los que están en uso se saltan) y
/// devuelve los bytes liberados.
pub fn clean_run(ids: &[String]) -> u64 {
    let mut freed = 0;
    let font = ids.iter().any(|i| i == "font_cache");
    if font {
        let _ = system::run("net.exe", &["stop", "FontCache", "/y"]);
    }
    for id in ids {
        // En carpetas temporales respetamos lo de las últimas 24 h:
        // puede ser de un instalador que está funcionando ahora mismo.
        let only_old = matches!(id.as_str(), "user_temp" | "windows_temp" | "update_cache");
        let day_ago = std::time::SystemTime::now() - Duration::from_secs(86_400);
        for (dir, px) in category_paths(id) {
            let mut list = Vec::new();
            walk(&dir, px, &mut |p, len| list.push((p.to_path_buf(), len)));
            for (p, len) in list {
                if only_old && fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|t| t > day_ago) {
                    continue;
                }
                if fs::remove_file(&p).is_ok() {
                    freed += len;
                }
            }
            if px.is_none() {
                // Los restos de juegos desinstalados se borran enteros; el resto conserva su carpeta raíz.
                remove_empty_dirs(&dir, id != "steam_orphans");
            }
        }
    }
    if font {
        let _ = system::run("net.exe", &["start", "FontCache"]);
    }
    freed
}

fn remove_empty_dirs(dir: &Path, is_root: bool) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                remove_empty_dirs(&e.path(), false);
            }
        }
    }
    if !is_root {
        let _ = fs::remove_dir(dir); // solo funciona si está vacía
    }
}

pub fn empty_recycle_bin() -> Result<()> {
    system::ps("Clear-RecycleBin -Force -ErrorAction SilentlyContinue").map(|_| ())
}

// ═════════════ Steam ═════════════

pub fn steam_path() -> Option<PathBuf> {
    registry::read_string(Hive::HKCU, r"Software\Valve\Steam", "SteamPath")
        .map(|s| PathBuf::from(s.replace('/', "\\")))
        .filter(|p| p.exists())
}

/// Bibliotecas de Steam (cada una con su carpeta steamapps).
pub fn steam_libraries(steam: &Path) -> Vec<PathBuf> {
    let mut libs = vec![steam.to_path_buf()];
    if let Ok(vdf) = fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf")) {
        for line in vdf.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("\"path\"") {
                let p = rest.trim().trim_matches('"').replace("\\\\", "\\");
                let pb = PathBuf::from(p);
                if pb.exists() && !libs.iter().any(|l| l.eq(&pb)) {
                    libs.push(pb);
                }
            }
        }
    }
    libs
}

/// Carpetas de shaders y de Workshop cuyo juego ya no está instalado
/// (Steam no las borra al desinstalar).
fn steam_orphans(steam: &Path) -> Vec<(PathBuf, Option<&'static str>)> {
    let libs = steam_libraries(steam);
    let installed: std::collections::HashSet<String> = libs
        .iter()
        .filter_map(|l| fs::read_dir(l.join("steamapps")).ok())
        .flat_map(|rd| rd.flatten())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.strip_prefix("appmanifest_")?.strip_suffix(".acf").map(String::from)
        })
        .collect();
    let mut out = Vec::new();
    for lib in &libs {
        for sub in [r"steamapps\shadercache", r"steamapps\workshop\content"] {
            let Ok(rd) = fs::read_dir(lib.join(sub)) else { continue };
            for e in rd.flatten() {
                let id = e.file_name().to_string_lossy().into_owned();
                if id.chars().all(|c| c.is_ascii_digit()) && !installed.contains(&id) {
                    out.push((e.path(), None));
                }
            }
        }
    }
    out
}

// ═════════════ Discos, sistema y Defender ═════════════

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveResult {
    pub letter: String,
    pub media: String,
    pub action: String,
    pub ok: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DriveRow {
    letter: String,
    media: String,
}

/// TRIM en SSD/NVMe y desfragmentación en HDD (Optimize-Volume elige solo).
pub async fn optimize_drives() -> Result<Vec<DriveResult>> {
    let script = "$r=foreach($v in Get-Volume|Where-Object{$_.DriveType -eq 'Fixed' -and $_.DriveLetter}){\
        $m='Desconocido';try{$p=Get-Partition -DriveLetter $v.DriveLetter|Get-Disk|Get-PhysicalDisk -ErrorAction Stop;$m=[string]$p.MediaType}catch{};\
        [pscustomobject]@{Letter=[string]$v.DriveLetter;Media=$m}};ConvertTo-Json -InputObject @($r) -Compress";
    let rows: Vec<DriveRow> = serde_json::from_str(system::ps_async(script).await?.trim())?;
    let mut out = Vec::new();
    for r in rows {
        let ssd = r.media.eq_ignore_ascii_case("SSD") || r.media.eq_ignore_ascii_case("SCM");
        let cmd = format!("Optimize-Volume -DriveLetter {} {}", r.letter, if ssd { "-ReTrim" } else { "" });
        let ok = system::ps_async(&cmd).await.is_ok();
        out.push(DriveResult {
            letter: r.letter,
            media: if ssd { "SSD".into() } else if r.media.eq_ignore_ascii_case("HDD") { "HDD".into() } else { r.media.clone() },
            action: if ssd { "TRIM".into() } else { "Optimización".into() },
            ok,
        });
    }
    Ok(out)
}

/// Las últimas líneas útiles de una salida larga.
fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.contains('%')).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// DISM repara la imagen de Windows y después SFC repara los archivos.
pub async fn repair_system() -> Result<String> {
    let dism = system::run_hidden("DISM.exe", &["/Online", "/Cleanup-Image", "/RestoreHealth"])
        .await
        .unwrap_or_else(|e| e.to_string());
    let sfc = system::run_hidden("sfc.exe", &["/scannow"]).await.unwrap_or_else(|e| e.to_string());
    Ok(format!("DISM:\n{}\n\nSFC:\n{}", tail(&dism, 2), tail(&sfc, 3)))
}

/// Reparaciones habituales de Microsoft Defender.
pub async fn fix_defender() -> Result<String> {
    let mp = r"C:\Program Files\Windows Defender\MpCmdRun.exe";
    let mut log = Vec::new();
    if Path::new(mp).exists() {
        let r1 = system::run_hidden(mp, &["-RemoveDefinitions", "-DynamicSignatures"]).await;
        log.push(format!("Firmas dinámicas: {}", if r1.is_ok() { "limpiadas" } else { "sin cambios" }));
        let r2 = system::run_hidden(mp, &["-SignatureUpdate"]).await;
        log.push(format!("Actualizar firmas: {}", if r2.is_ok() { "OK" } else { "falló (¿sin Internet?)" }));
    } else {
        log.push("Defender no está instalado o lo sustituye otro antivirus".into());
    }
    let r3 = system::ps_async("Get-AppxPackage Microsoft.SecHealthUI -AllUsers | Reset-AppxPackage").await;
    log.push(format!("App Seguridad de Windows: {}", if r3.is_ok() { "restablecida" } else { "no se pudo restablecer" }));
    let r4 = system::run_hidden("sc.exe", &["start", "WinDefend"]).await;
    log.push(format!("Servicio WinDefend: {}", if r4.is_ok() { "iniciado" } else { "ya estaba en marcha" }));
    Ok(log.join("\n"))
}

// ═════════════ Drivers de GPU ═════════════

pub fn driver_page(vendor: &str) -> Result<()> {
    let url = match vendor {
        "nvidia" => "https://www.nvidia.com/es-es/drivers/",
        "amd" => "https://www.amd.com/es/support/download/drivers.html",
        "intel" => "https://www.intel.es/content/www/es/es/support/detect.html",
        _ => return Err(SnappyError::Command("Fabricante desconocido".into())),
    };
    system::open_url(url)
}

// ═════════════ Desinstalador de bloatware ═════════════

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BloatApp {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub installed: bool,
}

/// Lista curada: nada de lo que hay aquí rompe la Store, Xbox Identity ni el sistema.
const BLOAT: &[(&str, &str, &str)] = &[
    ("Clipchamp.Clipchamp", "Clipchamp", "Editor de vídeo web de Microsoft."),
    ("Microsoft.BingNews", "Noticias", "App de noticias de Microsoft Start."),
    ("Microsoft.BingWeather", "El Tiempo", "App del tiempo."),
    ("Microsoft.BingSearch", "Bing Search", "Integración de búsqueda de Bing."),
    ("Microsoft.549981C3F5F10", "Cortana", "Asistente antiguo, sin uso en Windows 11."),
    ("Microsoft.GetHelp", "Obtener ayuda", "App de soporte."),
    ("Microsoft.Getstarted", "Consejos", "Tips de Windows."),
    ("Microsoft.MicrosoftSolitaireCollection", "Solitaire Collection", "Juegos de cartas con anuncios."),
    ("Microsoft.MicrosoftOfficeHub", "Microsoft 365 (Office)", "Lanzador/anuncio de Office (no borra Word/Excel instalados)."),
    ("Microsoft.People", "Contactos", "App de contactos."),
    ("Microsoft.PowerAutomateDesktop", "Power Automate", "Automatización para empresas."),
    ("Microsoft.Todos", "Microsoft To Do", "Lista de tareas."),
    ("Microsoft.WindowsFeedbackHub", "Centro de opiniones", "Enviar comentarios a Microsoft."),
    ("Microsoft.WindowsMaps", "Mapas", "Mapas sin conexión."),
    ("Microsoft.WindowsSoundRecorder", "Grabadora de sonido", "Grabadora de voz."),
    ("Microsoft.ZuneVideo", "Películas y TV", "Reproductor de vídeo antiguo."),
    ("MicrosoftCorporationII.QuickAssist", "Asistencia rápida", "Soporte remoto (a veces usado en estafas)."),
    ("Microsoft.OutlookForWindows", "Outlook (nuevo)", "Cliente de correo nuevo."),
    ("Microsoft.Windows.DevHome", "Dev Home", "Panel para desarrolladores (retirado por Microsoft)."),
    ("MSTeams", "Microsoft Teams (personal)", "Chat de Teams preinstalado."),
    ("Microsoft.Copilot", "Copilot", "App de Copilot."),
    ("Microsoft.YourPhone", "Vincular teléfono", "Enlace con el móvil."),
    ("Microsoft.MixedReality.Portal", "Portal de realidad mixta", "Para gafas de RV de Windows."),
    ("Microsoft.Microsoft3DViewer", "Visor 3D", "Visor de modelos 3D."),
];

pub async fn bloat_list() -> Result<Vec<BloatApp>> {
    let installed = system::ps_async("(Get-AppxPackage).Name -join \"`n\"").await?;
    let set: std::collections::HashSet<&str> = installed.lines().map(str::trim).collect();
    Ok(BLOAT
        .iter()
        .map(|&(id, name, description)| BloatApp { id, name, description, installed: set.contains(id) })
        .collect())
}

/// Desinstala las apps indicadas (solo de la lista curada). Se pueden
/// reinstalar gratis desde Microsoft Store.
pub async fn bloat_remove(ids: Vec<String>) -> Result<Vec<String>> {
    let mut removed = Vec::new();
    for id in ids {
        let Some(&(pkg, name, _)) = BLOAT.iter().find(|b| b.0 == id) else { continue };
        let cmd = format!("Get-AppxPackage -Name '{pkg}' | Remove-AppxPackage");
        if system::ps_async(&cmd).await.is_ok() {
            removed.push(name.to_string());
        }
    }
    Ok(removed)
}

// ═════════════ DNS ═════════════

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DnsProvider {
    pub id: &'static str,
    pub name: &'static str,
    pub primary: &'static str,
    pub secondary: &'static str,
    pub ping_ms: Option<f64>,
}

const DNS: &[(&str, &str, &str, &str)] = &[
    ("cloudflare", "Cloudflare", "1.1.1.1", "1.0.0.1"),
    ("google", "Google", "8.8.8.8", "8.8.4.4"),
    ("quad9", "Quad9", "9.9.9.9", "149.112.112.112"),
    ("adguard", "AdGuard (bloquea anuncios)", "94.140.14.14", "94.140.15.15"),
    ("opendns", "OpenDNS", "208.67.222.222", "208.67.220.220"),
];

/// Latencia real: conexión TCP al puerto 53 (mejor de 3 intentos).
fn tcp_ping(ip: &str) -> Option<f64> {
    let addr: SocketAddr = format!("{ip}:53").parse().ok()?;
    (0..3)
        .filter_map(|_| {
            let t = Instant::now();
            TcpStream::connect_timeout(&addr, Duration::from_millis(900)).ok()?;
            Some(t.elapsed().as_secs_f64() * 1000.0)
        })
        .reduce(f64::min)
        .map(|v| (v * 10.0).round() / 10.0)
}

pub fn dns_test() -> Vec<DnsProvider> {
    std::thread::scope(|s| {
        let handles: Vec<_> = DNS
            .iter()
            .map(|&(id, name, primary, secondary)| {
                s.spawn(move || DnsProvider { id, name, primary, secondary, ping_ms: tcp_ping(primary) })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}

pub async fn dns_current() -> Result<String> {
    let out = system::ps_async(
        "$i=(Get-NetRoute -DestinationPrefix '0.0.0.0/0' | Sort-Object RouteMetric | Select-Object -First 1).InterfaceIndex;\
         (Get-DnsClientServerAddress -InterfaceIndex $i -AddressFamily IPv4).ServerAddresses -join ', '",
    )
    .await?;
    Ok(out.trim().to_string())
}

/// Cambia el DNS de todos los adaptadores físicos conectados ("auto" = DHCP).
pub async fn dns_set(id: String) -> Result<()> {
    let target = if id == "auto" {
        "-ResetServerAddresses".to_string()
    } else {
        let p = DNS.iter().find(|d| d.0 == id).ok_or_else(|| SnappyError::Command("DNS desconocido".into()))?;
        format!("-ServerAddresses ('{}','{}')", p.2, p.3)
    };
    system::ps_async(&format!(
        "Get-NetAdapter -Physical | Where-Object {{$_.Status -eq 'Up'}} | ForEach-Object {{ Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex {target} }}; Clear-DnsClientCache"
    ))
    .await
    .map(|_| ())
}

// ═════════════ Instalar apps (winget) ═════════════

/// Apps que Snappy sabe instalar: id → (nombre, id de winget).
const INSTALLABLE: &[(&str, &str, &str)] = &[("vivaldi", "Vivaldi", "Vivaldi.Vivaldi"), ("steam", "Steam", "Valve.Steam")];

pub fn app_installed(id: &str) -> bool {
    match id {
        "vivaldi" => env_path("LOCALAPPDATA").is_some_and(|l| l.join(r"Vivaldi\Application\vivaldi.exe").exists())
            || Path::new(r"C:\Program Files\Vivaldi\Application\vivaldi.exe").exists(),
        "steam" => steam_path().is_some(),
        _ => false,
    }
}

/// Descarga e instala (o actualiza) la app con winget: bajado de la fuente
/// oficial y con el hash verificado por Windows.
pub async fn install_app(id: String) -> Result<String> {
    let &(_, name, pkg) = INSTALLABLE
        .iter()
        .find(|a| a.0 == id)
        .ok_or_else(|| SnappyError::Command("App desconocida".into()))?;
    let common = ["--id", pkg, "-e", "--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"];
    let verb = if app_installed(&id) { "upgrade" } else { "install" };
    let mut args = vec![verb];
    args.extend(common);
    match system::run_hidden("winget.exe", &args).await {
        Ok(_) => Ok(if verb == "install" { format!("{name} instalado") } else { format!("{name} actualizado") }),
        // winget devuelve error si ya está en la última versión: no es un fallo.
        Err(e) if verb == "upgrade" => Ok(format!("{name} ya está al día ({e})").chars().take(80).collect()),
        Err(e) => Err(e),
    }
}
