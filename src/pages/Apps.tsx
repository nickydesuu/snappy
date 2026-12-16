import { createSignal, For } from "solid-js";
import { api } from "../api";
import { PackPage } from "../components/Packs";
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

export function VivaldiPage() {
  return (
    <div class="stack">
      <div class="card tool">
        <div class="action-card flat">
          <div class="action-text">
            <div class="tweak-name">Herramientas de Vivaldi</div>
            <div class="tweak-desc">
              Las directivas se aplican al reiniciar Vivaldi; compruébalas en <code>vivaldi://policy</code>. Para la interfaz
              ligera y los flags, cierra Vivaldi antes de activarlos.
            </div>
          </div>
          <RunButton label="Limpiar caché de Vivaldi" run={() => clean("vivaldi", "Vivaldi")} />
        </div>
      </div>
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

export function SteamPage() {
  return (
    <div class="stack">
      <div class="card tool">
        <div class="action-card flat">
          <div class="action-text">
            <div class="tweak-name">Herramientas de Steam</div>
            <div class="tweak-desc">
              Reiniciar el web helper libera la RAM que acumula la tienda/biblioteca sin cerrar Steam ni tus juegos.
              La limpieza borra caché web, logs, volcados, redistribuibles sobrantes y descargas a medias.
            </div>
          </div>
          <div class="row-gap">
            <RunButton label="Reiniciar web helper" run={async () => { await api.steamRestartWebhelper(); toast("steamwebhelper reiniciado", "ok"); }} />
            <RunButton label="Limpiar Steam" run={() => clean("steam", "Steam")} />
          </div>
        </div>
      </div>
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
