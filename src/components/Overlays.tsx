import { For, Show } from "solid-js";
import { goTo, needsExplorer, needsReboot, restartExplorer, setNeedsReboot, status, toasts } from "../store";
import { installAndRestart, phase, update } from "../updater";
import { Icon, ICONS } from "./Icon";

export function Toasts() {
  return (
    <div class="toasts">
      <For each={toasts()}>{(t) => <div class={`toast toast-${t.kind}`}>{t.text}</div>}</For>
    </div>
  );
}

/** Avisos fijos abajo: actualización, reinicios pendientes y falta de permisos. */
export function Banners() {
  return (
    <div class="banners">
      <Show when={phase() === "available" || phase() === "downloading"}>
        <div class="banner banner-update">
          <Icon d={ICONS.download} size={16} />
          <span>Snappy {update()?.version} está disponible.</span>
          <button class="btn btn-ghost" onClick={() => goTo("settings")}>Ver novedades</button>
          <button class="btn btn-accent" disabled={phase() === "downloading"} onClick={installAndRestart}>
            {phase() === "downloading" ? "Actualizando…" : "Actualizar y reiniciar"}
          </button>
        </div>
      </Show>
      <Show when={status() && !status()!.elevated}>
        <div class="banner banner-warn">
          <Icon d={ICONS.warn} size={16} />
          <span>Snappy no tiene permisos de administrador: los ajustes del sistema fallarán.</span>
        </div>
      </Show>
      <Show when={needsExplorer()}>
        <div class="banner">
          <Icon d={ICONS.refresh} size={16} />
          <span>Algunos cambios se verán al reiniciar el Explorador.</span>
          <button class="btn btn-accent" onClick={restartExplorer}>Reiniciar ahora</button>
        </div>
      </Show>
      <Show when={needsReboot()}>
        <div class="banner">
          <Icon d={ICONS.refresh} size={16} />
          <span>Hay cambios que se aplicarán al reiniciar el PC.</span>
          <button class="btn btn-ghost" onClick={() => setNeedsReboot(false)}>Entendido</button>
        </div>
      </Show>
    </div>
  );
}
