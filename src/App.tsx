import { getCurrentWindow } from "@tauri-apps/api/window";
import { createEffect, Match, on, onCleanup, onMount, Show, Switch } from "solid-js";
import { api } from "./api";
import { loadSettings, stepScale } from "./appSettings";
import { CommandPalette } from "./components/CommandPalette";
import { Banners, Toasts } from "./components/Overlays";
import { PackPage } from "./components/Packs";
import { PalettePicker } from "./components/PalettePicker";
import { RunPanel } from "./components/RunPanel";
import { Sidebar } from "./components/Sidebar";
import { Splash } from "./components/Splash";
import { TitleBar } from "./components/TitleBar";
import { TaskbarGlass } from "./components/TaskbarGlass";
import { BravePage, FirefoxPage, SteamPage, VivaldiPage } from "./pages/Apps";
import { BenchmarkPage } from "./pages/Bench";
import { GameProfiles } from "./pages/Games";
import { MonitorPage, Overlay } from "./pages/Monitor";
import { BackupsPage, HomePage, PageHeader } from "./pages/Pages";
import { ModesPage } from "./pages/Profiles";
import { SettingsPage } from "./pages/Settings";
import { CleanupPage, DebloatPage, DnsCard, RescuePage } from "./pages/Tools";
import { groupOf, sectionById } from "./sections";
import { goTo, page, paletteOpen, refreshAll, setPaletteOpen, setStatus, toast } from "./store";
import { checkForUpdates } from "./updater";

export default function App() {
  // La ventana del overlay (Alt+H) carga la misma app pero solo pinta el panel.
  if (getCurrentWindow().label === "overlay") {
    document.documentElement.classList.add("overlay-window");
    return <Overlay />;
  }
  return <MainApp />;
}

function MainApp() {
  const section = () => sectionById(page());
  let content!: HTMLElement;
  // Cada página empieza arriba (si no, hereda el scroll de la anterior).
  createEffect(on(page, () => content?.scrollTo({ top: 0 })));

  const onKey = (e: KeyboardEvent) => {
    if (!e.ctrlKey) return;
    const actions: Record<string, () => unknown> = {
      k: () => setPaletteOpen((o) => !o),
      ",": () => goTo("settings"),
      "+": () => stepScale(1),
      "=": () => stepScale(1),
      "-": () => stepScale(-1),
      "0": () => stepScale(0),
    };
    const action = actions[e.key.toLowerCase()];
    if (action) {
      e.preventDefault();
      action();
    }
  };

  onMount(() => {
    window.addEventListener("keydown", onKey);
    // Sin pantalla de carga: se pinta con la caché y esto refresca detrás.
    refreshAll();
    loadSettings().then((s) => {
      if (s.checkUpdates) checkForUpdates();
    });
    api
      .ensureRestorePoint()
      .then((created) => {
        if (created) {
          toast("Punto de restauración inicial creado", "ok");
          api.appStatus().then(setStatus);
        }
      })
      .catch((e) => toast(String(e), "error"));
  });
  onCleanup(() => window.removeEventListener("keydown", onKey));

  return (
    <div class="app">
      <Sidebar />
      <div class="main">
        <TitleBar />
        <main ref={content} class={`content block-${groupOf(section()).block}`}>
          {/* `keyed` recrea el nodo al cambiar de página → se reproduce la animación de entrada */}
          <Show when={section()} keyed>
            {(s) => (
              <div class="page">
                <Show when={s.id !== "home"}><PageHeader section={s} /></Show>
                <Switch fallback={<PackPage section={s} />}>
                  <Match when={s.id === "home"}><HomePage /></Match>
                  <Match when={s.id === "profiles"}><ModesPage /></Match>
                  <Match when={s.id === "appearance"}>
                    <div class="stack"><PalettePicker /><PackPage section={s} /></div>
                  </Match>
                  <Match when={s.id === "taskbar"}>
                    <div class="stack"><TaskbarGlass /><PackPage section={s} /></div>
                  </Match>
                  <Match when={s.id === "network"}>
                    <div class="stack"><DnsCard /><PackPage section={s} /></div>
                  </Match>
                  <Match when={s.id === "gaming"}>
                    <div class="stack"><GameProfiles /><PackPage section={s} /></div>
                  </Match>
                  <Match when={s.id === "vivaldi"}><VivaldiPage /></Match>
                  <Match when={s.id === "brave"}><BravePage /></Match>
                  <Match when={s.id === "firefox"}><FirefoxPage /></Match>
                  <Match when={s.id === "steam"}><SteamPage /></Match>
                  <Match when={s.id === "benchmark"}><BenchmarkPage /></Match>
                  <Match when={s.id === "monitor"}><MonitorPage /></Match>
                  <Match when={s.id === "cleanup"}><CleanupPage /></Match>
                  <Match when={s.id === "rescue"}><RescuePage /></Match>
                  <Match when={s.id === "debloat"}><DebloatPage /></Match>
                  <Match when={s.id === "backups"}><BackupsPage /></Match>
                  <Match when={s.id === "settings"}><SettingsPage /></Match>
                </Switch>
              </div>
            )}
          </Show>
        </main>
        <Banners />
      </div>
      <Show when={paletteOpen()}>
        <CommandPalette />
      </Show>
      <RunPanel />
      <Toasts />
      <Splash />
    </div>
  );
}
