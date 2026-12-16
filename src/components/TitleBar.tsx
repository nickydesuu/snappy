import { getCurrentWindow } from "@tauri-apps/api/window";
import { setPaletteOpen } from "../store";
import { Icon, ICONS } from "./Icon";
import { ModeMenu } from "./ModeMenu";

// Barra de título propia: se arrastra desde cualquier zona vacía y el doble clic maximiza.
export function TitleBar() {
  const win = getCurrentWindow();
  return (
    <header class="titlebar" data-tauri-drag-region>
      <div class="titlebar-left">
        <button class="search-pill" onClick={() => setPaletteOpen(true)}>
          <Icon d={ICONS.search} size={14} />
          <span>Buscar…</span>
          <kbd>Ctrl K</kbd>
        </button>
        <ModeMenu />
      </div>
      <div class="window-controls">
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
