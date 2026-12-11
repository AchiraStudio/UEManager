import { useNav } from "../store/nav";
import { sectionOf } from "./sections";

/** The screens of the current section, across the top of the main panel. */
export function SubTabs() {
  const { view, go } = useNav();
  const section = sectionOf(view);
  // One screen needs no tabs.
  if (section.views.length < 2) return null;

  return (
    <nav aria-label={section.label} className="flex shrink-0 gap-7 border-b border-line px-6 pt-1.5">
      {section.views.map((item) => (
        <button
          key={item.view}
          type="button"
          aria-current={item.view === view ? "page" : undefined}
          onClick={() => go(item.view)}
          className="tab"
        >
          {item.label}
        </button>
      ))}
    </nav>
  );
}
