// Packs: cada sección se presenta como unas pocas tarjetas grandes que
// agrupan los tweaks que van juntos. Un clic aplica el pack entero; los
// tweaks sueltos siguen disponibles en «Ajustes individuales».

export interface Pack {
  id: string;
  title: string;
  desc: string;
  icon: string;
  tweaks: string[];
}

const I = {
  moon: "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z",
  clock: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  image: "M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15 9h.01",
  feather: "M20 4c-7 0-12 5-12 12v4M8 16h7M12 12h5",
  minus: "M5 12h14M4 18h16M4 6h16",
  win10: "M4 5l7-1v7H4zM13 4l7-1v8h-7zM4 13h7v7l-7-1zM13 13h7v8l-7-1z",
  ghost: "M6 20V10a6 6 0 0 1 12 0v10l-2-2-2 2-2-2-2 2-2-2zM10 10h.01M14 10h.01",
  wrench: "M14 7l3-3 3 3-3 3M17 4l-9 9M4 20l5-1 9-9-4-4-9 9z",
  menu: "M4 6h16M4 12h16M4 18h10",
  bolt: "M13 2L4 14h7l-1 8 9-12h-7z",
  sidebar: "M4 4h16v16H4zM9 4v16",
  eye: "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z",
  zen: "M12 21c-5 0-8-3-8-7 3 0 6 1 8 4 2-3 5-4 8-4 0 4-3 7-8 7zM12 18V9M12 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
  bellOff: "M6 8a6 6 0 0 1 10-4.5M18 9c0 7 3 8 3 8H8M13.7 21a2 2 0 0 1-3.4 0M3 3l18 18",
  sunrise: "M12 3v6M5 12l2 2M19 12l-2 2M3 19h18M7 19a5 5 0 0 1 10 0",
  ban: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM5.6 5.6l12.8 12.8",
  sparkOff: "M12 3l1.8 4.7 4.7 1.8-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM3 3l18 18",
  rocket: "M5 15c-1 1-1.5 4-1.5 4s3-.5 4-1.5M9 15l-3-3c1-4 4-8 11-9 0 7-5 10-9 11zM15 9h.01",
  gauge: "M4 14a8 8 0 1 1 16 0M12 14l4-5M8 20h8",
  chip: "M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4",
  wifi: "M2 9a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5h.01",
  leaf: "M5 19c0-8 6-14 15-14 0 9-6 15-14 15M5 19l7-7",
  globe: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
  disk: "M4 6h16v12H4zM8 14h.01M12 10h4",
  box: "M3 7l9-4 9 4-9 4zM3 7v10l9 4 9-4V7M12 11v10",
  shield: "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z",
  target: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 12h.01",
  flame: "M12 22c4 0 7-3 7-7 0-5-5-7-5-12-3 2-6 5-6 9-1-1-2-2-2-4-2 2-3 4-3 7 0 4 4 7 9 7z",
  mouse: "M12 3a6 6 0 0 0-6 6v6a6 6 0 0 0 12 0V9a6 6 0 0 0-6-6zM12 7v4",
  pad: "M6 9h4M8 7v4M15 10h.01M18 8h.01M7 5h10a5 5 0 0 1 5 5v1a5 5 0 0 1-9 3h-2a5 5 0 0 1-9-3v-1a5 5 0 0 1 5-5z",
  wave: "M2 12c3-4 5-4 8 0s5 4 8 0 3-2 4-2",
  lock: "M6 11h12v10H6zM8 11V7a4 4 0 0 1 8 0v4",
  steam: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM15 8.5a2.5 2.5 0 1 1 0 .01M8 15l4-2",
  tray: "M4 13h4l2 3h4l2-3h4M4 13l2-8h12l2 8v6H4z",
  power: "M12 3v9M6.3 6.3a8 8 0 1 0 11.4 0",
  news: "M4 5h13v14H5a1 1 0 0 1-1-1zM17 8h3v10a1 1 0 0 1-2 0M8 9h5M8 13h5",
};

