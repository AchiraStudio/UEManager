import type { Project } from "../../lib/types";
import { ProjectRow } from "./ProjectRow";

interface Props {
  projects: Project[];
  /** The project the person picked, if any. */
  selectedId: number | null;
  /** The project shown in the detail panel on wide windows. */
  shownId: number | null;
  onSelect: (id: number) => void;
  /** Projects selected for an action on several at once. */
  checked: ReadonlySet<number>;
  onCheck: (id: number, range: boolean) => void;
}

export function ProjectList({ projects, selectedId, shownId, onSelect, checked, onCheck }: Props) {
  return (
    <ul className="@container flex flex-col gap-0.5">
      {projects.map((project) => (
        <ProjectRow
          key={project.id}
          project={project}
          current={project.id === shownId}
          // Narrow windows hide the panel until a pick, so only mark the pick there.
          highlight={
            project.id === selectedId
              ? "bg-surface shadow-[inset_2px_0_0_var(--c-accent)]"
              : project.id === shownId
                ? "lg:bg-surface lg:shadow-[inset_2px_0_0_var(--c-accent)]"
                : ""
          }
          onSelect={() => onSelect(project.id)}
          checked={checked.has(project.id)}
          onCheck={(range) => onCheck(project.id, range)}
        />
      ))}
    </ul>
  );
}
