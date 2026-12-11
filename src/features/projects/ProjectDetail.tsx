import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/icons";
import { ProjectThumb } from "../../components/Thumb";
import * as api from "../../lib/api";
import {
  canLaunch,
  engineLabel,
  formatBytes,
  kindLabel,
  plural,
  statusInfo,
  timeAgo,
} from "../../lib/format";
import type { Compatibility, Project, ProjectFacts } from "../../lib/types";
import { useEngines } from "../../store/engines";
import { useLibrary } from "../../store/library";
import { AssociationRepair } from "./AssociationRepair";
import { SaveAsTemplate } from "./SaveAsTemplate";

// Each subject in the panel has its own card, so one block of text never runs into the next.
const SECTION = "card flex flex-col gap-2.5 p-4";

export function ProjectDetail({ project, onBack }: { project: Project; onBack: () => void }) {
  const {
    projects,
    launch,
    reveal,
    remove,
    launchingId,
    measuringId,
    sizeProgress,
    measureSize,
    cancelMeasure,
    report,
    copies: copyGroups,
  } = useLibrary();
  const status = statusInfo[project.status];
  const { engines, projectEngines, openWith } = useEngines();
  const [chosenId, setChosenId] = useState<number | null>(null);

  const [folder, setFolder] = useState<ProjectFacts | null>(null);
  // What the folder says is read when a project is shown, and only reads.
  useEffect(() => {
    let current = true;
    setFolder(null);
    api
      .projectFacts(project.id)
      .then((facts) => current && setFolder(facts))
      .catch(() => current && setFolder(null));
    return () => {
      current = false;
    };
  }, [project.id]);

  const measuring = measuringId === project.id;
  const sameName = projects.filter(
    (other) => other.id !== project.id && other.name.toLowerCase() === project.name.toLowerCase(),
  );
  // Copies share the project id Unreal wrote into DefaultGame.ini, which a renamed folder keeps.
  const copyIds = new Set(
    copyGroups.filter((group) => group.includes(project.id)).flat().filter((id) => id !== project.id),
  );
  const copies = [
    ...projects.filter((other) => copyIds.has(other.id)),
    ...sameName.filter((other) => !copyIds.has(other.id)),
  ];

  const resolvedId = projectEngines[project.id] ?? null;
  const resolved = engines.find((e) => e.id === resolvedId);
  const usable = engines.filter((e) => e.editorReady);
  const pickedId = chosenId ?? (resolved?.editorReady ? resolved.id : null) ?? usable[0]?.id ?? null;
  const picked = usable.find((e) => e.id === pickedId);

  // Whether the chosen engine can open this project, asked of the backend each time it changes.
  const [compat, setCompat] = useState<Compatibility | null>(null);
  useEffect(() => {
    setCompat(null);
    if (!picked) return;
    let current = true;
    api
      .checkCompatibility(project.id, picked.id)
      .then((result) => current && setCompat(result))
      .catch(() => current && setCompat(null));
    return () => {
      current = false;
    };
  }, [project.id, project.engineAssociation, picked?.id]);

  const facts: [string, string][] = [
    ["Engine", engineLabel(project.engineAssociation).full],
    ["Type", kindLabel[project.kind]],
    ["Platforms", project.targetPlatforms.join(", ") || "Not listed"],
    ["Plugins enabled in descriptor", String(project.enabledPlugins)],
    ["Category", project.category || "None"],
    ["Descriptor changed", timeAgo(project.modifiedAt, "Unknown")],
    ["Last opened here", timeAgo(project.lastLaunchedAt, "Never")],
    ...(folder
      ? ([
          folder.renderer ? ["Renderer", folder.renderer] : null,
          folder.graphicsApi ? ["Graphics API", folder.graphicsApi] : null,
          folder.buildConfiguration ? ["Packaging configuration", folder.buildConfiguration] : null,
          ["Source control", folder.sourceControl.join(", ") || "None found"],
        ].filter(Boolean) as [string, string][])
      : []),
  ];

  return (
    <div className="flex flex-col gap-3 p-4">
      <header className="flex flex-col gap-3">
        <Button small onClick={onBack} className="self-start lg:hidden">
          Back to list
        </Button>

        <ProjectThumb project={project} className="h-36 w-full rounded-2xl" />
        <div className="min-w-0">
          <h2 className="selectable break-words text-2xl leading-tight font-bold">{project.name}</h2>
          <p className="selectable path mt-1.5">{project.path}</p>
        </div>

        {project.description && (
          <p className="selectable break-words text-muted">{project.description}</p>
        )}

        {project.status !== "unverified" && (
          <p className="text-muted">
            <span className={`font-semibold ${status.tone}`}>{status.label}.</span> {status.detail}
          </p>
        )}
        {project.parseError && (
          <p className="selectable break-words font-mono text-xs text-danger">{project.parseError}</p>
        )}

        <div className="flex flex-wrap gap-2">
          <Button
            variant="primary"
            large
            className="w-full"
            disabled={!canLaunch(project) || launchingId !== null}
            onClick={() => launch(project)}
          >
            {launchingId === project.id ? "Opening" : "Open in Unreal"}
          </Button>
          <Button disabled={project.status === "missing"} onClick={() => reveal(project.id)}>
            Show in file manager
          </Button>
          {folder?.ides
            .filter((ide) => !ide.needsSolution || folder.solution)
            .map((ide) => (
              <Button
                key={ide.id}
                onClick={() => api.openInIde(project.id, ide.id).catch((e) => report(String(e)))}
              >
                Open in {ide.label}
              </Button>
            ))}
          {folder?.solution && (
            <Button onClick={() => api.openSolution(project.id).catch((e) => report(String(e)))}>
              Open solution
            </Button>
          )}
        </div>
      </header>

        <section aria-labelledby="engine-heading" className={SECTION}>
          <h3 id="engine-heading" className="card-title">
            Engine
          </h3>
          {!project.engineAssociation ? (
            <p className="text-muted">The project names no engine. Pick one below to open it.</p>
          ) : resolved ? (
            <p className="text-muted">
              Matches Unreal Engine {resolved.version ?? resolved.associationKey ?? "(unknown version)"}
              {resolved.status === "ready" ? "." : `. ${resolved.problems[0] ?? "It needs attention."}`}
            </p>
          ) : (
            <p className="text-warn">
              No listed engine matches {engineLabel(project.engineAssociation).full}. Install it, or
              add its folder under Engines.
            </p>
          )}
          {usable.length > 0 && (
            <div className="flex flex-wrap gap-2">
              <label className="flex w-full items-center gap-2 text-muted">
                <span className="shrink-0">Open with</span>
                <select
                  value={pickedId ?? ""}
                  onChange={(e) => setChosenId(Number(e.target.value))}
                  className="field text-text"
                >
                  {usable.map((e) => (
                    <option key={e.id} value={e.id}>
                      {e.version ?? "Unknown version"} ({e.path})
                    </option>
                  ))}
                </select>
              </label>
              <Button
                disabled={
                  !canLaunch(project) || !picked || launchingId !== null || compat?.level === "blocked"
                }
                onClick={() => picked && openWith(project.id, picked, project.name)}
              >
                Open with this engine
              </Button>
            </div>
          )}
          {compat && compat.notes.length > 0 && (
            <ul aria-label="Compatibility" className="space-y-1">
              {compat.notes.map((note) => (
                <li key={note} className={compat.level === "blocked" ? "text-danger" : "text-warn"}>
                  {note}
                </li>
              ))}
            </ul>
          )}
          {picked && canLaunch(project) && compat?.level !== "blocked" && (
            <AssociationRepair project={project} engine={picked} />
          )}
          <p className="text-xs text-muted">
            Opening a project with a newer engine than it was made in makes Unreal ask before it
            converts anything.
          </p>
        </section>

        <section aria-labelledby="facts-heading" className="card px-4 pt-3 pb-1">
          <h3 id="facts-heading" className="card-title pb-1">
            Details
          </h3>
          <dl className="divide-y divide-line">
            {facts.map(([term, value]) => (
              <div key={term} className="flex justify-between gap-4 py-2">
                <dt className="text-muted">{term}</dt>
                <dd className="selectable min-w-0 break-words text-right font-semibold">{value}</dd>
              </div>
            ))}
          </dl>
        </section>

        <section
          aria-labelledby="size-heading"
          className="card flex flex-wrap items-center gap-x-4 gap-y-2 p-4"
        >
          <div className="min-w-0 flex-1">
            <h3 id="size-heading" className="card-title">
              Size on disk
            </h3>
            <p className="text-muted" aria-live="polite">
              {measuring
                ? sizeProgress && sizeProgress.projectId === project.id
                  ? `Counting: ${formatBytes(sizeProgress.bytes)} in ${plural(sizeProgress.files, "file")} so far`
                  : "Counting files"
                : project.sizeBytes !== null
                  ? `${formatBytes(project.sizeBytes)}, measured ${timeAgo(project.sizeMeasuredAt, "earlier")}`
                  : "Not calculated yet. Counting runs in the background."}
            </p>
          </div>
          {measuring ? (
            <Button onClick={cancelMeasure}>Stop</Button>
          ) : (
            <Button
              disabled={project.status === "missing" || measuringId !== null}
              onClick={() => measureSize(project.id)}
            >
              {project.sizeBytes === null ? "Calculate size" : "Recalculate"}
            </Button>
          )}
        </section>

        {copies.length > 0 && (
          <section aria-labelledby="copies-heading" className={SECTION}>
            <h3 id="copies-heading" className="card-title text-warn">
              {copyIds.size > 0 ? "This project has copies" : "Another project has this name"}
            </h3>
            <p className="text-muted">
              {copyIds.size > 0
                ? `${plural(copyIds.size, "other project")} in the library came from the same project, found by the project id Unreal stores in DefaultGame.ini.`
                : `${plural(copies.length, "other project")} in the library share the name ${project.name}.`}{" "}
              Check which one you mean to open.
            </p>
            {copies.map((copy) => (
              <p key={copy.id} className="selectable path">
                {copy.path}
              </p>
            ))}
          </section>
        )}

        <details className="card group px-4 py-1">
          <summary className="card-title flex list-none items-center justify-between rounded-md py-2 marker:content-none hover:text-accent">
            More actions
            <Icon name="down" className="size-4 text-muted group-open:rotate-180" />
          </summary>
          <div className="flex flex-col gap-4 pt-2 pb-3">
            <SaveAsTemplate project={project} />

            <div className="flex flex-col items-start gap-1">
              <Button variant="quiet" onClick={() => remove(project.id)} className="-ml-3.5">
                Remove from library
              </Button>
              <p className="text-xs text-muted">
                Files stay on disk. A later scan of the same folder lists it again.
              </p>
            </div>
          </div>
        </details>
    </div>
  );
}
