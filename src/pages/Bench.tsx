import { createSignal, For, onMount, Show } from "solid-js";
import { api, type BenchResult } from "../api";
import { toast } from "../store";

// ───────── Escena de GPU: raymarching de esferas y suelo con niebla ─────────

const VERT = `#version 300 es
in vec2 p; void main(){ gl_Position = vec4(p, 0.0, 1.0); }`;

const FRAG = `#version 300 es
precision highp float;
uniform vec2 res; uniform float t; out vec4 o;
float sdSphere(vec3 p, float r){ return length(p) - r; }
float map(vec3 p){
  vec3 q = p; q.xz = mod(q.xz + 2.0, 4.0) - 2.0;
  float s = sdSphere(q - vec3(0.0, 0.8 + 0.3*sin(t*2.0 + p.x), 0.0), 0.8);
  float plane = p.y + 0.2*sin(p.x*1.5 + t)*cos(p.z*1.5);
  return min(s, plane);
}
vec3 normal(vec3 p){ vec2 e = vec2(0.001, 0.0);
  return normalize(vec3(map(p+e.xyy)-map(p-e.xyy), map(p+e.yxy)-map(p-e.yxy), map(p+e.yyx)-map(p-e.yyx))); }
float shadow(vec3 ro, vec3 rd){ float r = 1.0, d = 0.02;
  for(int i = 0; i < 48; i++){ float h = map(ro + rd*d); r = min(r, 8.0*h/d); d += clamp(h, 0.02, 0.4); if(h < 0.001 || d > 12.0) break; }
  return clamp(r, 0.0, 1.0); }
void main(){
  vec2 uv = (gl_FragCoord.xy - 0.5*res) / res.y;
  vec3 ro = vec3(4.0*sin(t*0.3), 2.2, t*1.5), rd = normalize(vec3(uv, 1.2));
  float d = 0.0; int i;
  for(i = 0; i < 128; i++){ float h = map(ro + rd*d); if(h < 0.001 || d > 40.0) break; d += h; }
  vec3 col = mix(vec3(0.04,0.05,0.07), vec3(0.17,0.9,0.85), 0.15);
  if(d < 40.0){
    vec3 p = ro + rd*d, n = normal(p), l = normalize(vec3(0.6, 0.8, -0.3));
    float dif = max(dot(n, l), 0.0) * shadow(p + n*0.01, l);
    vec3 base = mix(vec3(0.48,0.25,0.89), vec3(0.17,0.9,0.85), 0.5 + 0.5*sin(p.x*0.5 + p.z*0.3));
    col = base * (0.15 + dif) + pow(max(dot(reflect(rd, n), l), 0.0), 32.0) * 0.6;
    col = mix(col, vec3(0.04,0.05,0.07), 1.0 - exp(-0.03*d*d*0.1));
  }
  o = vec4(pow(col, vec3(0.4545)), 1.0);
}`;

interface GpuRun { avgFps: number; low1: number; low01: number; stutterPct: number; frames: number; frametimes: number[] }

/** Calcula las métricas a partir de los tiempos de frame (ms). */
function analyze(ft: number[], totalMs: number): GpuRun {
  const sorted = [...ft].sort((a, b) => b - a); // de peor a mejor
  const worst = (pct: number) => {
    const n = Math.max(1, Math.floor(ft.length * pct));
    const avg = sorted.slice(0, n).reduce((a, b) => a + b, 0) / n;
    return 1000 / avg;
  };
  const median = [...ft].sort((a, b) => a - b)[Math.floor(ft.length / 2)];
  const stutters = ft.filter((x) => x > median * 2).length;
  // Reducimos la gráfica a ~300 puntos (máximo de cada tramo: los picos importan).
  const step = Math.max(1, Math.floor(ft.length / 300));
  const graph: number[] = [];
  for (let i = 0; i < ft.length; i += step) graph.push(Math.max(...ft.slice(i, i + step)));
  const r = (x: number) => Math.round(x * 10) / 10;
  return {
    avgFps: r((ft.length / totalMs) * 1000),
    low1: r(worst(0.01)),
    low01: r(worst(0.001)),
    stutterPct: r((stutters / ft.length) * 100),
    frames: ft.length,
    frametimes: graph.map(r),
  };
}

