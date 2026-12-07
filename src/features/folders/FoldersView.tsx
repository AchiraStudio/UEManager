import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import * as api from "../../lib/api";
import { stepTint } from "../../lib/spectrum";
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
    <div className={nested ? "mt-2" : "card mx-5 mb-4 p-6"}>
      <h2 className="text-base font-semibold">Find more</h2>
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

      <div className="min-h-0 flex-1 overflow-y-auto">
        <ul className="flex flex-col gap-2.5 px-5 pb-4">
          {roots.map((root, index) => (
            <li
              key={root.id}
              style={{ "--i": index } as React.CSSProperties}
              className="rise card flex items-center gap-4 p-3"
            >
              <span
                aria-hidden="true"
                style={{ background: stepTint((root.path.toUpperCase().charCodeAt(0) || 0) + 3) }}
                className="stamp stamp-spectrum"
              >
                {/^[a-z]:/i.test(root.path) ? root.path.slice(0, 2).toUpperCase() : "/"}
              </span>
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
        {extras(false)}
        <p className="px-6 pb-5 text-xs text-muted">
          Engine installs, templates and caches are skipped while scanning. Removing a folder stops future scans of it. Projects already found stay in the library.
        </p>
      </div>
    </div>
  );
}
