import type { FilePlan } from "../../lib/types";

const MARK = { added: "+", removed: "-", context: " ", gap: "" } as const;
const TONE = {
  added: "bg-accent/10 text-text",
  removed: "bg-danger/10 text-text",
  context: "text-muted",
  gap: "text-muted",
} as const;

export function DiffView({ file }: { file: FilePlan }) {
  return (
    <section aria-label={`Changes to ${file.file}`} className="border border-line">
      <h4 className="flex items-baseline gap-2 border-b border-line bg-surface px-3 py-1.5">
        <span className="font-mono text-xs font-semibold">{file.file}</span>
        {file.creates && <span className="text-xs text-warn">Will be created</span>}
      </h4>
      <pre className="selectable overflow-x-auto py-1 font-mono text-xs leading-5">
        {file.diff.map((line, index) => (
          <div
            key={index}
            className={`flex whitespace-pre px-3 ${TONE[line.kind]}`}
          >
            {line.kind === "gap" ? (
              <span className="text-muted">...</span>
            ) : (
              <>
                <span aria-hidden className="w-4 shrink-0 select-none">
                  {MARK[line.kind]}
                </span>
                <span className="sr-only">
                  {line.kind === "added" ? "Added: " : line.kind === "removed" ? "Removed: " : ""}
                </span>
                <span>{line.text}</span>
              </>
            )}
          </div>
        ))}
      </pre>
    </section>
  );
}
