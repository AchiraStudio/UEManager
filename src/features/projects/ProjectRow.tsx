import { Button } from "../../components/Button";
import { ProjectThumb } from "../../components/Thumb";
import { canLaunch, engineLabel, statusInfo, timeAgo } from "../../lib/format";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";

/** One project as a card: picture, name and place, engine, state, when it was last opened. */
export function ProjectRow({
  project,
  highlight = "",
  current,
  onSelect,
  checked = false,
  onCheck,
}: {
  project: Project;
  /** Border classes for the selected row. */
  highlight?: string;
  current?: boolean;
  onSelect: () => void;
  checked?: boolean;
  /** Given, the row can be selected along with others. `range` means Shift was held. */
  onCheck?: (range: boolean) => void;
}) {
  const { launch, launchingId } = useLibrary();
  const status = statusInfo[project.status];

  return (
    <li
      className={`card flex items-center gap-3 overflow-hidden pr-3 hover:bg-raised ${checked ? "border-accent/60" : ""} ${highlight}`}
    >
      {onCheck && (
        <label className="-mr-3 flex size-11 shrink-0 cursor-pointer items-center justify-center">
          <input
            type="checkbox"
            aria-label={`Select ${project.name} (${project.path})`}
            checked={checked}
            onChange={(e) => onCheck((e.nativeEvent as MouseEvent).shiftKey)}
            className="size-4"
          />
        </label>
      )}
      <button
        type="button"
        aria-current={current ? "true" : undefined}
        onClick={(e) => {
          if (onCheck && (e.ctrlKey || e.metaKey || e.shiftKey)) onCheck(e.shiftKey);
          else onSelect();
        }}
        onDoubleClick={(e) => {
          if (!e.ctrlKey && !e.metaKey && !e.shiftKey && canLaunch(project)) void launch(project);
        }}
        className="flex min-w-0 flex-1 items-center gap-4 text-left focus-visible:-outline-offset-2"
      >
        <ProjectThumb project={project} className="h-24 w-24 rounded-none" />
        <span className="min-w-0 flex-1 py-3">
          <span className="block truncate text-base font-bold">{project.name}</span>
          <span className="mt-0.5 block truncate font-mono text-xs text-muted">{project.path}</span>
          <span className="mt-2 flex flex-wrap items-center gap-x-2 gap-y-1">
            <span className="chip text-text">{engineLabel(project.engineAssociation).tag}</span>
            {/* Healthy projects say nothing. A state here always means something to do. */}
            {project.status !== "unverified" && (
              <span className={`chip ${status.tone}`}>{status.label}</span>
            )}
            <span className="text-xs text-muted">
              {project.lastLaunchedAt !== null
                ? `Opened ${timeAgo(project.lastLaunchedAt, "earlier")}`
                : "Not opened yet"}
            </span>
          </span>
        </span>
      </button>
      {canLaunch(project) ? (
        <Button
          small
          aria-label={`Open ${project.name} in Unreal`}
          disabled={launchingId !== null}
          onClick={() => void launch(project)}
          className="w-[4.75rem]"
        >
          {launchingId === project.id ? "Opening" : "Open"}
        </Button>
      ) : (
        <span className="w-[4.75rem] shrink-0" />
      )}
    </li>
  );
}
