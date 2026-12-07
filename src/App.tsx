import { useEffect, useState } from "react";
import { Banners } from "./components/Banners";
import { Button } from "./components/Button";
import { EmptyState } from "./components/EmptyState";
import { Sidebar, type View } from "./components/Sidebar";
import { CreateView } from "./features/create/CreateView";
import { EnginesView } from "./features/engines/EnginesView";
import { FoldersView } from "./features/folders/FoldersView";
import { ProjectsView } from "./features/projects/ProjectsView";
import { onCreateProgress, onScanProgress, onSizeProgress } from "./lib/api";
import { useCreator } from "./store/creator";
import { useEngines } from "./store/engines";
import { useLibrary } from "./store/library";

export default function App() {
  const [view, setView] = useState<View>("projects");
  const { phase, projects, load, setProgress } = useLibrary();
  const { refresh: refreshEngines, loadProjectEngines, setMeasureProgress } = useEngines();
  const setCreateProgress = useCreator((state) => state.setProgress);

  // Startup reads the saved index. Disks are only walked when a scan is requested.
  useEffect(() => {
    void load();
  }, [load]);

  // Engines come from the registry and install manifest, which is cheap to read.
  useEffect(() => {
    void refreshEngines();
  }, [refreshEngines]);

  // A scan or removal can change which engine a project resolves to.
  useEffect(() => {
    void loadProjectEngines();
  }, [projects, loadProjectEngines]);

  useEffect(() => {
    const unlisten = onSizeProgress(setMeasureProgress);
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [setMeasureProgress]);

  useEffect(() => {
    const unlisten = onCreateProgress(setCreateProgress);
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [setCreateProgress]);

  useEffect(() => {
    const unlisten = onScanProgress(setProgress);
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [setProgress]);

  return (
    <div className="flex h-full">
      <Sidebar view={view} onSelect={setView} />
      <main className="flex min-w-0 flex-1 flex-col">
        <Banners />
        {phase === "loading" && (
          <EmptyState title="Reading your library">
            <p role="status" className="text-muted">
              Loading the saved project index.
            </p>
          </EmptyState>
        )}
        {phase === "failed" && (
          <EmptyState title="The library could not be loaded">
            <Button variant="primary" onClick={load}>
              Try again
            </Button>
          </EmptyState>
        )}
        {phase === "ready" && view === "projects" && <ProjectsView />}
        {phase === "ready" && view === "create" && <CreateView />}
        {phase === "ready" && view === "engines" && <EnginesView />}
        {phase === "ready" && view === "folders" && <FoldersView />}
      </main>
    </div>
  );
}
