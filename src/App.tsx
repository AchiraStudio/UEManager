import { useEffect, useState } from "react";
import { Banners } from "./components/Banners";
import { UpdateNotice } from "./components/UpdateNotice";
import { Button } from "./components/Button";
import { EmptyState } from "./components/EmptyState";
import { Sidebar, type View } from "./components/Sidebar";
import { ConfigView } from "./features/config/ConfigView";
import { CreateView } from "./features/create/CreateView";
import { EnginesView } from "./features/engines/EnginesView";
import { FoldersView } from "./features/folders/FoldersView";
import { ProjectsView } from "./features/projects/ProjectsView";
import {
  onCreateProgress,
  onProjectSizeProgress,
  onScanProgress,
  onSizeProgress,
} from "./lib/api";
import { useCreator } from "./store/creator";
import { useEngines } from "./store/engines";
import { useLibrary } from "./store/library";
import { useUpdates } from "./store/updates";

export default function App() {
  const [view, setView] = useState<View>("projects");
  const { phase, projects, load, setProgress } = useLibrary();
  const { refresh: refreshEngines, loadProjectEngines, setMeasureProgress } = useEngines();
  const { loadVersion, check: checkForUpdate } = useUpdates();
  const setSizeProgress = useLibrary((state) => state.setSizeProgress);
  const setCreateProgress = useCreator((state) => state.setProgress);

  // Startup reads the saved index. Disks are only walked when a scan is requested.
  useEffect(() => {
    void load();
  }, [load]);

  // One quiet look for a new release at startup. Failing offline is not worth a message.
  useEffect(() => {
    void loadVersion();
    void checkForUpdate(true);
  }, [loadVersion, checkForUpdate]);

  // A scan is the only way a new project appears, so a window that has been in the background for
  // a while looks again when it comes back. A scan that is already running is never doubled.
  useEffect(() => {
    const STALE_MS = 15 * 60 * 1000;
    const refresh = () => {
      const { roots, scanning, lastScanAt, scan } = useLibrary.getState();
      if (roots.length > 0 && !scanning && Date.now() - lastScanAt > STALE_MS) {
        void scan(true);
      }
    };
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, []);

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
    const unlisten = onProjectSizeProgress(setSizeProgress);
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [setSizeProgress]);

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
        <UpdateNotice />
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
        {phase === "ready" && view === "config" && <ConfigView />}
        {phase === "ready" && view === "folders" && <FoldersView />}
      </main>
    </div>
  );
}
