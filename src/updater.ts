// Actualizaciones desde las Releases de GitHub (plugin oficial de Tauri).
// Cada release va firmada: la app rechaza cualquier instalador sin la firma
// de la clave del autor.

import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { createSignal } from "solid-js";

export type UpdatePhase = "idle" | "checking" | "none" | "available" | "downloading" | "error";

export const [phase, setPhase] = createSignal<UpdatePhase>("idle");
export const [update, setUpdate] = createSignal<Update | null>(null);
export const [progress, setProgress] = createSignal(0);
export const [updateError, setUpdateError] = createSignal("");

export async function checkForUpdates(): Promise<Update | null> {
  setPhase("checking");
  try {
    const u = await check();
    setUpdate(u);
    setPhase(u ? "available" : "none");
    return u;
  } catch (e) {
    setUpdateError(String(e));
    setPhase("error");
    return null;
  }
}

/** Descarga, instala y reinicia Snappy en la nueva versión. */
export async function installAndRestart() {
  const u = update();
  if (!u) return;
  setPhase("downloading");
  let total = 0;
  let done = 0;
  try {
    await u.downloadAndInstall((ev) => {
      if (ev.event === "Started") total = ev.data.contentLength ?? 0;
      if (ev.event === "Progress") {
        done += ev.data.chunkLength;
        if (total) setProgress(done / total);
      }
    });
    await relaunch();
  } catch (e) {
    setUpdateError(String(e));
    setPhase("error");
  }
}
