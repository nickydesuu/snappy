import { createSignal, For, onMount, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api, type GameStatus, type ProfileResult } from "../api";
import { refreshAll, revertAll, setNeedsExplorer, setNeedsReboot, toast } from "../store";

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

const PROFILES = [
  { id: "competitive", name: "Competitivo (Esports)", desc: "Todo lo que baja latencia y sube FPS: planificador, energía al máximo, red, Game Bar fuera, prioridad a juegos, ratón 1:1 y GPU optimizada.", block: "optimize" },
  { id: "clean_desktop", name: "Escritorio limpio", desc: "La estética: menú clásico, sin anuncios ni sugerencias, sin Copilot ni Widgets, modo oscuro y acento cian de Snappy.", block: "personalize" },
  { id: "balanced", name: "Equilibrado", desc: "Solo lo más seguro de cada lado: mejoras de juego suaves, privacidad básica y limpieza de interfaz.", block: "gaming" },
];

export function ProfilesPage() {
  const [result, setResult] = createSignal<ProfileResult | null>(null);
  const [busy, setBusy] = createSignal<string | null>(null);
  const [confirm, setConfirm] = createSignal(false);

  const apply = async (id: string) => {
    setBusy(id);
    try {
      const r = await api.applyProfile(id);
      setResult(r);
      if (r.restartExplorer) setNeedsExplorer(true);
      if (r.restartPc) setNeedsReboot(true);
      await refreshAll();
      toast(`Perfil aplicado: ${r.applied.length} cambios`, r.failed.length ? "error" : "ok");
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setBusy(null);
    }
  };

  return (
    <div class="stack">
      <div class="profile-grid">
        <For each={PROFILES}>
          {(p) => (
            <div class={`card block-card block-${p.block}`}>
              <div class="block-title">{p.name}</div>
              <div class="block-desc">{p.desc}</div>
              <button class="btn btn-accent profile-btn" disabled={!!busy()} onClick={() => apply(p.id)}>
                {busy() === p.id ? "Aplicando…" : "Aplicar perfil"}
              </button>
            </div>
          )}
        </For>
        <div class="card block-card block-system">
          <div class="block-title">Restaurar todo</div>
          <div class="block-desc">Devuelve cada cambio de Snappy a su valor original usando las copias de seguridad.</div>
          <button class="btn btn-danger profile-btn" onClick={async () => {
            if (!confirm()) {
              setConfirm(true);
              setTimeout(() => setConfirm(false), 3000);
              return;
            }
            setConfirm(false);
            await revertAll();
          }}>{confirm() ? "¿Seguro? Pulsa otra vez" : "Restaurar todo"}</button>
        </div>
      </div>

      <Show when={result()}>
        {(r) => (
          <div class="card tool">
            <div class="tweak-name">Resultado</div>
            <div class="result-list">
              <div>✓ Aplicados ({r().applied.length}): {r().applied.join(", ") || "ninguno (ya estaba todo activo)"}</div>
              <Show when={r().skipped.length}><div>— Omitidos por tu hardware: {r().skipped.join(", ")}</div></Show>
              <For each={r().failed}>{([n, e]) => <div class="err">✗ {n}: {e}</div>}</For>
            </div>
          </div>
        )}
      </Show>
    </div>
  );
}
