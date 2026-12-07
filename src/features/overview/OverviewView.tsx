import type { CSSProperties } from "react";
import { Bars, Donut, type Bar, type Slice } from "../../components/charts";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import * as api from "../../lib/api";
import { canLaunch, engineLabel, formatBytes, originLabel, plural, statusInfo, timeAgo } from "../../lib/format";
import { engineColor, engineTint } from "../../lib/spectrum";
import type { Project, Status } from "../../lib/types";
import { useEngines } from "../../store/engines";
import { useLibrary } from "../../store/library";
import { useNav } from "../../store/nav";

const STATUS_COLOR: Record<Status, string> = {
  unverified: "#7d8ba3",
  needsAttention: "#f59e0b",
  missing: "#ef4444",
  broken: "#be123c",
};

const CARD = "card flex flex-col gap-4 p-5";

function CardTitle({ title, action }: { title: string; action?: { label: string; onClick: () => void } }) {
  return (
    <div className="flex items-center justify-between gap-3">
      <h2 className="text-base font-bold">{title}</h2>
      {action && (
        <Button variant="quiet" small onClick={action.onClick}>
          {action.label}
        </Button>
      )}
    </div>
  );
}

/** A glance at the library, built only from what the app has read from disk. */
export function OverviewView() {
  const { projects, roots, scanning, addFolder, launch, launchingId } = useLibrary();
  const engines = useEngines((state) => state.engines);
  const { go, showProject } = useNav();

  if (projects.length === 0) {
    return (
      <EmptyState title={roots.length === 0 ? "No projects yet" : "No .uproject files found"}>
        <p className="max-w-md text-muted">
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
  const recent = projects
    .filter(canLaunch)
    .sort((a, b) =>
      opened
        ? (b.lastLaunchedAt ?? -1) - (a.lastLaunchedAt ?? -1)
        : (b.modifiedAt ?? 0) - (a.modifiedAt ?? 0),
    )
    .slice(0, 4);

  const byEngine = new Map<string, Slice>();
  for (const project of projects) {
    const tag = engineLabel(project.engineAssociation).tag;
    const slice = byEngine.get(tag) ?? { label: tag, value: 0, color: engineColor(project.engineAssociation) };
    slice.value += 1;
    byEngine.set(tag, slice);
  }
  const slices = [...byEngine.values()].sort((a, b) => b.value - a.value);

  const statuses = (Object.keys(STATUS_COLOR) as Status[]).map((status): Bar => {
    const count = projects.filter((p) => p.status === status).length;
    return { label: statusInfo[status].label, detail: `${count} of ${projects.length}`, value: count, color: STATUS_COLOR[status] };
  });

  const sized = projects
    .filter((p): p is Project & { sizeBytes: number } => p.sizeBytes !== null)
    .sort((a, b) => b.sizeBytes - a.sizeBytes)
    .slice(0, 5);
  const disk: Bar[] = sized.map((p) => ({
    label: p.name,
    detail: formatBytes(p.sizeBytes),
    value: p.sizeBytes,
    color: engineColor(p.engineAssociation),
  }));

  const attention = projects.filter((p) => p.status !== "unverified");
  const report = (error: unknown) => useLibrary.getState().report(String(error));
  const rise = (i: number) => ({ "--i": i }) as CSSProperties;

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <ScreenHeader title="Overview" sub="Manage and track your Unreal projects">
        <Button disabled={scanning} onClick={() => go("projects")}>
          All projects
        </Button>
        <Button variant="primary" onClick={() => go("create")}>
          Create a project
        </Button>
      </ScreenHeader>

      <div className="grid min-h-0 flex-1 grid-cols-12 content-start gap-4 overflow-y-auto px-5 pb-5">
        <section aria-label="Recent projects" style={rise(0)} className={`${CARD} rise col-span-12 lg:col-span-5`}>
          <CardTitle title={opened ? "Pick up where you left off" : "Recently changed"} />
          <ul className="flex flex-col gap-2.5">
            {recent.map((project) => (
              <li
                key={project.id}
                style={{ background: engineTint(project.engineAssociation) }}
                className="tinted flex items-center gap-3 p-3"
              >
                <span className="stamp stamp-ink">{engineLabel(project.engineAssociation).tag}</span>
                <button
                  type="button"
                  onClick={() => showProject(project.id)}
                  className="min-w-0 flex-1 rounded-lg text-left"
                >
                  <span className="block truncate font-semibold">{project.name}</span>
                  <span className="block truncate text-xs text-tint-ink/75">
                    {opened && project.lastLaunchedAt !== null
                      ? `Opened ${timeAgo(project.lastLaunchedAt, "earlier")}`
                      : `Changed ${timeAgo(project.modifiedAt, "earlier")}`}
                  </span>
                </button>
                <Button
                  variant="dark"
                  small
                  aria-label={`Open ${project.name} in Unreal`}
                  disabled={launchingId !== null}
                  onClick={() => launch(project)}
                >
                  {launchingId === project.id ? "Opening" : "Open"}
                </Button>
              </li>
            ))}
          </ul>
        </section>

        <section aria-label="Projects by engine" style={rise(1)} className={`${CARD} rise col-span-12 md:col-span-6 lg:col-span-3`}>
          <CardTitle title="Projects by engine" />
          <div className="flex flex-col items-center gap-4">
            <Donut slices={slices} centre={String(projects.length)} caption="projects" />
            <ul className="flex w-full flex-col gap-1.5">
              {slices.map((slice) => (
                <li key={slice.label} className="flex items-center gap-2">
                  <span aria-hidden="true" style={{ background: slice.color }} className="size-2.5 rounded-full" />
                  <span className="flex-1 font-semibold">{slice.label}</span>
                  <span className="text-muted">{plural(slice.value, "project")}</span>
                </li>
              ))}
            </ul>
          </div>
        </section>

        <section aria-label="Project status" style={rise(2)} className={`${CARD} rise col-span-12 md:col-span-6 lg:col-span-4`}>
          <CardTitle title="How healthy is the library?" />
          <Bars bars={statuses} max={projects.length} />
          <p className="text-xs text-muted">
            Unverified means the descriptor reads correctly. Engine installs and plugins are not checked yet.
          </p>
        </section>

        <section aria-label="Disk use" style={rise(3)} className={`${CARD} rise col-span-12 lg:col-span-5`}>
          <CardTitle title="Where is the disk space going?" action={{ label: "Projects", onClick: () => go("projects") }} />
          {disk.length > 0 ? (
            <Bars bars={disk} />
          ) : (
            <p className="text-muted">
              No sizes counted yet. Open a project under Projects and choose Calculate size, and the largest
              ones appear here.
            </p>
          )}
        </section>

        <section aria-label="Engines" style={rise(4)} className={`${CARD} rise col-span-12 md:col-span-7 lg:col-span-4`}>
          <CardTitle title="Engines on this machine" action={{ label: "Manage", onClick: () => go("engines") }} />
          {engines.length === 0 ? (
            <p className="text-muted">No engines found yet. Add one under Engines.</p>
          ) : (
            <ul className="flex flex-col gap-2.5">
              {engines.slice(0, 4).map((engine) => (
                <li
                  key={engine.id}
                  style={{ background: engineTint(engine.version ?? "", engine.status === "missing") }}
                  className="tinted flex items-center gap-3 p-3"
                >
                  <span className="stamp stamp-ink">
                    {engine.version ? engine.version.replace(/\.0$/, "") : "?"}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-semibold">{originLabel[engine.origin]}</span>
                    <span className="block truncate text-xs text-tint-ink/75">{engine.path}</span>
                  </span>
                  <Button
                    variant="glass"
                    small
                    disabled={!engine.editorReady}
                    aria-label={`Start the ${engine.version ?? ""} editor`}
                    onClick={() => void api.launchEngineTool(engine.id, "editor").catch(report)}
                  >
                    Start
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </section>

        <section aria-label="Needs attention" style={rise(5)} className={`${CARD} rise col-span-12 md:col-span-5 lg:col-span-3`}>
          <CardTitle title="Needs a look" />
          {attention.length === 0 ? (
            <p className="text-muted">Nothing needs attention. Every project reads correctly.</p>
          ) : (
            <ul className="flex flex-col gap-2">
              {attention.slice(0, 5).map((project) => {
                const status = statusInfo[project.status];
                return (
                  <li key={project.id}>
                    <button
                      type="button"
                      onClick={() => showProject(project.id)}
                      className="inset flex w-full items-center gap-2 p-2.5 text-left hover:bg-raised"
                    >
                      <span className="min-w-0 flex-1 truncate font-semibold">{project.name}</span>
                      <span className={`chip ${status.tone}`}>{status.label}</span>
                    </button>
                  </li>
                );
              })}
            </ul>
          )}
        </section>
      </div>
    </div>
  );
}
