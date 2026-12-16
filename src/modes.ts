// Modos: perfiles de Snappy que se eligen en un clic (página Modos o el
// selector de la barra de título) y se aplican paso a paso, a la vista.

import { createSignal } from "solid-js";
import { createStore } from "solid-js/store";
import { api } from "./api";
import { refreshAll, setNeedsExplorer, setNeedsReboot, setStates, states, tweaks } from "./store";

export interface Mode {
  id: string;
  name: string;
  tagline: string;
  block: string;
  icon: string;
  impact: [string, number][]; // 0-5
  highlights: string[];
}

export const MODES: Mode[] = [
  {
    id: "performance",
    name: "Performance",
    tagline: "Máximo FPS y mínima latencia. Lo que usan los jugadores de esports.",
    block: "optimize",
    icon: "M13 2L4 14h7l-1 8 9-12h-7z",
    impact: [["Rendimiento", 5], ["Latencia", 5], ["Privacidad", 3], ["Estética", 1]],
    highlights: ["Energía al máximo", "Prioridad a juegos", "Red sin Nagle", "Ratón 1:1"],
  },
  {
    id: "smooth",
    name: "Smooth",
    tagline: "Todo responde al milisegundo sin perder lo bonito. Fluido de verdad.",
    block: "apps",
    icon: "M2 12c3-4 5-4 8 0s5 4 8 0 3-2 4-2",
    impact: [["Fluidez", 5], ["Rendimiento", 4], ["Estética", 4], ["Privacidad", 3]],
    highlights: ["Menús instantáneos", "Explorador al momento", "Scroll suave", "Sin anuncios"],
  },
  {
    id: "clean_desktop",
    name: "Escritorio limpio",
    tagline: "Minimalista y en calma: sin iconos, sin anuncios, sin distracciones.",
    block: "personalize",
    icon: "M12 3l1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z",
    impact: [["Estética", 5], ["Calma", 5], ["Privacidad", 3], ["Rendimiento", 2]],
    highlights: ["Escritorio vacío", "Menú clásico", "Sin Copilot", "Modo oscuro"],
  },
  {
    id: "balanced",
    name: "Equilibrado",
    tagline: "Lo más seguro de cada lado. Mejora todo un poco, sin contrapartidas.",
    block: "gaming",
    icon: "M12 3v18M5 7h14M7 7l-3 7a3 3 0 0 0 6 0zM17 7l-3 7a3 3 0 0 0 6 0z",
    impact: [["Rendimiento", 3], ["Fluidez", 3], ["Privacidad", 4], ["Estética", 3]],
    highlights: ["Juegos más fluidos", "Menos rastreo", "100 % seguro"],
  },
];

export type StepState = "pending" | "running" | "ok" | "already" | "skipped" | "error";
export interface Step { id: string; name: string; state: StepState; note?: string }

let profileMap: Record<string, string[]> | null = null;
export async function modeTweaks(id: string) {
  profileMap ??= await api.listProfiles();
  return profileMap[id] ?? [];
}

const MODE_KEY = "snappy.mode";
export const [currentMode, setCurrentMode] = createSignal<string | null>(localStorage.getItem(MODE_KEY));
export const [running, setRunning] = createSignal<Mode | null>(null);
export const [steps, setSteps] = createStore<Step[]>([]);
export const [done, setDone] = createSignal(false);
export const [flags, setFlags] = createSignal({ explorer: false, pc: false });

/** Aplica un modo tweak a tweak, con un ritmo mínimo para que se pueda seguir con la vista. */
export async function runMode(mode: Mode) {
  if (running()) return;
  const ids = await modeTweaks(mode.id);
  setSteps(ids.map((id) => ({ id, name: tweaks().find((t) => t.id === id)?.name ?? id, state: "pending" as StepState })));
  setDone(false);
  setFlags({ explorer: false, pc: false });
  setRunning(mode);

  for (let i = 0; i < ids.length; i++) {
    const t = tweaks().find((x) => x.id === ids[i]);
    setSteps(i, "state", "running");
    const started = performance.now();
    if (!t || !t.available) {
      setSteps(i, { state: "skipped", note: t?.unavailableReason ?? "no aplica" });
    } else if (states[t.id]) {
      setSteps(i, "state", "already");
    } else {
      try {
        const r = await api.setTweak(t.id, true);
        setStates(t.id, r.enabled);
        setSteps(i, "state", "ok");
        setFlags((f) => ({ explorer: f.explorer || r.restartExplorer, pc: f.pc || r.restartPc }));
      } catch (e) {
        setSteps(i, { state: "error", note: String(e) });
      }
    }
    const wait = 80 - (performance.now() - started);
    if (wait > 0) await new Promise((r) => setTimeout(r, wait));
  }
  setDone(true);
  setCurrentMode(mode.id);
  localStorage.setItem(MODE_KEY, mode.id);
  if (flags().explorer) setNeedsExplorer(true);
  if (flags().pc) setNeedsReboot(true);
  refreshAll();
}

export function closeRun() {
  setRunning(null);
}

export function forgetMode() {
  setCurrentMode(null);
  localStorage.removeItem(MODE_KEY);
}
