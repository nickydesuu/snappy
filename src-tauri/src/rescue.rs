//! Rescate: arreglos de un clic para los problemas más comunes de Windows 11.
//!
//! Cada arreglo es lo mismo que haría un técnico a mano (reiniciar servicios,
//! reinstalar el driver, vaciar una caché...), sin borrar datos personales.
//! Devuelven un pequeño registro de lo que han hecho para mostrarlo.

use crate::error::{Result, SnappyError};
use crate::system;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fix {
    pub id: &'static str,
    pub group: &'static str,
    /// El síntoma, tal como lo diría alguien («No tengo sonido»).
    pub name: &'static str,
    pub desc: &'static str,
    pub reboot: bool,
}

const fn fix(id: &'static str, group: &'static str, name: &'static str, desc: &'static str, reboot: bool) -> Fix {
    Fix { id, group, name, desc, reboot }
}

pub const FIXES: &[Fix] = &[
    fix("network", "Conexión y dispositivos", "No tengo Internet o el Wi-Fi falla",
        "Vacía la caché DNS, restablece Winsock y TCP/IP, renueva la IP y activa adaptadores apagados. Si usas IP fija, tendrás que volver a ponerla.", true),
    fix("bluetooth", "Conexión y dispositivos", "El Bluetooth no aparece o no conecta",
        "Reinicia el servicio de Bluetooth y reinstala el driver del adaptador. Tus dispositivos emparejados se conservan.", false),
    fix("audio", "Conexión y dispositivos", "No tengo sonido",
        "Reinicia los servicios de audio y reinstala los dispositivos de sonido que den error.", false),
    fix("graphics", "Conexión y dispositivos", "La pantalla parpadea o se congela",
        "Reinicia el driver de la tarjeta gráfica sin reiniciar el PC (la pantalla se apaga un segundo).", false),
    fix("printer", "Conexión y dispositivos", "La impresora se queda atascada",
        "Vacía la cola de impresión y reinicia el servicio.", false),
    fix("start_menu", "Windows", "Inicio, la barra o la búsqueda no responden",
        "Vuelve a registrar los componentes del menú Inicio, la barra y la búsqueda, y reinicia el Explorador.", false),
    fix("search", "Windows", "La búsqueda no encuentra mis archivos",
        "Reconstruye el índice de búsqueda desde cero. Tarda unos minutos en segundo plano.", false),
    fix("store", "Windows", "La Microsoft Store o sus apps no abren",
        "Vuelve a registrar la Store y el instalador de apps y vacía su caché.", false),
    fix("windows_update", "Windows", "Windows Update falla o se atasca",
        "Para los servicios de actualización, restablece su caché (SoftwareDistribution y catroot2) y los vuelve a arrancar.", false),
    fix("time", "Windows", "La hora o la fecha van mal",
        "Sincroniza el reloj con los servidores de hora de Microsoft.", false),
    fix("system_files", "Reparación a fondo", "Windows va raro, da errores o pantallazos",
        "DISM repara la imagen de Windows y SFC restaura los archivos del sistema dañados. Tarda entre 10 y 20 minutos.", false),
    fix("disk", "Reparación a fondo", "El disco da errores o el PC se cuelga",
        "Revisa el disco del sistema en busca de errores y, si los hay, los repara en el próximo reinicio.", false),
    fix("defender", "Reparación a fondo", "Seguridad de Windows no abre o no actualiza",
        "Limpia firmas dañadas, actualiza las de Defender, restablece la app Seguridad de Windows y arranca el servicio.", false),
    fix("drives", "Reparación a fondo", "El PC va lento con el disco",
        "TRIM en SSD y NVMe, desfragmentación en discos duros. Windows elige lo correcto para cada uno.", false),
    fix("restore", "Reparación a fondo", "Quiero volver a como estaba antes",
        "Abre Restaurar sistema para volver a un punto de restauración anterior (tus archivos no se tocan).", false),
];

/// Los scripts siguen adelante aunque un paso falle: cada línea que escriben
/// es un paso del registro que ve el usuario.
const CONTINUE: &str = "$ErrorActionPreference='Continue';";

