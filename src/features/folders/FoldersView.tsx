import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import * as api from "../../lib/api";
import { useLibrary } from "../../store/library";

export function FoldersView() {
  const { roots, scanning, scan, addFolder, addDrive, importRecent, removeFolder } = useLibrary();
  const [drives, setDrives] = useState<string[]>([]);

  useEffect(() => {
    api.listDrives().then(setDrives).catch(() => setDrives([]));
  }, []);

  const listed = new Set(roots.map((r) => r.path.toLowerCase()));
  const free = drives.filter((drive) => !listed.has(drive.toLowerCase()));

  const extras = (nested: boolean) => (
    <div className={nested ? "mt-4" : "card p-5"}>
      <h2 className="section-title">Find more</h2>
      <p className="mt-1 max-w-prose text-muted">
        Unreal Editor remembers the projects it opened, wherever they are. Adding a whole drive
        finds everything on it, including external drives, and takes longer to scan.
      </p>
      <div className="mt-3 flex flex-wrap items-center gap-2">
        <Button disabled={scanning} onClick={importRecent}>
          Add projects Unreal Editor opened
        </Button>
        {free.map((drive) => (
          <Button
            key={drive}
            variant="quiet"
            disabled={scanning}
            aria-label={`Scan the whole ${drive} drive`}
            onClick={() => addDrive(drive)}
          >
            Scan {drive}
          </Button>
        ))}
      </div>
    </div>
  );

  if (roots.length === 0) {
    return (
      <EmptyState title="No scan folders">
        <p className="max-w-md text-muted">
          Only the folders you add here are searched. A whole drive works too, but takes longer.
        </p>
        <Button variant="primary" disabled={scanning} onClick={addFolder}>
          Add a folder to scan
        </Button>
        {extras(true)}
      </EmptyState>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <ScreenHeader title="Scan folders" sub="Only these folders are searched for projects">
        <Button disabled={scanning} onClick={() => scan()}>
          Rescan
        </Button>
        <Button variant="primary" disabled={scanning} onClick={addFolder}>
          Add a folder
        </Button>
      </ScreenHeader>

      <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-6 pb-6">
        <section aria-labelledby="roots-heading">
          <h2 id="roots-heading" className="section-title mb-3">
            Folders being searched
          </h2>
          <ul className="card divide-y divide-line">
          {roots.map((root) => (
            <li key={root.id} className="flex items-center gap-4 px-4 py-3">
              <span className="min-w-0 flex-1">
                <span className="selectable path">{root.path}</span>
              </span>
              <Button
                aria-label={`Remove ${root.path} from scan folders`}
                disabled={scanning}
                onClick={() => removeFolder(root.id)}
              >
                Remove
              </Button>
            </li>
          ))}
          </ul>
          <p className="mt-2 max-w-prose text-xs text-muted">
            Engine installs, templates and caches are skipped while scanning. Removing a folder
            stops future scans of it. Projects already found stay in the library.
          </p>
        </section>
        {extras(false)}
      </div>
    </div>
  );
}
