import { TemplateThumb } from "../../components/Thumb";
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
  engineId,
  templates,
  selectedKey,
  onSelect,
}: {
  engineId: number;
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
    <div className="flex flex-col gap-1 pb-4">
      {groups.map((group) => (
        <section key={group.label} aria-label={group.label}>
          <h2 className="section-title px-2 pt-4 pb-1">{group.label}</h2>
          <ul className="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-1">
            {group.items.map((template) => {
              const selected = template.key === selectedKey;
              return (
                <li key={template.key} className="flex">
                  <button
                    type="button"
                    aria-pressed={selected}
                    onClick={() => onSelect(template.key)}
                    className={`flex w-full flex-col items-start rounded-[10px] p-2 text-left hover:bg-raised ${
                      selected ? "bg-raised" : ""
                    }`}
                  >
                    <TemplateThumb
                      engineId={engineId}
                      folder={template.blueprint ?? template.cpp ?? ""}
                      custom={template.custom}
                      name={template.displayName}
                      className={`aspect-[2/1] w-full ${selected ? "outline-2 outline-accent" : ""}`}
                    />
                    <span className="mt-2 leading-tight font-semibold">{template.displayName}</span>
                    <span className="mt-0.5 text-xs text-muted">
                      {[template.blueprint && "Blueprint", template.cpp && "C++"].filter(Boolean).join(", ")}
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
