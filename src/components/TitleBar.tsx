import { getCurrentWindow } from "@tauri-apps/api/window";
import { Show } from "solid-js";
import { goTo, page, setPaletteOpen } from "../store";
import { phase } from "../updater";
import { Icon, ICONS } from "./Icon";

// Barra de título propia: se arrastra desde cualquier zona vacía y el doble clic maximiza.
export function TitleBar() {
  const win = getCurrentWindow();
  return (
    <header class="titlebar" data-tauri-drag-region>
      <button class="search-pill" onClick={() => setPaletteOpen(true)}>
        <Icon d={ICONS.search} size={14} />
        <span>Buscar tweaks…</span>
        <kbd>Ctrl K</kbd>
      </button>
      <div class="window-controls">
        <button
          class="wc wc-settings"
          classList={{ active: page() === "settings" }}
          aria-label="Ajustes (Ctrl+,)"
          title="Ajustes (Ctrl+,)"
          onClick={() => goTo("settings")}
        >
          <Icon d={ICONS.gear} size={16} />
          <Show when={phase() === "available"}><i class="update-dot" /></Show>
        </button>
        <button class="wc" aria-label="Minimizar" onClick={() => win.minimize()}>
          <Icon d={ICONS.min} size={14} />
        </button>
        <button class="wc" aria-label="Maximizar" onClick={() => win.toggleMaximize()}>
          <Icon d={ICONS.max} size={12} />
        </button>
        <button class="wc wc-close" aria-label="Cerrar" onClick={() => win.close()}>
          <Icon d={ICONS.close} size={14} />
        </button>
      </div>
    </header>
  );
}