export const PACKS: Record<string, Pack[]> = {
  appearance: [
    { id: "dark", title: "Todo en oscuro", desc: "Windows y todas tus apps en modo oscuro.", icon: I.moon, tweaks: ["dark_mode"] },
    { id: "dark_auto", title: "Oscuro automático", desc: "Claro de día, oscuro de 20:00 a 08:00. Lo hace Windows solo.", icon: I.clock, tweaks: ["dark_mode_schedule"] },
    { id: "sharp", title: "Fondo nítido", desc: "Tu fondo de pantalla sin la compresión que le aplica Windows.", icon: I.image, tweaks: ["wallpaper_full_quality"] },
    { id: "light", title: "Interfaz ligera", desc: "Sin transparencias ni animaciones pesadas: todo responde antes.", icon: I.feather, tweaks: ["disable_transparency", "visual_effects_performance"] },
  ],
  taskbar: [
    { id: "minimal", title: "Barra minimal", desc: "Solo tus apps: sin búsqueda, vista de tareas, widgets ni globos.", icon: I.minus, tweaks: ["taskbar_hide_search", "taskbar_hide_taskview", "taskbar_no_widgets", "taskbar_no_badges"] },
    { id: "invisible", title: "Barra invisible", desc: "Se esconde sola y es más transparente cuando aparece.", icon: I.ghost, tweaks: ["taskbar_autohide", "taskbar_more_transparent"] },
    { id: "classic", title: "Estilo clásico", desc: "Iconos a la izquierda y ventanas con su nombre, como en Windows 10.", icon: I.win10, tweaks: ["taskbar_align_left", "taskbar_never_combine"] },
    { id: "power", title: "Para power users", desc: "«Finalizar tarea», segundos en el reloj, miniaturas al instante e Inicio con más anclados.", icon: I.wrench, tweaks: ["taskbar_end_task", "taskbar_seconds", "start_more_pins", "taskbar_fast_thumbnails"] },
  ],
  explorer: [
    { id: "classic_menu", title: "Menú clásico", desc: "El clic derecho completo de siempre, sin «Mostrar más opciones».", icon: I.menu, tweaks: ["classic_context_menu"] },
    { id: "instant", title: "Explorador al instante", desc: "Carpetas que abren al momento, vista compacta y directo a tus unidades.", icon: I.bolt, tweaks: ["explorer_fast", "explorer_compact", "explorer_open_thispc"] },
    { id: "clean_nav", title: "Panel lateral limpio", desc: "Fuera Galería, Inicio y OneDrive del panel lateral.", icon: I.sidebar, tweaks: ["explorer_hide_gallery", "explorer_hide_home", "explorer_hide_onedrive"] },
    { id: "see_all", title: "Ver todo", desc: "Extensiones, archivos ocultos y la ruta completa siempre visibles.", icon: I.eye, tweaks: ["show_extensions", "show_hidden_files", "explorer_full_path"] },
  ],
  desktop: [
    { id: "zen", title: "Escritorio zen", desc: "Solo tu fondo: sin iconos, flechas ni «- Acceso directo».", icon: I.zen, tweaks: ["desktop_hide_icons", "no_shortcut_arrow", "no_shortcut_suffix", "desktop_no_spotlight_icon"] },
    { id: "quiet", title: "Sin interrupciones", desc: "Sin notificaciones emergentes ni paneles de Snap que se cruzan.", icon: I.bellOff, tweaks: ["no_notification_center", "snap_flyout_off"] },
    { id: "clean_boot", title: "Arranque limpio", desc: "Inicio de sesión nítido, sin sonido ni anuncios en la pantalla de bloqueo.", icon: I.sunrise, tweaks: ["no_logon_blur", "lockscreen_no_tips", "no_startup_sound"] },
  ],
  declutter: [
    { id: "no_ads", title: "Cero anuncios", desc: "Fuera sugerencias, apps promocionadas y pantallas de «terminar de configurar».", icon: I.ban, tweaks: ["explorer_no_ads", "settings_no_suggestions", "no_start_suggested_apps", "no_welcome_experience", "start_no_recommendations"] },
    { id: "no_ai", title: "Sin Copilot ni Bing", desc: "Búsqueda solo en tu PC, sin IA ni resultados web.", icon: I.sparkOff, tweaks: ["disable_copilot", "no_web_search", "search_no_bing_highlights"] },
    { id: "light_boot", title: "Arranque ligero", desc: "OneDrive no se abre solo al iniciar Windows.", icon: I.rocket, tweaks: ["onedrive_no_autostart"] },
  ],
  latency: [
    { id: "fps", title: "FPS máximos", desc: "Prioridad a juegos, modo juego, HAGS, modelo Flip y temporizador preciso.", icon: I.gauge, tweaks: ["optimize_fps_input_lag", "game_mode_on", "graphics_presentation", "hags_on", "timer_resolution_global"] },
    { id: "power", title: "Energía al máximo", desc: "CPU siempre a tope y sin núcleos aparcados mientras juegas.", icon: I.bolt, tweaks: ["power_max_performance", "power_throttling_off"] },
    { id: "gpu", title: "Tu GPU a tope", desc: "Ajustes del driver de tu gráfica e interrupciones MSI.", icon: I.chip, tweaks: ["nvidia_optimize", "amd_optimize", "intel_gpu_performance", "msi_mode_gpu"] },
  ],
  network: [
    { id: "ping", title: "Ping bajo", desc: "Paquetes al instante: sin Nagle, sin límites y adaptador en baja latencia.", icon: I.wifi, tweaks: ["network_throttling_off", "nagle_off", "nic_low_latency"] },
    { id: "bandwidth", title: "Tu ancho de banda", desc: "Windows deja de usar tu subida para repartir actualizaciones a otros PCs.", icon: I.globe, tweaks: ["delivery_optimization_p2p_off"] },
  ],
  system: [
    { id: "no_waits", title: "Sin esperas", desc: "Apps de inicio al momento, apagado en segundos y sin reinicios sorpresa de Windows Update.", icon: I.clock, tweaks: ["startup_no_delay", "fast_shutdown", "wu_no_auto_reboot"] },
    { id: "light_windows", title: "Windows ligero", desc: "Menos servicios y tareas de fondo, menús instantáneos y disco más rápido.", icon: I.leaf, tweaks: ["reduce_background_services", "windows_services_debloat", "menu_show_delay", "ntfs_optimize", "large_system_cache_off"] },
    { id: "browsers", title: "Navegadores ligeros", desc: "Chrome, Edge, Brave y Vivaldi se cierran de verdad al cerrarlos.", icon: I.globe, tweaks: ["browser_background_off"] },
    { id: "space", title: "Más espacio y RAM", desc: "Sin hibernación (varios GB libres) ni compresión de memoria innecesaria.", icon: I.disk, tweaks: ["hibernation_off", "memory_compression_off"] },
    { id: "no_extras", title: "Sin extras de Microsoft", desc: "Fuera OneDrive, Xbox, impresión, indexación y apps de fondo.", icon: I.box, tweaks: ["onedrive_off", "xbox_services_off", "print_off", "search_indexing_off", "background_apps_off"] },
  ],
  privacy: [
    { id: "private", title: "Privacidad total", desc: "Telemetría, ID de publicidad, historial de actividad, encuestas y datos de escritura fuera.", icon: I.shield,
      tweaks: ["telemetry_minimum", "telemetry_services_off", "no_advertising_id", "activity_history_off", "tailored_experiences_off", "typing_data_off", "error_reporting_off"] },
  ],
  advanced: [
    { id: "extreme_latency", title: "Latencia extrema", desc: "Interrupciones fijas y temporizador que nunca duerme. Para jugadores exigentes.", icon: I.target, tweaks: ["gpu_interrupt_affinity", "interrupt_steering_off", "dynamic_tick_off"] },
    { id: "raw_power", title: "Rendimiento bruto", desc: "Sin mitigaciones de CPU ni VBS. Más FPS a cambio de seguridad: lee los detalles.", icon: I.flame, tweaks: ["mitigations_off", "vbs_hyperv_off"] },
    { id: "aim", title: "Puntería 1:1", desc: "El ratón se mueve exactamente lo que tú lo mueves, sin aceleración.", icon: I.mouse, tweaks: ["raw_mouse"] },
  ],
  gaming: [
    { id: "gamer", title: "Modo jugador", desc: "Sin Game Bar ni grabación de fondo, juegos con prioridad alta y sin el aviso de Shift ×5.", icon: I.pad, tweaks: ["game_bar_off", "game_enhancers", "no_sticky_keys"] },
  ],
  vivaldi: [
    { id: "viv_light", title: "Vivaldi ligero", desc: "Pestañas que hibernan, sin procesos al cerrar, sin corrector y en batería ahorra.", icon: I.leaf,
      tweaks: ["vivaldi_no_background", "vivaldi_memory_saver", "vivaldi_battery_saver", "vivaldi_no_spellcheck", "vivaldi_no_shopping"] },
    { id: "viv_smooth", title: "Vivaldi fluido", desc: "Interfaz sin animaciones lentas, scroll suave y flags de rendimiento.", icon: I.wave, tweaks: ["vivaldi_light_ui", "vivaldi_flags", "vivaldi_smooth_scroll"] },
    { id: "viv_private", title: "Vivaldi discreto", desc: "Sin métricas de Chromium ni precarga de páginas en segundo plano.", icon: I.lock, tweaks: ["vivaldi_no_metrics", "vivaldi_no_preload"] },
  ],
  brave: [
    { id: "brave_light", title: "Brave ligero", desc: "Cero procesos al cerrar, pestañas que hibernan antes, ahorro en batería y sin corrector.", icon: I.feather, tweaks: ["brave_no_background", "brave_memory_saver", "brave_battery_saver", "brave_no_spellcheck"] },
    { id: "brave_clean", title: "Brave sin extras", desc: "Fuera Rewards, Wallet, VPN, Leo (IA), News y Talk: solo el navegador.", icon: I.ban, tweaks: ["brave_no_crypto", "brave_no_ai", "brave_no_news"] },
    { id: "brave_smooth", title: "Brave fluido", desc: "Flags de rendimiento por GPU, descargas en paralelo y scroll suave.", icon: I.wave, tweaks: ["brave_flags", "brave_smooth_scroll"] },
    { id: "brave_private", title: "Brave discreto", desc: "Sin estadísticas de uso ni precarga de páginas en segundo plano.", icon: I.lock, tweaks: ["brave_no_telemetry", "brave_no_preload"] },
  ],
  firefox: [
    { id: "ff_fast", title: "Firefox rápido", desc: "Pinta antes las páginas, más caché gráfica y más conexiones a la vez.", icon: I.rocket, tweaks: ["firefox_fast"] },
    { id: "ff_smooth", title: "Firefox fluido", desc: "Scroll con física suave, como en Chrome y Edge.", icon: I.wave, tweaks: ["firefox_smooth_scroll"] },
    { id: "ff_clean", title: "Firefox limpio", desc: "Sin anuncios en la nueva pestaña ni en la barra, sin recomendaciones y sin IA.", icon: I.news, tweaks: ["firefox_clean_home", "firefox_no_nags", "firefox_no_ai"] },
    { id: "ff_quiet", title: "Firefox discreto", desc: "Sin telemetría, sin estudios y sin tareas programadas de fondo.", icon: I.lock, tweaks: ["firefox_no_telemetry", "firefox_no_background"] },
  ],
  steam: [
    { id: "steam_quiet", title: "Steam que no molesta", desc: "Arranca en la bandeja y su navegador interno nunca le quita CPU a tu juego.", icon: I.tray, tweaks: ["steam_silent_start", "steam_webhelper_low_priority"] },
    { id: "steam_close", title: "La X cierra Steam", desc: "Al cerrar la ventana de Steam se cierra de verdad, sin quedarse en la bandeja (salvo si estás jugando).", icon: I.power, tweaks: ["steam_close_on_x"] },
    { id: "steam_fast", title: "Descargas rápidas", desc: "Más conexiones a la vez y sin HTTP/2: a mucha gente le multiplica la velocidad de descarga.", icon: I.rocket, tweaks: ["steam_fast_downloads"] },
  ],
};
