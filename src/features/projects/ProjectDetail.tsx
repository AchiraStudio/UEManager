import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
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
import { engineTint } from "../../lib/spectrum";
import { AssociationRepair } from "./AssociationRepair";
import { SaveAsTemplate } from "./SaveAsTemplate";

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
    <div className="flex flex-col">
      <header
        style={{ background: engineTint(project.engineAssociation, !canLaunch(project)) }}
        className="flex flex-col gap-3 px-5 py-4 text-tint-ink"
      >
        <Button variant="glass" small onClick={onBack} className="self-start lg:hidden">
          Back to list
        </Button>

        <div className="flex items-start gap-3">
          <span title={engineLabel(project.engineAssociation).full} className="stamp stamp-ink mt-0.5">
            {engineLabel(project.engineAssociation).tag}
          </span>
          <div className="min-w-0 flex-1">
            <h2 className="selectable break-words text-xl leading-tight font-semibold">
              {project.name}
            </h2>
            <p className="selectable mt-0.5 break-all font-mono text-xs text-tint-ink/80">
              {project.path}
            </p>
          </div>
        </div>

        {project.description && (
          <p className="selectable break-words text-tint-ink/80">{project.description}</p>
        )}

        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
          <span className="pill">
            <span aria-hidden="true" className={`size-2 rounded-full ${status.dot}`} />
            {status.label}
          </span>
          <p className="min-w-0 flex-1 text-xs text-tint-ink/80">{status.detail}</p>
        </div>
        {project.parseError && (
          <p className="selectable break-words rounded-lg bg-[var(--c-pill)] px-2.5 py-1.5 font-mono text-xs text-[var(--c-on-pill)]">
            {project.parseError}
          </p>
        )}

        <div className="flex flex-wrap gap-2">
          <Button
            variant="dark"
            className="h-10 px-5"
            disabled={!canLaunch(project) || launchingId !== null}
            onClick={() => launch(project)}
          >
            {launchingId === project.id ? "Opening" : "Open in Unreal"}
          </Button>
          <Button variant="glass" disabled={project.status === "missing"} onClick={() => reveal(project.id)}>
            Show in file manager
          </Button>
          {folder?.ides
            .filter((ide) => !ide.needsSolution || folder.solution)
            .map((ide) => (
              <Button
                variant="glass"
                key={ide.id}
                onClick={() => api.openInIde(project.id, ide.id).catch((e) => report(String(e)))}
              >
                Open in {ide.label}
              </Button>
            ))}
          {folder?.solution && (
            <Button variant="glass" onClick={() => api.openSolution(project.id).catch((e) => report(String(e)))}>
              Open solution
            </Button>
          )}
        </div>
      </header>

      <div className="flex flex-col gap-4 p-5">
        <section aria-labelledby="engine-heading" className="inset flex flex-col gap-2.5 p-4">
          <h3 id="engine-heading" className="font-semibold">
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
              <select
                aria-label="Engine to open this project with"
                value={pickedId ?? ""}
                onChange={(e) => setChosenId(Number(e.target.value))}
                className="field w-auto flex-1"
              >
                {usable.map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.version ?? "Unknown version"} ({e.path})
                  </option>
                ))}
              </select>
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

        <dl className="inset divide-y divide-line px-4">
          {facts.map(([term, value]) => (
            <div key={term} className="flex justify-between gap-4 py-2">
              <dt className="text-muted">{term}</dt>
              <dd className="selectable min-w-0 break-words text-right">{value}</dd>
            </div>
          ))}
        </dl>

        <section
          aria-labelledby="size-heading"
          className="inset flex flex-wrap items-center gap-x-4 gap-y-2 p-4"
        >
          <div className="min-w-0 flex-1">
            <h3 id="size-heading" className="font-semibold">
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
          <section
            aria-labelledby="copies-heading"
            className="inset flex flex-col gap-1 border border-warn/60 p-4"
          >
            <h3 id="copies-heading" className="font-semibold text-warn">
              {copyIds.size > 0 ? "This project has copies" : "Another project has this name"}
            </h3>
            <p className="text-muted">
              {copyIds.size > 0
                ? `${plural(copyIds.size, "other project")} in the library came from the same project, found by the project id Unreal stores in DefaultGame.ini.`
                : `${plural(copies.length, "other project")} in the library share the name ${project.name}.`}{" "}
              Check which one you mean to open.
            </p>
            {copies.map((copy) => (
              <p key={copy.id} className="selectable break-all font-mono text-xs text-muted">
                {copy.path}
              </p>
            ))}
          </section>
        )}

        <details className="inset group">
          <summary className="flex list-none items-center justify-between rounded-2xl px-4 py-3 font-semibold marker:content-none hover:bg-raised">
            More actions
            <span aria-hidden="true" className="text-muted transition-transform group-open:rotate-180">
              v
            </span>
          </summary>
          <div className="flex flex-col gap-4 border-t border-line p-4">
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
    </div>
  );
}
