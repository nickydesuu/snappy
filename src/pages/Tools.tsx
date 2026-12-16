import { createSignal, For, onMount, Show } from "solid-js";
import { api, type BloatApp, type CleanCategory, type DnsProvider, type DriveResult } from "../api";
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
  broom: "M19 3l-7 7M5 21l3-9 4 4zM14 8l2 2",
  disk: "M4 6h16v12H4zM8 14h.01M12 10h4",
  wrench: "M14 7l3-3 3 3-3 3M17 4l-9 9M4 20l5-1 9-9-4-4-9 9z",
  shield: ICONS.shield,
  chip: "M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4",
};

export function MaintenancePage() {
  const [cats, setCats] = createSignal<CleanCategory[]>([]);
  const [selected, setSelected] = createSignal<Set<string>>(new Set());
  const [bin, setBin] = createSignal(false);
  const [drives, setDrives] = createSignal<DriveResult[]>([]);
  const [repair, setRepair] = createSignal("");
  const [defender, setDefender] = createSignal("");

  const scan = async () => {
    const c = await api.cleanScan();
    setCats(c);
    setSelected(new Set(c.filter((x) => x.defaultOn && x.bytes > 0).map((x) => x.id)));
  };
  const total = () => cats().filter((c) => selected().has(c.id)).reduce((a, c) => a + c.bytes, 0);
  const toggle = (id: string) => {
    const s = new Set(selected());
    s.has(id) ? s.delete(id) : s.add(id);
    setSelected(s);
  };

  return (
    <div class="stack">
      <ToolCard
        icon={I.broom}
        title="Limpiador de archivos basura"
        desc="Temporales, cachés de Windows Update, miniaturas, fuentes, Discord, Steam y navegadores. Los archivos en uso o de las últimas 24 h se respetan."
        action={<ActionButton label={cats().length ? "Volver a analizar" : "Analizar"} busyLabel="Analizando…" class="btn-ghost" run={scan} />}
      >
        <Show when={cats().length}>
          <div class="check-list">
            <For each={cats()}>
              {(c) => (
                <label class="check-row" classList={{ dim: c.bytes === 0 }}>
                  <input type="checkbox" checked={selected().has(c.id)} onChange={() => toggle(c.id)} />
                  <span class="check-name">{c.name}<small>{c.description}</small></span>
                  <span class="check-size">{fmtBytes(c.bytes)}</span>
                </label>
              )}
            </For>
            <label class="check-row">
              <input type="checkbox" checked={bin()} onChange={(e) => setBin(e.currentTarget.checked)} />
              <span class="check-name">Vaciar la papelera<small>Borrado permanente: no se puede deshacer.</small></span>
              <span />
            </label>
          </div>
          <div class="tool-footer">
            <span>Seleccionado: <b>{fmtBytes(total())}</b></span>
            <ActionButton
              label="Limpiar"
              busyLabel="Limpiando…"
              disabled={!selected().size && !bin()}
              run={async () => {
                const freed = await api.cleanRun([...selected()], bin());
                toast(`Liberados ${fmtBytes(freed)}`, "ok");
                await scan();
              }}
            />
          </div>
        </Show>
      </ToolCard>

      <ToolCard
        icon={I.disk}
        title="Optimizar unidades"
        desc="TRIM en SSD/NVMe (avisa al disco de qué bloques están libres) y desfragmentación solo en discos mecánicos."
        action={<ActionButton label="Optimizar" busyLabel="Optimizando…" run={async () => setDrives(await api.optimizeDrives())} />}
      >
        <Show when={drives().length}>
          <div class="result-list">
            <For each={drives()}>
              {(d) => <div>{d.letter}: · {d.media} · {d.action} · {d.ok ? "✓ hecho" : "✗ falló"}</div>}
            </For>
          </div>
        </Show>
      </ToolCard>

      <ToolCard
        icon={I.wrench}
        title="Reparar archivos de Windows"
        desc="DISM repara la imagen del sistema y SFC sustituye archivos dañados. Tarda entre 5 y 20 minutos; puedes seguir usando Snappy."
        action={<ActionButton label="Escanear y reparar" busyLabel="Reparando… (tarda)" run={async () => setRepair(await api.repairSystem())} />}
      >
        <Show when={repair()}><pre class="output">{repair()}</pre></Show>
      </ToolCard>

      <ToolCard
        icon={I.shield}
        title="Reparar Microsoft Defender"
        desc="Limpia firmas dinámicas corruptas, actualiza firmas, restablece la app Seguridad de Windows e inicia el servicio."
        action={<ActionButton label="Reparar" busyLabel="Reparando…" run={async () => setDefender(await api.fixDefender())} />}
      >
        <Show when={defender()}><pre class="output">{defender()}</pre></Show>
      </ToolCard>

      <ToolCard
        icon={I.chip}
        title="Asistente de drivers de GPU"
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
