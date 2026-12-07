import { create } from "zustand";
import * as api from "../lib/api";
import type { Project, ScanProgress, ScanRoot, ScanSummary } from "../lib/types";

interface LibraryState {
  projects: Project[];
  roots: ScanRoot[];
  /** "loading" only until the first read of the index finishes. */
  phase: "loading" | "ready" | "failed";
  error: string | null;
  notice: string | null;
  scanning: boolean;
  progress: ScanProgress | null;
  summary: ScanSummary | null;
  launchingId: number | null;

  load: () => Promise<void>;
  addFolder: () => Promise<void>;
  removeFolder: (id: number) => Promise<void>;
  scan: () => Promise<void>;
  cancelScan: () => Promise<void>;
  setProgress: (progress: ScanProgress) => void;
  launch: (project: Project) => Promise<void>;
  reveal: (id: number) => Promise<void>;
  remove: (id: number) => Promise<void>;
  /** Re-reads the saved index, for changes made outside this store. */
  reload: () => Promise<void>;
  report: (error: string) => void;
  announce: (notice: string) => void;
  dismissError: () => void;
  dismissSummary: () => void;
}

export const useLibrary = create<LibraryState>((set, get) => {
  const refresh = async () => {
    const [projects, roots] = await Promise.all([api.listProjects(), api.listScanRoots()]);
    set({ projects, roots });
  };

  /** Runs a user action and surfaces its failure in the error banner. */
  const attempt = async (action: () => Promise<void>) => {
    set({ error: null });
    try {
      await action();
    } catch (error) {
      set({ error: String(error) });
    }
  };

  return {
    projects: [],
    roots: [],
    phase: "loading",
    error: null,
    notice: null,
    scanning: false,
    progress: null,
    summary: null,
    launchingId: null,

    load: async () => {
      set({ phase: "loading", error: null });
      try {
        await refresh();
        set({ phase: "ready" });
      } catch (error) {
        set({ phase: "failed", error: String(error) });
      }
    },

    addFolder: () =>
      attempt(async () => {
        const path = await api.pickFolder();
        if (!path) return;
        await api.addScanRoot(path);
        await refresh();
        await get().scan();
      }),

    removeFolder: (id) =>
      attempt(async () => {
        await api.removeScanRoot(id);
        await refresh();
      }),

    scan: async () => {
      if (get().scanning) return;
      set({ scanning: true, progress: null, summary: null });
      await attempt(async () => {
        const summary = await api.scanProjects();
        await refresh();
        set({ summary });
      });
      set({ scanning: false, progress: null });
    },

    cancelScan: () => attempt(api.cancelScan),

    setProgress: (progress) => set({ progress }),

    launch: async (project) => {
      if (get().launchingId !== null) return;
      set({ launchingId: project.id, notice: null });
      await attempt(async () => {
        await api.launchProject(project.id);
        set({ notice: `Opening ${project.name}. Unreal Editor can take a while to appear.` });
        await refresh();
      });
      // A failed launch usually means the file moved, so re-read the statuses.
      if (get().error) await refresh().catch(() => {});
      set({ launchingId: null });
    },

    reveal: (id) => attempt(() => api.revealProject(id)),

    remove: (id) =>
      attempt(async () => {
        await api.removeProject(id);
        await refresh();
      }),

    reload: () => attempt(refresh),
    report: (error) => set({ error }),
    announce: (notice) => set({ notice }),
    dismissError: () => set({ error: null }),
    dismissSummary: () => set({ summary: null, notice: null }),
  };
});
