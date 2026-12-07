import { useCallback, useEffect, useState } from "react";
import { Button } from "../../components/Button";
import * as api from "../../lib/api";
import type { AssociationBackup, AssociationPreview, Engine, Project } from "../../lib/types";
import { useLibrary } from "../../store/library";
import { DiffView } from "../config/DiffView";

const when = (millis: number) =>
  new Date(millis).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });

type Pending =
  | { kind: "apply"; preview: AssociationPreview }
  | { kind: "restore"; backupId: string; preview: AssociationPreview };

/**
 * Points a project's descriptor at an installed engine. The change is shown as a diff first,
 * the descriptor is copied before it is written, and any copy can be put back.
 */
export function AssociationRepair({ project, engine }: { project: Project; engine: Engine }) {
  const { reload, report } = useLibrary();
  const [pending, setPending] = useState<Pending | null>(null);
  const [backups, setBackups] = useState<AssociationBackup[]>([]);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<string | null>(null);

  const loadBackups = useCallback(() => {
    api.listAssociationBackups(project.id).then(setBackups).catch(() => setBackups([]));
  }, [project.id]);

  useEffect(() => {
    setPending(null);
    setDone(null);
    loadBackups();
  }, [project.id, engine.id, loadBackups]);

  const run = async (work: () => Promise<void>) => {
    if (busy) return;
    setBusy(true);
    try {
      await work();
    } catch (error) {
      report(String(error));
    }
    setBusy(false);
  };

  const preview = () =>
    run(async () => {
      setDone(null);
      setPending({ kind: "apply", preview: await api.previewAssociation(project.id, engine.id) });
    });

  const confirm = () =>
    run(async () => {
      if (!pending) return;
      if (pending.kind === "apply") await api.applyAssociation(project.id, engine.id);
      else await api.restoreAssociation(project.id, pending.backupId);
      setPending(null);
      setDone("Done. The project file was copied first, and the copy is listed below.");
      await reload();
      loadBackups();
    });

  const previewRestore = (backupId: string) =>
    run(async () => {
      setDone(null);
      setPending({
        kind: "restore",
        backupId,
        preview: await api.previewAssociationRestore(project.id, backupId),
      });
    });

  const file = { file: `${project.name}.uproject`, creates: false, diff: pending?.preview.diff ?? [] };

  return (
    <div className="mt-2 flex flex-col gap-2 border-t border-line pt-3">
      <p className="font-semibold">Repair the engine association</p>
      <p className="text-muted">
        Rewrites one line of {project.name}.uproject so it names Unreal Engine{" "}
        {engine.version ?? "this engine"}. You see the change first, and the file is copied before
        it is written.
      </p>
      {!pending && (
        <Button className="self-start" disabled={busy} onClick={preview}>
          Preview the change
        </Button>
      )}
      {done && (
        <p role="status" className="text-accent">
          {done}
        </p>
      )}

      {pending && (
        <div className="flex flex-col gap-2">
          {pending.preview.diff.length === 0 ? (
            <p className="text-muted">The file already matches, so nothing would change.</p>
          ) : (
            <DiffView file={file} />
          )}
          <div className="flex gap-2">
            <Button
              variant="primary"
              disabled={busy || pending.preview.diff.length === 0}
              onClick={confirm}
            >
              {pending.kind === "apply" ? "Back up and apply" : "Restore this copy"}
            </Button>
            <Button variant="quiet" onClick={() => setPending(null)}>
              Cancel
            </Button>
          </div>
        </div>
      )}

      {backups.length > 0 && (
        <ul className="divide-y divide-line border-y border-line">
          {backups.map((backup) => (
            <li key={backup.id} className="flex items-center gap-3 py-2">
              <span className="min-w-0 flex-1">
                {when(backup.createdAt)}
                <span className="text-muted">
                  , named {backup.association ? backup.association : "no engine"}
                </span>
              </span>
              <Button variant="quiet" disabled={busy} onClick={() => previewRestore(backup.id)}>
                Preview restore
              </Button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
