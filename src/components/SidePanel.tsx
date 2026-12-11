import * as api from "../lib/api";
import { engineStatusInfo, formatBytes, originLabel, shortVersion } from "../lib/format";
import type { Project } from "../lib/types";
import { useEngines } from "../store/engines";
import { useLibrary } from "../store/library";
import { useNav } from "../store/nav";
import { Button } from "./Button";

/** Beside Home: the two facts about this computer that decide what you can do next. */
export function SidePanel() {
  const engines = useEngines((state) => state.engines);
  const projects = useLibrary((state) => state.projects);
  const { go, showProject } = useNav();
  const report = (error: unknown) => useLibrary.getState().report(String(error));

  const sized = projects
    .filter((p): p is Project & { sizeBytes: number } => p.sizeBytes !== null)
    .sort((a, b) => b.sizeBytes - a.sizeBytes)
    .slice(0, 6);
  const largest = sized[0]?.sizeBytes ?? 1;

  return (
    <aside
      aria-label="This computer"
      className="panel hidden w-72 shrink-0 flex-col gap-6 overflow-y-auto p-4 min-[1000px]:flex"
    >
      <section aria-labelledby="side-engines">
        <div className="flex items-center justify-between gap-2">
          <h2 id="side-engines" className="section-title">
            Engines
          </h2>
          <Button variant="quiet" small onClick={() => go("engines")}>
            Manage
          </Button>
        </div>
        {engines.length === 0 ? (
          <p className="mt-2 text-muted">No engine found yet. Add its folder under Manage.</p>
        ) : (
          <ul className="mt-1">
            {engines.map((engine) => (
              <li key={engine.id} className="flex items-center gap-3 border-b border-line py-2.5 last:border-b-0">
                <span className="version w-12 shrink-0 text-2xl">{shortVersion(engine.version)}</span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate">{originLabel[engine.origin]}</span>
                  {/* The folder tells two installs of one version apart. */}
                  {engine.status === "ready" ? (
                    <span title={engine.path} className="block truncate text-xs text-muted">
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
      </section>

      <section aria-labelledby="side-disk">
        <h2 id="side-disk" className="section-title">
          Largest projects
        </h2>
        {sized.length === 0 ? (
          <p className="mt-2 text-muted">
            No sizes counted yet. Select a project in the library and choose Calculate size.
          </p>
        ) : (
          <ul className="mt-2 flex flex-col">
            {sized.map((project) => (
              <li key={project.id}>
                <button
                  type="button"
                  onClick={() => showProject(project.id)}
                  className="w-full rounded-md px-1.5 py-1.5 text-left hover:bg-raised"
                >
                  <span className="flex justify-between gap-3">
                    <span className="min-w-0 truncate">{project.name}</span>
                    <span className="shrink-0 text-muted tabular-nums">{formatBytes(project.sizeBytes)}</span>
                  </span>
                  <span aria-hidden="true" className="mt-1 block h-0.5 bg-line">
                    <span
                      className="block h-full bg-muted"
                      style={{ width: `${Math.max((project.sizeBytes / largest) * 100, 2)}%` }}
                    />
                  </span>
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </aside>
  );
}
