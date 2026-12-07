import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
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

  const extras = (
    <div className="border-b border-line px-6 py-4">
      <h2 className="font-semibold">Find more</h2>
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
        {extras}
      </EmptyState>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex flex-wrap items-center gap-3 border-b border-line px-6 py-3">
        <h1 className="flex-1 text-base font-semibold">Scan folders</h1>
        <Button disabled={scanning} onClick={() => scan()}>
          Rescan
        </Button>
        <Button variant="primary" disabled={scanning} onClick={addFolder}>
          Add a folder
        </Button>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto">
        <ul className="divide-y divide-line border-b border-line">
          {roots.map((root) => (
            <li key={root.id} className="flex items-center gap-4 px-6 py-3">
              <span className="selectable min-w-0 flex-1 break-all font-mono text-xs">
                {root.path}
              </span>
              <Button
                variant="quiet"
                aria-label={`Remove ${root.path} from scan folders`}
                disabled={scanning}
                onClick={() => removeFolder(root.id)}
              >
                Remove
              </Button>
            </li>
          ))}
        </ul>
        {extras}
        <p className="px-6 py-3 text-xs text-muted">
          Removing a folder stops future scans of it. Projects already found stay in the library.
        </p>
      </div>
    </div>
  );
}
