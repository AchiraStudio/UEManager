import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ProjectThumb } from "../../components/Thumb";
import {
  canLaunch,
  engineLabel,
  kindLabel,
  plural,
  statusInfo,
  timeAgo,
  versionMark,
} from "../../lib/format";
import { useLibrary } from "../../store/library";
import { useNav } from "../../store/nav";
import { ProjectRow } from "../projects/ProjectRow";

/** Home answers one question: what was I working on, and can I get back to it? */
export function OverviewView() {
  const { projects, roots, scanning, addFolder, launch, reveal, launchingId } = useLibrary();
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
  const [last, ...rest] = projects
    .filter(canLaunch)
    .sort((a, b) =>
      opened
        ? (b.lastLaunchedAt ?? -1) - (a.lastLaunchedAt ?? -1)
        : (b.modifiedAt ?? 0) - (a.modifiedAt ?? 0),
    );
  const attention = projects.filter((p) => p.status !== "unverified");
  // A project that needs attention is listed once, under its own heading.
  const recent = rest.filter((p) => p.status === "unverified").slice(0, 5);

  return (
    <div className="@container min-h-0 flex-1 overflow-y-auto">
      <h1 className="sr-only">Home</h1>

      {last && (
        <section
          aria-labelledby="last-heading"
          className="flex flex-col items-start gap-6 border-b border-line p-6 @xl:flex-row @xl:items-center"
        >
          <ProjectThumb project={last} className="size-48" />
          <div className="w-full min-w-0 flex-1">
            <p className="text-muted">
              {last.lastLaunchedAt !== null
                ? `Opened ${timeAgo(last.lastLaunchedAt, "earlier")}`
                : `Changed ${timeAgo(last.modifiedAt, "earlier")}`}
            </p>
            <h2 id="last-heading" className="mt-1 truncate text-3xl font-semibold">
              {last.name}
            </h2>
            <p className="mt-3 flex items-baseline gap-3">
              <span title={engineLabel(last.engineAssociation).full} className="version text-3xl">
                {versionMark(last.engineAssociation)}
              </span>
              {last.kind !== "unknown" && <span className="text-muted">{kindLabel[last.kind]}</span>}
            </p>
            <p title={last.path} className="selectable mt-2 truncate font-mono text-xs text-muted">
              {last.path}
            </p>
            <div className="mt-4 flex flex-wrap gap-2">
              <Button
                variant="primary"
                large
                disabled={launchingId !== null}
                onClick={() => void launch(last)}
              >
                {launchingId === last.id ? "Opening" : "Open in Unreal"}
              </Button>
              <Button large onClick={() => showProject(last.id)}>
                Details
              </Button>
              <Button large variant="quiet" onClick={() => void reveal(last.id)}>
                Show folder
              </Button>
            </div>
          </div>
        </section>
      )}

      {recent.length > 0 && (
        <section aria-labelledby="recent-heading" className="px-4 pt-4 pb-2">
          <div className="flex items-center justify-between gap-3 px-2 pb-1">
            <h2 id="recent-heading" className="section-title">
              {opened ? "Recent" : "Recently changed"}
            </h2>
            <Button variant="quiet" small onClick={() => go("projects")}>
              All {plural(projects.length, "project")}
            </Button>
          </div>
          <ul className="flex flex-col gap-0.5">
            {recent.map((project) => (
              <ProjectRow key={project.id} project={project} onSelect={() => showProject(project.id)} />
            ))}
          </ul>
        </section>
      )}

      {attention.length > 0 && (
        <section aria-labelledby="attention-heading" className="px-4 pt-3 pb-4">
          <h2 id="attention-heading" className="section-title px-2 pb-1">
            Needs a look
          </h2>
          <ul>
            {attention.slice(0, 5).map((project) => (
              <li key={project.id}>
                <button
                  type="button"
                  onClick={() => showProject(project.id)}
                  className="flex w-full items-center gap-3 rounded-md px-2 py-2 text-left hover:bg-raised"
                >
                  <span className="min-w-0 flex-1 truncate">{project.name}</span>
                  <span className={`shrink-0 text-xs font-semibold ${statusInfo[project.status].tone}`}>
                    {statusInfo[project.status].label}
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
