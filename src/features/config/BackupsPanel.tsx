import { useState } from "react";
import { Button } from "../../components/Button";
import { useConfig } from "../../store/config";
import { DiffView } from "./DiffView";

const when = (millis: number) =>
  new Date(millis).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });

export function BackupsPanel() {
  const { backups, restorePreview, busy, previewRestore, closeRestore, restore, deleteBackup } =
    useConfig();
  const [confirming, setConfirming] = useState<string | null>(null);

  return (
    <section aria-labelledby="backups-heading" className="border-t border-line px-6 py-4">
      <h2 id="backups-heading" className="text-base font-semibold">
        Backups
      </h2>
      <p className="mt-1 max-w-prose text-muted">
        Each change and each restore saves the files first. Restoring puts them back exactly as
        they were, and is itself backed up.
      </p>

      {backups.length === 0 ? (
        <p className="mt-3 text-muted">No backups yet. One is made the first time you apply.</p>
      ) : (
        <ul className="mt-3 divide-y divide-line border-y border-line">
          {backups.map((backup) => {
            const open = restorePreview?.backupId === backup.id;
            return (
              <li key={backup.id} className="py-2.5">
                <div className="flex flex-wrap items-start gap-3">
                  <div className="min-w-0 flex-1">
                    <p className="font-semibold">
                      {when(backup.createdAt)}
                      <span className="font-normal text-muted">
                        {backup.reason === "restore" ? ", before a restore" : ", before a change"}
                      </span>
                    </p>
                    {backup.summary.map((line) => (
                      <p key={line} className="text-muted">
                        {line}
                      </p>
                    ))}
                    <p className="selectable font-mono text-xs text-muted">
                      {backup.files.map((f) => f.name).join(", ")}
                    </p>
                  </div>
                  {open ? (
                    <Button onClick={closeRestore}>Close preview</Button>
                  ) : (
                    <Button variant="quiet" disabled={busy} onClick={() => previewRestore(backup.id)}>
                      Preview restore
                    </Button>
                  )}
                  {confirming === backup.id ? (
                    <>
                      <Button
                        disabled={busy}
                        onClick={() => {
                          setConfirming(null);
                          void deleteBackup(backup.id);
                        }}
                      >
                        Delete for good
                      </Button>
                      <Button variant="quiet" onClick={() => setConfirming(null)}>
                        Keep
                      </Button>
                    </>
                  ) : (
                    <Button variant="quiet" disabled={busy} onClick={() => setConfirming(backup.id)}>
                      Delete
                    </Button>
                  )}
                </div>

                {open && restorePreview && (
                  <div className="mt-3 space-y-3">
                    {restorePreview.files.length === 0 ? (
                      <p className="text-muted">The files already match this backup.</p>
                    ) : (
                      <>
                        {restorePreview.files.map((file) => (
                          <DiffView key={file.file} file={file} />
                        ))}
                        <Button variant="primary" disabled={busy} onClick={() => restore(backup.id)}>
                          Restore these files
                        </Button>
                      </>
                    )}
                  </div>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
