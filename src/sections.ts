import type { Category } from "./api";

export type Block = "personalize" | "optimize" | "gaming" | "apps" | "tools" | "system";

export interface Section {
  id: string;
  label: string;
  subtitle: string;
  block: Block;
  icon: string; // path SVG (24x24, trazo)
  category?: Category;
}

// Iconos dibujados a mano en SVG de trazo: cero dependencias y nitidez a cualquier DPI.
export const SECTIONS: Section[] = [
  { id: "home", label: "Inicio", subtitle: "Estado de tu PC y de Snappy", block: "system",
    icon: "M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" },
  { id: "profiles", label: "Perfiles de 1 clic", subtitle: "Aplica un conjunto de tweaks de golpe", block: "system",
    icon: "M5 4h14v16l-7-4-7 4z" },

  { id: "taskbar", label: "Barra de tareas", subtitle: "Alineación, botones, transparencia y opciones ocultas", block: "personalize", category: "taskbar",
    icon: "M3 17h18v3H3zM6 18.5h2M10 18.5h2M14 18.5h2" },
  { id: "explorer", label: "Explorador", subtitle: "Menú contextual, panel lateral y velocidad", block: "personalize", category: "explorer",
    icon: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" },
  { id: "desktop", label: "Escritorio y bloqueo", subtitle: "Accesos directos, inicio de sesión y notificaciones", block: "personalize", category: "desktop",
    icon: "M3 5h18v11H3zM8 20h8M12 16v4" },
  { id: "appearance", label: "Apariencia", subtitle: "Modo oscuro, colores de acento, transparencias y efectos", block: "personalize", category: "appearance",
    icon: "M12 3a9 9 0 1 0 9 9c0-1.5-1.5-2-3-2h-2a2 2 0 0 1-2-2V6c0-1.5-.5-3-2-3zM7.5 11h.01M9.5 7.5h.01M14.5 7.5h.01" },
  { id: "declutter", label: "Limpieza de interfaz", subtitle: "Fuera anuncios, sugerencias, Copilot y Bing", block: "personalize", category: "declutter",
    icon: "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3" },

  { id: "latency", label: "FPS y latencia", subtitle: "Planificador, energía, interrupciones y GPU", block: "optimize", category: "latency",
    icon: "M13 2L4 14h7l-1 8 9-12h-7z" },
  { id: "network", label: "Red y ping", subtitle: "Pila TCP/IP, adaptador de red y DNS", block: "optimize", category: "network",
    icon: "M2 9a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5h.01" },
  { id: "system", label: "Sistema", subtitle: "Servicios, memoria, almacenamiento y navegadores", block: "optimize", category: "system",
    icon: "M4 6h16v12H4zM8 10h8M8 14h5" },
  { id: "privacy", label: "Privacidad", subtitle: "Telemetría, anuncios y rastreo", block: "optimize", category: "privacy",
    icon: "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z" },
  { id: "advanced", label: "Avanzado", subtitle: "Más rendimiento con contrapartidas: lee cada descripción", block: "optimize", category: "advanced",
    icon: "M12 3l10 18H2zM12 10v5M12 18h.01" },

  { id: "gaming", label: "Juegos", subtitle: "Perfiles por juego, Game Bar y prioridades", block: "gaming", category: "gaming",
    icon: "M6 9h4M8 7v4M15 10h.01M18 8h.01M7 5h10a5 5 0 0 1 5 5v1a5 5 0 0 1-9 3h-2a5 5 0 0 1-9-3v-1a5 5 0 0 1 5-5z" },
  { id: "benchmark", label: "Snappy Benchmark", subtitle: "Mide FPS, frametimes, lows y CPU antes y después de optimizar", block: "gaming",
    icon: "M4 20V10M10 20V4M16 20v-7M22 20H2" },
  { id: "monitor", label: "Monitor", subtitle: "CPU, GPU, RAM y temperatura en tiempo real · Alt+H para el overlay", block: "gaming",
    icon: "M3 12h4l3-7 4 14 3-7h4" },

  { id: "vivaldi", label: "Vivaldi", subtitle: "Navegador al máximo: memoria, procesos, flags e interfaz", block: "apps", category: "vivaldi",
    icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM8 9l4 7 4-7" },
  { id: "steam", label: "Steam", subtitle: "Cliente de Steam ligero: arranque, prioridad, limpieza y ajustes", block: "apps", category: "steam",
    icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM15 8.5a2.5 2.5 0 1 1 0 .01M8 15l4-2" },

  { id: "maintenance", label: "Mantenimiento", subtitle: "Limpieza, discos, reparación del sistema y drivers", block: "tools",
    icon: "M14 7l3-3 3 3-3 3M17 4l-9 9M4 20l5-1 9-9-4-4-9 9z" },
  { id: "debloat", label: "Desinstalar apps", subtitle: "Quita las apps preinstaladas que no usas", block: "tools",
    icon: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM15 15l4 4M19 15l-4 4" },

  { id: "backups", label: "Copias y restaurar", subtitle: "Punto de restauración y deshacer cambios", block: "system",
    icon: "M3 12a9 9 0 1 0 3-6.7M3 4v5h5M12 8v4l3 2" },
  { id: "settings", label: "Ajustes", subtitle: "Actualizaciones, overlay y acerca de Snappy", block: "system",
    icon: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z" },
];

export const BLOCK_LABEL: Record<Block, string> = {
  personalize: "Personalización",
  optimize: "Optimización",
  gaming: "Juegos",
  apps: "Apps",
  tools: "Herramientas",
  system: "",
};

export const sectionById = (id: string) => SECTIONS.find((s) => s.id === id) ?? SECTIONS[0];
export const sectionForCategory = (c: Category) => SECTIONS.find((s) => s.category === c)!;
