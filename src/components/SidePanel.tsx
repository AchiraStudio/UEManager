import { useState } from "react";
import * as api from "../lib/api";
import { artStyle } from "../lib/art";
import {
  canLaunch,
  engineStatusInfo,
  formatBytes,
  originLabel,
  shortVersion,
  timeAgo,
  versionMark,
} from "../lib/format";
import type { Project } from "../lib/types";
import { useEngines } from "../store/engines";
import { useLibrary } from "../store/library";
import { useNav } from "../store/nav";
import { Button } from "./Button";
import { Icon } from "./icons";
import { ProjectThumb } from "./Thumb";

const ROW = "flex w-full items-center gap-3 rounded-[10px] p-2 text-left hover:bg-raised";

/** Beside Home and Engines: what you opened lately, and what you can open it with. */
export function SidePanel() {
  const [tab, setTab] = useState<"recent" | "engines">("recent");

  return (
    <aside
      aria-label="Recent projects and engines"
      className="panel hidden w-72 shrink-0 flex-col overflow-hidden min-[1000px]:flex"
    >
      <div className="flex shrink-0 gap-6 border-b border-line px-5 pt-1.5">
        <button type="button" className="tab" aria-pressed={tab === "recent"} onClick={() => setTab("recent")}>
          <Icon name="clock" />
          Recent
        </button>
        <button type="button" className="tab" aria-pressed={tab === "engines"} onClick={() => setTab("engines")}>
          <Icon name="code" />
          Engines
        </button>
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-3">
        {tab === "recent" ? <Recent /> : <Engines />}
      </div>
    </aside>
  );
}

function Recent() {
  const { projects, scanning, addFolder } = useLibrary();
  const showProject = useNav((state) => state.showProject);

  const recent = projects
    .filter((p) => canLaunch(p) && p.lastLaunchedAt !== null)
    .sort((a, b) => (b.lastLaunchedAt ?? 0) - (a.lastLaunchedAt ?? 0))
    .slice(0, 6);
  const sized = projects
    .filter((p): p is Project & { sizeBytes: number } => p.sizeBytes !== null)
    .sort((a, b) => b.sizeBytes - a.sizeBytes)
    .slice(0, 5);
  const largest = sized[0]?.sizeBytes ?? 1;

  return (
    <>
      <Button disabled={scanning} onClick={addFolder} className="w-full">
        <Icon name="plus" />
        Add a folder to scan
      </Button>

      {recent.length === 0 ? (
        <p className="px-2 text-muted">Projects you open appear here.</p>
      ) : (
        <ul>
          {recent.map((project) => (
            <li key={project.id}>
              <button type="button" className={ROW} onClick={() => showProject(project.id)}>
                <ProjectThumb project={project} className="size-10 rounded-full" />
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-semibold">{project.name}</span>
                  <span className="block truncate text-xs text-muted">
                    {versionMark(project.engineAssociation)}, opened {timeAgo(project.lastLaunchedAt, "earlier")}
                  </span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}

      {sized.length > 0 && (
        <section aria-labelledby="side-disk" className="border-t border-line pt-4">
          <h2 id="side-disk" className="card-title px-2 pb-1">
            Largest projects
          </h2>
          <ul>
            {sized.map((project) => (
              <li key={project.id}>
                <button
                  type="button"
                  onClick={() => showProject(project.id)}
                  className="w-full rounded-[10px] p-2 text-left hover:bg-raised"
                >
                  <span className="flex justify-between gap-3">
                    <span className="min-w-0 truncate">{project.name}</span>
                    <span className="shrink-0 text-muted tabular-nums">{formatBytes(project.sizeBytes)}</span>
                  </span>
                  <span aria-hidden="true" className="mt-1.5 block h-1 overflow-hidden rounded-full bg-raised">
                    <span
                      className="block h-full rounded-full bg-primary"
                      style={{ width: `${Math.max((project.sizeBytes / largest) * 100, 2)}%` }}
                    />
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

function Engines() {
  const engines = useEngines((state) => state.engines);
  const go = useNav((state) => state.go);
  const report = (error: unknown) => useLibrary.getState().report(String(error));

  return (
    <>
      <Button onClick={() => go("engines")} className="w-full">
        Manage engines
      </Button>
      {engines.length === 0 ? (
        <p className="px-2 text-muted">No engine found yet. Add its folder under Manage engines.</p>
      ) : (
        <ul>
          {engines.map((engine) => (
            <li key={engine.id} className="flex items-center gap-3 p-2">
              <span aria-hidden="true" className="art size-10 rounded-full" style={artStyle(engine.version)}>
                <span className="art-label">{shortVersion(engine.version)}</span>
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate font-semibold">Unreal {shortVersion(engine.version)}</span>
                {/* The folder tells two installs of one version apart. */}
                {engine.status === "ready" ? (
                  <span title={`${originLabel[engine.origin]}: ${engine.path}`} className="block truncate text-xs text-muted">
                    {engine.path}
                  </span>
                ) : (
                  <span className={`block truncate text-xs ${engineStatusInfo[engine.status].tone}`}>
                    {engineStatusInfo[engine.status].label}
                  </span>
                )}
              </span>
              <Button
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
    </>
  );
}
