import { For, Show } from "solid-js";
import { closeRun, done, flags, running, steps, type StepState } from "../modes";
import { restartExplorer } from "../store";
import { Icon } from "./Icon";

const NOTE: Record<StepState, string> = {
  pending: "", running: "aplicando…", ok: "aplicado", already: "ya estaba", skipped: "no aplica", error: "error",
};

/** Panel global que enseña en directo cómo se aplica un modo, ajuste a ajuste. */
export function RunPanel() {
  const finished = () => steps.filter((s) => s.state !== "pending" && s.state !== "running").length;
  const count = (st: StepState) => steps.filter((s) => s.state === st).length;
  const pct = () => (steps.length ? finished() / steps.length : 0);

  return (
    <Show when={running()}>
      {(mode) => (
        <div class="run-backdrop">
          <div class={`card run-panel block-${mode().block}`}>
            <header class="run-head">
              <div class="run-icon" classList={{ done: done() }}>
                <Show when={done()} fallback={<Icon d={mode().icon} size={26} />}>
                  <svg viewBox="0 0 24 24" width="28" height="28"><path class="check-draw" d="M5 12.5l4.5 4.5L19 7.5" /></svg>
                </Show>
              </div>
              <div>
                <h2>{done() ? `Modo ${mode().name} activado` : `Activando ${mode().name}…`}</h2>
                <p>{finished()} de {steps.length} ajustes</p>
              </div>
            </header>
            <div class="meter run-meter"><div class="meter-fill" style={{ transform: `scaleX(${pct()})` }} /></div>

            <ul class="run-list">
              <For each={steps}>
                {(s) => (
                  <li class={`run-step ${s.state}`}>
                    <span class="run-dot" />
                    <span class="run-name">{s.name}</span>
                    <span class="run-note">{s.note ?? NOTE[s.state]}</span>
                  </li>
                )}
              </For>
            </ul>

            <Show when={done()}>
              <footer class="run-summary">
                <div class="run-counts">
                  <span class="c-ok"><b>{count("ok")}</b> aplicados</span>
                  <span><b>{count("already")}</b> ya activos</span>
                  <span><b>{count("skipped")}</b> no aplican</span>
                  <Show when={count("error")}><span class="c-err"><b>{count("error")}</b> con error</span></Show>
                </div>
                <Show when={flags().pc}><p class="note">Algunos cambios se completan al reiniciar el PC.</p></Show>
                <div class="row-gap">
                  <Show when={flags().explorer}>
                    <button class="btn btn-ghost" onClick={restartExplorer}>Reiniciar Explorador</button>
                  </Show>
                  <button class="btn btn-accent" onClick={closeRun}>Listo</button>
                </div>
              </footer>
            </Show>
          </div>
        </div>
      )}
    </Show>
  );
}
