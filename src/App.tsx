import { useEffect } from "react";
import { Banners } from "./components/Banners";
import { Button } from "./components/Button";
import { EmptyState } from "./components/EmptyState";
import { TopBar } from "./components/TopBar";
import { SidePanel } from "./components/SidePanel";
import { SubTabs } from "./components/SubTabs";
import { StatusStrip } from "./components/StatusStrip";
import { ConfigView } from "./features/config/ConfigView";
import { CreateView } from "./features/create/CreateView";
import { EnginesView } from "./features/engines/EnginesView";
import { FoldersView } from "./features/folders/FoldersView";
import { OverviewView } from "./features/overview/OverviewView";
import { ProjectsView } from "./features/projects/ProjectsView";
import {
  onCloseRequested,
  onCreateProgress,
  onProjectSizeProgress,
  onScanProgress,
  onSizeProgress,
} from "./lib/api";
import { useCreator } from "./store/creator";
import { useEngines } from "./store/engines";
import { useLibrary } from "./store/library";
import { useNav } from "./store/nav";
import { useUpdates } from "./store/updates";

export default function App() {
  const view = useNav((state) => state.view);
  const { phase, projects, load, setProgress } = useLibrary();
  const { refresh: refreshEngines, loadProjectEngines, setMeasureProgress } = useEngines();
  const { loadVersion, check: checkForUpdate } = useUpdates();
  const setSizeProgress = useLibrary((state) => state.setSizeProgress);
  const setCreateProgress = useCreator((state) => state.setProgress);

  // Startup reads the saved index. Disks are only walked when a scan is requested.
  useEffect(() => {
    void load();
  }, [load]);

  // A quiet look for a new release at startup and every few hours. A new one downloads by itself.
  // Failing offline is not worth a message.
  useEffect(() => {
    void loadVersion();
    void checkForUpdate(true);
    const timer = setInterval(() => void checkForUpdate(true), 4 * 60 * 60 * 1000);
    return () => clearInterval(timer);
  }, [loadVersion, checkForUpdate]);

  // A downloaded update is installed on the way out, so nobody has to stop for it.
  useEffect(() => {
    const unlisten = onCloseRequested(() => useUpdates.getState().install(false));
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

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
    <div className="flex h-full flex-col">
      <TopBar />
      <div className="flex min-h-0 flex-1 gap-3 px-3">
        <main className="panel flex min-w-0 flex-1 flex-col overflow-hidden">
          <SubTabs />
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
          {phase === "ready" && (
            <div key={view} className="enter flex min-h-0 flex-1 flex-col">
              {view === "overview" && <OverviewView />}
              {view === "projects" && <ProjectsView />}
              {view === "create" && <CreateView />}
              {view === "engines" && <EnginesView />}
              {view === "config" && <ConfigView />}
              {view === "folders" && <FoldersView />}
            </div>
          )}
        </main>
        {(view === "overview" || view === "engines") && phase === "ready" && <SidePanel />}
      </div>
      <StatusStrip />
    </div>
  );
}
