import { createEffect, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { api, type BenchResult, type GpuResult } from "../api";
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

type GpuRun = Required<GpuResult>;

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
  const avgFps = (ft.length / totalMs) * 1000;
  const low1 = worst(0.01);
  return {
    avgFps: r(avgFps),
    low1: r(low1),
    low01: r(worst(0.001)),
    stutterPct: r((stutters / ft.length) * 100),
    frames: ft.length,
    frametimes: graph.map(r),
    avgFrametime: Math.round((totalMs / ft.length) * 100) / 100,
    minFps: r(1000 / sorted[0]),
    // Qué parte de la fluidez media se mantiene en los peores momentos.
    consistency: Math.round((low1 / avgFps) * 100),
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

// ───────── Puntuación Snappy ─────────

/** Valores de referencia (un PC gaming de gama alta ≈ 100 % en cada parte). */
const REF = { single: 2000, multi: 25000, fps: 600, low1: 400, mem: 30, disk: 5000 };

function parts(r: BenchResult) {
  const cpu = (r.cpu.single / REF.single + r.cpu.multi / REF.multi) / 2;
  const gpu = (r.gpu.avgFps / REF.fps) * 0.6 + (r.gpu.low1 / REF.low1) * 0.4;
  const mem = r.sys ? r.sys.memGbps / REF.mem : 0;
  const disk = r.sys ? (r.sys.diskWriteMbps + r.sys.diskReadMbps) / 2 / REF.disk : 0;
  return { cpu, gpu, mem, disk };
}

function snappyScore(r: BenchResult) {
  const p = parts(r);
  return Math.round((p.cpu * 0.3 + p.gpu * 0.35 + p.mem * 0.15 + p.disk * 0.2) * 10000);
}

function tier(score: number) {
  if (score >= 9000) return "Bestia";
  if (score >= 7000) return "Muy rápido";
  if (score >= 5000) return "Rápido";
  if (score >= 3000) return "Sólido";
  return "Básico";
}

function ScoreCard(props: { r: BenchResult; prev?: BenchResult }) {
  const score = () => props.r.score ?? snappyScore(props.r);
  const [shown, setShown] = createSignal(0);
  // Cuenta hasta la puntuación con una curva rápida (solo cambia el texto).
  createEffect(() => {
    const to = score();
    const start = performance.now();
    let raf = 0;
    const step = (now: number) => {
      const t = Math.min(1, (now - start) / 900);
      setShown(Math.round(to * (1 - Math.pow(1 - t, 3))));
      if (t < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    onCleanup(() => cancelAnimationFrame(raf));
  });
  const bars = () => {
    const p = parts(props.r);
    return [["CPU", p.cpu], ["GPU", p.gpu], ["RAM", p.mem], ["Disco", p.disk]] as [string, number][];
  };
  const d = () => delta(score(), props.prev ? props.prev.score ?? snappyScore(props.prev) : undefined);

  return (
    <section class="card score-card">
      <div class="score-glow" />
      <div class="score-main">
        <span class="hero-kicker">Puntuación Snappy</span>
        <b class="score-num">{shown().toLocaleString("es-ES")}</b>
        <div class="row-gap">
          <span class="score-tier">{tier(score())}</span>
          <Show when={d()}>{(x) => <span class="stat-delta" classList={{ good: x().good, bad: !x().good }}>{x().text} vs anterior</span>}</Show>
        </div>
      </div>
      <div class="score-bars">
        <For each={bars()}>
          {([name, v], i) => (
            <div class="score-bar">
              <span>{name}</span>
              <div class="meter"><div class="meter-fill" style={{ transform: `scaleX(${Math.min(1, v)})`, "transition-delay": `${i() * 80}ms` }} /></div>
              <b>{Math.round(v * 100)}%</b>
            </div>
          )}
        </For>
      </div>
    </section>
  );
}

type Phase = "idle" | "cpu" | "sys" | "gpu";
const PHASE_TEXT: Record<Phase, string> = {
  idle: "La escena de GPU aparecerá aquí",
  cpu: "Midiendo CPU (un núcleo y todos los hilos)…",
  sys: "Midiendo RAM y velocidad real del disco…",
  gpu: "",
};

export function BenchmarkPage() {
  const [history, setHistory] = createSignal<BenchResult[]>([]);
  const [phase, setPhase] = createSignal<Phase>("idle");
  const [progress, setProgress] = createSignal(0);
  const [label, setLabel] = createSignal("");
  let canvas!: HTMLCanvasElement;
  let results!: HTMLDivElement;

  onMount(() => api.benchHistory().then(setHistory));

  const latest = () => history()[history().length - 1];
  const previous = () => history()[history().length - 2];

  const run = async () => {
    try {
      setProgress(0);
      setPhase("cpu");
      const cpu = await api.benchCpu();
      setPhase("sys");
      const sys = await api.benchSystem();
      setPhase("gpu");
      await new Promise((r) => setTimeout(r, 50));
      const gpu = await runGpu(canvas, 15, setProgress);
      const result: BenchResult = { date: new Date().toLocaleString("es-ES"), label: label() || `Prueba ${history().length + 1}`, cpu, gpu, sys };
      result.score = snappyScore(result);
      setHistory(await api.benchSave(result));
      setLabel("");
      toast(`¡Listo! Puntuación ${result.score.toLocaleString("es-ES")} · desliza para ver los resultados`, "ok");
      // Al terminar, bajamos solos hasta los resultados.
      requestAnimationFrame(() => results?.scrollIntoView({ behavior: "smooth", block: "start" }));
    } catch (e) {
      toast(`Benchmark: ${e}`, "error");
    } finally {
      setPhase("idle");
    }
  };

  const Stat = (p: { name: string; value: string | number; d?: ReturnType<typeof delta> }) => (
    <div class="stat">
      <div class="info-label">{p.name}</div>
      <div class="stat-value">{p.value}</div>
      <Show when={p.d}>{(d) => <div class="stat-delta" classList={{ good: d().good, bad: !d().good }}>{d().text}</div>}</Show>
    </div>
  );

  return (
    <div class="stack">
      <div class="card tool">
        <div class="action-card flat">
          <div class="action-text">
            <div class="tweak-name">Cómo usarlo</div>
            <div class="tweak-desc">
              Haz una prueba «Antes», aplica un modo o packs (reinicia si lo piden) y haz otra «Después». Dura ~25 s:
              cierra programas pesados y no muevas la ventana.
            </div>
          </div>
          <input class="text-input" placeholder="Nombre (p. ej. Antes)" value={label()} onInput={(e) => setLabel(e.currentTarget.value)} />
          <button class="btn btn-accent" disabled={phase() !== "idle"} onClick={run}>
            {phase() === "idle" ? "Iniciar benchmark" : phase() === "gpu" ? `GPU ${Math.round(progress() * 100)} %` : "Midiendo…"}
          </button>
        </div>
        <div class="bench-stage" classList={{ running: phase() === "gpu" }}>
          <canvas ref={canvas} width="1920" height="1080" />
          <Show when={phase() !== "gpu"}>
            <div class="bench-placeholder">
              <Show when={phase() !== "idle"}><span class="spinner" /></Show>
              {PHASE_TEXT[phase()]}
            </div>
          </Show>
        </div>
      </div>

      <div ref={results} class="stack">
        <Show when={latest()}>
          {(r) => (
            <>
              <ScoreCard r={r()} prev={previous()} />
              <div class="card tool">
                <div class="tweak-name">{r().label} · <span class="muted">{r().date}</span></div>
                <h4 class="bench-group">Juego (GPU)</h4>
                <div class="stats">
                  <Stat name="FPS medios" value={r().gpu.avgFps} d={delta(r().gpu.avgFps, previous()?.gpu.avgFps)} />
                  <Stat name="1 % low" value={r().gpu.low1} d={delta(r().gpu.low1, previous()?.gpu.low1)} />
                  <Stat name="0,1 % low" value={r().gpu.low01} d={delta(r().gpu.low01, previous()?.gpu.low01)} />
                  <Stat name="FPS mínimos" value={r().gpu.minFps ?? "—"} />
                  <Stat name="Frametime" value={r().gpu.avgFrametime ? `${r().gpu.avgFrametime} ms` : "—"} />
                  <Stat name="Consistencia" value={r().gpu.consistency != null ? `${r().gpu.consistency} %` : "—"} />
                  <Stat name="Tirones" value={`${r().gpu.stutterPct} %`} d={delta(r().gpu.stutterPct, previous()?.gpu.stutterPct, true)} />
                </div>
                <h4 class="bench-group">Sistema</h4>
                <div class="stats">
                  <Stat name="CPU 1 núcleo" value={r().cpu.single} d={delta(r().cpu.single, previous()?.cpu.single)} />
                  <Stat name={`CPU ${r().cpu.threads} hilos`} value={r().cpu.multi} d={delta(r().cpu.multi, previous()?.cpu.multi)} />
                  <Stat name="RAM" value={r().sys ? `${r().sys!.memGbps} GB/s` : "—"} d={delta(r().sys?.memGbps ?? 0, previous()?.sys?.memGbps)} />
                  <Stat name="Disco escritura" value={r().sys ? `${r().sys!.diskWriteMbps} MB/s` : "—"} />
                  <Stat name="Disco lectura" value={r().sys ? `${r().sys!.diskReadMbps} MB/s` : "—"} />
                </div>
                <div class="info-label graph-label">Frametimes (ms) · los picos son tirones</div>
                <FrameGraph ft={r().gpu.frametimes} />
              </div>
            </>
          )}
        </Show>
      </div>

      <Show when={history().length > 1}>
        <div class="card tool">
          <div class="tool-footer">
            <div class="tweak-name">Historial</div>
            <button class="btn btn-ghost" onClick={async () => { await api.benchClear(); setHistory([]); }}>Borrar historial</button>
          </div>
          <table class="bench-table">
            <thead><tr><th>Prueba</th><th>Fecha</th><th>Puntuación</th><th>FPS</th><th>1 %</th><th>Tirones</th><th>CPU multi</th><th>Disco</th></tr></thead>
            <tbody>
              <For each={[...history()].reverse()}>
                {(h) => (
                  <tr>
                    <td>{h.label}</td><td>{h.date}</td><td><b>{(h.score ?? snappyScore(h)).toLocaleString("es-ES")}</b></td>
                    <td>{h.gpu.avgFps}</td><td>{h.gpu.low1}</td><td>{h.gpu.stutterPct} %</td><td>{h.cpu.multi}</td>
                    <td>{h.sys ? `${h.sys.diskReadMbps} MB/s` : "—"}</td>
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
