import type { TemplateInfo } from "../../lib/types";

/** Epic's category keys, in the order they are shown. */
const CATEGORIES: [string, string][] = [
  ["Custom", "Your templates"],
  ["Games", "Games"],
  ["AEC", "Architecture"],
  ["SIM", "Simulation"],
  ["MFG", "Automotive and manufacturing"],
  ["ME", "Film, video and live events"],
];

export function TemplateList({
  templates,
  selectedKey,
  onSelect,
}: {
  templates: TemplateInfo[];
  selectedKey: string | null;
  onSelect: (key: string) => void;
}) {
  const known = new Set(CATEGORIES.map(([key]) => key));
  const groups = [
    ...CATEGORIES,
    // A category this app does not know still shows, under its own key.
    ...[...new Set(templates.map((t) => t.category))]
      .filter((key) => !known.has(key))
      .map((key): [string, string] => [key, key || "Other"]),
  ]
    .map(([key, label]) => ({ label, items: templates.filter((t) => t.category === key) }))
    .filter((group) => group.items.length > 0);

  return (
    <div>
      {groups.map((group) => (
        <section key={group.label} aria-label={group.label}>
          <h2 className="sticky top-0 border-b border-line bg-bg px-6 py-2 text-xs font-semibold uppercase tracking-wide text-muted">
            {group.label}
          </h2>
          <ul className="divide-y divide-line border-b border-line">
            {group.items.map((template) => {
              const selected = template.key === selectedKey;
              return (
                <li key={template.key}>
                  <button
                    type="button"
                    aria-pressed={selected}
                    onClick={() => onSelect(template.key)}
                    className={`flex w-full cursor-pointer flex-col gap-0.5 px-6 py-3 text-left ${
                      selected ? "bg-raised" : "hover:bg-surface"
                    }`}
                  >
                    <span className="flex items-baseline gap-2">
                      <span className={selected ? "font-semibold" : ""}>{template.displayName}</span>
                      <span className="text-xs text-muted">
                        {[template.blueprint && "Blueprint", template.cpp && "C++"]
                          .filter(Boolean)
                          .join(" or ")}
                      </span>
                    </span>
                    <span className="line-clamp-2 text-muted">{template.description}</span>
                  </button>
                </li>
              );
            })}
          </ul>
        </section>
      ))}
    </div>
  );
}
