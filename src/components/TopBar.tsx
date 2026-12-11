import * as api from "../lib/api";
import { useLibrary } from "../store/library";
import { useNav } from "../store/nav";
import { useTheme } from "../store/theme";
import { useUpdates } from "../store/updates";
import { Icon } from "./icons";
import { Mark } from "./Mark";
import { Menu } from "./Menu";
import { SECTIONS, sectionOf } from "./sections";

const ARROW =
  "grid size-8 place-items-center rounded-md text-text enabled:hover:bg-raised disabled:opacity-35";

/** The title bar and main navigation. Its empty parts drag the window. */
export function TopBar() {
  const { view, past, future, go, back, forward } = useNav();
  const current = sectionOf(view);

  return (
    <header data-tauri-drag-region className="flex h-15 shrink-0 items-center gap-1 pl-3">
      <AppMenu />

      <button type="button" aria-label="Back" disabled={past.length === 0} onClick={back} className={`${ARROW} ml-1`}>
        <Icon name="back" />
      </button>
      <button type="button" aria-label="Forward" disabled={future.length === 0} onClick={forward} className={ARROW}>
        <Icon name="forward" />
      </button>

      <nav aria-label="Main" className="ml-3 flex gap-1">
        {SECTIONS.map((section) => {
          const active = section === current;
          return (
            <button
              key={section.label}
              type="button"
              aria-current={active ? "true" : undefined}
              onClick={() => go(section.views[0].view)}
              className={`flex h-9 items-center gap-2 rounded-[10px] px-4 text-[0.9375rem] font-semibold ${
                active ? "bg-surface text-text shadow-[inset_0_0_0_1px_var(--c-line)]" : "text-muted hover:bg-panel hover:text-text"
              }`}
            >
              <Icon name={section.icon} />
              {section.label}
            </button>
          );
        })}
      </nav>

      <div data-tauri-drag-region className="h-full flex-1" />
      <WindowControls />
    </header>
  );
}

function AppMenu() {
  const { theme, set } = useTheme();
  const go = useNav((state) => state.go);
  const { scanning, roots, scan } = useLibrary();
  const check = useUpdates((state) => state.check);
  const next = theme === "dark" ? "light" : "dark";

  return (
    <Menu
      label="UEManager menu"
      buttonClass="flex h-10 items-center gap-1.5 rounded-[10px] px-1.5 hover:bg-raised"
      menuClass="top-full left-0 mt-1"
      button={
        <>
          <Mark className="size-8" />
          <Icon name="down" className="size-3.5 text-muted" />
        </>
      }
    >
      {(close) => {
        const run = (work: () => void) => () => {
          close();
          work();
        };
        return (
          <>
            <button type="button" className="menu-item" onClick={run(() => go("folders"))}>
              Scan folders
            </button>
            <button
              type="button"
              className="menu-item"
              disabled={scanning || roots.length === 0}
              onClick={run(() => void scan())}
            >
              Rescan for projects
            </button>
            <hr className="my-1 border-line" />
            <button type="button" className="menu-item" onClick={run(() => set(next))}>
              Use the {next} theme
            </button>
            <button type="button" className="menu-item" onClick={run(() => void check())}>
              Check for updates
            </button>
          </>
        );
      }}
    </Menu>
  );
}

function WindowControls() {
  const button = "grid h-8 w-11 place-items-center text-muted";
  const plain = `${button} hover:bg-raised hover:text-text`;
  return (
    <div className="flex self-start">
      <button type="button" aria-label="Minimize" onClick={() => void api.minimizeWindow()} className={plain}>
        <Icon name="minimize" />
      </button>
      <button type="button" aria-label="Maximize or restore" onClick={() => void api.toggleMaximizeWindow()} className={plain}>
        <Icon name="maximize" className="size-3.5" />
      </button>
      <button type="button" aria-label="Close" onClick={() => void api.closeWindow()} className={`${button} hover:bg-[#c42b1c] hover:text-[#fff]`}>
        <Icon name="close" />
      </button>
    </div>
  );
}
