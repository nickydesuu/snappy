import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api, type GamePreset, type GameStatus } from "../api";
import { toast } from "../store";

/** Perfil que coincide con estas elecciones (las opciones que no nombra dan igual). */
const matchPreset = (g: GameStatus, ch: Record<string, string>): GamePreset | undefined =>
  g.presets.find((p) => Object.entries(p.choices).every(([o, c]) => (ch[o] ?? "keep") === c));

/** Estado legible de un juego a partir de lo que hay en su archivo. */
function gameState(g: GameStatus): { label: string; tone: "off" | "idle" | "ok" } {
  if (!g.detected) return { label: "No instalado", tone: "off" };
  const preset = matchPreset(g, g.current);
  if (preset) return { label: `Perfil ${preset.label}`, tone: "ok" };
  const changed = Object.values(g.current).some((c) => c !== "keep");
  return changed ? { label: "Personalizado", tone: "ok" } : { label: "Sin optimizar", tone: "idle" };
}

const PRESET_DESC: Record<string, string> = {
  quality: "Máxima calidad visual: para PCs potentes o para hacer capturas.",
  balanced: "Buen aspecto con FPS estables: lo recomendado para la mayoría.",
  performance: "Máximos FPS y mínima latencia: lo que se usa en competitivo.",
  nohesi: "Para servidores de No Hesi con mucho tráfico: reflejos y sombras ligeros, sin humo en los retrovisores.",
  custom: "Tus propios ajustes: cambia lo que quieras en las opciones de abajo.",
};

/** Iniciales con degradado: sin logos de terceros. */
const initials = (name: string) => name.split(/\s+/).map((w) => w[0]).join("").slice(0, 2).toUpperCase();

function GameModal(props: { game: GameStatus; onClose: () => void; reload: () => void }) {
  const g = () => props.game;
  const [choices, setChoices] = createStore<Record<string, string>>({ ...g().current });
  // «Personalizado» manda en cuanto tocas una opción a mano.
  const [custom, setCustom] = createSignal(!matchPreset(g(), g().current));
  const active = () => (custom() ? "custom" : matchPreset(g(), choices)?.id ?? "custom");
  const [readOnly, setReadOnly] = createSignal(g().readOnly);
  const [busy, setBusy] = createSignal(false);

  const pickPreset = (p: GamePreset) => {
    setChoices({ ...p.choices });
    setCustom(false);
  };
  const pickOption = (option: string, choice: string) => {
    setChoices(option, choice);
    setCustom(true);
  };

  const onKey = (e: KeyboardEvent) => e.key === "Escape" && props.onClose();
  onMount(() => window.addEventListener("keydown", onKey));
  onCleanup(() => window.removeEventListener("keydown", onKey));

  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    try {
      await f();
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div class="modal-backdrop" onClick={props.onClose}>
      <div class="card modal game-modal" onClick={(e) => e.stopPropagation()}>
        <header class="game-modal-head">
          <div class="game-badge">{initials(g().name)}</div>
          <div>
            <h2>{g().name}</h2>
            <p class="note">Cierra el juego antes de aplicar. Se guarda una copia de tu configuración original.</p>
          </div>
          <button class="modal-x" aria-label="Cerrar" onClick={props.onClose}>×</button>
        </header>

        <section class="profile-pick">
          <div class="profile-seg">
            <For each={g().presets}>
              {(p) => (
                <button classList={{ active: active() === p.id }} onClick={() => pickPreset(p)}>{p.label}</button>
              )}
            </For>
            <button classList={{ active: active() === "custom" }} onClick={() => setCustom(true)}>Personalizado</button>
          </div>
          <p>{PRESET_DESC[active()] ?? PRESET_DESC.custom}</p>
        </section>

        <div class="options">
          <For each={g().options}>
            {(o) => (
              <div class="option">
                <div class="option-label">
                  {o.label}
                  <small>{o.description}</small>
                </div>
                <div class="segmented">
                  <For each={o.choices}>
                    {(c) => (
                      <button classList={{ active: (choices[o.id] ?? "keep") === c.id }} onClick={() => pickOption(o.id, c.id)}>
                        {c.label}
                      </button>
                    )}
                  </For>
                </div>
              </div>
            )}
          </For>
        </div>

        <footer class="tool-footer game-modal-foot">
          <label class="inline-check">
            <input type="checkbox" checked={readOnly()} onChange={(e) => setReadOnly(e.currentTarget.checked)} />
            Solo lectura (el juego no podrá cambiarlo)
          </label>
          <div class="row-gap">
            <Show when={g().hasBackup}>
              <button class="btn btn-ghost" disabled={busy()} onClick={() => run(async () => {
                await api.gameRestore(g().id);
                toast(`${g().name}: configuración original restaurada`, "ok");
                props.reload();
                props.onClose();
              })}>Restaurar original</button>
            </Show>
            <button class="btn btn-accent" disabled={busy()} onClick={() => run(async () => {
              await api.gameApply(g().id, { ...choices }, readOnly());
              toast(`${g().name} optimizado`, "ok");
              props.reload();
              props.onClose();
            })}>{busy() ? "Aplicando…" : "Aplicar"}</button>
          </div>
        </footer>
      </div>
    </div>
  );
}

export function GameProfiles() {
  const [games, setGames] = createSignal<GameStatus[]>([]);
  const [open, setOpen] = createSignal<GameStatus | null>(null);
  const load = () => api.gamesList().then((g) => setGames([...g].sort((a, b) => Number(b.detected) - Number(a.detected))));
  onMount(load);

  return (
    <div class="stack">
      <div class="game-grid">
        <For each={games()} fallback={<div class="empty">Buscando juegos…</div>}>
          {(g) => {
            const st = () => gameState(g);
            return (
              <article class={`card game-tile tone-${st().tone}`}>
                <div class="game-tile-top">
                  <div class="game-badge">{initials(g.name)}</div>
                  <div class="game-tile-text">
                    <h3>{g.name}</h3>
                    <span class="game-state">{st().label}</span>
                  </div>
                </div>
                <Show when={g.companions.length}>
                  <div class="game-companions">
                    <For each={g.companions}>{(c) => <span>✓ {c}</span>}</For>
                  </div>
                </Show>
                <Show when={g.detected}>
                  <button class="btn btn-accent game-open" onClick={() => setOpen(g)}>Optimizar</button>
                </Show>
              </article>
            );
          }}
        </For>
      </div>
      <h3 class="list-title">Ajustes de Windows para jugar</h3>
      <Show when={open()}>{(g) => <GameModal game={g()} onClose={() => setOpen(null)} reload={load} />}</Show>
    </div>
  );
}
