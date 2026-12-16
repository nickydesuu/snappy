// Ajustes de la propia app (se guardan en %APPDATA%\Snappy\settings.json).

import { getVersion } from "@tauri-apps/api/app";
import { createSignal } from "solid-js";
import { api, type Settings } from "./api";
import { toast } from "./store";

export const [settings, setSettingsSignal] = createSignal<Settings | null>(null);
export const [version, setVersion] = createSignal("");

/** Escalas de la interfaz que se pueden elegir (0 = automática). */
export const SCALES = [0, 0.8, 0.9, 1, 1.1, 1.25] as const;

export async function loadSettings() {
  const [s, v] = await Promise.all([api.getSettings(), getVersion()]);
  setSettingsSignal(s);
  setVersion(v);
  return s;
}

export async function saveSettings(patch: Partial<Settings>) {
  const current = settings();
  if (!current) return;
  const next = { ...current, ...patch };
  setSettingsSignal(next);
  try {
    await api.setSettings(next);
  } catch (e) {
    toast(String(e), "error");
  }
}

/** Ctrl + / Ctrl − : sube o baja un paso de escala; Ctrl 0 vuelve a automática. */
export function stepScale(dir: 1 | -1 | 0) {
  if (dir === 0) return saveSettings({ uiScale: 0 });
  const steps = SCALES.filter((s) => s > 0);
  const cur = settings()?.uiScale || 1;
  const i = steps.findIndex((s) => s >= cur - 0.001);
  const next = steps[Math.min(steps.length - 1, Math.max(0, (i < 0 ? 2 : i) + dir))];
  return saveSettings({ uiScale: next });
}
