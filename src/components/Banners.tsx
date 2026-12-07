import { plural } from "../lib/format";
import type { ScanSummary } from "../lib/types";
import { useLibrary } from "../store/library";
import { Button } from "./Button";
import { CreateStatus } from "./CreateStatus";

function describe(summary: ScanSummary): string {
  const parts = [
    `${summary.cancelled ? "Scan stopped early" : "Scan finished"}: ${plural(summary.found, "project")} found, ${summary.added} new.`,
  ];
  if (summary.unreadableFolders > 0) {
    parts.push(`${plural(summary.unreadableFolders, "folder")} could not be read.`);
  }
  if (summary.missingRoots.length > 0) {
    parts.push(`Not available: ${summary.missingRoots.join(", ")}.`);
  }
  return parts.join(" ");
}

/** Scan progress, results and errors, shared by every view. */
export function Banners() {
  const { error, notice, summary, scanning, progress } = useLibrary();
  const { cancelScan, dismissError, dismissSummary } = useLibrary();
  const message = notice ?? (summary ? describe(summary) : null);

  return (
    <>
      {error && (
        <div role="alert" className="flex items-center gap-3 border-b border-line bg-surface px-6 py-2">
          <p className="selectable min-w-0 flex-1 break-words text-danger">{error}</p>
          <Button variant="quiet" onClick={dismissError}>
            Dismiss
          </Button>
        </div>
      )}

      <CreateStatus />

      {scanning && (
        <div className="flex items-center gap-3 border-b border-line bg-surface px-6 py-2">
          <div className="min-w-0 flex-1">
            <p role="status">
              Scanning
              {progress &&
                `: ${plural(progress.projectsFound, "project")} so far, ${plural(progress.foldersVisited, "folder")} checked`}
            </p>
            <p className="truncate font-mono text-xs text-muted">{progress?.currentFolder}</p>
          </div>
          <Button onClick={cancelScan}>Stop scan</Button>
        </div>
      )}

      {!scanning && message && (
        <div className="flex items-center gap-3 border-b border-line bg-surface px-6 py-2">
          <p role="status" className="min-w-0 flex-1 break-words">
            {message}
          </p>
          <Button variant="quiet" onClick={dismissSummary}>
            Dismiss
          </Button>
        </div>
      )}
    </>
  );
}
