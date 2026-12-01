import { canLaunch, engineLabel, statusInfo } from "../../lib/format";
import type { Project } from "../../lib/types";

interface Props {
  projects: Project[];
  /** The project the person picked, if any. */
  selectedId: number | null;
  /** The project shown in the detail panel on wide windows. */
  shownId: number | null;
  onSelect: (id: number) => void;
  onLaunch: (project: Project) => void;
}

export function ProjectList({ projects, selectedId, shownId, onSelect, onLaunch }: Props) {
  return (
    <ul className="divide-y divide-line">
      {projects.map((project) => {
        const status = statusInfo[project.status];
        // Narrow windows hide the panel until a pick, so only highlight there after one.
        const highlight =
          project.id === selectedId
            ? "bg-raised"
            : project.id === shownId
              ? "lg:bg-raised hover:bg-surface"
              : "hover:bg-surface";

        return (
          <li key={project.id}>
            <button
              type="button"
              aria-current={project.id === shownId ? "true" : undefined}
              onClick={() => onSelect(project.id)}
              onDoubleClick={() => canLaunch(project) && onLaunch(project)}
              className={`flex w-full cursor-pointer items-center gap-4 px-6 py-3 text-left focus-visible:-outline-offset-2 ${highlight}`}
            >
              <span
                title={engineLabel(project.engineAssociation).full}
                className="w-14 shrink-0 font-mono text-base"
              >
                {engineLabel(project.engineAssociation).tag}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate font-semibold">{project.name}</span>
                <span className="block truncate text-xs text-muted">{project.path}</span>
              </span>
              <span className={`shrink-0 text-xs ${status.tone}`}>{status.label}</span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
