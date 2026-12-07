import { useEffect } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import * as api from "../../lib/api";
import { engineStatusInfo, formatBytes, originLabel, plural, timeAgo } from "../../lib/format";
import { engineTint } from "../../lib/spectrum";
import type { Engine } from "../../lib/types";
import { useEngines } from "../../store/engines";
import { useLibrary } from "../../store/library";
import { ToolchainPanel } from "./ToolchainPanel";

function EngineRow({ engine, index }: { engine: Engine; index: number }) {
  const { measuringId, measureProgress, measure, cancelMeasure, reveal, removeEngine } =
    useEngines();
  const report = (error: unknown) => useLibrary.getState().report(String(error));
  const status = engineStatusInfo[engine.status];
  const measuring = measuringId === engine.id;
  const present = engine.status !== "missing";

  return (
    <li
      style={{
        background: engineTint(engine.version ?? "", engine.status === "missing"),
        "--i": index,
      } as React.CSSProperties}
      className="rise flex flex-wrap gap-x-5 gap-y-3 rounded-3xl p-5 text-tint-ink shadow-[var(--shadow-card)]"
    >
      <span
        aria-hidden="true"
        className="w-24 shrink-0 font-num text-5xl leading-none font-semibold"
      >
        {engine.version ? engine.version.replace(/\.0$/, "") : "?"}
      </span>

      <div className="min-w-0 flex-1 basis-64">
        <p>
          <span className="text-base font-semibold">{originLabel[engine.origin]}</span>
          <span className="text-tint-ink/80">
            {engine.custom ? ", added by you" : ""}
            {engine.associationKey ? `, projects call it ${engine.associationKey}` : ""}
          </span>
        </p>
        <p className="selectable break-all font-mono text-xs text-tint-ink/80">{engine.path}</p>
        <p className="mt-1.5 flex flex-wrap items-center gap-2">
          <span className="pill">
            <span
              aria-hidden="true"
              className={`size-2 rounded-full ${
                engine.status === "ready"
                  ? "bg-[#7ff0b4]"
                  : engine.status === "incomplete"
                    ? "bg-[#ffc857]"
                    : "bg-[#ff8a7a]"
              }`}
            />
            {status.label}
          </span>
          <span className="text-tint-ink/80" aria-live="polite">
            {measuring
              ? measureProgress
                ? `Counting: ${formatBytes(measureProgress.bytes)} in ${plural(measureProgress.files, "file")} so far`
                : "Counting files"
              : engine.sizeBytes !== null
                ? `${formatBytes(engine.sizeBytes)}, measured ${timeAgo(engine.sizeMeasuredAt, "earlier")}`
                : "Size not calculated"}
          </span>
        </p>
        {engine.problems.map((problem) => (
          <p key={problem} className="mt-1 text-tint-ink/80">
            {problem}
          </p>
        ))}
      </div>

      <div className="flex w-full flex-wrap items-center gap-2">
        <Button
          variant="dark"
          disabled={!engine.editorReady}
          onClick={() => void api.launchEngineTool(engine.id, "editor").catch(report)}
        >
          Start editor
        </Button>
        <Button
          variant="glass"
          disabled={!present}
          onClick={() => void api.launchEngineTool(engine.id, "frontend").catch(report)}
        >
          Unreal Frontend
        </Button>
        <Button variant="glass" disabled={!present} onClick={() => reveal(engine.id)}>
          Show in file manager
        </Button>
        {measuring ? (
          <Button variant="glass" onClick={cancelMeasure}>
            Stop
          </Button>
        ) : (
          <Button
            variant="glass"
            disabled={!present || measuringId !== null}
            onClick={() => measure(engine.id)}
          >
            {engine.sizeBytes === null ? "Calculate size" : "Recalculate"}
          </Button>
        )}
        {engine.custom && (
          <Button
            variant="glass"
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
      <ScreenHeader title="Engines" sub={plural(engines.length, "engine") + " found"}>
        <Button disabled={refreshing} onClick={refresh}>
          Find engines
        </Button>
        <Button variant="primary" onClick={addEngine}>
          Add an engine folder
        </Button>
      </ScreenHeader>

      <div className="min-h-0 flex-1 overflow-y-auto">
        {engines.length === 0 ? (
          <div className="card mx-5 mb-4 flex flex-col items-start gap-2 p-7">
            <h2 className="text-lg font-semibold">No engines found</h2>
            <p className="max-w-lg text-muted">
              Engines are found from the registry and the install manifest. A source build that was
              never registered, or a copy on another drive, can be added by choosing its folder.
              Epic Games Launcher is not required.
            </p>
          </div>
        ) : (
          <ul className="grid gap-4 px-5 pb-4 xl:grid-cols-2">
            {engines.map((engine, index) => (
              <EngineRow key={engine.id} engine={engine} index={index} />
            ))}
          </ul>
        )}
        <ToolchainPanel />
      </div>
    </div>
  );
}
