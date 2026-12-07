export type View = "projects" | "create" | "engines" | "folders";

const ITEMS: { view: View; label: string }[] = [
  { view: "projects", label: "Projects" },
  { view: "create", label: "Create project" },
  { view: "engines", label: "Engines" },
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
    </aside>
  );
}
