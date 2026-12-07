import { useEffect } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import * as api from "../../lib/api";
import { engineStatusInfo, formatBytes, originLabel, plural, timeAgo } from "../../lib/format";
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
    <li className="flex gap-4 px-6 py-3">
      <span className="w-16 shrink-0 font-mono text-base font-semibold">
        {engine.version ? engine.version.replace(/\.0$/, "") : "?"}
      </span>

      <div className="min-w-0 flex-1">
        <p>
          <span className="font-semibold">{originLabel[engine.origin]}</span>
          <span className="text-muted">
            {engine.custom ? ", added by you" : ""}
            {engine.associationKey ? `, projects call it ${engine.associationKey}` : ""}
          </span>
        </p>
        <p className="selectable break-all font-mono text-xs text-muted">{engine.path}</p>
        <p className={status.tone}>{status.label}</p>
        {engine.problems.map((problem) => (
          <p key={problem} className="text-muted">
            {problem}
          </p>
        ))}
        <p className="mt-1 text-muted" aria-live="polite">
          {measuring
            ? measureProgress
              ? `Counting: ${formatBytes(measureProgress.bytes)} in ${plural(measureProgress.files, "file")} so far`
              : "Counting files"
            : engine.sizeBytes !== null
              ? `${formatBytes(engine.sizeBytes)}, measured ${timeAgo(engine.sizeMeasuredAt, "earlier")}`
              : "Size not calculated"}
        </p>
      </div>

      <div className="flex shrink-0 flex-wrap content-start justify-end gap-1">
        {measuring ? (
          <Button onClick={cancelMeasure}>Stop</Button>
        ) : (
          <Button
            variant="quiet"
            disabled={!present || measuringId !== null}
            onClick={() => measure(engine.id)}
          >
            {engine.sizeBytes === null ? "Calculate size" : "Recalculate"}
          </Button>
        )}
        <Button
          variant="quiet"
          disabled={!engine.editorReady}
          onClick={() => void api.launchEngineTool(engine.id, "editor").catch(report)}
        >
          Start editor
        </Button>
        <Button
          variant="quiet"
          disabled={!present}
          onClick={() => void api.launchEngineTool(engine.id, "frontend").catch(report)}
        >
          Unreal Frontend
        </Button>
        <Button variant="quiet" disabled={!present} onClick={() => reveal(engine.id)}>
          Show in file manager
        </Button>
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
      <div className="flex flex-wrap items-center gap-3 border-b border-line px-6 py-3">
        <h1 className="flex-1 text-base font-semibold">{plural(engines.length, "engine")}</h1>
        <Button disabled={refreshing} onClick={refresh}>
          Find engines
        </Button>
        <Button variant="primary" onClick={addEngine}>
          Add an engine folder
        </Button>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto">
        {engines.length === 0 ? (
          <div className="flex flex-col items-start gap-2 px-6 py-8">
            <h2 className="text-lg font-semibold">No engines found</h2>
            <p className="max-w-lg text-muted">
              Engines are found from the registry and the install manifest. A source build that was
              never registered, or a copy on another drive, can be added by choosing its folder.
              Epic Games Launcher is not required.
            </p>
          </div>
        ) : (
          <ul className="divide-y divide-line border-b border-line">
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
