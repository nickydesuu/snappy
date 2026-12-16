// Estado global de la app con señales de Solid (reactividad fina, sin Virtual DOM).

import { createSignal } from "solid-js";
import { createStore, produce } from "solid-js/store";
import { api, type AppStatus, type SystemInfo, type TweakInfo } from "./api";
import { sectionById } from "./sections";

const CACHE_KEY = "snappy.cache.v1";

interface Cache {
  tweaks: TweakInfo[];
  states: Record<string, boolean>;
}

function readCache(): Cache {
  try {
    return JSON.parse(localStorage.getItem(CACHE_KEY) ?? "") as Cache;
  } catch {
    return { tweaks: [], states: {} };
  }
}

// Arrancamos con lo último que vimos → la ventana pinta al instante.
const cached = readCache();

export const [tweaks, setTweaks] = createSignal<TweakInfo[]>(cached.tweaks);
export const [states, setStates] = createStore<Record<string, boolean>>(cached.states);
export const [busy, setBusy] = createStore<Record<string, boolean>>({});
export const [page, setPage] = createSignal("home");
export const [highlight, setHighlight] = createSignal<string | null>(null);
export const [paletteOpen, setPaletteOpen] = createSignal(false);
export const [needsExplorer, setNeedsExplorer] = createSignal(false);
export const [needsReboot, setNeedsReboot] = createSignal(false);
export const [sysInfo, setSysInfo] = createSignal<SystemInfo | null>(null);
export const [status, setStatus] = createSignal<AppStatus | null>(null);

function saveCache() {
  localStorage.setItem(CACHE_KEY, JSON.stringify({ tweaks: tweaks(), states: { ...states } }));
}

// ───────── Avisos (toasts) ─────────

export type ToastKind = "ok" | "error" | "info";
export interface Toast { id: number; kind: ToastKind; text: string }
export const [toasts, setToasts] = createSignal<Toast[]>([]);
let toastSeq = 0;

export function toast(text: string, kind: ToastKind = "info") {
  const id = ++toastSeq;
  setToasts((t) => [...t, { id, kind, text }]);
  setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), kind === "error" ? 6000 : 3200);
}

// ───────── Acciones ─────────

/** Carga en paralelo, sin bloquear la interfaz. */
export async function refreshAll() {
  const [list, st] = await Promise.allSettled([api.listTweaks(), api.getStates()]);
  if (list.status === "fulfilled") setTweaks(list.value);
  if (st.status === "fulfilled") setStates(st.value);
  saveCache();
  api.systemInfo().then(setSysInfo).catch(() => {});
  api.appStatus().then(setStatus).catch(() => {});
}

/**
 * UI optimista: el interruptor cambia en 0 ms y Rust trabaja detrás.
 * Si falla, se devuelve al estado anterior y se avisa.
 */
export async function toggleTweak(t: TweakInfo) {
  if (busy[t.id] || !t.available) return;
  const prev = !!states[t.id];
  const next = !prev;
  setStates(t.id, next);
  setBusy(t.id, true);
  try {
    const r = await api.setTweak(t.id, next);
    setStates(t.id, r.enabled);
    if (r.restartExplorer) setNeedsExplorer(true);
    if (r.restartPc) setNeedsReboot(true);
    saveCache();
    api.appStatus().then(setStatus).catch(() => {});
  } catch (e) {
    setStates(t.id, prev);
    toast(`${t.name}: ${e}`, "error");
  } finally {
    setBusy(t.id, false);
  }
}

/**
 * Aplica (`on`) o quita varios tweaks seguidos. Se salta los que no aplican
 * a tu hardware o ya están como se pide. Devuelve los nombres que fallaron.
 */
export async function setMany(ids: string[], on: boolean): Promise<string[]> {
  const failed: string[] = [];
  for (const id of ids) {
    const t = tweaks().find((x) => x.id === id);
    if (!t || !t.available || !!states[id] === on || busy[id]) continue;
    setBusy(id, true);
    try {
      const r = await api.setTweak(id, on);
      setStates(id, r.enabled);
      if (r.restartExplorer) setNeedsExplorer(true);
      if (r.restartPc) setNeedsReboot(true);
    } catch {
      failed.push(t.name);
    } finally {
      setBusy(id, false);
    }
  }
  saveCache();
  api.appStatus().then(setStatus).catch(() => {});
  return failed;
}

export async function restartExplorer() {
  try {
    await api.restartExplorer();
    setNeedsExplorer(false);
    toast("Explorador reiniciado", "ok");
  } catch (e) {
    toast(`No se pudo reiniciar el Explorador: ${e}`, "error");
  }
}

export async function revertAll() {
  try {
    const n = await api.revertAll();
    setStates(produce((s) => { for (const k in s) s[k] = false; }));
    await refreshAll();
    toast(n ? `Revertidos ${n} tweaks a su estado original` : "No había nada que revertir", "ok");
  } catch (e) {
    toast(`Error al revertir: ${e}`, "error");
  }
}

/** Última pestaña visitada de cada grupo de la barra lateral. */
const lastInGroup: Record<string, string> = {};

export function goToGroup(group: string, first: string) {
  setPage(lastInGroup[group] ?? first);
}

export function goTo(sectionId: string, tweakId?: string) {
  setPage(sectionId);
  const s = sectionById(sectionId);
  lastInGroup[s.group] = s.id;
  if (tweakId) {
    setHighlight(tweakId);
    setTimeout(() => setHighlight(null), 1400);
  }
}
