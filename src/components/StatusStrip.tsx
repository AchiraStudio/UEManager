import { canLaunch, formatBytes, plural, timeAgo } from "../lib/format";
import { useCreator } from "../store/creator";
import { useEngines } from "../store/engines";
import { useLibrary } from "../store/library";
import { useNav } from "../store/nav";
import { useUpdates } from "../store/updates";
import { Button } from "./Button";
import { Icon } from "./icons";
import { Menu } from "./Menu";

/** The bottom bar: recent projects, whatever is running now, and the version. */
export function StatusStrip() {
  return (
    <footer className="grid h-11 shrink-0 grid-cols-[1fr_minmax(0,26rem)_1fr] items-center gap-4 px-3 text-xs text-muted">
      <RecentMenu />
      <Activity />
      <Version />
    </footer>
  );
}

function RecentMenu() {
  const { projects, launch, launchingId } = useLibrary();
  const showProject = useNav((state) => state.showProject);
  const recent = projects
    .filter((p) => canLaunch(p) && p.lastLaunchedAt !== null)
    .sort((a, b) => (b.lastLaunchedAt ?? 0) - (a.lastLaunchedAt ?? 0))
    .slice(0, 5);

  return (
    <div className="justify-self-start">
      <Menu
        label="Recently opened projects"
        buttonClass="flex h-8 items-center gap-1.5 rounded-md px-2 font-semibold hover:bg-raised hover:text-text"
        menuClass="bottom-full left-0 mb-2 w-72 text-sm text-text"
        button={
          <>
            <Icon name="clock" />
            Recent
            <Icon name="down" className="size-3.5" />
          </>
        }
      >
        {(close) =>
          recent.length === 0 ? (
            <p className="px-2.5 py-2 text-muted">Projects you open appear here.</p>
          ) : (
            recent.map((project) => (
              <div key={project.id} className="flex items-center gap-1">
                <button
                  type="button"
                  className="menu-item min-w-0"
                  onClick={() => {
                    close();
                    showProject(project.id);
                  }}
                >
                  <span className="truncate">{project.name}</span>
                </button>
                <Button
                  small
                  variant="quiet"
                  disabled={launchingId !== null}
                  aria-label={`Open ${project.name} in Unreal`}
                  onClick={() => {
                    close();
                    void launch(project);
                  }}
                >
                  Open
                </Button>
              </div>
            ))
          )
        }
      </Menu>
    </div>
  );
}

/** One line for the work in progress, or a summary of the library when idle. */
function Activity() {
  const { projects, scanning, progress, cancelScan, lastScanAt } = useLibrary();
  const engines = useEngines((state) => state.engines.length);
  const creator = useCreator();

  if (creator.creating) {
    const p = creator.progress;
    return (
      <Running
        title={
          p
            ? `Copying: ${p.filesDone} of ${p.filesTotal} files, ${formatBytes(p.bytesDone)} of ${formatBytes(p.bytesTotal)}`
            : "Copying: planning"
        }
        share={p && p.bytesTotal > 0 ? p.bytesDone / p.bytesTotal : 0}
        onStop={creator.cancel}
      />
    );
  }

  if (scanning) {
    return (
      <Running
        title={
          progress
            ? `Scanning: ${plural(progress.projectsFound, "project")}, ${plural(progress.foldersVisited, "folder")} checked`
            : "Scanning"
        }
        detail={progress?.currentFolder}
        share={null}
        onStop={cancelScan}
      />
    );
  }

  return (
    <p className="truncate text-center">
      {plural(projects.length, "project")}, {plural(engines, "engine")}.
      {lastScanAt > 0 && ` Scanned ${timeAgo(Math.floor(lastScanAt / 1000), "just now")}.`}
    </p>
  );
}

/** Updates arrive on their own. This only speaks when one is waiting, or when asked to check. */
function Version() {
  const { version, phase, next, error, install } = useUpdates();
  const creating = useCreator((state) => state.creating);

  return (
    <div className="flex min-w-0 items-center justify-end gap-3">
      <p role="status" title={error ?? undefined} className="truncate">
        {phase === "checking" && "Checking for updates"}
        {phase === "current" && "You have the latest version"}
        {phase === "downloading" && `Downloading ${next}`}
        {phase === "ready" && `${next} installs when you close`}
        {phase === "failed" && <span className="text-danger">Update failed. Try again from the menu.</span>}
      </p>
      {phase === "ready" && (
        <Button variant="primary" small disabled={creating} onClick={() => void install(true)}>
          Restart now
        </Button>
      )}
      {version && <p className="shrink-0 font-mono">v{version}</p>}
    </div>
  );
}

function Running({
  title,
  detail,
  share,
  onStop,
}: {
  title: string;
  detail?: string;
  /** Null when the total is not known. */
  share: number | null;
  onStop: () => void;
}) {
  const percent = share === null ? undefined : Math.round(share * 100);
  return (
    <div className="flex min-w-0 items-center gap-3">
      <div className="min-w-0 flex-1">
        <p role="status" title={detail} className="truncate text-text">
          {title}
        </p>
        <div
          role="progressbar"
          aria-label="Progress"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent}
          className="mt-1 h-0.5 overflow-hidden bg-raised"
        >
          <div
            className={`h-full bg-primary ${share === null ? "sweep w-1/3" : ""}`}
            style={share === null ? undefined : { width: `${percent}%` }}
          />
        </div>
      </div>
      <Button small onClick={onStop}>
        Stop
      </Button>
    </div>
  );
}
