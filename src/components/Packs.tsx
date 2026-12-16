import { createSignal, For, Show } from "solid-js";
import { PACKS, type Pack } from "../packs";
import type { Section } from "../sections";
import { busy, setMany, states, toast, tweaks } from "../store";
import { Icon } from "./Icon";
import { TweakCard } from "./TweakCard";

function PackCard(props: { pack: Pack }) {
  const [working, setWorking] = createSignal(false);
  const list = () => props.pack.tweaks.map((id) => tweaks().find((t) => t.id === id)).filter((t) => t?.available);
  const total = () => list().length;
  const on = () => list().filter((t) => states[t!.id]).length;
  const full = () => total() > 0 && on() === total();
  const running = () => working() || list().some((t) => busy[t!.id]);
  const reason = () => props.pack.tweaks.map((id) => tweaks().find((t) => t.id === id)?.unavailableReason).find(Boolean);

  const toggle = async () => {
    if (running() || !total()) return;
    setWorking(true);
    const failed = await setMany(props.pack.tweaks, !full());
    setWorking(false);
    if (failed.length) toast(`${props.pack.title}: no se pudo con ${failed.join(", ")}`, "error");
  };

  return (
    <article class="pack card" classList={{ on: full(), partial: on() > 0 && !full(), working: running(), off: !total() }}>
      <div class="pack-icon"><Icon d={props.pack.icon} size={26} /></div>
      <div class="pack-text">
        <h3>{props.pack.title}</h3>
        <p>{total() ? props.pack.desc : reason() ?? "No disponible en este PC"}</p>
      </div>
      <div class="pack-foot">
        <span class="pack-state">
          {full() ? "Activo" : on() > 0 ? `${on()} de ${total()}` : total() === 1 ? "1 ajuste" : `${total()} ajustes`}
        </span>
        <button class="pack-btn" disabled={running() || !total()} onClick={toggle}>
          {running() ? <span class="spinner" /> : full() ? "Quitar" : "Activar"}
        </button>
      </div>
      <div class="pack-progress" style={{ transform: `scaleX(${total() ? on() / total() : 0})` }} />
    </article>
  );
}

/** Packs de la sección + ajustes individuales plegados (para quien quiera afinar). */
export function PackPage(props: { section: Section }) {
  const [open, setOpen] = createSignal(false);
  const packs = () => PACKS[props.section.id] ?? [];
  const individual = () => tweaks().filter((t) => t.category === props.section.category);
  return (
    <div class="stack">
      <div class="pack-grid">
        <For each={packs()}>{(p) => <PackCard pack={p} />}</For>
      </div>
      <Show when={individual().length}>
        <button class="fine-tune" classList={{ open: open() }} onClick={() => setOpen(!open())}>
          <span>Ajustes individuales</span>
          <small>{individual().length}</small>
          <svg viewBox="0 0 24 24" width="16" height="16"><path d="M6 9l6 6 6-6" /></svg>
        </button>
        <Show when={open()}>
          <div class="tweak-grid compact">
            <For each={individual()}>{(t) => <TweakCard tweak={t} />}</For>
          </div>
        </Show>
      </Show>
    </div>
  );
}
