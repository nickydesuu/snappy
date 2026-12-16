import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api } from "../api";
import { Icon, ICONS } from "../components/Icon";
import {
  refreshAll, restartExplorer, revertAll, setNeedsExplorer, setNeedsReboot, setStates, states, tweaks,
} from "../store";

interface Meta {
  id: string;
  name: string;
  tagline: string;
  block: string;
  icon: string;
  impact: [string, number][]; // 0-5
  highlights: string[];
}

const PROFILES: Meta[] = [
  {
    id: "competitive",
    name: "Competitivo",
    tagline: "Máximo FPS y mínima latencia. Todo lo que usan los jugadores de esports.",
    block: "optimize",
    icon: "M13 2L4 14h7l-1 8 9-12h-7z",
    impact: [["Rendimiento", 5], ["Latencia", 5], ["Privacidad", 3], ["Estética", 1]],
    highlights: ["Energía al máximo", "Prioridad a juegos", "Red sin Nagle", "Ratón 1:1", "Sin Game Bar"],
  },
  {
    id: "clean_desktop",
    name: "Escritorio limpio",
    tagline: "Windows 11 bonito y tranquilo: sin anuncios, sin distracciones y con el estilo de Snappy.",
    block: "personalize",
    icon: "M12 3l1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z",
    impact: [["Estética", 5], ["Privacidad", 3], ["Rendimiento", 2], ["Latencia", 1]],
    highlights: ["Menú clásico", "Sin Copilot ni Widgets", "Sin anuncios", "Modo oscuro", "Acento cian"],
  },
  {
    id: "balanced",
    name: "Equilibrado",
    tagline: "Lo más seguro de cada lado. Mejora todo un poco sin ninguna contrapartida.",
    block: "gaming",
    icon: "M12 3v18M5 7h14M7 7l-3 7a3 3 0 0 0 6 0zM17 7l-3 7a3 3 0 0 0 6 0z",
    impact: [["Rendimiento", 3], ["Latencia", 3], ["Privacidad", 4], ["Estética", 3]],
    highlights: ["Juegos más fluidos", "Menos rastreo", "Interfaz limpia", "100 % seguro"],
  },
];

type StepState = "pending" | "running" | "ok" | "already" | "skipped" | "error";
interface Step { id: string; name: string; state: StepState; note?: string }

/** Anillo de progreso SVG (cuántos ajustes del perfil ya tienes). */
function Ring(props: { value: number; total: number }) {
  const R = 22;
  const C = 2 * Math.PI * R;
  const pct = () => (props.total ? props.value / props.total : 0);
  return (
    <svg class="ring" viewBox="0 0 56 56" width="56" height="56">
      <circle class="ring-bg" cx="28" cy="28" r={R} />
      <circle class="ring-fg" cx="28" cy="28" r={R} stroke-dasharray={`${C}`} stroke-dashoffset={`${C * (1 - pct())}`} />
      <text x="28" y="32" text-anchor="middle">{Math.round(pct() * 100)}%</text>
    </svg>
  );
}

function ProfileCard(props: { meta: Meta; ids: string[]; onApply: () => void; busy: boolean }) {
  const list = () => props.ids.map((id) => tweaks().find((t) => t.id === id)).filter((t) => t && t.available);
  const active = () => list().filter((t) => states[t!.id]).length;
  return (
    <article class={`card profile-card block-${props.meta.block}`}>
      <div class="pc-art">
        <div class="pc-orb" />
        <div class="pc-orb pc-orb-2" />
        <div class="pc-grid" />
        <div class="pc-icon"><Icon d={props.meta.icon} size={44} /></div>
      </div>
      <div class="pc-body">
        <h2 class="pc-title">{props.meta.name}</h2>
        <p class="pc-tag">{props.meta.tagline}</p>

        <div class="pc-impact">
          <For each={props.meta.impact}>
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

        <div class="pc-stats">
          <Ring value={active()} total={list().length} />
          <div>
            <b>{list().length} ajustes</b>
            <span>{active() === list().length && list().length ? "¡Ya lo tienes todo activo!" : `${active()} ya activos en tu PC`}</span>
          </div>
        </div>

        <div class="pc-chips">
          <For each={props.meta.highlights}>{(h) => <span>{h}</span>}</For>
        </div>

        <button class="btn btn-accent pc-apply" disabled={props.busy} onClick={props.onApply}>
          Aplicar perfil <span class="arrow">→</span>
        </button>
      </div>
    </article>
  );
}

