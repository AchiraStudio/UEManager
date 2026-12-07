import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import { plural } from "../../lib/format";
import { useLibrary } from "../../store/library";
import { useNav } from "../../store/nav";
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
        <ScreenHeader title="Projects" sub={plural(projects.length, "project") + " in the library"}>
          <input
            type="search"
            aria-label="Filter projects by name, path or engine"
            placeholder="Search by name, path or engine"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            className="field max-w-sm flex-1 rounded-full pl-5"
          />
          <Button disabled={scanning || roots.length === 0} onClick={() => scan()}>
            Rescan
          </Button>
        </ScreenHeader>
      </div>

      <div className="flex min-h-0 flex-1 gap-4 px-5 pb-5">
        <section
          aria-label="Project list"
          className={`card min-w-0 flex-1 flex-col overflow-hidden ${selected ? "hidden lg:flex" : "flex"}`}
        >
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
            className={`card min-w-0 overflow-y-auto lg:block lg:w-[26rem] lg:flex-none ${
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
