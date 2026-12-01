import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { useLibrary } from "../../store/library";

export function FoldersView() {
  const { roots, scanning, scan, addFolder, removeFolder } = useLibrary();

  if (roots.length === 0) {
    return (
      <EmptyState title="No scan folders">
        <p className="max-w-md text-muted">
          Only the folders you add here are searched. A whole drive works too, but takes longer.
        </p>
        <Button variant="primary" disabled={scanning} onClick={addFolder}>
          Add a folder to scan
        </Button>
      </EmptyState>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex flex-wrap items-center gap-3 border-b border-line px-6 py-3">
        <h1 className="flex-1 text-base font-semibold">Scan folders</h1>
        <Button disabled={scanning} onClick={scan}>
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
        <p className="px-6 py-3 text-xs text-muted">
          Removing a folder stops future scans of it. Projects already found stay in the library.
        </p>
      </div>
    </div>
  );
}
