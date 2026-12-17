<div align="center">

<img src="src/assets/isotype.png" width="112" alt="Snappy" />

# snappy

**Personaliza y optimiza Windows 11 a fondo. Ligera, transparente y reversible.**

[![Release](https://img.shields.io/github/v/release/nickydesuu/snappy?color=2CE6D8&label=versi%C3%B3n)](https://github.com/nickydesuu/snappy/releases/latest)
[![CI](https://github.com/nickydesuu/snappy/actions/workflows/ci.yml/badge.svg)](https://github.com/nickydesuu/snappy/actions/workflows/ci.yml)
![Windows 11](https://img.shields.io/badge/Windows-11-7B3FE4)
![Rust](https://img.shields.io/badge/Rust-Tauri%202-B8F22C)
[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-F21B7F)](LICENSE)

[**Descargar**](https://github.com/nickydesuu/snappy/releases/latest) · [Características](#características) · [Cómo funciona](#cómo-funciona) · [Compilar](#compilar)

<img src="docs/screenshot.png" width="900" alt="Snappy" />

</div>

## Por qué Snappy

- **Aplica y olvídate.** Todo lo que cambia Snappy queda guardado en Windows (Registro, servicios, planes de energía, archivos de configuración). Cierras la app y el PC sigue optimizado: **cero procesos en segundo plano**.
- **Ligera de verdad.** Rust + Tauri 2 con el WebView2 del propio Windows: instalador de **~3 MB**, sin Electron ni Chromium embebido.
- **Privada.** Snappy no recoge ningún dato ni tiene telemetría. Solo se conecta a GitHub para buscar actualizaciones (y a winget si le pides instalar una app).
- **Todo es reversible.** Antes de tocar nada guarda el valor original de cada ajuste en `%APPDATA%\Snappy\backups`, crea un punto de restauración la primera vez y cualquier cambio se deshace con un clic.
- **Sencilla, pero potente.** Eliges un **modo** (Performance, Smooth, Escritorio limpio o Equilibrado) o activas **packs** visuales de un clic. Los más de 100 ajustes individuales siguen ahí, plegados, para quien quiera afinar.

## Características

| | |
|---|---|
| ⚡ **Modos** | *Performance*, *Smooth*, *Escritorio limpio* y *Equilibrado*, desde la barra de título o su página, aplicados paso a paso a la vista. *Windows original* lo deshace todo. |
| 🎨 **Personalización** | **Paletas de color** con vista previa (acento, Inicio, barra de tareas y bordes de todas las ventanas), barra de tareas minimal, invisible o con **4 niveles de transparencia** (opaca, Mica, más transparente o cristal), menú contextual clásico, escritorio zen sin iconos, fondo sin compresión, modo oscuro programado y fuera anuncios, Copilot, Widgets y Bing. |
| ⚡ **FPS y latencia** | Planificador multimedia (MMCSS), plan *Máximo rendimiento* sin Core Parking, interrupciones MSI, modelo Flip, HAGS, temporizador global, perfiles para NVIDIA, AMD e Intel. |
| 🌐 **Red** | Nagle desactivado, sin Network Throttling, adaptador en baja latencia (EEE, moderación de interrupciones, LSO) y selector de DNS con test de latencia real. |
| 🧹 **Sistema y privacidad** | Servicios innecesarios, SysMain, compresión de memoria, NTFS, hibernación, navegadores sin procesos en segundo plano, OneDrive, telemetría, ID de publicidad e historial de actividad. |
| 🎮 **Juegos** | Fichas que muestran si tienes cada juego y cómo está configurado; al pulsar *Optimizar* se abre su ventana con el perfil **Calidad, Equilibrado o Rendimiento** y decenas de opciones propias (pasa solo a *Personalizado* si tocas alguna). Perfiles para **Assetto Corsa** (incluye perfil *No Hesi*; detecta **Content Manager** y **Custom Shaders Patch**), **Fortnite, Valorant, Apex Legends, CS2 y Rocket League**, con copia de seguridad, prioridad alta automática y Game Bar fuera. |
| 📊 **Snappy Benchmark** | **Puntuación Snappy** con nivel (de *Básico* a *Bestia*) a partir de CPU (1 núcleo y multihilo), GPU sin VSync (FPS medios, mínimos, 1 % y 0,1 % lows, frametime, consistencia y tirones), ancho de banda de **RAM** y velocidad de **disco**. Al acabar te lleva solo a los resultados y guarda un historial para comparar antes/después. |
| 🖥️ **Monitor · Alt+H** | CPU, frecuencia, GPU, VRAM, RAM y temperatura en vivo con detección de *thermal throttling* y cuellos de botella, más un overlay en juego que deja pasar los clics. |
| 🧹 **Limpieza** | Cuánto puedes liberar de un vistazo, separado en **Windows** (temporales, Windows Update, optimización de entrega, miniaturas, logs, volcados...) y **apps** (Steam, Discord, Spotify, Epic, VS Code, Vivaldi, navegadores). |
| 🛟 **Rescate** | Arreglos de un clic para lo que más falla en Windows 11: Internet y Wi-Fi, **Bluetooth** (reinstala el driver), sonido, pantalla, impresora, menú Inicio, búsqueda, Microsoft Store, Windows Update, hora, archivos del sistema (DISM + SFC), disco, Defender, TRIM y Restaurar sistema. Más un desinstalador de bloatware seguro. |
| 🧩 **Apps** | **Vivaldi**, **Brave** (sin Rewards, Wallet, VPN ni Leo; flags y scroll suave) y **Firefox** (más rápido, scroll suave, sin anuncios, IA ni tareas de fondo), y **Steam** (arranque silencioso, **descargas más rápidas** y **la X lo cierra del todo**). Todas se instalan o actualizan con un clic. |

Con **130 tweaks**, buscador global (`Ctrl+K`), escala automática según tu pantalla (`Ctrl +` / `Ctrl −`) y actualizaciones automáticas firmadas desde *Ajustes* (`Ctrl+,`).

## Cómo funciona

Cada tweak es un dato declarativo en Rust, no un script:

```rust
tw("classic_context_menu", Explorer, "Menú contextual clásico",
    "Recupera el menú de clic derecho completo de Windows 10.",
    Registry(&[sz(HKCU, r"Software\Classes\CLSID\{86ca1aa0-...}\InprocServer32", "", "")]))
```

El motor se encarga del resto: guarda el estado original, aplica, detecta si está activo y lo revierte exactamente como estaba (incluidas las claves que creó). Hay tres tipos: valores del **Registro**, **servicios** de Windows y operaciones **a medida** (powercfg, adaptadores de red, NVAPI...).

Los juegos se describen en [`src-tauri/data/games.json`](src-tauri/data/games.json): añadir uno nuevo no requiere tocar código.

```
src/                 Interfaz (SolidJS + TypeScript, CSS propio)
src-tauri/src/
  tweaks/            Motor y catálogo de tweaks
  commands/          API que usa la interfaz
  registry.rs        Acceso seguro al Registro
  backup.rs          Copias de seguridad por tweak
  games.rs           Editor de configuración de juegos (.ini / KeyValues)
  monitor.rs         Contadores de rendimiento nativos (PDH)
  bench.rs, tools.rs, nvapi.rs, system.rs ...
```

## Instalación

Descarga `Snappy_x.y.z_x64-setup.exe` desde [Releases](https://github.com/nickydesuu/snappy/releases/latest). Snappy pide permisos de administrador al abrirse porque modifica ajustes del sistema.

> **«Windows protegió tu PC».** El instalador aún no tiene firma de código (es de pago y está pendiente), así que SmartScreen avisa con cualquier programa nuevo sin firmar. Pulsa **Más información → Ejecutar de todas formas**. El código es abierto y cada versión la compila GitHub Actions a partir de este repositorio.

> Los ajustes de navegadores (Chrome, Edge, Brave, Vivaldi y Firefox) usan las directivas oficiales de cada navegador, así que verás el aviso «Administrado por tu organización». Es normal y desaparece al quitarlos.

> Algunos tweaks del apartado **Avanzado** tienen contrapartidas (seguridad, batería, compatibilidad con anti-trampas). Lee su descripción antes de activarlos.

## Compilar

Requisitos: [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 20+ y las *Visual Studio C++ Build Tools*.

```powershell
npm install
npm run tauri dev      # desarrollo (sin admin: los ajustes de HKLM fallarán)
npm run tauri build    # instalador en src-tauri/target/release/bundle
```

Publicar una versión (la GitHub Action compila, firma y publica la Release; las apps instaladas se actualizan desde *Ajustes*):

```powershell
npm run release -- 0.4.0
```

## Licencia

[MIT](LICENSE) © nickydesuu
