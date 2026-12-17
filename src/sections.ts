import type { Category } from "./api";
import { ICONS } from "./components/Icon";

/** Grupo = entrada de la barra lateral. Sus secciones son pestañas dentro. */
export type GroupId = "home" | "modes" | "personalize" | "optimize" | "gaming" | "apps" | "tools" | "settings";

export interface Section {
  id: string;
  label: string;
  subtitle: string;
  group: GroupId;
  category?: Category;
}

export interface Group {
  id: GroupId;
  label: string;
  icon: string;
  /** Colores de acento del grupo (clase `.block-*`). */
  block: string;
}

export const GROUPS: Group[] = [
  { id: "home", label: "Inicio", block: "system", icon: "M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" },
  { id: "modes", label: "Modos", block: "system", icon: "M13 2L4 14h7l-1 8 9-12h-7z" },
  { id: "personalize", label: "Personalizar", block: "personalize",
    icon: "M12 3a9 9 0 1 0 9 9c0-1.5-1.5-2-3-2h-2a2 2 0 0 1-2-2V6c0-1.5-.5-3-2-3zM7.5 11h.01M9.5 7.5h.01M14.5 7.5h.01" },
  { id: "optimize", label: "Optimizar", block: "optimize", icon: "M4 14a8 8 0 1 1 16 0M12 14l4-5M8 20h8" },
  { id: "gaming", label: "Juegos", block: "gaming",
    icon: "M6 9h4M8 7v4M15 10h.01M18 8h.01M7 5h10a5 5 0 0 1 5 5v1a5 5 0 0 1-9 3h-2a5 5 0 0 1-9-3v-1a5 5 0 0 1 5-5z" },
  { id: "apps", label: "Apps", block: "apps", icon: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" },
  { id: "tools", label: "Herramientas", block: "tools", icon: "M14 7l3-3 3 3-3 3M17 4l-9 9M4 20l5-1 9-9-4-4-9 9z" },
  { id: "settings", label: "Ajustes", block: "system", icon: ICONS.gear },
];

export const SECTIONS: Section[] = [
  { id: "home", label: "Hola de nuevo", subtitle: "Estado de tu PC y de Snappy", group: "home" },
  { id: "profiles", label: "Modos", subtitle: "Elige cómo quieres que se sienta tu PC y Snappy lo aplica paso a paso", group: "modes" },

  { id: "appearance", label: "Apariencia", subtitle: "Paletas de color, modo oscuro, transparencias y efectos", group: "personalize", category: "appearance" },
  { id: "taskbar", label: "Barra de tareas", subtitle: "Alineación, botones, autoocultar y opciones ocultas", group: "personalize", category: "taskbar" },
  { id: "explorer", label: "Explorador", subtitle: "Menú contextual, panel lateral y velocidad", group: "personalize", category: "explorer" },
  { id: "desktop", label: "Escritorio", subtitle: "Iconos, accesos directos, inicio de sesión y notificaciones", group: "personalize", category: "desktop" },
  { id: "declutter", label: "Sin distracciones", subtitle: "Fuera anuncios, sugerencias, Copilot y Bing", group: "personalize", category: "declutter" },

  { id: "latency", label: "FPS y latencia", subtitle: "Planificador, energía, interrupciones y GPU", group: "optimize", category: "latency" },
  { id: "network", label: "Red", subtitle: "Pila TCP/IP, adaptador de red y DNS", group: "optimize", category: "network" },
  { id: "system", label: "Sistema", subtitle: "Servicios, memoria, almacenamiento y navegadores", group: "optimize", category: "system" },
  { id: "privacy", label: "Privacidad", subtitle: "Telemetría, anuncios y rastreo", group: "optimize", category: "privacy" },
  { id: "advanced", label: "Avanzado", subtitle: "Más rendimiento con contrapartidas: lee cada descripción", group: "optimize", category: "advanced" },

  { id: "gaming", label: "Juegos", subtitle: "Perfiles por juego, Game Bar y prioridades", group: "gaming", category: "gaming" },
  { id: "benchmark", label: "Benchmark", subtitle: "Puntuación, FPS, frametimes, CPU, RAM y disco antes y después de optimizar", group: "gaming" },
  { id: "monitor", label: "Monitor", subtitle: "CPU, GPU, RAM y temperatura en tiempo real · Alt+H para el overlay", group: "gaming" },

  { id: "vivaldi", label: "Vivaldi", subtitle: "Navegador al máximo: memoria, procesos, flags e interfaz", group: "apps", category: "vivaldi" },
  { id: "brave", label: "Brave", subtitle: "Brave ligero y limpio: sin cripto, sin IA y con flags de rendimiento", group: "apps", category: "brave" },
  { id: "firefox", label: "Firefox", subtitle: "Firefox rápido, fluido y sin anuncios ni tareas de fondo", group: "apps", category: "firefox" },
  { id: "steam", label: "Steam", subtitle: "Cliente de Steam ligero: arranque, cierre total, descargas y limpieza", group: "apps", category: "steam" },

  { id: "cleanup", label: "Limpieza", subtitle: "Libera espacio de Windows y de tus apps en un clic", group: "tools" },
  { id: "rescue", label: "Rescate", subtitle: "Arreglos de un clic para los problemas más comunes de Windows 11", group: "tools" },
  { id: "debloat", label: "Desinstalar apps", subtitle: "Quita las apps preinstaladas que no usas", group: "tools" },
  { id: "backups", label: "Copias", subtitle: "Punto de restauración y deshacer cambios", group: "tools" },

  { id: "settings", label: "Ajustes", subtitle: "Actualizaciones, pantalla y acerca de Snappy", group: "settings" },
];

export const sectionById = (id: string) => SECTIONS.find((s) => s.id === id) ?? SECTIONS[0];
export const sectionForCategory = (c: Category) => SECTIONS.find((s) => s.category === c)!;
export const groupOf = (s: Section) => GROUPS.find((g) => g.id === s.group)!;
export const sectionsOf = (g: GroupId) => SECTIONS.filter((s) => s.group === g);
