import { formatBytes } from "../lib/format";
import { useUpdates } from "../store/updates";
import { Button } from "./Button";

/** Shows only when there is something to say: an update, its progress, or a failed check. */
export function UpdateNotice() {
  const { phase, next, downloaded, total, error, install, restart, dismiss } = useUpdates();

  if (phase === "available" && next) {
    return (
      <Notice tone="text-accent">
        <p className="min-w-0 flex-1">
          <span className="font-semibold">Version {next.version} is available.</span>
          {next.notes && (
            <span className="selectable ml-2 whitespace-pre-line text-muted">
              {next.notes.length > 240 ? `${next.notes.slice(0, 240)}...` : next.notes}
            </span>
          )}
        </p>
        <Button variant="primary" onClick={install}>
          Download and install
        </Button>
        <Button variant="quiet" onClick={dismiss}>
          Later
        </Button>
      </Notice>
    );
  }

  if (phase === "downloading") {
    return (
      <Notice tone="text-text">
        <p role="status" className="flex-1">
          Downloading the update
          {total
            ? `: ${formatBytes(downloaded)} of ${formatBytes(total)}`
            : downloaded > 0
              ? `: ${formatBytes(downloaded)}`
              : ""}
        </p>
      </Notice>
    );
  }

  if (phase === "ready") {
    return (
      <Notice tone="text-accent">
        <p role="status" className="flex-1">
          The update is installed. Restart UEManager to use it.
        </p>
        <Button variant="primary" onClick={restart}>
          Restart now
        </Button>
        <Button variant="quiet" onClick={dismiss}>
          Later
        </Button>
      </Notice>
    );
  }

  if (phase === "failed" && error) {
    return (
      <Notice tone="text-danger">
        <p role="alert" className="min-w-0 flex-1 break-words">
          Could not check for or install the update. {error}
        </p>
        <Button variant="quiet" onClick={dismiss}>
          Dismiss
        </Button>
      </Notice>
    );
  }

  return null;
}

function Notice({ tone, children }: { tone: string; children: React.ReactNode }) {
  return (
    <div className={`flex flex-wrap items-center gap-3 border-b border-line bg-surface px-6 py-2.5 ${tone}`}>
      {children}
    </div>
  );
}
