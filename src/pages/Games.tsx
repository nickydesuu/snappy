import { createSignal, For, onMount, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api, type GameStatus } from "../api";
import { toast } from "../store";

function GameCard(props: { game: GameStatus; reload: () => void }) {
  const g = () => props.game;
  const [choices, setChoices] = createStore<Record<string, string>>({ ...g().current });
  const [readOnly, setReadOnly] = createSignal(g().readOnly);
  const [busy, setBusy] = createSignal(false);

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
    <div class="card game" classList={{ dim: !g().detected }}>
      <div class="game-head">
        <div>
          <div class="block-title">{g().name}</div>
          <div class="tweak-desc">
            {g().detected ? `${g().files.length} archivo(s) de configuración encontrados` : "No instalado o aún no lo has abierto nunca"}
          </div>
        </div>
        <Show when={g().detected}>
          <div class="presets">
            <For each={Object.entries(g().presets)}>
              {([name, preset]) => (
                <button class="chip" onClick={() => setChoices({ ...choices, ...preset })}>{name}</button>
              )}
            </For>
          </div>
        </Show>
      </div>

      <Show when={g().detected}>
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
                      <button classList={{ active: (choices[o.id] ?? "keep") === c.id }} onClick={() => setChoices(o.id, c.id)}>
                        {c.label}
                      </button>
                    )}
                  </For>
                </div>
              </div>
            )}
          </For>
        </div>
        <div class="tool-footer">
          <label class="inline-check">
            <input type="checkbox" checked={readOnly()} onChange={(e) => setReadOnly(e.currentTarget.checked)} />
            Marcar como solo lectura (el juego no podrá cambiarlo)
          </label>
          <div class="row-gap">
            <Show when={g().hasBackup}>
              <button class="btn btn-ghost" disabled={busy()} onClick={() => run(async () => {
                await api.gameRestore(g().id);
                toast(`${g().name}: configuración original restaurada`, "ok");
                props.reload();
              })}>Restaurar original</button>
            </Show>
            <button class="btn btn-accent" disabled={busy()} onClick={() => run(async () => {
              const n = await api.gameApply(g().id, { ...choices }, readOnly());
              toast(`${g().name}: aplicado en ${n} archivo(s). Se guardó una copia del original.`, "ok");
              props.reload();
            })}>{busy() ? "Aplicando…" : "Aplicar"}</button>
          </div>
        </div>
      </Show>
    </div>
  );
}

export function GameProfiles() {
  const [games, setGames] = createSignal<GameStatus[]>([]);
  const load = () => api.gamesList().then((g) => setGames([...g].sort((a, b) => Number(b.detected) - Number(a.detected))));
  onMount(load);
  return (
    <div class="stack">
      <h3 class="list-title">Perfiles por juego</h3>
      <p class="note">Snappy edita los archivos de configuración del juego con el juego cerrado. Ciérralo antes de aplicar.</p>
      <For each={games()} fallback={<div class="empty">Buscando juegos…</div>}>
        {(g) => <GameCard game={g} reload={load} />}
      </For>
      <h3 class="list-title">Ajustes de Windows para jugar</h3>
    </div>
  );
}

