import { createEffect, Show } from "solid-js";
import type { TweakInfo } from "../api";
import { busy, highlight, states, status, toggleTweak } from "../store";

export function Toggle(props: { on: boolean; busy?: boolean; disabled?: boolean; label: string; onChange: () => void }) {
  return (
    <button
      role="switch"
      aria-checked={props.on}
      aria-label={props.label}
      disabled={props.disabled}
      class="toggle"
      classList={{ on: props.on, busy: props.busy }}
      onClick={(e) => {
        e.stopPropagation();
        props.onChange();
      }}
    >
      <span class="toggle-fill" />
      <span class="toggle-knob" />
    </button>
  );
}

export function TweakCard(props: { tweak: TweakInfo }) {
  let el!: HTMLDivElement;
  const t = () => props.tweak;
  const noAdmin = () => t().needsAdmin && status() && !status()!.elevated;

  // Si llegamos desde el buscador, centramos la tarjeta y la iluminamos.
  createEffect(() => {
    if (highlight() === t().id) el.scrollIntoView({ block: "center", behavior: "smooth" });
  });

  return (
    <div
      ref={el}
      class="card tweak"
      classList={{ applied: !!states[t().id], flash: highlight() === t().id, unavailable: !t().available }}
      onClick={() => toggleTweak(t())}
    >
      <div class="tweak-text">
        <div class="tweak-name">{t().name}</div>
        <div class="tweak-desc">{t().description}</div>
        <div class="badges">
          <Show when={!t().available}>
            <span class="badge">{t().unavailableReason}</span>
          </Show>
          <Show when={t().risk === "advanced"}>
            <span class="badge badge-adv">Avanzado</span>
          </Show>
          <Show when={t().restartExplorer}>
            <span class="badge">Reinicia Explorador</span>
          </Show>
          <Show when={t().restartPc}>
            <span class="badge">Requiere reinicio</span>
          </Show>
          <Show when={noAdmin()}>
            <span class="badge badge-warn">Necesita admin</span>
          </Show>
        </div>
      </div>
      <Toggle
        on={!!states[t().id]}
        busy={busy[t().id]}
        disabled={!t().available}
        label={t().name}
        onChange={() => toggleTweak(t())}
      />
    </div>
  );
}
