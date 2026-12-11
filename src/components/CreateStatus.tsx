import { useCreator } from "../store/creator";
import { useLibrary } from "../store/library";
import { Button } from "./Button";

/** The outcome of creating a project or saving a template, shown in every view. */
export function CreateStatus() {
  const { creating, result, open, dismissResult } = useCreator();
  const reveal = useLibrary((state) => state.reveal);

  // Progress shows in the bottom bar. This is the outcome.
  if (creating || !result) return null;
  const isTemplate = result.kind === "template";
  return (
    <div className="flex shrink-0 flex-wrap items-center gap-2 border-b border-line bg-surface py-2 pr-2 pl-5">
      <div className="min-w-0 flex-1">
        <p role="status">
          {result.cancelled
            ? "Stopped. Nothing was left behind."
            : isTemplate
              ? `Saved the template ${result.name}. Find it under New project.`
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
