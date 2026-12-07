import { useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { plural } from "../../lib/format";
import { useLibrary } from "../../store/library";
import { ProjectDetail } from "./ProjectDetail";
import { ProjectList } from "./ProjectList";

export function ProjectsView() {
  const { projects, roots, scanning, scan, addFolder, launch } = useLibrary();
  const [query, setQuery] = useState("");
  const [selectedId, setSelectedId] = useState<number | null>(null);

  const needle = query.trim().toLowerCase();
  const visible = projects.filter((p) =>
    `${p.name} ${p.path} ${p.engineAssociation}`.toLowerCase().includes(needle),
  );
  const selected = visible.find((p) => p.id === selectedId);
  const shown = selected ?? visible[0];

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
    <div className="flex min-h-0 flex-1">
      <section className={`min-w-0 flex-1 flex-col ${selected ? "hidden lg:flex" : "flex"}`}>
        <div className="flex items-center gap-3 border-b border-line px-6 py-3">
          <h1 className="shrink-0 text-base font-semibold">{plural(projects.length, "project")}</h1>
          <input
            type="search"
            aria-label="Filter projects by name, path or engine"
            placeholder="Filter by name, path or engine"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            className="h-9 min-w-0 flex-1 rounded-md border border-line bg-surface px-3 placeholder:text-muted"
          />
          <Button disabled={scanning || roots.length === 0} onClick={() => scan()}>
            Rescan
          </Button>
        </div>

        <div className="min-h-0 flex-1 overflow-y-auto">
          {visible.length > 0 ? (
            <ProjectList
              projects={visible}
              selectedId={selected?.id ?? null}
              shownId={shown?.id ?? null}
              onSelect={setSelectedId}
              onLaunch={launch}
            />
          ) : (
            <EmptyState title="No matching projects">
              <p className="break-all text-muted">Nothing matches "{query}".</p>
              <Button onClick={() => setQuery("")}>Clear filter</Button>
            </EmptyState>
          )}
        </div>
      </section>

      {shown && (
        <section
          aria-label="Project details"
          className={`min-w-0 overflow-y-auto border-line bg-surface lg:block lg:w-96 lg:flex-none lg:border-l ${
            selected ? "block flex-1" : "hidden"
          }`}
        >
          <ProjectDetail project={shown} onBack={() => setSelectedId(null)} />
        </section>
      )}
    </div>
  );
}
