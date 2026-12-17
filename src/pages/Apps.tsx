import { createResource, createSignal, For, Show } from "solid-js";
import { api } from "../api";
import { PackPage } from "../components/Packs";
import { Icon } from "../components/Icon";
import { fmtBytes } from "./Tools";
import { sectionById } from "../sections";
import { toast } from "../store";

function RunButton(props: { label: string; run: () => Promise<unknown> }) {
  const [busy, setBusy] = createSignal(false);
  return (
    <button class="btn btn-ghost" disabled={busy()} onClick={async () => {
      setBusy(true);
      try { await props.run(); } catch (e) { toast(String(e), "error"); } finally { setBusy(false); }
    }}>{busy() ? "Trabajando…" : props.label}</button>
  );
}

/** Ajustes que solo se pueden cambiar con seguridad desde dentro de la propia app. */
function Checklist(props: { title: string; note: string; items: [string, string][] }) {
  return (
    <div class="card tool">
      <div class="tweak-name">{props.title}</div>
      <p class="note">{props.note}</p>
      <ol class="manual">
        <For each={props.items}>{([where, what]) => <li><b>{where}</b> — {what}</li>}</For>
      </ol>
    </div>
  );
}

const clean = async (id: string, name: string) => {
  const freed = await api.cleanRun([id], false);
  toast(`${name}: liberados ${fmtBytes(freed)}`, "ok");
};

/** Cabecera de la app: estado, instalar/actualizar con winget y acciones rápidas. */
function AppHero(props: { id: string; name: string; tagline: string; icon: string; children?: any }) {
  const [installed, { refetch }] = createResource(() => api.appInstalled(props.id));
  const [busy, setBusy] = createSignal(false);
  const install = async () => {
    setBusy(true);
    try {
      toast(await api.installApp(props.id), "ok");
      refetch();
    } catch (e) {
      toast(`${props.name}: ${e}`, "error");
    } finally {
      setBusy(false);
    }
  };
  return (
    <section class="card app-hero">
      <div class="app-hero-glow" />
      <div class="app-logo"><Icon d={props.icon} size={34} /></div>
      <div class="app-hero-text">
        <div class="app-hero-title">
          <h2>{props.name}</h2>
          <Show when={installed() !== undefined}>
            <span class="app-status" classList={{ ok: installed() }}>{installed() ? "Instalado" : "No instalado"}</span>
          </Show>
        </div>
        <p>{props.tagline}</p>
      </div>
      <div class="app-hero-actions">
        <button class="btn btn-accent" disabled={busy()} onClick={install}>
          {busy() ? <><span class="spinner" /> {installed() ? "Actualizando…" : "Descargando…"}</> : installed() ? "Actualizar" : "Descargar e instalar"}
        </button>
        {props.children}
      </div>
    </section>
  );
}

const VIVALDI_ICON = "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM8 9l4 7 4-7";
const BRAVE_ICON = "M12 3l7 3-1 9-6 6-6-6-1-9zM9 10l3 3 3-3";
const FIREFOX_ICON = "M12 3a9 9 0 1 0 9 9c0-2-1-4-2-5 0 2-1 3-2 3 1-3-1-6-4-7 1 3-1 5-3 5-2 0-2-2-1-3-2 1-3 3-3 5";
const STEAM_ICON = "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM15 8.5a2.5 2.5 0 1 1 0 .01M8 15l4-2";

export function VivaldiPage() {
  return (
    <div class="stack">
      <AppHero id="vivaldi" name="Vivaldi" icon={VIVALDI_ICON}
        tagline="Las directivas se aplican al reiniciar Vivaldi (verás «Administrado por tu organización»: es normal). Para la interfaz y los flags, ciérralo antes.">
        <RunButton label="Limpiar caché" run={() => clean("vivaldi", "Vivaldi")} />
      </AppHero>
      <PackPage section={sectionById("vivaldi")} />
      <Checklist
        title="Ajustes recomendados dentro de Vivaldi"
        note="Estos solo se pueden cambiar con seguridad desde la configuración de Vivaldi (Ctrl+F12):"
        items={[
          ["General → Inicio", "activa «Carga diferida de las pestañas restauradas» (lazy load): arranca al instante aunque tengas 50 pestañas."],
          ["Pestañas → Vista de pestañas", "desactiva las miniaturas emergentes si no las usas."],
          ["Pestañas → Hibernación", "usa «Hibernar pestañas en segundo plano» en pilas y espacios de trabajo grandes."],
          ["Extensiones", "cada extensión es un proceso más: quita las que no uses a diario."],
          ["Privacidad → Bloqueo de rastreadores y anuncios", "bloquear anuncios = páginas más ligeras y menos CPU."],
        ]}
      />
    </div>
  );
}

