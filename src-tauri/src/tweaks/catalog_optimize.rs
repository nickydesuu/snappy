//! Bloque B/C · Optimización del sistema y gaming (50 %).
//! Todo es persistente: se aplica una vez y funciona con Snappy cerrado.

use super::custom;
use super::{
    absent, dw, dwd, svc, sz, szd, tw, Category::*, Requires, Risk, Tweak, TweakKind::*, DISABLED, MANUAL,
};
use crate::registry::Hive::*;
use crate::system::Vendor;

const SYSPROFILE: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const GAMES_TASK: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
const KERNEL: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel";
const MEMMGMT: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
const GCS: &str = r"System\GameConfigStore";
const CHROME: &str = r"SOFTWARE\Policies\Google\Chrome";
const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const BRAVE: &str = r"SOFTWARE\Policies\BraveSoftware\Brave";
const VIVALDI: &str = r"SOFTWARE\Policies\Vivaldi";

macro_rules! ifeo_high {
    ($exe:literal) => {
        dw(HKLM, concat!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\", $exe, r"\PerfOptions"), "CpuPriorityClass", 3)
    };
}
const RISKY: Risk = Risk::Advanced;

pub static TWEAKS: &[Tweak] = &[
    // ═════════════ FPS y latencia ═════════════
    Tweak { restart_pc: true, ..tw("optimize_fps_input_lag", Latency, "Optimizar FPS e input lag",
        "Ajusta el planificador multimedia (MMCSS) para que los juegos tengan prioridad de CPU y GPU sobre tareas normales, con quantums cortos para la ventana activa.",
        Registry(&[
            dwd(HKLM, GAMES_TASK, "GPU Priority", 8, 8),
            dwd(HKLM, GAMES_TASK, "Priority", 6, 2),
            szd(HKLM, GAMES_TASK, "Scheduling Category", "High", "Medium"),
            szd(HKLM, GAMES_TASK, "SFIO Priority", "High", "Normal"),
            dwd(HKLM, SYSPROFILE, "SystemResponsiveness", 10, 20),
            dwd(HKLM, r"SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation", 0x26, 2),
        ])) },
    tw("power_max_performance", Latency, "Plan de energía Máximo rendimiento",
        "Crea y activa el plan «Snappy Máximo rendimiento» con la CPU al 100 % mínimo y sin aparcamiento de núcleos (Core Parking) al estar enchufado. En batería no se toca.",
        Custom(custom::POWER_MAX)),
    Tweak { risk: RISKY, restart_pc: true, ..tw("msi_mode_gpu", Latency, "Interrupciones MSI en la GPU",
        "Cambia la GPU al modo Message Signaled Interrupts: la tarjeta avisa a la CPU por mensaje en vez de por línea compartida. Menos latencia de hardware.",
        Custom(custom::MSI_MODE)) },
    Tweak { restart_pc: true, ..tw("graphics_presentation", Latency, "Optimizar latencia de presentación",
        "Activa el modelo Flip para juegos en ventana (Optimizaciones de juegos en ventana) y desactiva las optimizaciones de pantalla completa que añaden retraso.",
        Registry(&[
            dw(HKCU, GCS, "GameDVR_FSEBehaviorMode", 2),
            dw(HKCU, GCS, "GameDVR_HonorUserFSEBehaviorMode", 1),
            dw(HKCU, GCS, "GameDVR_FSEBehavior", 2),
            dw(HKCU, GCS, "GameDVR_DXGIHonorFSEWindowsCompatible", 1),
            sz(HKCU, r"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings", "SwapEffectUpgradeEnable=1;"),
        ])) },
    Tweak { restart_pc: true, ..tw("hags_on", Latency, "Programación de GPU acelerada por hardware",
        "La propia GPU gestiona su memoria de vídeo (HAGS): menos trabajo de CPU y menos latencia en GPUs modernas.",
        Registry(&[dw(HKLM, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2)])) },
    tw("game_mode_on", Latency, "Modo Juego de Windows",
        "Activa el Modo Juego: Windows Update no instala drivers ni reinicia mientras juegas y prioriza recursos al juego.",
        Registry(&[dw(HKCU, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1), dw(HKCU, r"Software\Microsoft\GameBar", "AllowAutoGameMode", 1)])),
    Tweak { restart_pc: true, ..tw("timer_resolution_global", Latency, "Resolución de temporizador global",
        "Desde Windows 11 cada programa tiene su propio temporizador. Esto hace que la resolución alta que pide un juego (0,5–1 ms) se respete siempre, sin dejar Snappy abierto.",
        Registry(&[dw(HKLM, KERNEL, "GlobalTimerResolutionRequests", 1)])) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("power_throttling_off", Latency, "Desactivar Power Throttling",
        "Windows deja de frenar procesos en segundo plano para ahorrar energía. En portátiles gasta más batería.",
        Registry(&[dw(HKLM, r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", "PowerThrottlingOff", 1)])) },
    Tweak { requires: Requires::Gpu(Vendor::Nvidia), restart_pc: false, ..tw("nvidia_optimize", Latency, "Optimizar NVIDIA",
        "Perfil global del Panel de NVIDIA: energía en «Preferir rendimiento máximo», filtrado de texturas en «Alto rendimiento», modo de baja latencia activado y sin estado P2 forzado en CUDA.",
        Custom(custom::NVIDIA)) },
    Tweak { requires: Requires::Gpu(Vendor::Amd), restart_pc: true, ..tw("amd_optimize", Latency, "Optimizar AMD Radeon",
        "Desactiva ULPS (estado de energía ultrabajo) para que la GPU no tarde en despertar. Anti-Lag se activa en Adrenalin: el driver no expone una forma segura de cambiarlo desde fuera.",
        Custom(custom::AMD_ULPS)) },
    Tweak { requires: Requires::Gpu(Vendor::Intel), ..tw("intel_gpu_performance", Latency, "Optimizar gráficos Intel",
        "Pone el plan de energía de Intel Graphics en «Máximo rendimiento» al estar enchufado.",
        Custom(custom::INTEL_GPU)) },

    // ═════════════ Red ═════════════
    Tweak { restart_pc: true, ..tw("network_throttling_off", Network, "Sin Network Throttling",
        "NetworkThrottlingIndex = 0xFFFFFFFF: Windows no limita los paquetes de red mientras reproduces multimedia.",
        Registry(&[dwd(HKLM, SYSPROFILE, "NetworkThrottlingIndex", 0xFFFF_FFFF, 10)])) },
    Tweak { restart_pc: true, ..tw("nagle_off", Network, "Desactivar algoritmo de Nagle",
        "TcpAckFrequency y TCPNoDelay en tus adaptadores activos: los paquetes pequeños (los de los juegos) se envían al instante en vez de agruparse.",
        Custom(custom::NAGLE)) },
    tw("nic_low_latency", Network, "Adaptador de red en baja latencia",
        "Desactiva Energy Efficient Ethernet, Green Ethernet y la moderación de interrupciones de tu tarjeta de red. La conexión se corta 2–3 segundos al aplicar.",
        Custom(custom::NIC_LATENCY)),
    Tweak { risk: RISKY, ..tw("lso_off", Network, "Desactivar Large Send Offload (LSO)",
        "La CPU trocea los paquetes en vez de la tarjeta: latencia más predecible. Puede subir un poco el uso de CPU en descargas grandes.",
        Custom(custom::LSO)) },
    tw("delivery_optimization_p2p_off", Network, "Sin compartir actualizaciones por P2P",
        "Windows deja de subir trozos de actualizaciones a otros PCs de Internet con tu conexión. Tu subida queda libre para juegos y llamadas.",
        Registry(&[dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0)])),

    // ═════════════ Sistema y calidad de vida ═════════════
    Tweak { restart_pc: true, ..tw("reduce_background_services", System, "Reducir actividad en segundo plano",
        "SysMain (Superfetch) desactivado y servicios de diagnóstico/compatibilidad en manual: menos disco y RAM ocupados por Windows.",
        Services(&[svc("SysMain", DISABLED), svc("WerSvc", MANUAL), svc("PcaSvc", MANUAL), svc("DPS", MANUAL)])) },
    Tweak { risk: RISKY, ..tw("background_apps_off", System, "Sin apps de la Store en segundo plano",
        "Las apps de la Microsoft Store no se ejecutan cuando están cerradas. Ojo: apps como WhatsApp o Teams de la Store dejarán de notificar cerradas.",
        Registry(&[
            dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1),
            dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground", 2),
        ])) },
    Tweak { requires: Requires::Ram(16), restart_pc: true, ..tw("memory_compression_off", System, "Desactivar compresión de memoria",
        "Con 16 GB o más, comprimir RAM gasta CPU sin necesidad. Windows usará la memoria directamente.",
        Custom(custom::MEM_COMPRESSION)) },
    tw("hibernation_off", System, "Desactivar hibernación",
        "Borra hiberfil.sys y libera varios GB de disco. Desactiva también el Inicio rápido (el arranque «en frío» es más limpio).",
        Custom(custom::HIBERNATION)),
    Tweak { restart_pc: true, ..tw("ntfs_optimize", System, "Optimizar almacenamiento NTFS",
        "No actualiza la fecha de «último acceso» en cada lectura ni crea nombres cortos 8.3: menos escrituras y carga de archivos más fluida.",
        Registry(&[
            dwd(HKLM, r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate", 0x8000_0001, 0x8000_0002),
            dwd(HKLM, r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisable8dot3NameCreation", 1, 2),
        ])) },
    Tweak { restart_pc: true, ..tw("large_system_cache_off", System, "Caché de sistema para escritorio",
        "Asegura que la caché del sistema de archivos prioriza los programas abiertos (modo escritorio) y no la caché de disco.",
        Registry(&[dwd(HKLM, MEMMGMT, "LargeSystemCache", 0, 0)])) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("search_indexing_off", System, "Desactivar indexación de búsqueda",
        "Para el servicio Windows Search: menos uso de disco. Buscar archivos desde Inicio será más lento.",
        Services(&[svc("WSearch", DISABLED)])) },
    Tweak { restart_pc: true, ..tw("menu_show_delay", System, "Menús instantáneos",
        "Los submenús se abren sin los 400 ms de espera por defecto. Se nota al cerrar sesión.",
        Registry(&[szd(HKCU, r"Control Panel\Desktop", "MenuShowDelay", "0", "400")])) },
    tw("startup_no_delay", System, "Apps de inicio sin esperas",
        "Windows retrasa unos segundos las apps que arrancan contigo «para no saturar». En un SSD sobra: arrancan al momento.",
        Registry(&[
            dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0),
            dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "WaitForIdleState", 0),
        ])),
    Tweak { restart_pc: true, ..tw("fast_shutdown", System, "Apagado rápido",
        "Windows no espera 5–20 segundos a programas colgados al apagar o reiniciar: los cierra a los 2. Guarda tu trabajo antes de apagar.",
        Registry(&[
            szd(HKCU, r"Control Panel\Desktop", "AutoEndTasks", "1", "0"),
            szd(HKCU, r"Control Panel\Desktop", "HungAppTimeout", "2000", "5000"),
            szd(HKCU, r"Control Panel\Desktop", "WaitToKillAppTimeout", "2000", "20000"),
            szd(HKLM, r"SYSTEM\CurrentControlSet\Control", "WaitToKillServiceTimeout", "2000", "5000"),
        ])) },
    tw("wu_no_auto_reboot", System, "Windows Update no te reinicia el PC",
        "Las actualizaciones se instalan igual, pero Windows no reinicia solo mientras tienes la sesión abierta (adiós a reinicios en mitad de una partida).",
        Registry(&[dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU", "NoAutoRebootWithLoggedOnUsers", 1)])),
    tw("browser_background_off", System, "Navegadores sin procesos al cerrar",
        "Chrome, Edge, Brave y Vivaldi no se quedan en segundo plano consumiendo RAM al cerrar la ventana (y Edge no se precarga al arrancar Windows). El navegador mostrará «administrado por tu organización».",
        Registry(&[
            dw(HKLM, CHROME, "BackgroundModeEnabled", 0),
            dw(HKLM, EDGE, "BackgroundModeEnabled", 0),
            dw(HKLM, EDGE, "StartupBoostEnabled", 0),
            dw(HKLM, BRAVE, "BackgroundModeEnabled", 0),
            dw(HKLM, VIVALDI, "BackgroundModeEnabled", 0),
        ])),
    Tweak { risk: RISKY, ..tw("browser_hw_accel_off", System, "Navegadores sin aceleración por hardware",
        "Los navegadores no compiten con el juego por la GPU/VRAM. Los vídeos en el navegador gastarán más CPU.",
        Registry(&[
            dw(HKLM, CHROME, "HardwareAccelerationModeEnabled", 0),
            dw(HKLM, EDGE, "HardwareAccelerationModeEnabled", 0),
            dw(HKLM, BRAVE, "HardwareAccelerationModeEnabled", 0),
            dw(HKLM, VIVALDI, "HardwareAccelerationModeEnabled", 0),
        ])) },
    Tweak { post: Some(custom::kill_onedrive), ..tw("onedrive_off", System, "Desactivar OneDrive",
        "Directiva que impide sincronizar con OneDrive y lo quita del arranque: cero uso de red, disco y CPU en segundo plano. Tus archivos no se borran.",
        Registry(&[
            dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\OneDrive", "DisableFileSyncNGSC", 1),
            absent(HKCU, r"Software\Microsoft\Windows\CurrentVersion\Run", "OneDrive"),
        ])) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("xbox_services_off", System, "Desactivar servicios de Xbox",
        "Deshabilita Xbox Live (autenticación, guardado en la nube, red). Rompe Game Pass y los juegos de la app Xbox: úsalo solo si no los usas.",
        Services(&[svc("XblAuthManager", DISABLED), svc("XblGameSave", DISABLED), svc("XboxNetApiSvc", DISABLED)])) },
    Tweak { restart_pc: true, ..tw("windows_services_debloat", System, "Desactivar servicios innecesarios",
        "Fax, modo demo de tienda, mapas descargados, registro remoto, seguimiento de vínculos, programa Insider, control parental y uso compartido de Windows Media.",
        Services(&[
            svc("Fax", DISABLED), svc("RetailDemo", DISABLED), svc("MapsBroker", DISABLED),
            svc("RemoteRegistry", DISABLED), svc("TrkWks", DISABLED), svc("wisvc", DISABLED),
            svc("WpcMonSvc", DISABLED), svc("WMPNetworkSvc", DISABLED), svc("PhoneSvc", MANUAL),
            svc("lfsvc", MANUAL),
        ])) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("print_off", System, "Desactivar impresión",
        "Deshabilita la cola de impresión (Spooler). Solo si no usas impresora: también cierra una vía de ataque conocida (PrintNightmare).",
        Services(&[svc("Spooler", DISABLED)])) },

    // ═════════════ Privacidad ═════════════
    tw("telemetry_minimum", Privacy, "Telemetría al mínimo",
        "Directiva AllowTelemetry = 0. En Windows Home se queda en «Requerido» (el mínimo permitido).",
        Registry(&[dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0)])),
    Tweak { restart_pc: true, ..tw("telemetry_services_off", Privacy, "Desactivar servicio de telemetría",
        "Deshabilita «Experiencias del usuario y telemetría asociadas» (DiagTrack) y el enrutador de mensajes push WAP.",
        Services(&[svc("DiagTrack", DISABLED), svc("dmwappushservice", DISABLED)])) },
    tw("no_advertising_id", Privacy, "Sin ID de publicidad",
        "Las apps no pueden usar tu identificador para mostrarte anuncios personalizados.",
        Registry(&[dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0), dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo", "DisabledByGroupPolicy", 1)])),
    tw("activity_history_off", Privacy, "Sin historial de actividad",
        "Windows no guarda ni envía a Microsoft las apps y archivos que abres.",
        Registry(&[
            dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
            dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0),
            dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 0),
        ])),
    tw("tailored_experiences_off", Privacy, "Sin experiencias personalizadas ni encuestas",
        "Microsoft no usa tus datos de diagnóstico para recomendaciones, no te pide opiniones y no rastrea las apps que abres para el Inicio.",
        Registry(&[
            dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0),
            dw(HKCU, r"Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0),
            dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackProgs", 0),
        ])),
    tw("typing_data_off", Privacy, "No enviar datos de escritura",
        "Windows deja de recopilar lo que escribes y dibujas para «mejorar» el reconocimiento.",
        Registry(&[
            dw(HKCU, r"Software\Microsoft\InputPersonalization", "RestrictImplicitTextCollection", 1),
            dw(HKCU, r"Software\Microsoft\InputPersonalization", "RestrictImplicitInkCollection", 1),
            dw(HKCU, r"Software\Microsoft\Input\TIPC", "Enabled", 0),
        ])),
    tw("error_reporting_off", Privacy, "Sin informes de errores a Microsoft",
        "Los cuelgues de programas no se envían a Microsoft.",
        Registry(&[dw(HKLM, r"SOFTWARE\Microsoft\Windows\Windows Error Reporting", "Disabled", 1)])),

    // ═════════════ Avanzado ═════════════
    Tweak { risk: RISKY, restart_pc: true, ..tw("gpu_interrupt_affinity", Advanced, "Afinidad de interrupciones de la GPU",
        "Las interrupciones de la GPU se atienden siempre en el núcleo lógico 2 en vez del 0, que ya va cargado con el resto del sistema.",
        Custom(custom::GPU_AFFINITY)) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("interrupt_steering_off", Advanced, "Desactivar Dynamic Interrupt Steering",
        "Windows deja de mover interrupciones de un núcleo a otro bajo carga: frametimes más estables.",
        Registry(&[dw(HKLM, KERNEL, "InterruptSteeringDisabled", 1)])) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("dynamic_tick_off", Advanced, "Desactivar Dynamic Tick",
        "El temporizador del sistema late siempre (no se «duerme» para ahorrar energía). Si tienes BitLocker, Snappy lo suspende solo durante el siguiente reinicio para que no pida la clave.",
        Custom(custom::DYNAMIC_TICK)) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("mitigations_off", Advanced, "Desactivar mitigaciones Spectre/Meltdown",
        "Recupera rendimiento de CPU (sobre todo en Intel antiguos) a cambio de menos protección contra exploits locales. No lo actives en un PC compartido.",
        Registry(&[dw(HKLM, MEMMGMT, "FeatureSettingsOverride", 3), dw(HKLM, MEMMGMT, "FeatureSettingsOverrideMask", 3)])) },
    Tweak { risk: RISKY, restart_pc: true, ..tw("vbs_hyperv_off", Advanced, "Desactivar VBS e Hyper-V",
        "Quita la Integridad de memoria y el hipervisor: +5–10 % de FPS en algunos juegos. Máquinas virtuales (VirtualBox con Hyper-V, WSL2) dejan de funcionar y algunos anti-trampas (FACEIT, Vanguard) pueden exigirlo activado.",
        Custom(custom::VBS)) },
    Tweak { post: Some(custom::refresh_mouse), ..tw("raw_mouse", Advanced, "Ratón 1:1 sin aceleración",
        "Desactiva «Mejorar la precisión del puntero»: el cursor se mueve exactamente lo que mueves el ratón.",
        Registry(&[
            szd(HKCU, r"Control Panel\Mouse", "MouseSpeed", "0", "1"),
            szd(HKCU, r"Control Panel\Mouse", "MouseThreshold1", "0", "6"),
            szd(HKCU, r"Control Panel\Mouse", "MouseThreshold2", "0", "10"),
        ])) },

    // ═════════════ Gaming ═════════════
    tw("game_bar_off", Gaming, "Desactivar Xbox Game Bar y Game DVR",
        "Apaga la Game Bar y la grabación en segundo plano, que consumen GPU y pueden causar tirones e input lag.",
        Registry(&[
            dwd(HKCU, GCS, "GameDVR_Enabled", 0, 1),
            dw(HKCU, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
            dw(HKCU, r"Software\Microsoft\GameBar", "UseNexusForGameBarEnabled", 0),
            dw(HKCU, r"Software\Microsoft\GameBar", "ShowStartupPanel", 0),
            dw(HKLM, r"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR", 0),
        ])),
    Tweak { restart_pc: true, ..tw("no_sticky_keys", Gaming, "Sin teclas especiales accidentales",
        "Pulsar 5 veces Shift (o mantenerlo) ya no abre el aviso de Teclas especiales / filtro en mitad de una partida.",
        Registry(&[
            szd(HKCU, r"Control Panel\Accessibility\StickyKeys", "Flags", "506", "510"),
            szd(HKCU, r"Control Panel\Accessibility\ToggleKeys", "Flags", "58", "62"),
            szd(HKCU, r"Control Panel\Accessibility\Keyboard Response", "Flags", "122", "126"),
        ])) },
    tw("game_enhancers", Gaming, "Game Enhancers: prioridad alta automática",
        "Windows lanza Fortnite, Valorant, CS2, Apex, Rocket League, Overwatch y Geometry Dash con prioridad de CPU alta. Lo hace el propio Windows: no necesita Snappy abierto.",
        Registry(&[
            ifeo_high!("FortniteClient-Win64-Shipping.exe"),
            ifeo_high!("VALORANT-Win64-Shipping.exe"),
            ifeo_high!("cs2.exe"),
            ifeo_high!("r5apex.exe"),
            ifeo_high!("RocketLeague.exe"),
            ifeo_high!("Overwatch.exe"),
            ifeo_high!("GeometryDash.exe"),
        ])),
];