/**
 * Renderiza lo más rápido posible, sin esperar al VSync: cada frame se
 * dibuja y se sincroniza con la GPU (readPixels de 1 píxel) y el siguiente
 * se programa con MessageChannel, que no está limitado a la tasa de refresco.
 */
function runGpu(canvas: HTMLCanvasElement, seconds: number, onProgress: (p: number) => void): Promise<GpuRun> {
  return new Promise((resolve, reject) => {
    const gl = canvas.getContext("webgl2", { antialias: false, preserveDrawingBuffer: false, powerPreference: "high-performance" });
    if (!gl) return reject("WebGL2 no disponible");
    const sh = (type: number, src: string) => {
      const s = gl.createShader(type)!;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw gl.getShaderInfoLog(s);
      return s;
    };
    const prog = gl.createProgram()!;
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, VERT));
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, FRAG));
    gl.linkProgram(prog);
    gl.useProgram(prog);
    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(prog, "p");
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
    const uRes = gl.getUniformLocation(prog, "res");
    const uT = gl.getUniformLocation(prog, "t");
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2f(uRes, canvas.width, canvas.height);

    const px = new Uint8Array(4);
    const ch = new MessageChannel();
    const warmup = 1500;
    const start = performance.now();
    let last = start;
    const ft: number[] = [];

    ch.port1.onmessage = () => {
      const now = performance.now();
      const el = now - start;
      if (el > warmup) ft.push(now - last);
      last = now;
      gl.uniform1f(uT, el / 1000);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); // espera a la GPU
      onProgress(Math.min(1, el / (seconds * 1000 + warmup)));
      if (el < seconds * 1000 + warmup) ch.port2.postMessage(0);
      else resolve(analyze(ft, ft.reduce((a, b) => a + b, 0)));
    };
    ch.port2.postMessage(0);
  });
}

function FrameGraph(props: { ft: number[] }) {
  const max = () => Math.max(16.7, ...props.ft) * 1.1;
  const points = () =>
    props.ft.map((v, i) => `${(i / Math.max(1, props.ft.length - 1)) * 600},${120 - (v / max()) * 120}`).join(" ");
  return (
    <svg class="frame-graph" viewBox="0 0 600 120" preserveAspectRatio="none">
      <polyline points={points()} />
    </svg>
  );
}

const delta = (now: number, before?: number, invert = false) => {
  if (before == null || before === 0) return null;
  const d = ((now - before) / before) * 100 * (invert ? -1 : 1);
  return { text: `${d >= 0 ? "+" : ""}${d.toFixed(1)} %`, good: d >= 0 };
};

