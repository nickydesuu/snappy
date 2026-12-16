import { For, Show } from "solid-js";
import isotype from "../assets/isotype.png";
import { BLOCK_LABEL, SECTIONS, type Block, type Section } from "../sections";
import { version } from "../appSettings";
import { page, setPage, states, tweaks } from "../store";
import { Icon } from "./Icon";

const ORDER: Block[] = ["system", "personalize", "optimize", "gaming", "apps", "tools"];
/** Secciones fijas al pie de la barra lateral. */
const FOOTER = ["backups", "settings"];

function NavItem(props: { s: Section }) {
  const count = () =>
    props.s.category ? tweaks().filter((t) => t.category === props.s.category && states[t.id]).length : 0;
  return (
    <button class="nav-item" classList={{ active: page() === props.s.id }} onClick={() => setPage(props.s.id)}>
      <Icon d={props.s.icon} />
      <span>{props.s.label}</span>
      <Show when={count() > 0}>
        <span class="nav-count">{count()}</span>
      </Show>
    </button>
  );
}

export function Sidebar() {
  return (
    <nav class="sidebar" data-tauri-drag-region>
      <div class="brand" data-tauri-drag-region>
        <img src={isotype} alt="" width="34" height="34" draggable={false} />
        <span class="wordmark">
          snapp<span class="wordmark-y">y<i /></span>
        </span>
        <Show when={version()}><span class="brand-version">v{version()}</span></Show>
      </div>

      <div class="nav-scroll">
        <For each={ORDER}>
          {(block) => (
            <div class={`nav-group block-${block}`}>
              <Show when={BLOCK_LABEL[block]}>
                <div class="nav-label">{BLOCK_LABEL[block]}</div>
              </Show>
              <For each={SECTIONS.filter((s) => s.block === block && !FOOTER.includes(s.id))}>
                {(s) => <NavItem s={s} />}
              </For>
            </div>
          )}
        </For>
      </div>

      <div class="nav-group block-system nav-bottom">
        <For each={SECTIONS.filter((s) => FOOTER.includes(s.id))}>{(s) => <NavItem s={s} />}</For>
      </div>
    </nav>
  );
}
