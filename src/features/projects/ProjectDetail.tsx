import { useState } from "react";
import { Button } from "../../components/Button";
import { canLaunch, engineLabel, kindLabel, statusInfo, timeAgo } from "../../lib/format";
import type { Project } from "../../lib/types";
import { useEngines } from "../../store/engines";
import { useLibrary } from "../../store/library";
import { SaveAsTemplate } from "./SaveAsTemplate";

export function ProjectDetail({ project, onBack }: { project: Project; onBack: () => void }) {
  const { launch, reveal, remove, launchingId } = useLibrary();
  const status = statusInfo[project.status];
  const { engines, projectEngines, openWith } = useEngines();
  const [chosenId, setChosenId] = useState<number | null>(null);

  const resolvedId = projectEngines[project.id] ?? null;
  const resolved = engines.find((e) => e.id === resolvedId);
  const usable = engines.filter((e) => e.editorReady);
  const pickedId = chosenId ?? (resolved?.editorReady ? resolved.id : null) ?? usable[0]?.id ?? null;
  const picked = usable.find((e) => e.id === pickedId);

  const facts: [string, string][] = [
    ["Engine", engineLabel(project.engineAssociation).full],
    ["Type", kindLabel[project.kind]],
    ["Platforms", project.targetPlatforms.join(", ") || "Not listed"],
    ["Plugins enabled in descriptor", String(project.enabledPlugins)],
    ["Category", project.category || "None"],
    ["Descriptor changed", timeAgo(project.modifiedAt, "Unknown")],
    ["Last opened here", timeAgo(project.lastLaunchedAt, "Never")],
  ];

  return (
    <div className="flex flex-col gap-5 p-6">
      <Button variant="quiet" onClick={onBack} className="self-start lg:hidden">
        Back to list
      </Button>

      <header>
        <h2 className="selectable break-words text-xl font-semibold">{project.name}</h2>
        {project.description && (
          <p className="selectable mt-1 break-words text-muted">{project.description}</p>
        )}
      </header>

      <div>
        <p className={`font-semibold ${status.tone}`}>{status.label}</p>
        <p className="text-muted">{status.detail}</p>
        {project.parseError && (
          <p className="selectable mt-1 break-words font-mono text-xs text-danger">
            {project.parseError}
          </p>
        )}
      </div>

      <div className="flex flex-wrap gap-2">
        <Button
          variant="primary"
          disabled={!canLaunch(project) || launchingId !== null}
          onClick={() => launch(project)}
        >
          {launchingId === project.id ? "Opening" : "Open in Unreal"}
        </Button>
        <Button disabled={project.status === "missing"} onClick={() => reveal(project.id)}>
          Show in file manager
        </Button>
      </div>

      <section aria-labelledby="engine-heading" className="flex flex-col gap-2">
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
              className="h-9 min-w-0 flex-1 rounded-md border border-line bg-surface px-2"
            >
              {usable.map((e) => (
                <option key={e.id} value={e.id}>
                  {e.version ?? "Unknown version"} ({e.path})
                </option>
              ))}
            </select>
            <Button
              disabled={!canLaunch(project) || !picked || launchingId !== null}
              onClick={() => picked && openWith(project.id, picked, project.name)}
            >
              Open with this engine
            </Button>
          </div>
        )}
        <p className="text-xs text-muted">
          Opening a project with a newer engine than it was made in makes Unreal ask before it
          converts anything.
        </p>
      </section>

      <dl className="divide-y divide-line border-y border-line">
        {facts.map(([term, value]) => (
          <div key={term} className="flex justify-between gap-4 py-2">
            <dt className="text-muted">{term}</dt>
            <dd className="selectable min-w-0 break-words text-right">{value}</dd>
          </div>
        ))}
      </dl>

      <div>
        <p className="text-muted">Location</p>
        <p className="selectable break-all font-mono text-xs">{project.path}</p>
      </div>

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
  );
}
