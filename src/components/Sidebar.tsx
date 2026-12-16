import { For, Show } from "solid-js";
import { version } from "../appSettings";
import isotype from "../assets/isotype.png";
import { GROUPS, sectionById, sectionsOf, type Group } from "../sections";
import { goToGroup, page } from "../store";
import { phase } from "../updater";
import { Icon } from "./Icon";

function NavItem(props: { g: Group }) {
  const active = () => sectionById(page()).group === props.g.id;
  return (
    <button
      class={`nav-item block-${props.g.block}`}
      classList={{ active: active() }}
      onClick={() => goToGroup(props.g.id, sectionsOf(props.g.id)[0].id)}
    >
      <Icon d={props.g.icon} />
      <span>{props.g.label}</span>
      <Show when={props.g.id === "settings" && phase() === "available"}><i class="update-dot" /></Show>
    </button>
  );
}

export function Sidebar() {
  const main = GROUPS.filter((g) => g.id !== "settings");
  const settings = GROUPS.find((g) => g.id === "settings")!;
  return (
    <nav class="sidebar" data-tauri-drag-region>
      <div class="brand" data-tauri-drag-region>
        <img src={isotype} alt="" width="34" height="34" draggable={false} />
        <span class="wordmark">
          snapp<span class="wordmark-y">y<i /></span>
        </span>
        <Show when={version()}><span class="brand-version">v{version()}</span></Show>
      </div>
      <div class="nav-main">
        <For each={main}>{(g) => <NavItem g={g} />}</For>
      </div>
      <div class="nav-bottom">
        <NavItem g={settings} />
      </div>
    </nav>
  );
}
