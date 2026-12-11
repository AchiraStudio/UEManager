import { Button } from "../../components/Button";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";

/** What can be done to several projects at once. It stays above the list while any are selected. */
export function SelectionBar({
  picks,
  total,
  onAll,
  onClear,
}: {
  picks: Project[];
  /** How many projects the list is showing. */
  total: number;
  onAll: () => void;
  onClear: () => void;
}) {
  const { projects, measuringId, measureSize, cancelMeasure, remove } = useLibrary();
  const measurable = picks.filter((p) => p.status !== "missing").map((p) => p.id);
  const counting = projects.find((p) => p.id === measuringId);

  return (
    <div
      role="group"
      aria-label="Selected projects"
      className="sticky -top-2 z-10 -mx-2 -mt-2 mb-2 flex flex-wrap items-center gap-2 border-b border-line bg-panel px-4 py-2"
    >
      <p className="mr-auto font-semibold" aria-live="polite">
        {picks.length} of {total} selected
      </p>
      {picks.length < total && (
        <Button small onClick={onAll}>
          Select all
        </Button>
      )}
      {measuringId !== null ? (
        <Button small onClick={cancelMeasure}>
          Stop counting
        </Button>
      ) : (
        <Button small disabled={measurable.length === 0} onClick={() => measureSize(...measurable)}>
          Calculate size
        </Button>
      )}
      <Button small onClick={() => void remove(...picks.map((p) => p.id)).then(onClear)}>
        Remove from library
      </Button>
      <Button small variant="quiet" onClick={onClear}>
        Clear
      </Button>
      <p className="w-full text-xs text-muted" aria-live="polite">
        {counting
          ? `Counting the size of ${counting.name}`
          : "Removing keeps the files on disk. A later scan lists them again."}
      </p>
    </div>
  );
}
