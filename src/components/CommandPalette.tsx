import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { sectionForCategory, SECTIONS } from "../sections";
import { goTo, setPaletteOpen, states, tweaks } from "../store";
import { Icon, ICONS } from "./Icon";

interface Item {
  key: string;
  title: string;
  hint: string;
  on?: boolean;
  haystack: string;
  run: () => void;
}

// Normaliza para buscar sin importar tildes ni mayúsculas ("menu" encuentra "Menú").
const norm = (s: string) => s.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

export function CommandPalette() {
  const [q, setQ] = createSignal("");
  const [sel, setSel] = createSignal(0);
  let input!: HTMLInputElement;

  const items = createMemo<Item[]>(() => {
    const words = norm(q()).split(/\s+/).filter(Boolean);
    const all: Item[] = [
      ...tweaks().map((t) => {
        const s = sectionForCategory(t.category);
        return {
          key: t.id,
          title: t.name,
          hint: s.label,
          on: !!states[t.id],
          haystack: norm(`${t.name} ${t.description} ${s.label} ${t.id}`),
          run: () => goTo(s.id, t.id),
        };
      }),
      ...SECTIONS.map((s) => ({
        key: `section:${s.id}`,
        title: `Ir a ${s.label}`,
        hint: "Sección",
        haystack: norm(`ir a ${s.label} ${s.subtitle}`),
        run: () => goTo(s.id),
      })),
    ];
    // Primero lo que coincide en el título; después lo que coincide en la descripción.
    const inTitle = (i: Item) => (words.every((w) => norm(i.title).includes(w)) ? 0 : 1);
    return all
      .filter((i) => words.every((w) => i.haystack.includes(w)))
      .sort((a, b) => inTitle(a) - inTitle(b))
      .slice(0, 9);
  });

  const close = () => setPaletteOpen(false);
  const choose = (i?: Item) => {
    if (!i) return;
    i.run();
    close();
  };

  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape") close();
    else if (e.key === "ArrowDown") { e.preventDefault(); setSel((s) => Math.min(s + 1, items().length - 1)); }
    else if (e.key === "ArrowUp") { e.preventDefault(); setSel((s) => Math.max(s - 1, 0)); }
    else if (e.key === "Enter") choose(items()[sel()]);
  };

  onMount(() => {
    input.focus();
    window.addEventListener("keydown", onKey);
  });
  onCleanup(() => window.removeEventListener("keydown", onKey));

  return (
    <div class="palette-backdrop" onClick={close}>
      <div class="palette card" onClick={(e) => e.stopPropagation()}>
        <div class="palette-input">
          <Icon d={ICONS.search} size={16} />
          <input
            ref={input}
            placeholder="Busca un tweak o una sección…"
            value={q()}
            onInput={(e) => { setQ(e.currentTarget.value); setSel(0); }}
          />
          <kbd>Esc</kbd>
        </div>
        <div class="palette-list">
          <For each={items()} fallback={<div class="palette-empty">Nada coincide con «{q()}»</div>}>
            {(i, idx) => (
              <button
                class="palette-item"
                classList={{ selected: sel() === idx() }}
                onMouseMove={() => setSel(idx())}
                onClick={() => choose(i)}
              >
                <span class="pi-title">{i.title}</span>
                <Show when={i.on !== undefined}>
                  <span class="pi-dot" classList={{ on: i.on }} />
                </Show>
                <span class="pi-hint">{i.hint}</span>
              </button>
            )}
          </For>
        </div>
      </div>
    </div>
  );
}
