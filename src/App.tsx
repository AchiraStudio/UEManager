import { useEffect, useState } from "react";
import { Banners } from "./components/Banners";
import { Button } from "./components/Button";
import { EmptyState } from "./components/EmptyState";
import { Sidebar, type View } from "./components/Sidebar";
import { FoldersView } from "./features/folders/FoldersView";
import { ProjectsView } from "./features/projects/ProjectsView";
import { onScanProgress } from "./lib/api";
import { useLibrary } from "./store/library";

export default function App() {
  const [view, setView] = useState<View>("projects");
  const { phase, load, setProgress } = useLibrary();

  // Startup reads the saved index. Disks are only walked when a scan is requested.
  useEffect(() => {
    void load();
  }, [load]);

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
        {phase === "ready" && (view === "projects" ? <ProjectsView /> : <FoldersView />)}
      </main>
    </div>
  );
}
