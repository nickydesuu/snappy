import { createSignal, For, Show } from "solid-js";
import { api } from "../api";
import { Icon, ICONS } from "../components/Icon";
import { currentMode, MODES } from "../modes";
import { sectionsOf, type Section } from "../sections";
import { goTo, page, revertAll, setStatus, states, status, sysInfo, toast, tweaks } from "../store";

/** Porcentaje de ajustes seguros disponibles que ya están activos. */
function snappyLevel() {
  const safe = tweaks().filter((t) => t.available && t.risk === "safe");
  return safe.length ? Math.round((safe.filter((t) => states[t.id]).length / safe.length) * 100) : 0;
}

function BigRing(props: { value: number }) {
  const R = 54;
  const C = 2 * Math.PI * R;
  return (
    <svg class="big-ring" viewBox="0 0 132 132" width="132" height="132">
      <defs>
        <linearGradient id="ringGrad" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stop-color="#7B3FE4" />
          <stop offset="55%" stop-color="#2CE6D8" />
          <stop offset="100%" stop-color="#B8F22C" />
        </linearGradient>
      </defs>
      <circle class="ring-bg" cx="66" cy="66" r={R} />
      <circle class="ring-fg" cx="66" cy="66" r={R} stroke="url(#ringGrad)" stroke-dasharray={`${C}`} stroke-dashoffset={`${C * (1 - props.value / 100)}`} />
      <text x="66" y="70" text-anchor="middle">{props.value}%</text>
    </svg>
  );
}

const QUICK: { go: string; title: string; desc: string; icon: string; block: string }[] = [
  { go: "appearance", title: "Paletas", desc: "Pinta Windows a tu gusto", block: "personalize", icon: "M12 3a9 9 0 1 0 9 9c0-1.5-1.5-2-3-2h-2a2 2 0 0 1-2-2V6c0-1.5-.5-3-2-3zM7.5 11h.01M9.5 7.5h.01M14.5 7.5h.01" },
  { go: "benchmark", title: "Benchmark", desc: "Mide antes y después", block: "gaming", icon: "M4 20V10M10 20V4M16 20v-7M22 20H2" },
  { go: "monitor", title: "Monitor", desc: "Tu PC en vivo · Alt+H", block: "gaming", icon: "M3 12h4l3-7 4 14 3-7h4" },
  { go: "cleanup", title: "Limpiar", desc: "Libera espacio en un clic", block: "tools", icon: "M19 3l-7 7M5 21l3-9 4 4zM14 8l2 2" },
];

export function HomePage() {
  const mode = () => MODES.find((m) => m.id === currentMode());
  const gpu = () => sysInfo()?.gpus?.[0];
  return (
    <div class="home">
      <section class="card hero">
        <div class="hero-glow" />
        <div class="hero-text">
          <span class="hero-kicker">Hola de nuevo</span>
          <h1>
            <Show when={mode()} fallback={<>Tu PC, <em>a tu manera</em></>}>
              Modo <em>{mode()!.name}</em>
            </Show>
          </h1>
          <p>
            {mode()?.tagline ?? "Elige un modo y Snappy ajusta Windows por ti. Todo es permanente y reversible: puedes cerrar la app y el PC sigue optimizado."}
          </p>
          <div class="row-gap">
            <button class="btn btn-accent" onClick={() => goTo("profiles")}>{mode() ? "Cambiar modo" : "Elegir modo"}</button>
            <button class="btn btn-ghost" onClick={() => goTo("appearance")}>Personalizar</button>
          </div>
        </div>
        <div class="hero-score">
          <BigRing value={snappyLevel()} />
          <span>Nivel Snappy</span>
        </div>
      </section>

      <section class="card safe-card">
        <span class="safe-icon"><Icon d={ICONS.shield} size={26} /></span>
        <div class="safe-text">
          <b>Snappy no va a romper tu PC</b>
          <p>
            Cada cambio guarda antes cómo estaba y se deshace con un clic, uno a uno o todos a la vez. Aun así, te
            recomendamos crear un punto de restauración antes de empezar: tarda un minuto y es tu red de seguridad.
          </p>
        </div>
        <button class="btn btn-accent" onClick={() => goTo("backups")}>Hacer copia de seguridad</button>
      </section>

      <div class="spec-row">
        <span><b>{sysInfo()?.osName ?? "Windows"}</b>{sysInfo()?.displayVersion}</span>
        <span class="ellipsis" title={sysInfo()?.cpu}><b>CPU</b>{sysInfo()?.cpu.replace(/\(R\)|\(TM\)|CPU|Processor/g, "").trim()}</span>
        <span class="ellipsis" title={gpu()?.name}><b>GPU</b>{gpu()?.name.replace(/\(R\)|\(TM\)/g, "")}</span>
        <span><b>RAM</b>{sysInfo()?.ramGb} GB</span>
      </div>

      <div class="quick-grid">
        <For each={QUICK}>
          {(q) => (
            <button class={`card quick block-${q.block}`} onClick={() => goTo(q.go)}>
              <span class="quick-icon"><Icon d={q.icon} size={22} /></span>
              <b>{q.title}</b>
              <span>{q.desc}</span>
            </button>
          )}
        </For>
      </div>
    </div>
  );
}

export function BackupsPage() {
  const [creating, setCreating] = createSignal(false);
  const [confirm, setConfirm] = createSignal(false);
  const applied = () => tweaks().filter((t) => states[t.id]).length;

  const createPoint = async () => {
    setCreating(true);
    try {
      await api.createRestorePoint();
      toast("Punto de restauración creado", "ok");
      api.appStatus().then(setStatus);
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setCreating(false);
    }
  };

  const doRevert = async () => {
    if (!confirm()) {
      setConfirm(true);
      setTimeout(() => setConfirm(false), 3000);
      return;
    }
    setConfirm(false);
    await revertAll();
  };

  return (
    <div class="stack anim-list">
      <div class="card action-card">
        <Icon d={ICONS.shield} size={22} />
        <div class="action-text">
          <div class="tweak-name">Punto de restauración</div>
          <div class="tweak-desc">
            {status()?.restorePointCreated ? "Ya tienes uno de Snappy." : "Copia completa de la configuración de Windows."} Windows solo permite uno cada 24 h.
          </div>
        </div>
        <button class="btn btn-accent" disabled={creating()} onClick={createPoint}>
          {creating() ? "Creando…" : "Crear ahora"}
        </button>
      </div>

      <div class="card action-card">
        <Icon d={ICONS.undo} size={22} />
        <div class="action-text">
          <div class="tweak-name">Deshacer todo</div>
          <div class="tweak-desc">
            {applied()} ajustes activos. Snappy guardó cómo estaba cada uno ({status()?.backups ?? 0} copias) y los devuelve exactamente a su valor original.
          </div>
        </div>
        <button class="btn btn-danger" onClick={doRevert}>
          {confirm() ? "¿Seguro? Pulsa otra vez" : "Deshacer todo"}
        </button>
      </div>
    </div>
  );
}

/** Título de la sección y, si su grupo tiene varias, pestañas para cambiar entre ellas. */
export function PageHeader(props: { section: Section }) {
  const tabs = () => sectionsOf(props.section.group);
  return (
    <div class="page-header">
      <Show when={tabs().length > 1}>
        <nav class="tabs">
          <For each={tabs()}>
            {(s) => (
              <button classList={{ active: page() === s.id }} onClick={() => goTo(s.id)}>{s.label}</button>
            )}
          </For>
        </nav>
      </Show>
      <h1>{props.section.label}</h1>
      <p>{props.section.subtitle}</p>
    </div>
  );
}
