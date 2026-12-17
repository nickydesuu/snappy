import { createResource, createSignal, For, Show } from "solid-js";
import { api } from "../api";
import { setMany, states, toast } from "../store";

/**
 * Transparencia de la barra de tareas por niveles. Los tres primeros son
 * ajustes de Windows (sin nada en segundo plano); el «Cristal» total solo es
 * posible con TranslucentTB, que se queda en la bandeja.
 */
const LEVELS = [
  { id: "opaque", name: "Opaca", desc: "Sin transparencias en ningún sitio de Windows: lo más ligero para la GPU." },
  { id: "normal", name: "Mica", desc: "El efecto de serie de Windows 11: la barra deja ver un poco el fondo." },
  { id: "more", name: "Más transparente", desc: "El modo de transparencia oculto de Windows: se ve mucho más el fondo. Reinicia el Explorador al aplicarlo." },
  { id: "glass", name: "Cristal", desc: "Totalmente transparente con TranslucentTB (gratis y de código abierto). Windows no lo permite sin ella, así que se queda en la bandeja." },
] as const;

type Level = (typeof LEVELS)[number]["id"];

export function TaskbarGlass() {
  const [tb, { refetch }] = createResource(() => api.appInstalled("translucenttb"));
  const [busy, setBusy] = createSignal(false);
  /** Nivel elegido que obliga a desinstalar TranslucentTB: se confirma antes. */
  const [pending, setPending] = createSignal<Level | null>(null);
  const level = (): Level =>
    tb() ? "glass" : states.disable_transparency ? "opaque" : states.taskbar_more_transparent ? "more" : "normal";

  const choose = async (id: Level) => {
    if (busy() || id === level()) return setPending(null);
    if (tb() && id !== "glass" && pending() !== id) return setPending(id);
    setPending(null);
    setBusy(true);
    try {
      if (tb() && id !== "glass") toast(await api.uninstallApp("translucenttb"), "ok");
      if (id === "glass") {
        toast("Descargando TranslucentTB…");
        toast(await api.installApp("translucenttb"), "ok");
      } else {
        const failed = [
          ...(await setMany(["disable_transparency"], id === "opaque")),
          ...(await setMany(["taskbar_more_transparent"], id === "more")),
        ];
        if (failed.length) toast(`No se pudo aplicar: ${failed.join(", ")}`, "error");
      }
      refetch();
    } catch (e) {
      toast(String(e), "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <section class="card glass-card">
      <div class="glass-head">
        <h3>Transparencia de la barra de tareas</h3>
        <Show when={busy()}><span class="spinner" /></Show>
      </div>
      <div class="glass-levels">
        <For each={LEVELS}>
          {(l) => (
            <button class="glass-level" classList={{ on: level() === l.id, ask: pending() === l.id }} disabled={busy() || tb.loading} onClick={() => choose(l.id)}>
              <span class={`glass-preview p-${l.id}`}><i /></span>
              <b>{l.name}</b>
            </button>
          )}
        </For>
      </div>
      <Show
        when={pending()}
        fallback={<p class="glass-desc">{LEVELS.find((l) => l.id === level())?.desc}</p>}
      >
        <p class="glass-desc glass-warn">
          Para usar «{LEVELS.find((l) => l.id === pending())?.name}» hay que desinstalar TranslucentTB. Pulsa otra vez para
          confirmarlo.
        </p>
      </Show>
    </section>
  );
}