/** Panel que aplica los tweaks uno a uno y lo enseña en directo. */
function RunPanel(props: { meta: Meta; steps: Step[]; done: boolean; restartExplorer: boolean; restartPc: boolean; onClose: () => void }) {
  const finished = () => props.steps.filter((s) => s.state !== "pending" && s.state !== "running").length;
  const count = (st: StepState) => props.steps.filter((s) => s.state === st).length;
  const pct = () => (props.steps.length ? finished() / props.steps.length : 0);

  return (
    <div class="run-backdrop">
      <div class={`card run-panel block-${props.meta.block}`}>
        <header class="run-head">
          <div class="run-icon" classList={{ done: props.done }}>
            <Show when={props.done} fallback={<Icon d={props.meta.icon} size={26} />}>
              <svg viewBox="0 0 24 24" width="28" height="28"><path class="check-draw" d="M5 12.5l4.5 4.5L19 7.5" /></svg>
            </Show>
          </div>
          <div>
            <h2>{props.done ? `${props.meta.name} aplicado` : `Aplicando ${props.meta.name}…`}</h2>
            <p>{finished()} de {props.steps.length} ajustes</p>
          </div>
        </header>
        <div class="meter run-meter"><div class="meter-fill" style={{ transform: `scaleX(${pct()})` }} /></div>

        <ul class="run-list">
          <For each={props.steps}>
            {(s) => (
              <li class={`run-step ${s.state}`}>
                <span class="run-dot" />
                <span class="run-name">{s.name}</span>
                <span class="run-note">
                  {{ pending: "", running: "aplicando…", ok: "aplicado", already: "ya estaba", skipped: s.note ?? "no aplica", error: s.note ?? "error" }[s.state]}
                </span>
              </li>
            )}
          </For>
        </ul>

        <Show when={props.done}>
          <footer class="run-summary">
            <div class="run-counts">
              <span class="c-ok"><b>{count("ok")}</b> aplicados</span>
              <span><b>{count("already")}</b> ya activos</span>
              <span><b>{count("skipped")}</b> no aplican</span>
              <Show when={count("error")}><span class="c-err"><b>{count("error")}</b> con error</span></Show>
            </div>
            <Show when={props.restartPc}><p class="note">Algunos cambios se completan al reiniciar el PC.</p></Show>
            <div class="row-gap">
              <Show when={props.restartExplorer}>
                <button class="btn btn-ghost" onClick={restartExplorer}>Reiniciar Explorador</button>
              </Show>
              <button class="btn btn-accent" onClick={props.onClose}>Listo</button>
            </div>
          </footer>
        </Show>
      </div>
    </div>
  );
}

export function ProfilesPage() {
  const [map] = createResource(api.listProfiles);
  const [running, setRunning] = createSignal<Meta | null>(null);
  const [steps, setSteps] = createStore<Step[]>([]);
  const [done, setDone] = createSignal(false);
  const [flags, setFlags] = createSignal({ explorer: false, pc: false });
  const [confirm, setConfirm] = createSignal(false);
  const totalActive = createMemo(() => Object.values(states).filter(Boolean).length);

  const apply = async (meta: Meta) => {
    const ids = map()?.[meta.id] ?? [];
    setSteps(ids.map((id) => ({ id, name: tweaks().find((t) => t.id === id)?.name ?? id, state: "pending" as StepState })));
    setDone(false);
    setFlags({ explorer: false, pc: false });
    setRunning(meta);

    for (let i = 0; i < ids.length; i++) {
      const t = tweaks().find((x) => x.id === ids[i]);
      setSteps(i, "state", "running");
      const started = performance.now();
      if (!t || !t.available) {
        setSteps(i, { state: "skipped", note: t?.unavailableReason ?? "no aplica" });
      } else if (states[t.id]) {
        setSteps(i, "state", "already");
      } else {
        try {
          const r = await api.setTweak(t.id, true);
          setStates(t.id, r.enabled);
          setSteps(i, "state", "ok");
          setFlags((f) => ({ explorer: f.explorer || r.restartExplorer, pc: f.pc || r.restartPc }));
        } catch (e) {
          setSteps(i, { state: "error", note: String(e) });
        }
      }
      // Ritmo mínimo por paso para que se pueda seguir con la vista.
      const wait = 90 - (performance.now() - started);
      if (wait > 0) await new Promise((r) => setTimeout(r, wait));
    }
    setDone(true);
    if (flags().explorer) setNeedsExplorer(true);
    if (flags().pc) setNeedsReboot(true);
    refreshAll();
  };

  return (
    <div class="stack">
      <div class="profiles-hero card">
        <div>
          <h2>Optimiza tu PC en un clic</h2>
          <p>Cada perfil agrupa los ajustes que mejor funcionan juntos. Se aplican uno a uno, con copia de seguridad, y puedes deshacerlos cuando quieras.</p>
        </div>
        <div class="hero-stat"><b>{totalActive()}</b><span>ajustes activos ahora</span></div>
      </div>

      <div class="profile-grid anim-list">
        <For each={PROFILES}>
          {(meta) => <ProfileCard meta={meta} ids={map()?.[meta.id] ?? []} busy={!!running()} onApply={() => apply(meta)} />}
        </For>
      </div>

      <div class="card restore-card">
        <Icon d={ICONS.undo} size={22} />
        <div class="action-text">
          <div class="tweak-name">Restaurar todo</div>
          <div class="tweak-desc">Devuelve cada cambio de Snappy a su valor original usando las copias de seguridad.</div>
        </div>
        <button class="btn btn-danger" onClick={async () => {
          if (!confirm()) {
            setConfirm(true);
            setTimeout(() => setConfirm(false), 3000);
            return;
          }
          setConfirm(false);
          await revertAll();
        }}>{confirm() ? "¿Seguro? Pulsa otra vez" : "Restaurar todo"}</button>
      </div>

      <Show when={running()}>
        {(meta) => (
          <RunPanel
            meta={meta()}
            steps={steps}
            done={done()}
            restartExplorer={flags().explorer}
            restartPc={flags().pc}
            onClose={() => setRunning(null)}
          />
        )}
      </Show>
    </div>
  );
}
