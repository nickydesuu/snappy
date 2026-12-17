import { createEffect, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { api, type BloatApp, type CleanCategory, type DnsProvider, type RescueFix } from "../api";
import { Icon, ICONS } from "../components/Icon";
import { sysInfo, toast } from "../store";

export const fmtBytes = (b: number) =>
  b >= 1e9 ? `${(b / 1e9).toFixed(1)} GB` : b >= 1e6 ? `${(b / 1e6).toFixed(0)} MB` : `${Math.round(b / 1e3)} KB`;

/** Botón que muestra "trabajando…" mientras dura la acción. */
function ActionButton(props: { label: string; busyLabel?: string; class?: string; disabled?: boolean; run: () => Promise<unknown> }) {
  const [busy, setBusy] = createSignal(false);
  return (
    <button
      class={`btn ${props.class ?? "btn-accent"}`}
      disabled={busy() || props.disabled}
      onClick={async () => {
        setBusy(true);
        try {
          await props.run();
        } catch (e) {
          toast(String(e), "error");
        } finally {
          setBusy(false);
        }
      }}
    >
      {busy() ? props.busyLabel ?? "Trabajando…" : props.label}
    </button>
  );
}

function ToolCard(props: { icon: string; title: string; desc: string; action: any; children?: any }) {
  return (
    <div class="card tool">
      <div class="action-card flat">
        <Icon d={props.icon} size={22} />
        <div class="action-text">
          <div class="tweak-name">{props.title}</div>
          <div class="tweak-desc">{props.desc}</div>
        </div>
        {props.action}
      </div>
      {props.children}
    </div>
  );
}

const I = {
  disk: "M4 6h16v12H4zM8 14h.01M12 10h4",
  wrench: "M14 7l3-3 3 3-3 3M17 4l-9 9M4 20l5-1 9-9-4-4-9 9z",
  shield: ICONS.shield,
  chip: "M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4",
};

/** Número que se anima de su valor anterior al nuevo (solo cambia el texto). */
function CountUp(props: { value: number; format: (n: number) => string }) {
  const [shown, setShown] = createSignal(0);
  let from = 0;
  let raf = 0;
  createEffect(() => {
    const to = props.value;
    const start = performance.now();
    const begin = from;
    cancelAnimationFrame(raf);
    const step = (now: number) => {
      const t = Math.min(1, (now - start) / 650);
      const eased = 1 - Math.pow(1 - t, 3);
      setShown(begin + (to - begin) * eased);
      if (t < 1) raf = requestAnimationFrame(step);
      else from = to;
    };
    raf = requestAnimationFrame(step);
  });
  onCleanup(() => cancelAnimationFrame(raf));
  return <>{props.format(shown())}</>;
}

const CLEAN_ICON = {
  windows: "M4 5l7-1v7H4zM13 4l7-1v8h-7zM4 13h7v7l-7-1zM13 13h7v8l-7-1z",
  apps: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
};

export function CleanupPage() {
  const [cats, setCats] = createSignal<CleanCategory[]>([]);
  const [selected, setSelected] = createSignal<Set<string>>(new Set());
  const [bin, setBin] = createSignal(false);
  const [phase, setPhase] = createSignal<"scanning" | "ready" | "cleaning">("scanning");
  const [freed, setFreed] = createSignal<number | null>(null);

  const scan = async () => {
    setPhase("scanning");
    try {
      const c = await api.cleanScan();
      setCats(c);
      setSelected(new Set(c.filter((x) => x.defaultOn && x.bytes > 0).map((x) => x.id)));
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setPhase("ready");
    }
  };
  onMount(scan);

  const total = () => cats().filter((c) => selected().has(c.id)).reduce((a, c) => a + c.bytes, 0);
  const toggle = (id: string) => {
    const s = new Set(selected());
    s.has(id) ? s.delete(id) : s.add(id);
    setSelected(s);
  };
  const clean = async () => {
    setPhase("cleaning");
    try {
      const n = await api.cleanRun([...selected()], bin());
      setFreed(n);
      setBin(false);
      await scan();
    } catch (e) {
      toast(String(e), "error");
      setPhase("ready");
    }
  };

  const Column = (p: { group: "windows" | "apps"; title: string }) => (
    <section class="clean-col">
      <h3 class="clean-col-title"><Icon d={CLEAN_ICON[p.group]} size={16} /> {p.title}</h3>
      <div class="clean-tiles">
        <For each={cats().filter((c) => c.group === p.group)}>
          {(c) => (
            <button
              class="card clean-tile"
              classList={{ on: selected().has(c.id), empty: c.bytes === 0 }}
              disabled={c.bytes === 0}
              title={c.description}
              onClick={() => toggle(c.id)}
            >
              <span class="ct-name">{c.name}</span>
              <span class="ct-size">{c.bytes ? fmtBytes(c.bytes) : "Limpio"}</span>
              <span class="ct-desc">{c.description}</span>
              <i class="ct-check" />
            </button>
          )}
        </For>
        <Show when={p.group === "windows"}>
          <button class="card clean-tile danger" classList={{ on: bin() }} onClick={() => setBin(!bin())}>
            <span class="ct-name">Papelera</span>
            <span class="ct-size">Vaciar</span>
            <span class="ct-desc">Borrado permanente: no se puede deshacer.</span>
            <i class="ct-check" />
          </button>
        </Show>
      </div>
    </section>
  );

  return (
    <div class="stack">
      <section class="card clean-hero" classList={{ working: phase() !== "ready" }}>
        <div class="clean-hero-glow" />
        <div class="clean-amount">
          <span class="clean-kicker">
            {phase() === "scanning" ? "Analizando tu PC…" : phase() === "cleaning" ? "Limpiando…" : "Puedes liberar"}
          </span>
          <b><CountUp value={total()} format={fmtBytes} /></b>
          <Show when={freed() !== null}>
            <span class="clean-freed">✓ Has liberado {fmtBytes(freed()!)}</span>
          </Show>
        </div>
        <div class="row-gap">
          <button class="btn btn-ghost" disabled={phase() !== "ready"} onClick={scan}>Analizar de nuevo</button>
          <button class="btn btn-accent clean-go" disabled={phase() !== "ready" || (!selected().size && !bin())} onClick={clean}>
            {phase() === "cleaning" ? <span class="spinner" /> : "Limpiar"}
          </button>
        </div>
      </section>
      <p class="note">Los archivos en uso o de las últimas 24 h se respetan. Cierra Discord, Steam o Vivaldi para limpiarlos del todo.</p>
      <div class="clean-cols">
        <Column group="windows" title="Windows" />
        <Column group="apps" title="Apps" />
      </div>
    </div>
  );
}

/** Icono de cada arreglo de Rescate. */
const FIX_ICONS: Record<string, string> = {
  network: "M2 9a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5h.01",
  bluetooth: "M7 7l10 10-5 4V3l5 4L7 17",
  audio: "M4 9h4l5-4v14l-5-4H4zM17 9a4 4 0 0 1 0 6M19.5 6.5a8 8 0 0 1 0 11",
  graphics: "M3 5h18v11H3zM8 20h8M12 16v4",
  printer: "M7 9V3h10v6M7 17H4v-8h16v8h-3M7 14h10v7H7z",
  start_menu: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
  search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM21 21l-5-5",
  store: "M4 8h16l-1 12H5zM9 8V6a3 3 0 0 1 6 0v2",
  windows_update: "M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5",
  time: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  system_files: I.wrench,
  disk: I.disk,
  defender: I.shield,
  drives: "M13 2L4 14h7l-1 8 9-12h-7z",
  restore: ICONS.undo,
};

function FixTile(props: { fix: RescueFix }) {
  const [busy, setBusy] = createSignal(false);
  const [log, setLog] = createSignal("");
  const [failed, setFailed] = createSignal(false);
  const run = async () => {
    setBusy(true);
    setLog("");
    try {
      setLog(await api.rescueRun(props.fix.id));
      setFailed(false);
      toast(props.fix.reboot ? `${props.fix.name}: hecho. Reinicia el PC para terminar` : `${props.fix.name}: hecho`, "ok");
    } catch (e) {
      setLog(String(e));
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };
  return (
    <div class="card fix-tile" classList={{ working: busy(), done: !!log() && !failed() }}>
      <div class="fix-head">
        <span class="fix-icon"><Icon d={FIX_ICONS[props.fix.id] ?? I.wrench} size={20} /></span>
        <h3>{props.fix.name}</h3>
      </div>
      <p>{props.fix.desc}</p>
      <Show when={log()}><pre class="output" classList={{ bad: failed() }}>{log()}</pre></Show>
      <div class="fix-foot">
        <Show when={props.fix.reboot}><span class="fix-reboot">Requiere reiniciar</span></Show>
        <button class="btn btn-accent" disabled={busy()} onClick={run}>
          {busy() ? <><span class="spinner" /> Arreglando…</> : props.fix.id === "restore" ? "Abrir" : log() ? "Repetir" : "Arreglar"}
        </button>
      </div>
    </div>
  );
}

export function RescuePage() {
  const [fixes, setFixes] = createSignal<RescueFix[]>([]);
  onMount(async () => setFixes(await api.rescueList()));
  const groups = () => [...new Set(fixes().map((f) => f.group))];

  return (
    <div class="stack">
      <section class="card rescue-hero">
        <div class="rescue-hero-glow" />
        <span class="rescue-kicker">¿Algo va mal?</span>
        <h2>Elige lo que te pasa y Snappy lo arregla</h2>
        <p>Son los arreglos que haría un técnico a mano. Ninguno borra tus archivos. Consejo: si no has reiniciado el PC hoy, prueba eso primero.</p>
      </section>

      <For each={groups()}>
        {(g) => (
          <section class="rescue-group">
            <h3 class="rescue-group-title">{g}</h3>
            <div class="fix-grid">
              <For each={fixes().filter((f) => f.group === g)}>{(f) => <FixTile fix={f} />}</For>
            </div>
          </section>
        )}
      </For>

      <ToolCard
        icon={I.chip}
        title="Drivers de la tarjeta gráfica"
        desc="Snappy detecta tu gráfica y te lleva a la descarga oficial. Consejo: elige la instalación personalizada «solo driver» para evitar programas extra."
        action={null}
      >
        <div class="result-list">
          <For each={sysInfo()?.gpus ?? []} fallback={<div>No se detectó ninguna GPU dedicada o integrada.</div>}>
            {(g) => (
              <div class="gpu-row">
                <span><b>{g.name}</b> · driver {g.driverVersion} ({g.driverDate})</span>
                <ActionButton label="Buscar driver oficial" class="btn-ghost" run={() => api.openDriverPage(g.vendor)} />
              </div>
            )}
          </For>
        </div>
      </ToolCard>
    </div>
  );
}

export function DebloatPage() {
  const [apps, setApps] = createSignal<BloatApp[]>([]);
  const [sel, setSel] = createSignal<Set<string>>(new Set());
  const [confirm, setConfirm] = createSignal(false);
  const load = async () => setApps(await api.bloatList());
  onMount(load);

  const toggle = (id: string) => {
    const s = new Set(sel());
    s.has(id) ? s.delete(id) : s.add(id);
    setSel(s);
  };

  return (
    <div class="stack">
      <div class="card tool">
        <p class="note">
          Lista revisada: nada de aquí rompe la Microsoft Store, Xbox Identity ni Windows. Cualquier app se puede
          reinstalar gratis desde la Microsoft Store.
        </p>
        <div class="check-list">
          <For each={apps()} fallback={<div class="empty">Leyendo apps instaladas…</div>}>
            {(a) => (
              <label class="check-row" classList={{ dim: !a.installed }}>
                <input type="checkbox" disabled={!a.installed} checked={sel().has(a.id)} onChange={() => toggle(a.id)} />
                <span class="check-name">{a.name}<small>{a.description}</small></span>
                <span class="check-size">{a.installed ? "Instalada" : "No instalada"}</span>
              </label>
            )}
          </For>
        </div>
        <div class="tool-footer">
          <span>{sel().size} seleccionadas</span>
          <ActionButton
            label={confirm() ? "¿Seguro? Pulsa otra vez" : "Desinstalar seleccionadas"}
            busyLabel="Desinstalando…"
            class="btn-danger"
            disabled={!sel().size}
            run={async () => {
              if (!confirm()) {
                setConfirm(true);
                setTimeout(() => setConfirm(false), 3000);
                return;
              }
              setConfirm(false);
              const removed = await api.bloatRemove([...sel()]);
              toast(removed.length ? `Desinstaladas: ${removed.join(", ")}` : "No se desinstaló nada", removed.length ? "ok" : "error");
              setSel(new Set<string>());
              await load();
            }}
          />
        </div>
      </div>
    </div>
  );
}

export function DnsCard() {
  const [list, setList] = createSignal<DnsProvider[]>([]);
  const [current, setCurrent] = createSignal("");
  const refreshCurrent = () => api.dnsCurrent().then(setCurrent).catch(() => {});
  onMount(refreshCurrent);
  const best = () => list().filter((d) => d.pingMs != null).sort((a, b) => a.pingMs! - b.pingMs!)[0]?.id;

  return (
    <ToolCard
      icon="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"
      title="Selector de DNS"
      desc={`DNS actual: ${current() || "—"}. Un DNS rápido acelera la carga de webs y la conexión a servidores de juegos (no baja el ping dentro de la partida).`}
      action={<ActionButton label={list().length ? "Repetir test" : "Medir latencia"} busyLabel="Midiendo…" class="btn-ghost" run={async () => setList(await api.dnsTest())} />}
    >
      <Show when={list().length}>
        <div class="check-list">
          <For each={[...list()].sort((a, b) => (a.pingMs ?? 9999) - (b.pingMs ?? 9999))}>
            {(d) => (
              <div class="check-row">
                <span class="check-name">
                  {d.name} {d.id === best() && <em class="best">más rápido</em>}
                  <small>{d.primary} · {d.secondary}</small>
                </span>
                <span class="check-size">{d.pingMs != null ? `${d.pingMs} ms` : "sin respuesta"}</span>
                <ActionButton label="Usar" class="btn-ghost" run={async () => {
                  await api.dnsSet(d.id);
                  toast(`DNS cambiado a ${d.name}`, "ok");
                  refreshCurrent();
                }} />
              </div>
            )}
          </For>
          <div class="check-row">
            <span class="check-name">Automático<small>El que te da el router (DHCP)</small></span>
            <span />
            <ActionButton label="Usar" class="btn-ghost" run={async () => {
              await api.dnsSet("auto");
              toast("DNS automático restaurado", "ok");
              refreshCurrent();
            }} />
          </div>
        </div>
      </Show>
    </ToolCard>
  );
}
