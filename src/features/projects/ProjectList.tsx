import { Button } from "../../components/Button";
import { canLaunch, engineLabel, statusInfo } from "../../lib/format";
import { engineTint } from "../../lib/spectrum";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";

interface Props {
  projects: Project[];
  /** The project the person picked, if any. */
  selectedId: number | null;
  /** The project shown in the detail panel on wide windows. */
  shownId: number | null;
  onSelect: (id: number) => void;
  onLaunch: (project: Project) => void;
}

/** A project whose files cannot be opened has no engine colour to show, so it recedes. */
export const isReceded = (project: Project) => !canLaunch(project);

export function ProjectList({ projects, selectedId, shownId, onSelect, onLaunch }: Props) {
  const launchingId = useLibrary((state) => state.launchingId);

  return (
    <ul className="flex flex-col gap-2.5 p-3.5">
      {projects.map((project, index) => {
        const status = statusInfo[project.status];
        const label = engineLabel(project.engineAssociation);
        const shown = project.id === shownId;
        // Narrow windows hide the panel until a pick, so only mark the pick there.
        const marked = project.id === selectedId || shown;

        return (
          <li
            key={project.id}
            style={{
              background: engineTint(project.engineAssociation, isReceded(project)),
              "--i": index,
            } as React.CSSProperties}
            className={`rise group flex items-center gap-2 rounded-2xl pr-2.5 text-tint-ink shadow-[var(--drop)] transition-[transform,filter] hover:-translate-y-px hover:brightness-105 motion-reduce:transform-none ${
              marked ? "outline-2 outline-offset-2 outline-text max-lg:outline-none" : ""
            } ${project.id === selectedId ? "max-lg:outline-2 max-lg:outline-offset-2 max-lg:outline-text" : ""}`}
          >
            <button
              type="button"
              aria-current={shown ? "true" : undefined}
              onClick={() => onSelect(project.id)}
              onDoubleClick={() => canLaunch(project) && onLaunch(project)}
              className="flex min-w-0 flex-1 items-center gap-3.5 rounded-2xl px-3.5 py-3 text-left focus-visible:-outline-offset-2 focus-visible:outline-text"
            >
              <span title={label.full} className="stamp stamp-ink">
                {label.tag}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate text-base font-semibold">{project.name}</span>
                <span className="block truncate text-xs text-tint-ink/80">{project.path}</span>
              </span>
              <span className="flex w-32 shrink-0 justify-end">
                <span className="pill">
                  <span aria-hidden="true" className={`size-2 rounded-full ${status.dot}`} />
                  {status.label}
                </span>
              </span>
            </button>
            <span className="flex w-14 shrink-0 justify-end">
              {canLaunch(project) && (
                <Button
                  variant="dark"
                  small
                  aria-label={`Open ${project.name} in Unreal`}
                  disabled={launchingId !== null}
                  onClick={() => onLaunch(project)}
                  className={`transition-opacity focus-visible:opacity-100 group-hover:opacity-100 ${
                    shown ? "opacity-100" : "opacity-0"
                  }`}
                >
                  {launchingId === project.id ? "Opening" : "Open"}
                </Button>
              )}
            </span>
          </li>
        );
      })}
    </ul>
  );
}
