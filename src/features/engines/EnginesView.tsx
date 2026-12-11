import { useEffect } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import * as api from "../../lib/api";
import { engineStatusInfo, formatBytes, originLabel, plural, shortVersion, timeAgo } from "../../lib/format";
import type { Engine } from "../../lib/types";
import { useEngines } from "../../store/engines";
import { useLibrary } from "../../store/library";
import { ToolchainPanel } from "./ToolchainPanel";

function EngineRow({ engine, primary }: { engine: Engine; primary: boolean }) {
  const { measuringId, measureProgress, measure, cancelMeasure, reveal, removeEngine } =
    useEngines();
  const report = (error: unknown) => useLibrary.getState().report(String(error));
  const status = engineStatusInfo[engine.status];
  const measuring = measuringId === engine.id;
  const present = engine.status !== "missing";

  return (
    <li className="flex flex-wrap gap-x-5 gap-y-2 border-t border-line px-5 py-5">
      <h2 className="w-24 shrink-0">
        <span className="sr-only">Unreal Engine </span>
        <span className="version text-5xl">{shortVersion(engine.version)}</span>
      </h2>
      <div className="min-w-0 flex-1 basis-80">
        <p>
          <span className="font-semibold">{originLabel[engine.origin]}</span>
          <span className="text-muted">
            {engine.custom ? ", added by you" : ""}
            {engine.associationKey ? `, projects call it ${engine.associationKey}` : ""}
          </span>
        </p>
        <p className="selectable mt-0.5 break-all font-mono text-xs text-muted">{engine.path}</p>
        <p className="mt-1.5 text-muted">
          <span className={`font-semibold ${status.tone}`}>{status.label}.</span>{" "}
          <span aria-live="polite">
            {measuring
              ? measureProgress
                ? `Counting: ${formatBytes(measureProgress.bytes)} in ${plural(measureProgress.files, "file")} so far`
                : "Counting files"
              : engine.sizeBytes !== null
                ? `${formatBytes(engine.sizeBytes)}, measured ${timeAgo(engine.sizeMeasuredAt, "earlier")}.`
                : "Size not calculated."}
          </span>
        </p>
        {engine.problems.map((problem) => (
          <p key={problem} className="mt-1 text-warn">
            {problem}
          </p>
        ))}

        <div className="mt-3 flex flex-wrap items-center gap-2">
          <Button
            variant={primary ? "primary" : "secondary"}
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
          <Button variant="quiet" disabled={!present} onClick={() => reveal(engine.id)}>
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
        <Button onClick={addEngine}>
          Add an engine folder
        </Button>
      </ScreenHeader>

      <div className="min-h-0 flex-1 overflow-y-auto">
        {engines.length === 0 ? (
          <div className="flex flex-col items-start gap-2 border-t border-line px-5 py-6">
            <h2 className="text-lg font-semibold">No engines found</h2>
            <p className="max-w-lg text-muted">
              Engines are found from the registry and the install manifest. A source build that was
              never registered, or a copy on another drive, can be added by choosing its folder.
              Epic Games Launcher is not required.
            </p>
          </div>
        ) : (
          <ul>
            {engines.map((engine) => (
              <EngineRow
                key={engine.id}
                engine={engine}
                // One orange button: the first editor that can start.
                primary={engine.id === engines.find((e) => e.editorReady)?.id}
              />
            ))}
          </ul>
        )}
        <ToolchainPanel />
      </div>
    </div>
  );
}
