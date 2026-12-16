import { createSignal, For, onMount, Show } from "solid-js";
import { api } from "../api";
import { setNeedsExplorer, toast } from "../store";

const SWATCHES: [string, string][] = [
  ["Snappy", "#2CE6D8"],
  ["Violeta", "#7B3FE4"],
  ["Lima", "#B8F22C"],
  ["Magenta", "#F21B7F"],
  ["Océano", "#3B82F6"],
  ["Menta", "#34D399"],
  ["Ámbar", "#F5A524"],
  ["Coral", "#FF6B6B"],
  ["Hielo", "#A5B4FC"],
  ["Grafito", "#64748B"],
];

/** Paleta de Windows con vista previa en vivo de un mini escritorio. */
export function PalettePicker() {
  const [color, setColor] = createSignal("#2CE6D8");
  const [taskbar, setTaskbar] = createSignal(true);
  const [borders, setBorders] = createSignal(true);
  const [custom, setCustom] = createSignal(false);
  const [busy, setBusy] = createSignal(false);

  onMount(async () => {
    const c = await api.paletteCurrent().catch(() => null);
    if (!c) return;
    if (c.color) setColor(c.color);
    setTaskbar(c.taskbar || !c.custom);
    setBorders(c.borders || !c.custom);
    setCustom(c.custom);
  });

  const apply = async () => {
    setBusy(true);
    try {
      await api.paletteApply(color(), taskbar(), borders());
      setCustom(true);
      setNeedsExplorer(true);
      toast("Paleta aplicada a Windows", "ok");
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setBusy(false);
    }
  };

  const reset = async () => {
    setBusy(true);
    try {
      await api.paletteReset();
      setCustom(false);
      setNeedsExplorer(true);
      const c = await api.paletteCurrent();
      if (c.color) setColor(c.color);
      toast("Colores originales restaurados", "ok");
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <section class="card palette-card" style={{ "--pc": color() }}>
      <div class="pal-preview" classList={{ borders: borders(), tinted: taskbar() }}>
        <div class="pv-wall" />
        <div class="pv-window">
          <div class="pv-title"><i /><i /><i /></div>
          <div class="pv-lines"><span /><span /><span /></div>
        </div>
        <div class="pv-start">
          <div class="pv-tiles"><b /><b /><b /><b /><b /><b /></div>
        </div>
        <div class="pv-taskbar">
          <i class="pv-logo" /><i /><i /><i class="pv-active" /><i />
        </div>
      </div>

      <div class="pal-controls">
        <div>
          <h3 class="list-title">Paleta de Windows</h3>
          <p class="note">Un color para el acento, el menú Inicio, la barra de tareas y los bordes de todas tus ventanas.</p>
        </div>
        <div class="swatches">
          <For each={SWATCHES}>
            {([name, hex]) => (
              <button
                class="swatch"
                classList={{ active: color().toUpperCase() === hex }}
                style={{ "--c": hex }}
                title={name}
                aria-label={name}
                onClick={() => setColor(hex)}
              />
            )}
          </For>
          <label class="swatch swatch-custom" title="Elegir cualquier color">
            <input type="color" value={color()} onInput={(e) => setColor(e.currentTarget.value.toUpperCase())} />
          </label>
        </div>
        <div class="pal-options">
          <label class="inline-check">
            <input type="checkbox" checked={taskbar()} onChange={(e) => setTaskbar(e.currentTarget.checked)} />
            Teñir Inicio y barra de tareas
          </label>
          <label class="inline-check">
            <input type="checkbox" checked={borders()} onChange={(e) => setBorders(e.currentTarget.checked)} />
            Bordes y barras de título
          </label>
        </div>
        <div class="row-gap">
          <button class="btn btn-accent pal-apply" disabled={busy()} onClick={apply}>Aplicar paleta</button>
          <Show when={custom()}>
            <button class="btn btn-ghost" disabled={busy()} onClick={reset}>Colores originales</button>
          </Show>
        </div>
      </div>
    </section>
  );
}
