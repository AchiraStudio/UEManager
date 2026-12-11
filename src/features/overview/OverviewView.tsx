import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { Icon } from "../../components/icons";
import { ScreenHeader } from "../../components/ScreenHeader";
import { ProjectThumb } from "../../components/Thumb";
import {
  canLaunch,
  engineLabel,
  kindLabel,
  plural,
  statusInfo,
  timeAgo,
} from "../../lib/format";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";
import { useNav } from "../../store/nav";
import { ProjectRow } from "../projects/ProjectRow";

/** One of the projects you were last in, large enough to recognise. */
function ProjectCard({ project }: { project: Project }) {
  const { launch, reveal, launchingId } = useLibrary();
  const showProject = useNav((state) => state.showProject);
  const when =
    project.lastLaunchedAt !== null
      ? `Opened ${timeAgo(project.lastLaunchedAt, "earlier")}`
      : `Changed ${timeAgo(project.modifiedAt, "earlier")}`;

  return (
    <li className="card flex flex-col overflow-hidden @xl:flex-row">
      <ProjectThumb project={project} className="h-40 w-full rounded-none @xl:h-auto @xl:w-56" />
      <div className="min-w-0 flex-1 p-5">
        <h3 className="truncate text-xl font-bold">{project.name}</h3>
        <p className="mt-1.5 text-muted">
          {project.kind !== "unknown" ? `${kindLabel[project.kind]} project, ` : ""}
          {engineLabel(project.engineAssociation).full}. {when}.
        </p>
        <p className="selectable path mt-2">{project.path}</p>
        <div className="mt-4 flex flex-wrap gap-2">
          <Button
            variant="primary"
            aria-label={`Open ${project.name} in Unreal`}
            disabled={launchingId !== null}
            onClick={() => void launch(project)}
          >
            {launchingId === project.id ? "Opening" : "Open in Unreal"}
          </Button>
          <Button aria-label={`Details of ${project.name}`} onClick={() => showProject(project.id)}>
            Details
          </Button>
          <Button aria-label={`Show the folder of ${project.name}`} onClick={() => void reveal(project.id)}>
            Show folder
          </Button>
        </div>
      </div>
    </li>
  );
}

/** Home answers one question: what was I working on, and can I get back to it? */
export function OverviewView() {
  const { projects, roots, scanning, addFolder } = useLibrary();
  const { go, showProject } = useNav();

  if (projects.length === 0) {
    return (
      <EmptyState title={roots.length === 0 ? "No projects yet" : "No .uproject files found"}>
        <p className="text-muted">
          {roots.length === 0
            ? "Choose a folder that holds Unreal projects. UEManager reads every .uproject under it and changes nothing."
            : `${plural(roots.length, "folder")} in the scan list. Add another folder, or scan again after creating a project.`}
        </p>
        <Button variant="primary" disabled={scanning} onClick={addFolder}>
          Add a folder to scan
        </Button>
      </EmptyState>
    );
  }

  const opened = projects.some((p) => p.lastLaunchedAt !== null);
  const ordered = projects
    .filter(canLaunch)
    .sort((a, b) =>
      opened
        ? (b.lastLaunchedAt ?? -1) - (a.lastLaunchedAt ?? -1)
        : (b.modifiedAt ?? 0) - (a.modifiedAt ?? 0),
    );
  const top = ordered.slice(0, 3);
  const attention = projects.filter((p) => p.status !== "unverified");
  // A project that needs attention is listed once, under its own heading.
  const more = ordered
    .slice(3)
    .filter((p) => p.status === "unverified")
    .slice(0, 5);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <ScreenHeader title="Overview" sub={`${plural(projects.length, "project")} in your library`}>
        <Button onClick={() => go("projects")}>All projects</Button>
        <Button variant="primary" onClick={() => go("create")}>
          <Icon name="plus" />
          Create a project
        </Button>
      </ScreenHeader>

      <div className="@container flex min-h-0 flex-1 flex-col gap-8 overflow-y-auto px-6 pb-6">
        {top.length > 0 && (
          <section aria-labelledby="last-heading">
            <h2 id="last-heading" className="section-title mb-3">
              {opened ? "Pick up where you left off" : "Recently changed"}
            </h2>
            <ul className="flex flex-col gap-3">
              {top.map((project) => (
                <ProjectCard key={project.id} project={project} />
              ))}
            </ul>
          </section>
        )}

        {more.length > 0 && (
          <section aria-labelledby="recent-heading">
            <h2 id="recent-heading" className="section-title mb-3">
              More projects
            </h2>
            <ul className="flex flex-col gap-2">
              {more.map((project) => (
                <ProjectRow key={project.id} project={project} onSelect={() => showProject(project.id)} />
              ))}
            </ul>
          </section>
        )}

        {attention.length > 0 && (
          <section aria-labelledby="attention-heading">
            <h2 id="attention-heading" className="section-title mb-3">
              Needs a look
            </h2>
            <ul className="card divide-y divide-line overflow-hidden">
              {attention.slice(0, 5).map((project) => (
                <li key={project.id}>
                  <button
                    type="button"
                    onClick={() => showProject(project.id)}
                    className="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-raised focus-visible:-outline-offset-2"
                  >
                    <span className="min-w-0 flex-1">
                      <span className="block truncate font-semibold">{project.name}</span>
                      <span className="block text-xs text-muted">{statusInfo[project.status].detail}</span>
                    </span>
                    <span className={`chip ${statusInfo[project.status].tone}`}>
                      {statusInfo[project.status].label}
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>
    </div>
  );
}