export function BravePage() {
  return (
    <div class="stack">
      <AppHero id="brave" name="Brave" icon={BRAVE_ICON}
        tagline="Las directivas se aplican al reiniciar Brave (verás «Administrado por tu organización»: es normal). Para los flags, ciérralo antes.">
        <RunButton label="Limpiar caché" run={() => clean("brave", "Brave")} />
      </AppHero>
      <PackPage section={sectionById("brave")} />
      <Checklist
        title="Ajustes recomendados dentro de Brave"
        note="Estos están en brave://settings y es mejor que los elijas tú:"
        items={[
          ["Shields", "deja el bloqueo de anuncios y rastreadores en «Agresivo» si las webs que usas no se rompen: páginas más ligeras."],
          ["Sistema", "activa «Ahorro de memoria» y desactiva «Seguir ejecutando apps en segundo plano» si no lo hace ya Snappy."],
          ["Apariencia", "oculta los botones de la barra que no uses (Leo, Wallet, VPN) para una barra limpia."],
          ["Extensiones", "cada extensión es un proceso más: quita las que no uses a diario."],
        ]}
      />
    </div>
  );
}

export function FirefoxPage() {
  return (
    <div class="stack">
      <AppHero id="firefox" name="Firefox" icon={FIREFOX_ICON}
        tagline="Las directivas se aplican al reiniciar Firefox (verás «Administrado por tu organización»: es normal). Para la velocidad y el scroll, ciérralo antes.">
        <RunButton label="Limpiar caché" run={() => clean("firefox", "Firefox")} />
      </AppHero>
      <PackPage section={sectionById("firefox")} />
      <Checklist
        title="Ajustes recomendados dentro de Firefox"
        note="Estos están en about:preferences y es mejor que los elijas tú:"
        items={[
          ["General → Rendimiento", "deja marcado «Usar la configuración de rendimiento recomendada» salvo que tengas tirones con la GPU."],
          ["Privacidad → Protección contra rastreo", "«Estricta» = páginas más ligeras; si alguna web falla, vuelve a «Estándar»."],
          ["General → Pestañas", "activa «Cerrar pestañas inactivas» si tienes poca RAM."],
          ["Complementos", "cada complemento ocupa memoria: quita los que no uses a diario."],
        ]}
      />
    </div>
  );
}

export function SteamPage() {
  return (
    <div class="stack">
      <AppHero id="steam" name="Steam" icon={STEAM_ICON}
        tagline="Steam no tiene opción para salir del todo al cerrar con la X: activa «La X cierra Steam» o usa «Cerrar del todo».">
        <RunButton label="Cerrar del todo" run={async () => { await api.steamShutdown(); toast("Steam se está cerrando por completo", "ok"); }} />
        <RunButton label="Liberar RAM" run={async () => { await api.steamRestartWebhelper(); toast("Navegador de Steam reiniciado: RAM liberada", "ok"); }} />
        <RunButton label="Limpiar" run={() => clean("steam", "Steam")} />
      </AppHero>
      <PackPage section={sectionById("steam")} />
      <Checklist
        title="Ajustes recomendados dentro de Steam"
        note="Steam no guarda estos ajustes en un sitio documentado, así que Snappy no los toca a ciegas. Cámbialos en Steam → Configuración:"
        items={[
          ["Interfaz", "desactiva «Aceleración por GPU en las vistas web» si tienes gráfica integrada o poca RAM, y «Desplazamiento suave»."],
          ["Biblioteca", "activa «Modo de bajo ancho de banda» y «Modo de bajo rendimiento», y desactiva el contenido de la comunidad."],
          ["En la partida", "desactiva la interfaz de Steam en partida (overlay) si no la usas: menos input lag y RAM."],
          ["Grabación de partidas", "desactívala si no grabas: graba en segundo plano y consume GPU."],
          ["Descargas", "desactiva «Permitir descargas durante las partidas»."],
          ["Caché de sombreadores", "déjala ACTIVADA: precompila shaders y evita tirones al jugar."],
        ]}
      />
    </div>
  );
}