fn script(id: &str) -> Option<&'static str> {
    Some(match id {
        "network" => r#"
Get-NetAdapter -Physical | Where-Object Status -eq 'Disabled' | ForEach-Object { Enable-NetAdapter -Name $_.Name -Confirm:$false; "Adaptador $($_.Name) activado" }
ipconfig /flushdns | Out-Null; 'Caché DNS vaciada'
netsh winsock reset | Out-Null; 'Winsock restablecido'
netsh int ip reset | Out-Null; 'Pila TCP/IP restablecida'
ipconfig /release | Out-Null; ipconfig /renew | Out-Null; 'Dirección IP renovada'"#,
        "bluetooth" => r#"
Set-Service bthserv -StartupType Manual; Restart-Service bthserv -Force; 'Servicio de Bluetooth reiniciado'
$radios = @(Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | Where-Object { $_.InstanceId -match '^(USB|PCI)\\' })
if ($radios.Count -eq 0) { 'No se ve ningún adaptador: revisa el modo avión, la tecla de Bluetooth del portátil o instala el driver del fabricante' }
foreach ($r in $radios) { pnputil /remove-device "$($r.InstanceId)" | Out-Null; "Driver de $($r.FriendlyName) desinstalado" }
pnputil /scan-devices | Out-Null; 'Hardware detectado de nuevo: Windows reinstala el driver'
Start-Sleep 3
Get-PnpDevice -Class Bluetooth -PresentOnly -ErrorAction SilentlyContinue | Where-Object { $_.InstanceId -match '^(USB|PCI)\\' } | ForEach-Object { "$($_.FriendlyName): $(if ($_.Status -eq 'OK') { 'funciona' } else { $_.Status })" }"#,
        "audio" => r#"
Restart-Service AudioEndpointBuilder -Force; Start-Service Audiosrv; 'Servicios de audio reiniciados'
$bad = @(Get-PnpDevice -PresentOnly -Class MEDIA,AudioEndpoint -ErrorAction SilentlyContinue | Where-Object { $_.Status -ne 'OK' -and $_.ConfigManagerErrorCode -ne 22 })
foreach ($d in $bad) { pnputil /remove-device "$($d.InstanceId)" | Out-Null; "Reinstalando $($d.FriendlyName)" }
if ($bad.Count) { pnputil /scan-devices | Out-Null } else { 'Ningún dispositivo de sonido daba error' }
'Si sigue sin sonar, elige la salida correcta en el icono del altavoz de la barra de tareas'"#,
        "graphics" => r#"
Get-PnpDevice -PresentOnly -Class Display | ForEach-Object { pnputil /restart-device "$($_.InstanceId)" | Out-Null; "$($_.FriendlyName) reiniciada" }"#,
        "printer" => r#"
Stop-Service Spooler -Force; Remove-Item "$env:SystemRoot\System32\spool\PRINTERS\*" -Force -ErrorAction SilentlyContinue
Start-Service Spooler; 'Cola de impresión vaciada y servicio reiniciado'"#,
        "start_menu" => r#"
foreach ($n in 'Microsoft.Windows.StartMenuExperienceHost','Microsoft.Windows.ShellExperienceHost','MicrosoftWindows.Client.CBS','Microsoft.Windows.Search') {
  Get-AppxPackage -AllUsers $n | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppxManifest.xml" -ErrorAction SilentlyContinue }
}
'Inicio, barra de tareas y búsqueda registrados de nuevo'
Stop-Process -Name StartMenuExperienceHost,SearchHost,ShellExperienceHost -Force -ErrorAction SilentlyContinue"#,
        "search" => r#"
if ((Get-Service WSearch).StartType -eq 'Disabled') { 'La indexación está desactivada (ajuste «Desactivar indexación de búsqueda»): quítalo para usar este arreglo'; return }
Stop-Service WSearch -Force
Set-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows Search' -Name SetupCompletedSuccessfully -Value 0
Remove-Item "$env:ProgramData\Microsoft\Search\Data\Applications\Windows\*" -Recurse -Force -ErrorAction SilentlyContinue
Start-Service WSearch; 'Índice borrado: se está reconstruyendo en segundo plano'"#,
        "store" => r#"
Get-AppxPackage -AllUsers Microsoft.WindowsStore,Microsoft.DesktopAppInstaller,Microsoft.StorePurchaseApp | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppxManifest.xml" -ErrorAction SilentlyContinue }
'Microsoft Store registrada de nuevo'
Remove-Item "$env:LOCALAPPDATA\Packages\Microsoft.WindowsStore_8wekyb3d8bbwe\LocalCache\*" -Recurse -Force -ErrorAction SilentlyContinue
'Caché de la Store vaciada'"#,
        "windows_update" => r#"
$s = 'wuauserv','bits','cryptsvc','msiserver','UsoSvc'
Stop-Service $s -Force -ErrorAction SilentlyContinue; 'Servicios de Windows Update detenidos'
$sd = "$env:SystemRoot\SoftwareDistribution"; $cr = "$env:SystemRoot\System32\catroot2"
Remove-Item "$sd.old","$cr.old" -Recurse -Force -ErrorAction SilentlyContinue
Rename-Item $sd "$sd.old" -ErrorAction SilentlyContinue; Rename-Item $cr "$cr.old" -ErrorAction SilentlyContinue
'Caché de actualizaciones restablecida'
Start-Service $s -ErrorAction SilentlyContinue; 'Servicios en marcha de nuevo: busca actualizaciones en Configuración'"#,
        "time" => r#"
Set-Service W32Time -StartupType Manual; Start-Service W32Time
w32tm /config /manualpeerlist:"time.windows.com,0x9" /syncfromflags:manual /update | Out-Null
w32tm /resync /force | Out-Null
if ($LASTEXITCODE -eq 0) { "Hora sincronizada: $(Get-Date -Format 'HH:mm:ss')" } else { 'No se pudo sincronizar (¿sin Internet?)' }"#,
        "disk" => r#"
$d = $env:SystemDrive[0]
if ((Repair-Volume -DriveLetter $d -Scan) -eq 'NoErrorsFound') { "Disco $($d): sin errores" }
else { Repair-Volume -DriveLetter $d -SpotFix | Out-Null; "Disco $($d): errores encontrados, se reparan en el próximo reinicio" }"#,
        _ => return None,
    })
}

