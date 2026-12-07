import { plural, timeAgo } from "../lib/format";
import { useEngines } from "../store/engines";
import { useLibrary } from "../store/library";
import { useUpdates } from "../store/updates";

/** A thin line under the stage: what the library holds, when it was last looked at, the version. */
export function StatusStrip() {
  const projects = useLibrary((state) => state.projects.length);
  const lastScanAt = useLibrary((state) => state.lastScanAt);
  const scanning = useLibrary((state) => state.scanning);
  const engines = useEngines((state) => state.engines.length);
  const { version, phase, check } = useUpdates();
  const checking = phase === "checking";

  return (
    <footer className="flex h-8 shrink-0 items-center gap-4 px-6 text-xs text-muted">
      <p>
        {plural(projects, "project")}, {plural(engines, "engine")}
      </p>
      <p>
        {scanning
          ? "Scanning"
          : lastScanAt > 0
            ? `Last scan ${timeAgo(Math.floor(lastScanAt / 1000), "just now")}`
            : "Not scanned in this session"}
      </p>
      <div className="ml-auto flex items-center gap-3">
        {phase === "current" && <p role="status">You are on the latest version.</p>}
        {version && <p className="font-mono">v{version}</p>}
        <button
          type="button"
          disabled={checking || phase === "downloading"}
          onClick={() => void check()}
          className="underline underline-offset-2 enabled:hover:text-text disabled:no-underline"
        >
          {checking ? "Checking for updates" : "Check for updates"}
        </button>
      </div>
    </footer>
  );
}
