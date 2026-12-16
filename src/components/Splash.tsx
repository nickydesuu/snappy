import { createSignal, For, onMount, Show } from "solid-js";
import isotype from "../assets/isotype.png";

const WORD = "Bienvenido";

/**
 * Bienvenida al abrir: ~1 s en total y solo `transform`/`opacity`, así que
 * va a la tasa de refresco del monitor. No bloquea: la app ya está cargando
 * debajo y los clics atraviesan la capa mientras se desvanece.
 */
export function Splash() {
  const [leaving, setLeaving] = createSignal(false);
  const [gone, setGone] = createSignal(false);
  onMount(() => {
    setTimeout(() => setLeaving(true), 820);
    setTimeout(() => setGone(true), 1120);
  });
  return (
    <Show when={!gone()}>
      <div class="splash" classList={{ leaving: leaving() }} aria-hidden="true">
        <div class="splash-glow" />
        <img class="splash-logo" src={isotype} alt="" width="92" height="92" />
        <div class="splash-word">
          <For each={[...WORD]}>{(ch, i) => <span style={{ "--i": i() }}>{ch}</span>}</For>
        </div>
        <div class="splash-line" />
      </div>
    </Show>
  );
}
