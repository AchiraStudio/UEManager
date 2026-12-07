import { Button } from "../../components/Button";
import { plural } from "../../lib/format";
import { useConfig } from "../../store/config";
import { DiffView } from "./DiffView";
import { readable } from "./values";

/** Shows exactly what will be written, and where the backup goes, before anything changes. */
export function ReviewPanel() {
  const { plan, planError, busy, overview, closeReview, apply } = useConfig();
  const byId = new Map(overview?.settings.map((s) => [s.id, s]));
  const real = plan?.changes.filter((c) => !c.unchanged) ?? [];
  const same = plan?.changes.filter((c) => c.unchanged) ?? [];

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex flex-wrap items-center gap-3 border-b border-line px-6 py-3">
        <h2 className="flex-1 text-base font-semibold">Review before applying</h2>
        <Button onClick={closeReview}>Back to settings</Button>
        <Button
          variant="primary"
          disabled={busy || !plan || real.length === 0}
          onClick={apply}
        >
          Back up and apply
        </Button>
      </div>

      <div className="min-h-0 flex-1 space-y-5 overflow-y-auto px-6 py-4">
        {planError && (
          <p role="alert" className="text-danger">
            {planError}
          </p>
        )}
        {!plan && !planError && (
          <p role="status" className="text-muted">
            Preparing the preview.
          </p>
        )}

        {plan && (
          <>
            <p className="max-w-prose text-muted">
              {real.length === 0
                ? "Every chosen value is already in the files, so there is nothing to write."
                : `${plural(real.length, "setting")} will change in ${plural(plan.files.length, "file")}. The files are copied to a backup first, comments and other keys stay as they are, and the backup can be restored from this screen.`}
            </p>

            {plan.notes.length > 0 && (
              <ul className="space-y-1">
                {plan.notes.map((note) => (
                  <li key={note} className="text-warn">
                    {note}
                  </li>
                ))}
              </ul>
            )}

            <table className="w-full max-w-4xl text-left">
              <caption className="sr-only">Settings that will change</caption>
              <thead className="text-muted">
                <tr>
                  <th className="py-1 pr-4 font-normal">Setting</th>
                  <th className="py-1 pr-4 font-normal">Now</th>
                  <th className="py-1 font-normal">After</th>
                </tr>
              </thead>
              <tbody>
                {real.map((change) => {
                  const setting = byId.get(change.id);
                  return (
                    <tr key={change.id} className="border-t border-line align-top">
                      <td className="py-1.5 pr-4">{change.label}</td>
                      <td className="py-1.5 pr-4 text-muted">
                        {setting ? readable(setting, change.before) : (change.before ?? "Not set")}
                      </td>
                      <td className="py-1.5 font-semibold">
                        {setting ? readable(setting, change.after) : change.after}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>

            {same.length > 0 && (
              <p className="text-muted">
                Already set, left alone: {same.map((c) => c.label).join(", ")}.
              </p>
            )}

            <div className="space-y-3">
              {plan.files.map((file) => (
                <DiffView key={file.file} file={file} />
              ))}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
