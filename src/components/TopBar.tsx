import { useNav, type View } from "../store/nav";
import { useTheme, type Theme } from "../store/theme";

const ITEMS: { view: View; label: string }[] = [
  { view: "overview", label: "Overview" },
  { view: "projects", label: "Projects" },
  { view: "create", label: "Create" },
  { view: "engines", label: "Engines" },
  { view: "config", label: "Configuration" },
  { view: "folders", label: "Scan folders" },
];

// Only built features get a navigation entry. The rest are listed in plan.md.
export function TopBar() {
  const { view, go } = useNav();
  return (
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 pt-4">
      <p className="font-display text-xl font-bold tracking-tight">UEManager</p>
      <nav
        aria-label="Main"
        className="order-3 flex max-w-full basis-full gap-1 overflow-x-auto rounded-full bg-surface p-1 shadow-[var(--shadow-card)] md:order-none md:mx-auto md:basis-auto"
      >
        {ITEMS.map((item) => {
          const active = item.view === view;
          return (
            <button
              key={item.view}
              type="button"
              aria-current={active ? "page" : undefined}
              onClick={() => go(item.view)}
              className={`h-9 shrink-0 rounded-full px-4 font-semibold whitespace-nowrap transition-colors ${
                active
                  ? "bg-primary text-on-primary"
                  : "text-muted hover:bg-raised hover:text-text"
              }`}
            >
              {item.label}
            </button>
          );
        })}
      </nav>
      <ThemeSwitch />
    </header>
  );
}

function ThemeSwitch() {
  const { theme, set } = useTheme();
  const options: { value: Theme; label: string }[] = [
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
  ];
  return (
    <div role="group" aria-label="Theme" className="seg ml-auto md:ml-0">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={theme === option.value}
          onClick={() => set(option.value)}
          className="min-w-14 text-xs"
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
