import { stepTint } from "../../lib/spectrum";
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

  let position = 0;
  return (
    <div className="flex flex-col gap-1 pb-4">
      {groups.map((group) => (
        <section key={group.label} aria-label={group.label}>
          <h2 className="px-6 pt-4 pb-2 text-base font-semibold">{group.label}</h2>
          <ul className="grid grid-cols-[repeat(auto-fill,minmax(13.5rem,1fr))] gap-3 px-5">
            {group.items.map((template) => {
              const selected = template.key === selectedKey;
              const index = position++;
              return (
                <li key={template.key} className="flex">
                  <button
                    type="button"
                    aria-pressed={selected}
                    onClick={() => onSelect(template.key)}
                    style={{ background: stepTint(index + 2), "--i": index } as React.CSSProperties}
                    className={`rise flex min-h-32 w-full flex-col items-start gap-1.5 rounded-2xl p-4 text-left text-tint-ink transition-[transform,filter] hover:-translate-y-0.5 hover:brightness-105 motion-reduce:transform-none ${
                      selected ? "outline-2 outline-offset-2 outline-text" : ""
                    }`}
                  >
                    <span className="text-lg leading-tight font-bold">
                      {template.displayName}
                    </span>
                    <span className="line-clamp-2 flex-1 text-xs text-tint-ink/80">
                      {template.description}
                    </span>
                    <span className="flex gap-1.5">
                      {template.blueprint && <span className="pill">Blueprint</span>}
                      {template.cpp && <span className="pill">C++</span>}
                    </span>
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