export function BenchmarkPage() {
  const [history, setHistory] = createSignal<BenchResult[]>([]);
  const [phase, setPhase] = createSignal<"idle" | "cpu" | "gpu">("idle");
  const [progress, setProgress] = createSignal(0);
  const [label, setLabel] = createSignal("");
  let canvas!: HTMLCanvasElement;

  onMount(() => api.benchHistory().then(setHistory));

  const latest = () => history()[history().length - 1];
  const previous = () => history()[history().length - 2];

  const run = async () => {
    try {
      setPhase("cpu");
      setProgress(0);
      const cpu = await api.benchCpu();
      setPhase("gpu");
      await new Promise((r) => setTimeout(r, 50));
      const gpu = await runGpu(canvas, 15, setProgress);
      const result: BenchResult = {
        date: new Date().toLocaleString("es-ES"),
        label: label() || `Prueba ${history().length + 1}`,
        cpu,
        gpu,
      };
      setHistory(await api.benchSave(result));
      setLabel("");
      toast(`Benchmark completado: ${gpu.avgFps} FPS de media`, "ok");
    } catch (e) {
      toast(`Benchmark: ${e}`, "error");
    } finally {
      setPhase("idle");
    }
  };

  const Stat = (p: { name: string; value: string | number; d: ReturnType<typeof delta> }) => (
    <div class="stat">
      <div class="info-label">{p.name}</div>
      <div class="stat-value">{p.value}</div>
      <Show when={p.d}>{(d) => <div class="stat-delta" classList={{ good: d().good, bad: !d().good }}>{d().text} vs anterior</div>}</Show>
    </div>
  );

  return (
    <div class="stack">
      <div class="card tool">
        <div class="action-card flat">
          <div class="action-text">
            <div class="tweak-name">Cómo usarlo</div>
            <div class="tweak-desc">
              1) Haz una prueba «Antes». 2) Aplica tweaks y reinicia si lo piden. 3) Haz otra prueba «Después» y compara.
              Cierra programas pesados durante la prueba (dura ~20 s) y no muevas la ventana.
            </div>
          </div>
          <input class="text-input" placeholder="Nombre (p. ej. Antes)" value={label()} onInput={(e) => setLabel(e.currentTarget.value)} />
          <button class="btn btn-accent" disabled={phase() !== "idle"} onClick={run}>
            {phase() === "cpu" ? "Midiendo CPU…" : phase() === "gpu" ? `GPU ${Math.round(progress() * 100)} %` : "Iniciar benchmark"}
          </button>
        </div>
        <div class="bench-stage" classList={{ running: phase() === "gpu" }}>
          <canvas ref={canvas} width="1920" height="1080" />
          <Show when={phase() !== "gpu"}>
            <div class="bench-placeholder">{phase() === "cpu" ? "Midiendo CPU (un núcleo y todos los hilos)…" : "La escena de GPU aparecerá aquí"}</div>
          </Show>
        </div>
      </div>

      <Show when={latest()}>
        {(r) => (
          <div class="card tool">
            <div class="tweak-name">{r().label} · <span class="muted">{r().date}</span></div>
            <div class="stats">
              <Stat name="FPS medios" value={r().gpu.avgFps} d={delta(r().gpu.avgFps, previous()?.gpu.avgFps)} />
              <Stat name="1 % low" value={r().gpu.low1} d={delta(r().gpu.low1, previous()?.gpu.low1)} />
              <Stat name="0,1 % low" value={r().gpu.low01} d={delta(r().gpu.low01, previous()?.gpu.low01)} />
              <Stat name="Stutter" value={`${r().gpu.stutterPct} %`} d={delta(r().gpu.stutterPct, previous()?.gpu.stutterPct, true)} />
              <Stat name="CPU 1 núcleo" value={r().cpu.single} d={delta(r().cpu.single, previous()?.cpu.single)} />
              <Stat name={`CPU ${r().cpu.threads} hilos`} value={r().cpu.multi} d={delta(r().cpu.multi, previous()?.cpu.multi)} />
            </div>
            <div class="info-label graph-label">Frametimes (ms) · los picos son tirones</div>
            <FrameGraph ft={r().gpu.frametimes} />
          </div>
        )}
      </Show>

      <Show when={history().length > 1}>
        <div class="card tool">
          <div class="tool-footer">
            <div class="tweak-name">Historial</div>
            <button class="btn btn-ghost" onClick={async () => { await api.benchClear(); setHistory([]); }}>Borrar historial</button>
          </div>
          <table class="bench-table">
            <thead><tr><th>Prueba</th><th>Fecha</th><th>FPS</th><th>1 %</th><th>0,1 %</th><th>Stutter</th><th>CPU 1n</th><th>CPU multi</th></tr></thead>
            <tbody>
              <For each={[...history()].reverse()}>
                {(h) => (
                  <tr>
                    <td>{h.label}</td><td>{h.date}</td><td>{h.gpu.avgFps}</td><td>{h.gpu.low1}</td><td>{h.gpu.low01}</td>
                    <td>{h.gpu.stutterPct} %</td><td>{h.cpu.single}</td><td>{h.cpu.multi}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </Show>
    </div>
  );
}
