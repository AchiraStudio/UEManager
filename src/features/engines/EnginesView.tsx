import { useEffect } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import * as api from "../../lib/api";
import { artStyle } from "../../lib/art";
import { engineStatusInfo, formatBytes, originLabel, plural, shortVersion, timeAgo } from "../../lib/format";
import type { Engine } from "../../lib/types";
import { useEngines } from "../../store/engines";
import { useLibrary } from "../../store/library";
import { ToolchainPanel } from "./ToolchainPanel";

function EngineRow({ engine }: { engine: Engine }) {
  const { measuringId, measureProgress, measure, cancelMeasure, reveal, removeEngine } =
    useEngines();
  const report = (error: unknown) => useLibrary.getState().report(String(error));
  const status = engineStatusInfo[engine.status];
  const measuring = measuringId === engine.id;
  const present = engine.status !== "missing";

  return (
    <li className="card flex flex-col overflow-hidden @xl:flex-row">
      <span aria-hidden="true" className="art h-28 w-full @xl:h-auto @xl:w-48" style={artStyle(engine.version)}>
        <span className="art-label">{shortVersion(engine.version)}</span>
      </span>
      <div className="min-w-0 flex-1 p-5">
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
          <h2 className="text-xl font-bold">Unreal Engine {shortVersion(engine.version)}</h2>
          <span className={`chip ${status.tone}`}>{status.label}</span>
        </div>
        <p className="mt-1 text-muted">
          {originLabel[engine.origin]}
          {engine.custom ? ", added by you" : ""}
        </p>
        <p className="selectable path mt-2">{engine.path}</p>
        <p className="mt-2 text-muted" aria-live="polite">
          {measuring
            ? measureProgress
              ? `Counting: ${formatBytes(measureProgress.bytes)} in ${plural(measureProgress.files, "file")} so far`
              : "Counting files"
            : engine.sizeBytes !== null
              ? `${formatBytes(engine.sizeBytes)} on disk, measured ${timeAgo(engine.sizeMeasuredAt, "earlier")}`
              : "Size not calculated"}
        </p>
        {engine.associationKey && (
          <p className="mt-1 text-xs break-all text-muted">Projects call it {engine.associationKey}</p>
        )}
        {engine.problems.map((problem) => (
          <p key={problem} className="mt-2 text-warn">
            {problem}
          </p>
        ))}

        <div className="mt-4 flex flex-wrap items-center gap-2">
          <Button
            variant="primary"
            disabled={!engine.editorReady}
            onClick={() => void api.launchEngineTool(engine.id, "editor").catch(report)}
          >
            Start editor
          </Button>
          <Button
            disabled={!present}
            onClick={() => void api.launchEngineTool(engine.id, "frontend").catch(report)}
          >
            Unreal Frontend
          </Button>
          <Button disabled={!present} onClick={() => reveal(engine.id)}>
            Show folder
          </Button>
          {measuring ? (
            <Button variant="quiet" onClick={cancelMeasure}>
              Stop
            </Button>
          ) : (
            <Button
              variant="quiet"
              disabled={!present || measuringId !== null}
              onClick={() => measure(engine.id)}
            >
              {engine.sizeBytes === null ? "Calculate size" : "Recalculate"}
            </Button>
          )}
          {engine.custom && (
            <Button
              variant="quiet"
              aria-label={`Remove ${engine.path} from the list`}
              onClick={() => removeEngine(engine.id)}
            >
              Remove
            </Button>
          )}
        </div>
      </div>
    </li>
  );
}

export function EnginesView() {
  const { engines, loaded, refreshing, refresh, addEngine } = useEngines();

  // Reading the registry and install manifest is cheap, so each visit looks again.
  useEffect(() => {
    void refresh();
  }, [refresh]);

  if (!loaded) {
    return (
      <EmptyState title="Looking for engines">
        <p role="status" className="text-muted">
          Reading the registry and install manifest.
        </p>
      </EmptyState>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <ScreenHeader title="Engines" sub={plural(engines.length, "engine")}>
        <Button disabled={refreshing} onClick={refresh}>
          Find engines
        </Button>
        <Button variant="primary" onClick={addEngine}>
          Add an engine folder
        </Button>
      </ScreenHeader>

      <div className="@container flex min-h-0 flex-1 flex-col gap-8 overflow-y-auto px-6 pb-6">
        {engines.length === 0 ? (
          <div className="card flex flex-col items-start gap-2 p-5">
            <h2 className="text-lg font-semibold">No engines found</h2>
            <p className="max-w-lg text-muted">
              Engines are found from the registry and the install manifest. A source build that was
              never registered, or a copy on another drive, can be added by choosing its folder.
              Epic Games Launcher is not required.
            </p>
          </div>
        ) : (
          <ul className="flex flex-col gap-3">
            {engines.map((engine) => (
              <EngineRow key={engine.id} engine={engine} />
            ))}
          </ul>
        )}
        <ToolchainPanel />
      </div>
    </div>
  );
}
