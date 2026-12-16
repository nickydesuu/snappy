import { createResource, For, Show } from "solid-js";
import { Icon } from "../components/Icon";
import { currentMode, modeTweaks, MODES, runMode, running, type Mode } from "../modes";
import { states, tweaks } from "../store";

function ModeCard(props: { mode: Mode }) {
  const [ids] = createResource(() => props.mode.id, modeTweaks);
  const list = () => (ids() ?? []).map((id) => tweaks().find((t) => t.id === id)).filter((t) => t?.available);
  const active = () => list().filter((t) => states[t!.id]).length;
  const pct = () => (list().length ? Math.round((active() / list().length) * 100) : 0);
  const isCurrent = () => currentMode() === props.mode.id;

  return (
    <article class={`card mode-card block-${props.mode.block}`} classList={{ current: isCurrent() }}>
      <div class="mc-art">
        <div class="pc-orb" />
        <div class="pc-orb pc-orb-2" />
        <div class="pc-grid" />
        <div class="pc-icon"><Icon d={props.mode.icon} size={40} /></div>
        <Show when={isCurrent()}><span class="mc-badge">Activo</span></Show>
      </div>
      <div class="mc-body">
        <h2 class="pc-title">{props.mode.name}</h2>
        <p class="pc-tag">{props.mode.tagline}</p>
        <div class="pc-impact">
          <For each={props.mode.impact}>
            {([label, level], row) => (
              <div class="pc-impact-row">
                <span>{label}</span>
                <div class="pips">
                  <For each={[0, 1, 2, 3, 4]}>
                    {(p) => <i classList={{ on: p < level }} style={{ "--d": `${row() * 60 + p * 35}ms` }} />}
                  </For>
                </div>
              </div>
            )}
          </For>
        </div>
        <div class="mc-foot">
          <span class="mc-coverage"><b>{pct()}%</b> ya en tu PC</span>
          <button class="btn btn-accent pc-apply" disabled={!!running()} onClick={() => runMode(props.mode)}>
            {isCurrent() ? "Volver a aplicar" : "Activar"} <span class="arrow">→</span>
          </button>
        </div>
      </div>
    </article>
  );
}

export function ModesPage() {
  return (
    <div class="mode-grid">
      <For each={MODES}>{(m) => <ModeCard mode={m} />}</For>
    </div>
  );
}
