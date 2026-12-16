import { createSignal, For, Show } from "solid-js";
import { api } from "../api";
import { Icon, ICONS } from "../components/Icon";
import { TweakCard } from "../components/TweakCard";
import { SECTIONS, type Block, type Section } from "../sections";
import { goTo, revertAll, setStatus, states, status, sysInfo, toast, tweaks } from "../store";

export function CategoryPage(props: { section: Section }) {
  const list = () => tweaks().filter((t) => t.category === props.section.category);
  return (
    <div class="tweak-grid">
      <For each={list()} fallback={<div class="empty">Cargando tweaks…</div>}>
        {(t) => <TweakCard tweak={t} />}
      </For>
    </div>
  );
}

function blockProgress(block: Block) {
  const cats = SECTIONS.filter((s) => s.block === block).map((s) => s.category);
  const list = tweaks().filter((t) => cats.includes(t.category) && t.available);
  return { on: list.filter((t) => states[t.id]).length, total: list.length };
}

export function HomePage() {
  const blocks: { id: Block; label: string; desc: string; go: string }[] = [
    { id: "personalize", label: "Personalización", desc: "Barra, Explorador, apariencia y limpieza", go: "taskbar" },
    { id: "optimize", label: "Optimización", desc: "FPS, red, sistema, privacidad y avanzado", go: "latency" },
    { id: "gaming", label: "Juegos", desc: "Perfiles por juego, Game Bar y prioridades", go: "gaming" },
  ];
  const gpu = () => sysInfo()?.gpus?.[0];

  return (
    <div class="home">
      <div class="info-grid">
        <div class="card info">
          <div class="info-label">Sistema</div>
          <div class="info-value">{sysInfo()?.osName ?? "—"}</div>
          <div class="info-sub">{sysInfo() ? `${sysInfo()!.displayVersion} · build ${sysInfo()!.build}` : ""}</div>
        </div>
        <div class="card info">
          <div class="info-label">Procesador</div>
          <div class="info-value ellipsis" title={sysInfo()?.cpu}>{sysInfo()?.cpu || "—"}</div>
          <div class="info-sub">{sysInfo() ? `${sysInfo()!.cores} hilos` : ""}</div>
        </div>
        <div class="card info">
          <div class="info-label">Gráficos</div>
          <div class="info-value ellipsis" title={gpu()?.name}>{gpu()?.name ?? "—"}</div>
          <div class="info-sub">{gpu() ? `Driver ${gpu()!.driverVersion}` : ""}</div>
        </div>
        <div class="card info">
          <div class="info-label">Memoria</div>
          <div class="info-value">{sysInfo() ? `${sysInfo()!.ramGb} GB` : "—"}</div>
          <div class="info-sub">{status()?.restorePointCreated ? "Punto de restauración creado" : "Sin punto de restauración"}</div>
        </div>
      </div>

      <div class="block-grid">
        <For each={blocks}>
          {(b) => {
            const p = () => blockProgress(b.id);
            return (
              <button class={`card block-card block-${b.id}`} onClick={() => goTo(b.go)}>
                <div class="block-title">{b.label}</div>
                <div class="block-desc">{b.desc}</div>
                <div class="meter">
                  <div class="meter-fill" style={{ transform: `scaleX(${p().total ? p().on / p().total : 0})` }} />
                </div>
                <div class="block-count">{p().on} de {p().total} activos</div>
              </button>
            );
          }}
        </For>
      </div>

      <div class="quick-grid">
        <button class="card quick" onClick={() => goTo("profiles")}><b>Perfiles de 1 clic</b><span>Competitivo, escritorio limpio o equilibrado</span></button>
        <button class="card quick" onClick={() => goTo("benchmark")}><b>Snappy Benchmark</b><span>Mide antes y después de optimizar</span></button>
        <button class="card quick" onClick={() => goTo("monitor")}><b>Monitor · Alt+H</b><span>CPU, GPU, RAM y temperatura en vivo</span></button>
        <button class="card quick" onClick={() => goTo("maintenance")}><b>Mantenimiento</b><span>Limpieza, TRIM, SFC/DISM y drivers</span></button>
      </div>
    </div>
  );
}

export function BackupsPage() {
  const [creating, setCreating] = createSignal(false);
  const [confirm, setConfirm] = createSignal(false);
  const applied = () => tweaks().filter((t) => states[t.id]);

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
    <div class="backups">
      <div class="card action-card">
        <Icon d={ICONS.shield} size={22} />
        <div class="action-text">
          <div class="tweak-name">Punto de restauración del sistema</div>
          <div class="tweak-desc">
            Copia completa de la configuración de Windows. Snappy crea uno automáticamente la primera vez.
            Windows solo permite uno cada 24 h.
          </div>
        </div>
        <button class="btn btn-accent" disabled={creating()} onClick={createPoint}>
          {creating() ? "Creando…" : "Crear ahora"}
        </button>
      </div>

      <div class="card action-card">
        <Icon d={ICONS.undo} size={22} />
        <div class="action-text">
          <div class="tweak-name">Revertir todos los cambios</div>
          <div class="tweak-desc">
            Restaura cada valor exactamente como estaba antes de Snappy
            (copias en %APPDATA%\Snappy\backups · {status()?.backups ?? 0} archivos).
          </div>
        </div>
        <button class="btn btn-danger" onClick={doRevert}>
          {confirm() ? "¿Seguro? Pulsa otra vez" : "Revertir todo"}
        </button>
      </div>

      <h3 class="list-title">Activos ahora ({applied().length})</h3>
      <div class="tweak-grid">
        <For each={applied()} fallback={<div class="empty">No hay ningún tweak activo.</div>}>
          {(t) => <TweakCard tweak={t} />}
        </For>
      </div>
    </div>
  );
}

export function PageHeader(props: { section: Section }) {
  return (
    <div class="page-header">
      <h1>{props.section.id === "home" ? "Hola de nuevo" : props.section.label}</h1>
      <p>{props.section.subtitle}</p>
      <Show when={props.section.id === "home"}>
        <p class="soon">Todo lo que aplica Snappy es permanente: puedes cerrar la app y el PC sigue optimizado.</p>
      </Show>
    </div>
  );
}
