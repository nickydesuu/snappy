import { getVersion } from "@tauri-apps/api/app";
import { createResource, createSignal, For, Match, onMount, Show, Switch } from "solid-js";
import { api, type Corner, type Settings } from "../api";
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

export function SettingsPage() {
  const [version] = createResource(getVersion);
  const [settings, setSettings] = createSignal<Settings | null>(null);
  onMount(() => api.getSettings().then(setSettings));

  const save = async (patch: Partial<Settings>) => {
    const next = { ...settings()!, ...patch };
    setSettings(next);
    try {
      await api.setSettings(next);
    } catch (e) {
      toast(String(e), "error");
    }
  };

  return (
    <div class="stack">
      <div class="card tool">
        <div class="settings-row">
          <div class="action-text">
            <div class="tweak-name">Actualizaciones</div>
            <div class="tweak-desc">
              <Switch fallback={<>Tienes la versión {version()}.</>}>
                <Match when={phase() === "checking"}>Buscando actualizaciones…</Match>
                <Match when={phase() === "none"}>Tienes la última versión ({version()}).</Match>
                <Match when={phase() === "available"}>
                  Nueva versión disponible: <b>{update()!.version}</b> (tienes la {version()}).
                </Match>
                <Match when={phase() === "downloading"}>Descargando… {Math.round(progress() * 100)} %</Match>
                <Match when={phase() === "error"}>No se pudo comprobar: {updateError()}</Match>
              </Switch>
            </div>
          </div>
          <Show
            when={phase() === "available" || phase() === "downloading"}
            fallback={
              <button class="btn btn-ghost" disabled={phase() === "checking"} onClick={checkForUpdates}>
                Buscar actualizaciones
              </button>
            }
          >
            <button class="btn btn-accent" disabled={phase() === "downloading"} onClick={installAndRestart}>
              Actualizar y reiniciar
            </button>
          </Show>
        </div>
        <Show when={phase() === "available" && update()?.body}>
          <pre class="output notes">{update()!.body}</pre>
        </Show>
        <Show when={settings()}>
          <div class="settings-row">
            <div class="action-text">
              <div class="tweak-name">Buscar al abrir Snappy</div>
              <div class="tweak-desc">Comprueba una vez al arrancar; nunca se queda nada en segundo plano.</div>
            </div>
            <Toggle
              on={settings()!.checkUpdates}
              label="Buscar actualizaciones al abrir"
              onChange={() => save({ checkUpdates: !settings()!.checkUpdates })}
            />
          </div>
        </Show>
      </div>

      <div class="card tool">
        <div class="settings-row">
          <div class="action-text">
            <div class="tweak-name">Posición del overlay (Alt+H)</div>
            <div class="tweak-desc">Esquina de la pantalla donde aparece el monitor en juego.</div>
          </div>
          <div class="segmented">
            <For each={CORNERS}>
              {([id, label]) => (
                <button classList={{ active: settings()?.overlayCorner === id }} onClick={() => save({ overlayCorner: id })}>
                  {label}
                </button>
              )}
            </For>
          </div>
        </div>
      </div>

      <div class="card tool">
        <div class="settings-row">
          <div class="action-text">
            <div class="tweak-name">Datos de Snappy</div>
            <div class="tweak-desc">Copias de seguridad de cada tweak, historial del benchmark y ajustes (%APPDATA%\Snappy).</div>
          </div>
          <button class="btn btn-ghost" onClick={() => api.openDataFolder().catch((e) => toast(String(e), "error"))}>
            Abrir carpeta
          </button>
        </div>
      </div>

      <div class="card tool about">
        <img src={isotype} alt="" width="56" height="56" />
        <div class="action-text">
          <div class="about-name">snappy <span class="muted">v{version()}</span></div>
          <div class="tweak-desc">Win11 Optimize &amp; Personalize · Rust + Tauri · Licencia MIT · Hecho por nickydesuu</div>
        </div>
        <button class="btn btn-ghost" onClick={() => api.openRepo().catch((e) => toast(String(e), "error"))}>
          Ver en GitHub
        </button>
      </div>
    </div>
  );
}
