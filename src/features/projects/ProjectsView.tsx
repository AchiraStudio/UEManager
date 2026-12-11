import { useEffect, useRef, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import { plural } from "../../lib/format";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";
import { useNav } from "../../store/nav";
import { ProjectDetail } from "./ProjectDetail";
import { ProjectList } from "./ProjectList";
import { SelectionBar } from "./SelectionBar";

type Sort = "library" | "name" | "opened" | "engine";

const SORTS: Record<Exclude<Sort, "library">, (a: Project, b: Project) => number> = {
  name: (a, b) => a.name.localeCompare(b.name),
  opened: (a, b) => (b.lastLaunchedAt ?? 0) - (a.lastLaunchedAt ?? 0),
  engine: (a, b) =>
    b.engineAssociation.localeCompare(a.engineAssociation, undefined, { numeric: true }),
};

export function ProjectsView() {
  const { projects, roots, scanning, scan, addFolder } = useLibrary();
  const [query, setQuery] = useState("");
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [sort, setSort] = useState<Sort>("library");

  const needle = query.trim().toLowerCase();
  const matches = projects.filter((p) =>
    `${p.name} ${p.path} ${p.engineAssociation}`.toLowerCase().includes(needle),
  );
  const visible = sort === "library" ? matches : [...matches].sort(SORTS[sort]);
  const selected = visible.find((p) => p.id === selectedId);
  const shown = selected ?? visible[0];

  const [checked, setChecked] = useState<ReadonlySet<number>>(new Set());
  // Where a Shift click starts from: the last row that was clicked or ticked.
  const anchor = useRef<number | null>(null);
  // Actions only touch what is on screen, so a search never hides something about to be removed.
  const picks = visible.filter((p) => checked.has(p.id));
  const check = (id: number, range: boolean) => {
    const next = new Set(checked);
    const from = visible.findIndex((p) => p.id === (anchor.current ?? shown?.id));
    const to = visible.findIndex((p) => p.id === id);
    if (range && from >= 0) {
      for (const p of visible.slice(Math.min(from, to), Math.max(from, to) + 1)) next.add(p.id);
    } else if (!next.delete(id)) {
      next.add(id);
    }
    anchor.current = id;
    setChecked(next);
  };
  const clearChecked = () => setChecked(new Set());
  useEffect(() => {
    if (checked.size === 0) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && setChecked(new Set());
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [checked]);

  // Another screen can ask for one project to be shown.
  const focusId = useNav((state) => state.focusProjectId);
  const clearFocus = useNav((state) => state.clearFocus);
  useEffect(() => {
    if (focusId !== null) {
      setSelectedId(focusId);
      setQuery("");
      clearFocus();
    }
  }, [focusId, clearFocus]);

  if (projects.length === 0) {
    return roots.length === 0 ? (
      <EmptyState title="No projects yet">
        <p className="max-w-md text-muted">
          Choose a folder that holds Unreal projects. UEManager reads every .uproject under it and
          changes nothing.
        </p>
        <Button variant="primary" disabled={scanning} onClick={addFolder}>
          Add a folder to scan
        </Button>
      </EmptyState>
    ) : (
      <EmptyState title={scanning ? "Looking for projects" : "No .uproject files found"}>
        <p className="max-w-md text-muted">
          {plural(roots.length, "folder")} in the scan list. Add another folder under Scan folders,
          or scan again after creating a project.
        </p>
        <Button variant="primary" disabled={scanning} onClick={() => scan()}>
          Scan again
        </Button>
      </EmptyState>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className={selected ? "hidden lg:block" : ""}>
        <ScreenHeader title="Projects" sub={plural(projects.length, "project")}>
          <label className="flex min-w-48 max-w-sm flex-1 items-center gap-2 text-muted">
            Search
            <input
              type="search"
              placeholder="Name, path or engine"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              className="field text-text"
            />
          </label>
          <label className="flex items-center gap-2 text-muted">
            Sort
            <select value={sort} onChange={(e) => setSort(e.target.value as Sort)} className="field w-auto text-text">
              <option value="library">Library order</option>
              <option value="name">Name</option>
              <option value="opened">Last opened</option>
              <option value="engine">Newest engine</option>
            </select>
          </label>
          <Button disabled={scanning || roots.length === 0} onClick={() => scan()}>
            Rescan
          </Button>
        </ScreenHeader>
      </div>

      <div className="flex min-h-0 flex-1 border-t border-line">
        <section
          aria-label="Project list"
          className={`min-w-0 flex-1 overflow-y-auto p-2 ${selected ? "hidden lg:block" : ""}`}
        >
          {picks.length > 0 && (
            <SelectionBar
              picks={picks}
              total={visible.length}
              onAll={() => setChecked(new Set(visible.map((p) => p.id)))}
              onClear={clearChecked}
            />
          )}
          {visible.length > 0 ? (
            <ProjectList
              projects={visible}
              selectedId={selected?.id ?? null}
              shownId={shown?.id ?? null}
              onSelect={(id) => {
                anchor.current = id;
                setSelectedId(id);
              }}
              checked={checked}
              onCheck={check}
            />
          ) : (
            <EmptyState title="No matching projects" inList>
              <p className="break-all text-muted">Nothing matches "{query}".</p>
              <Button onClick={() => setQuery("")}>Clear filter</Button>
            </EmptyState>
          )}
        </section>

        {shown && (
          <section
            aria-label="Project details"
            className={`min-w-0 overflow-y-auto lg:block lg:w-[24rem] lg:flex-none lg:border-l lg:border-line ${
              selected ? "block flex-1" : "hidden"
            }`}
          >
            <ProjectDetail project={shown} onBack={() => setSelectedId(null)} />
          </section>
        )}
      </div>
    </div>
  );
}
