import { formatBytes } from "../lib/format";
import { useCreator } from "../store/creator";
import { useLibrary } from "../store/library";
import { Button } from "./Button";

/** Progress and outcome of creating a project or saving a template, shown in every view. */
export function CreateStatus() {
  const { creating, progress, result, cancel, open, dismissResult } = useCreator();
  const reveal = useLibrary((state) => state.reveal);

  if (creating) {
    const percent =
      progress && progress.bytesTotal > 0
        ? Math.round((progress.bytesDone / progress.bytesTotal) * 100)
        : 0;
    return (
      <div className="flex items-center gap-3 border-b border-line bg-surface px-6 py-2">
        <div className="min-w-0 flex-1">
          <p role="status">
            {progress
              ? `Copying: ${progress.filesDone} of ${progress.filesTotal} files, ${formatBytes(progress.bytesDone)} of ${formatBytes(progress.bytesTotal)}`
              : "Copying: planning"}
          </p>
          <div
            role="progressbar"
            aria-label="Copy progress"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={percent}
            className="mt-1 h-1 rounded-full bg-raised"
          >
            <div className="h-1 rounded-full bg-accent" style={{ width: `${percent}%` }} />
          </div>
        </div>
        <Button onClick={cancel}>Stop</Button>
      </div>
    );
  }

  if (!result) return null;
  const isTemplate = result.kind === "template";
  return (
    <div className="flex flex-wrap items-center gap-3 border-b border-line bg-surface px-6 py-2">
      <div className="min-w-0 flex-1">
        <p role="status">
          {result.cancelled
            ? "Stopped. Nothing was left behind."
            : isTemplate
              ? `Saved the template ${result.name}. Find it under Create project.`
              : `Created ${result.name}.`}
        </p>
        {!result.cancelled && !isTemplate && (
          <p className="selectable break-all font-mono text-xs text-muted">{result.path}</p>
        )}
        {result.warnings.map((warning) => (
          <p key={warning} className="text-warn">
            {warning}
          </p>
        ))}
      </div>
      {!result.cancelled && !isTemplate && result.projectId !== null && (
        <>
          <Button variant="primary" onClick={open}>
            Open in Unreal
          </Button>
          <Button onClick={() => result.projectId !== null && reveal(result.projectId)}>
            Show in file manager
          </Button>
        </>
      )}
      <Button variant="quiet" onClick={dismissResult}>
        Dismiss
      </Button>
    </div>
  );
}
