import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { currentMode, forgetMode, MODES, runMode } from "../modes";
import { revertAll } from "../store";
import { Icon, ICONS } from "./Icon";

/** Selector de modo en la barra de título: «Modo: Smooth ▾». */
export function ModeMenu() {
  const [open, setOpen] = createSignal(false);
  const [confirm, setConfirm] = createSignal(false);
  const current = () => MODES.find((m) => m.id === currentMode());
  let root!: HTMLDivElement;

  const onDoc = (e: MouseEvent) => {
    if (!root.contains(e.target as Node)) setOpen(false);
  };
  onMount(() => document.addEventListener("mousedown", onDoc));
  onCleanup(() => document.removeEventListener("mousedown", onDoc));

  const restore = async () => {
    if (!confirm()) {
      setConfirm(true);
      setTimeout(() => setConfirm(false), 3000);
      return;
    }
    setConfirm(false);
    setOpen(false);
    await revertAll();
    forgetMode();
  };

  return (
    <div class="mode-menu" ref={root}>
      <button class={`mode-trigger block-${current()?.block ?? "system"}`} classList={{ open: open() }} onClick={() => setOpen(!open())}>
        <Icon d={current()?.icon ?? MODES[0].icon} size={14} />
        <span>{current() ? current()!.name : "Elegir modo"}</span>
        <svg class="chev" viewBox="0 0 24 24" width="14" height="14"><path d="M6 9l6 6 6-6" /></svg>
      </button>
      <Show when={open()}>
        <div class="mode-pop card">
          <For each={MODES}>
            {(m) => (
              <button
                class={`mode-opt block-${m.block}`}
                classList={{ active: m.id === currentMode() }}
                onClick={() => {
                  setOpen(false);
                  runMode(m);
                }}
              >
                <span class="mode-opt-icon"><Icon d={m.icon} size={18} /></span>
                <span class="mode-opt-text"><b>{m.name}</b><small>{m.tagline}</small></span>
              </button>
            )}
          </For>
          <button class="mode-opt mode-restore" onClick={restore}>
            <span class="mode-opt-icon"><Icon d={ICONS.undo} size={18} /></span>
            <span class="mode-opt-text">
              <b>{confirm() ? "¿Seguro? Pulsa otra vez" : "Windows original"}</b>
              <small>Deshace todo lo que ha cambiado Snappy</small>
            </span>
          </button>
        </div>
      </Show>
    </div>
  );
}
