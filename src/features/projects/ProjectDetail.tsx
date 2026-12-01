import { Button } from "../../components/Button";
import { canLaunch, engineLabel, kindLabel, statusInfo, timeAgo } from "../../lib/format";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";

export function ProjectDetail({ project, onBack }: { project: Project; onBack: () => void }) {
  const { launch, reveal, remove, launchingId } = useLibrary();
  const status = statusInfo[project.status];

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