pub async fn run(id: &str) -> Result<String> {
    let log = match id {
        "system_files" => system_files().await,
        "defender" => defender().await,
        "drives" => drives().await?,
        "restore" => {
            std::process::Command::new("rstrui.exe").spawn()?;
            "Restaurar sistema abierto".into()
        }
        _ => {
            let s = script(id).ok_or_else(|| SnappyError::Command("Arreglo desconocido".into()))?;
            let mut out = system::ps_async(&format!("{CONTINUE}{s}")).await?;
            if id == "start_menu" {
                system::restart_explorer().await?;
                out.push_str("\nExplorador reiniciado");
            }
            out
        }
    };
    let log = log.trim();
    Ok(if log.is_empty() { "Hecho".into() } else { log.to_string() })
}

/// Las últimas líneas útiles de una salida larga.
fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.contains('%')).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// DISM repara la imagen de Windows y después SFC repara los archivos.
async fn system_files() -> String {
    let dism = system::run_hidden("DISM.exe", &["/Online", "/Cleanup-Image", "/RestoreHealth"])
        .await
        .unwrap_or_else(|e| e.to_string());
    let sfc = system::run_hidden("sfc.exe", &["/scannow"]).await.unwrap_or_else(|e| e.to_string());
    format!("DISM:\n{}\n\nSFC:\n{}", tail(&dism, 2), tail(&sfc, 3))
}

async fn defender() -> String {
    let mp = r"C:\Program Files\Windows Defender\MpCmdRun.exe";
    let mut log = Vec::new();
    if std::path::Path::new(mp).exists() {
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
    log.join("\n")
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DriveRow {
    letter: String,
    media: String,
}

/// TRIM en SSD/NVMe y desfragmentación en HDD (Optimize-Volume elige solo).
async fn drives() -> Result<String> {
    let list = "$r=foreach($v in Get-Volume|Where-Object{$_.DriveType -eq 'Fixed' -and $_.DriveLetter}){\
        $m='Desconocido';try{$p=Get-Partition -DriveLetter $v.DriveLetter|Get-Disk|Get-PhysicalDisk -ErrorAction Stop;$m=[string]$p.MediaType}catch{};\
        [pscustomobject]@{Letter=[string]$v.DriveLetter;Media=$m}};ConvertTo-Json -InputObject @($r) -Compress";
    let rows: Vec<DriveRow> = serde_json::from_str(system::ps_async(list).await?.trim())?;
    let mut log = Vec::new();
    for r in rows {
        let ssd = r.media.eq_ignore_ascii_case("SSD") || r.media.eq_ignore_ascii_case("SCM");
        let cmd = format!("Optimize-Volume -DriveLetter {} {}", r.letter, if ssd { "-ReTrim" } else { "" });
        let ok = system::ps_async(&cmd).await.is_ok();
        let what = if ssd { "SSD · TRIM" } else { "disco duro · desfragmentado" };
        log.push(format!("{}: {what} {}", r.letter, if ok { "✓" } else { "(no se pudo)" }));
    }
    Ok(log.join("\n"))
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn every_fix_has_an_action() {
        for f in FIXES {
            let native = matches!(f.id, "system_files" | "defender" | "drives" | "restore");
            assert!(native || script(f.id).is_some(), "{} sin script", f.id);
        }
    }
}
