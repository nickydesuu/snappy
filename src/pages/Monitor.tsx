import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { api, type Snapshot } from "../api";
import { goTo, toast } from "../store";

const HISTORY = 60;

/** Pide una muestra por segundo solo mientras el componente está visible. */
function useSnapshots() {
  const [snap, setSnap] = createSignal<Snapshot | null>(null);
  const [cpuHist, setCpuHist] = createSignal<number[]>([]);
  const [gpuHist, setGpuHist] = createSignal<number[]>([]);
  let timer: number | undefined;
  const push = (set: (f: (p: number[]) => number[]) => void, v: number | null) =>
    set((h) => [...h, v ?? 0].slice(-HISTORY));
  const tick = async () => {
    try {
      const s = await api.hwSnapshot();
      setSnap(s);
      push(setCpuHist, s.cpu);
      push(setGpuHist, s.gpu);
    } catch { /* se reintenta en el siguiente segundo */ }
  };
  onMount(() => {
    tick();
    timer = window.setInterval(tick, 1000);
  });
  onCleanup(() => clearInterval(timer));
  return { snap, cpuHist, gpuHist };
}

function Spark(props: { data: number[]; class?: string }) {
  const pts = () =>
    props.data.map((v, i) => `${(i / (HISTORY - 1)) * 300},${60 - (Math.min(100, v) / 100) * 60}`).join(" ");
  return (
    <svg class={`spark ${props.class ?? ""}`} viewBox="0 0 300 60" preserveAspectRatio="none">
      <polyline points={pts()} />
    </svg>
  );
}

function Meter(props: { label: string; value: number | null; unit?: string; max?: number; sub?: string; hist?: number[]; cls?: string }) {
  const pct = () => (props.value == null ? 0 : Math.min(1, props.value / (props.max ?? 100)));
  return (
    <div class={`card meter-card ${props.cls ?? ""}`}>
      <div class="info-label">{props.label}</div>
      <div class="stat-value">
        {props.value == null ? "—" : `${props.unit ? Math.round(props.value * 10) / 10 : Math.round(props.value)}${props.unit ?? " %"}`}
      </div>
      <div class="info-sub">{props.sub ?? ""}</div>
      <div class="meter"><div class="meter-fill" style={{ transform: `scaleX(${pct()})` }} /></div>
      <Show when={props.hist}><Spark data={props.hist!} class={props.cls} /></Show>
    </div>
  );
}

interface Tip { text: string; tweaks: [string, string][] }

/** Diagnóstico sencillo de cuellos de botella a partir de la muestra actual. */
function diagnose(s: Snapshot): Tip[] {
  const tips: Tip[] = [];
  if (s.throttling)
    tips.push({
      text: "Thermal throttling: la CPU está bajando su frecuencia por temperatura o límite de energía. Limpia el polvo, usa una base refrigeradora en portátil y comprueba que está enchufado.",
      tweaks: [["latency", "power_max_performance"]],
    });
  if ((s.gpu ?? 0) > 95)
    tips.push({
      text: "Cuello de botella en la GPU (al 100 %): baja la resolución o la calidad en el juego. Ayudan HAGS y el perfil competitivo de tu juego.",
      tweaks: [["latency", "hags_on"], ["latency", "graphics_presentation"]],
    });
  if ((s.cpu ?? 0) > 90)
    tips.push({
      text: "La CPU va al límite: libera procesos en segundo plano y fija la energía al máximo.",
      tweaks: [["system", "reduce_background_services"], ["system", "browser_background_off"], ["latency", "power_max_performance"]],
    });
  if (s.ramTotalGb && s.ramUsedGb / s.ramTotalGb > 0.85)
    tips.push({
      text: "RAM casi llena: Windows empezará a usar el disco y habrá tirones. Cierra navegadores y quita apps de segundo plano.",
      tweaks: [["system", "background_apps_off"], ["system", "browser_background_off"]],
    });
  return tips;
}

export function MonitorPage() {
  const { snap, cpuHist, gpuHist } = useSnapshots();
  const tips = () => (snap() ? diagnose(snap()!) : []);

  return (
    <div class="stack">
      <div class="monitor-grid">
        <Meter label="CPU" value={snap()?.cpu ?? null} sub={snap()?.cpuMhz ? `${(snap()!.cpuMhz! / 1000).toFixed(2)} GHz` : ""} hist={cpuHist()} cls="m-cyan" />
        <Meter label="GPU" value={snap()?.gpu ?? null} sub={snap()?.vramGb != null ? `${snap()!.vramGb} GB de VRAM en uso` : ""} hist={gpuHist()} cls="m-lime" />
        <Meter label="RAM" value={snap()?.ramUsedGb ?? null} unit=" GB" max={snap()?.ramTotalGb ?? 16} sub={snap() ? `de ${snap()!.ramTotalGb} GB` : ""} cls="m-violet" />
        <Meter label="Temperatura" value={snap()?.tempC ?? null} unit=" °C" max={100} sub="Zona térmica ACPI (placa/CPU)" cls="m-magenta" />
      </div>

      <div class="card tool">
        <div class="action-card flat">
          <div class="action-text">
            <div class="tweak-name">Overlay en juego · Alt+H</div>
            <div class="tweak-desc">
              Panel pequeño siempre encima, que deja pasar los clics. Funciona en juegos en ventana o pantalla completa sin bordes
              (en pantalla completa exclusiva Windows no deja dibujar encima). Solo existe mientras Snappy está abierto.
            </div>
          </div>
          <button class="btn btn-accent" onClick={async () => {
            try { await api.toggleOverlay(); } catch (e) { toast(String(e), "error"); }
          }}>Abrir / cerrar overlay</button>
        </div>
      </div>

      <h3 class="list-title">Diagnóstico</h3>
      <For each={tips()} fallback={<div class="card tool ok-box">✓ Sin cuellos de botella ahora mismo. Abre un juego para analizarlo bajo carga.</div>}>
        {(t) => (
          <div class="card tool warn-box">
            <div class="tweak-desc">{t.text}</div>
            <div class="row-gap">
              <For each={t.tweaks}>
                {([sec, id]) => <button class="chip" onClick={() => goTo(sec, id)}>Ver tweak →</button>}
              </For>
            </div>
          </div>
        )}
      </For>
    </div>
  );
}

/** Contenido de la ventana del overlay (Alt+H). */
export function Overlay() {
  const { snap } = useSnapshots();
  const row = (k: string, v: string) => (
    <div class="ov-row"><span>{k}</span><b>{v}</b></div>
  );
  return (
    <div class="overlay">
      <div class="ov-title">snappy<i /></div>
      {row("CPU", snap()?.cpu != null ? `${snap()!.cpu} %` : "—")}
      {row("Frecuencia", snap()?.cpuMhz ? `${(snap()!.cpuMhz! / 1000).toFixed(2)} GHz` : "—")}
      {row("GPU", snap()?.gpu != null ? `${snap()!.gpu} %` : "—")}
      {row("RAM", snap() ? `${snap()!.ramUsedGb} / ${snap()!.ramTotalGb} GB` : "—")}
      {row("Temp.", snap()?.tempC != null ? `${snap()!.tempC} °C` : "—")}
      <Show when={snap()?.throttling}><div class="ov-warn">⚠ Thermal throttling</div></Show>
    </div>
  );
}
