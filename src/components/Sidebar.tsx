import { useUpdates } from "../store/updates";

export type View = "projects" | "create" | "engines" | "config" | "folders";

const ITEMS: { view: View; label: string }[] = [
  { view: "projects", label: "Projects" },
  { view: "create", label: "Create project" },
  { view: "engines", label: "Engines" },
  { view: "config", label: "Configuration" },
  { view: "folders", label: "Scan folders" },
];

// Only built features get a navigation entry. The rest are listed in plan.md.
export function Sidebar({ view, onSelect }: { view: View; onSelect: (view: View) => void }) {
  return (
    <aside className="flex w-48 shrink-0 flex-col gap-6 border-r border-line bg-surface p-3">
      <p className="px-3 pt-2 text-base font-semibold">UEManager</p>
      <nav aria-label="Main" className="flex flex-col gap-1">
        {ITEMS.map((item) => {
          const active = item.view === view;
          return (
            <button
              key={item.view}
              type="button"
              aria-current={active ? "page" : undefined}
              onClick={() => onSelect(item.view)}
              className={`h-9 cursor-pointer rounded-md px-3 text-left ${
                active ? "bg-raised font-semibold text-text" : "text-muted hover:text-text"
              }`}
            >
              {item.label}
            </button>
          );
        })}
      </nav>
      <Version />
    </aside>
  );
}

function Version() {
  const { version, phase, check } = useUpdates();
  const checking = phase === "checking";
  return (
    <div className="mt-auto flex flex-col gap-1 px-3 pb-1 text-xs text-muted">
      {version && <p className="font-mono">Version {version}</p>}
      <button
        type="button"
        disabled={checking || phase === "downloading"}
        onClick={() => void check()}
        className="cursor-pointer self-start text-left underline underline-offset-2 enabled:hover:text-text disabled:cursor-default disabled:no-underline"
      >
        {checking ? "Checking for updates" : "Check for updates"}
      </button>
      {phase === "current" && <p role="status">You are on the latest version.</p>}
    </div>
  );
}
