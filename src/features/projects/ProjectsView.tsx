import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { Icon } from "../../components/icons";
import { ScreenHeader } from "../../components/ScreenHeader";
import { plural } from "../../lib/format";
import type { Project } from "../../lib/types";
import { useLibrary } from "../../store/library";
import { useNav } from "../../store/nav";
import { ProjectDetail } from "./ProjectDetail";
import { ProjectList } from "./ProjectList";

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
          <label className="relative min-w-40 max-w-xs flex-1">
            <Icon name="search" className="pointer-events-none absolute top-2.5 left-3 size-4 text-muted" />
            <input
              type="search"
              aria-label="Filter projects by name, path or engine"
              placeholder="Search name, path or engine"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              className="field !pl-9"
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
          {visible.length > 0 ? (
            <ProjectList
              projects={visible}
              selectedId={selected?.id ?? null}
              shownId={shown?.id ?? null}
              onSelect={setSelectedId}
            />
          ) : (
            <EmptyState title="No matching projects">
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
