import { Button } from "../../components/Button";
import { ProjectThumb } from "../../components/Thumb";
import { canLaunch, engineLabel, statusInfo, timeAgo, versionMark } from "../../lib/format";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";

/** One project in a list: picture, name and place, engine version, when it was last opened. */
export function ProjectRow({
  project,
  highlight = "",
  current,
  onSelect,
  checked = false,
  onCheck,
}: {
  project: Project;
  /** Background classes for the selected row. */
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
      className={`flex items-center gap-3 rounded-md pr-2 hover:bg-surface ${checked ? "bg-surface" : ""} ${highlight}`}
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
        className="flex min-w-0 flex-1 items-center gap-3 rounded-md p-2 text-left focus-visible:-outline-offset-2"
      >
        <ProjectThumb project={project} className="size-11" />
        <span className="min-w-0 flex-1">
          <span className="block truncate font-semibold">{project.name}</span>
          <span className="block truncate text-xs text-muted">{project.path}</span>
        </span>
        {/* Healthy projects say nothing. A label here always means something to do. */}
        {project.status !== "unverified" && (
          <span className={`shrink-0 text-xs font-semibold ${status.tone}`}>{status.label}</span>
        )}
        <span className="hidden w-24 shrink-0 text-right text-xs text-muted @lg:block">
          {timeAgo(project.lastLaunchedAt, "Not opened yet")}
        </span>
        <span title={engineLabel(project.engineAssociation).full} className="version w-12 shrink-0 text-right text-xl">
          {versionMark(project.engineAssociation)}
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
