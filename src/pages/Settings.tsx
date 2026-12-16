import { For, Match, Show, Switch } from "solid-js";
import { api, type Corner } from "../api";
import { SCALES, saveSettings, settings, version } from "../appSettings";
import isotype from "../assets/isotype.png";
import { Toggle } from "../components/TweakCard";
import { toast } from "../store";
import { checkForUpdates, installAndRestart, phase, progress, update, updateError } from "../updater";

const CORNERS: [Corner, string][] = [
  ["top-left", "Arriba izq."],
  ["top-right", "Arriba der."],
  ["bottom-left", "Abajo izq."],
  ["bottom-right", "Abajo der."],
];

const scaleLabel = (s: number) => (s === 0 ? "Auto" : `${Math.round(s * 100)} %`);

function Row(props: { title: string; desc: any; children: any }) {
  return (
    <div class="settings-row">
      <div class="action-text">
        <div class="tweak-name">{props.title}</div>
        <div class="tweak-desc">{props.desc}</div>
      </div>
      {props.children}
    </div>
  );
}

export function SettingsPage() {
  return (
    <div class="stack anim-list">
      <section class="card tool">
        <div class="settings-head">
          <span class="version-badge">v{version()}</span>
          <h3 class="list-title">Actualizaciones</h3>
        </div>
        <Row
          title="Versión instalada"
          desc={
            <Switch fallback={<>Snappy {version()}.</>}>
              <Match when={phase() === "checking"}>Buscando actualizaciones…</Match>
              <Match when={phase() === "none"}>Tienes la última versión.</Match>
              <Match when={phase() === "available"}>
                Nueva versión disponible: <b>{update()!.version}</b>
              </Match>
              <Match when={phase() === "downloading"}>Descargando… {Math.round(progress() * 100)} %</Match>
              <Match when={phase() === "error"}>No se pudo comprobar: {updateError()}</Match>
            </Switch>
          }
        >
          <Show
            when={phase() === "available" || phase() === "downloading"}
            fallback={
              <button class="btn btn-ghost" disabled={phase() === "checking"} onClick={checkForUpdates}>
                {phase() === "checking" ? "Buscando…" : "Buscar actualizaciones"}
              </button>
            }
          >
            <button class="btn btn-accent" disabled={phase() === "downloading"} onClick={installAndRestart}>
              Actualizar y reiniciar
            </button>
          </Show>
        </Row>
        <Show when={phase() === "downloading"}>
          <div class="meter"><div class="meter-fill" style={{ transform: `scaleX(${progress()})` }} /></div>
        </Show>
        <Show when={phase() === "available" && update()?.body}>
          <pre class="output notes">{update()!.body}</pre>
        </Show>
        <Show when={settings()}>
          <Row title="Buscar automáticamente" desc="Comprueba una vez al abrir Snappy. Nunca se queda nada en segundo plano.">
            <Toggle
              on={settings()!.checkUpdates}
              label="Buscar actualizaciones al abrir"
              onChange={() => saveSettings({ checkUpdates: !settings()!.checkUpdates })}
            />
          </Row>
        </Show>
      </section>

      <section class="card tool">
        <h3 class="list-title">Pantalla</h3>
        <Row
          title="Escala de la interfaz"
          desc={<>«Auto» se adapta a tu pantalla. Atajos: <kbd>Ctrl +</kbd> <kbd>Ctrl −</kbd> <kbd>Ctrl 0</kbd></>}
        >
          <div class="segmented">
            <For each={[...SCALES]}>
              {(s) => (
                <button classList={{ active: settings()?.uiScale === s }} onClick={() => saveSettings({ uiScale: s })}>
                  {scaleLabel(s)}
                </button>
              )}
            </For>
          </div>
        </Row>
        <Row title="Posición del overlay (Alt+H)" desc="Esquina de la pantalla donde aparece el monitor en juego.">
          <div class="segmented">
            <For each={CORNERS}>
              {([id, label]) => (
                <button classList={{ active: settings()?.overlayCorner === id }} onClick={() => saveSettings({ overlayCorner: id })}>
                  {label}
                </button>
              )}
            </For>
          </div>
        </Row>
      </section>

      <section class="card tool">
        <h3 class="list-title">Datos</h3>
        <Row title="Carpeta de Snappy" desc="Copias de seguridad de cada tweak, historial del benchmark y ajustes (%APPDATA%\Snappy).">
          <button class="btn btn-ghost" onClick={() => api.openDataFolder().catch((e) => toast(String(e), "error"))}>
            Abrir carpeta
          </button>
        </Row>
      </section>

      <section class="card tool about">
        <img src={isotype} alt="" width="56" height="56" />
        <div class="action-text">
          <div class="about-name">snappy <span class="muted">v{version()}</span></div>
          <div class="tweak-desc">Win11 Optimize &amp; Personalize · Rust + Tauri · Licencia MIT · Hecho por nickydesuu</div>
        </div>
        <button class="btn btn-ghost" onClick={() => api.openRepo().catch((e) => toast(String(e), "error"))}>
          Ver en GitHub
        </button>
      </section>
    </div>
  );
}
