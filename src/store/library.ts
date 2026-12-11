import { create } from "zustand";
import * as api from "../lib/api";
import type {
  Project,
  ProjectSizeProgress,
  ScanProgress,
  ScanRoot,
  ScanSummary,
} from "../lib/types";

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
  /** Groups of project ids that came from one project. */
  copies: number[][];
  /** When the last scan finished, in milliseconds. Zero before any scan. */
  lastScanAt: number;
  /** The project whose size is being counted, with the running total. */
  measuringId: number | null;
  sizeProgress: ProjectSizeProgress | null;

  load: () => Promise<void>;
  addFolder: () => Promise<void>;
  removeFolder: (id: number) => Promise<void>;
  /** `quiet` is for automatic scans: the summary shows only when something new was found. */
  scan: (quiet?: boolean) => Promise<void>;
  cancelScan: () => Promise<void>;
  /** Counts one project after another. Stop ends the whole run. */
  measureSize: (...ids: number[]) => Promise<void>;
  cancelMeasure: () => Promise<void>;
  setSizeProgress: (progress: ProjectSizeProgress) => void;
  addDrive: (root: string) => Promise<void>;
  importRecent: () => Promise<void>;
  setProgress: (progress: ScanProgress) => void;
  launch: (project: Project) => Promise<void>;
  reveal: (id: number) => Promise<void>;
  remove: (...ids: number[]) => Promise<void>;
  /** Re-reads the saved index, for changes made outside this store. */
  reload: () => Promise<void>;
  report: (error: string) => void;
  announce: (notice: string) => void;
  dismissError: () => void;
  dismissSummary: () => void;
}

export const useLibrary = create<LibraryState>((set, get) => {
  let stopCounting = false;

  const refresh = async () => {
    const [projects, roots] = await Promise.all([api.listProjects(), api.listScanRoots()]);
    set({ projects, roots });
    // Copies are found from each project's files, so a failure only hides that hint.
    api.findCopies().then((copies) => set({ copies })).catch(() => {});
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
    copies: [],
    lastScanAt: 0,
    measuringId: null,
    sizeProgress: null,

    load: async () => {
      set({ phase: "loading", error: null });
      try {
        await refresh();
        set({ phase: "ready" });
        // The saved index is shown at once. Looking for changes follows in the background.
        if (get().roots.length > 0) void get().scan(true);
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

    scan: async (quiet = false) => {
      if (get().scanning) return;
      set({ scanning: true, progress: null, ...(quiet ? {} : { summary: null }) });
      await attempt(async () => {
        const summary = await api.scanProjects();
        await refresh();
        if (!quiet || summary.added > 0) set({ summary });
      });
      set({ scanning: false, progress: null, lastScanAt: Date.now() });
    },

    cancelScan: () => attempt(api.cancelScan),

    setProgress: (progress) => set({ progress }),

    measureSize: async (...ids) => {
      if (get().measuringId !== null) return;
      stopCounting = false;
      await attempt(async () => {
        for (const id of ids) {
          if (stopCounting) break;
          set({ measuringId: id, sizeProgress: null });
          set({ projects: await api.measureProject(id) });
        }
      });
      set({ measuringId: null, sizeProgress: null });
    },

    cancelMeasure: () => {
      stopCounting = true;
      return attempt(() => api.cancelMeasure());
    },

    setSizeProgress: (sizeProgress) => set({ sizeProgress }),

    addDrive: (root) =>
      attempt(async () => {
        await api.addScanRoot(root);
        await refresh();
        await get().scan();
      }),

    importRecent: () =>
      attempt(async () => {
        const summary = await api.importRecentProjects();
        await refresh();
        set({
          notice:
            summary.found === 0
              ? "Unreal Editor has no recently opened projects on this machine."
              : summary.added === 0
                ? `Unreal Editor remembers ${summary.found} projects, and all of them are already in the library.`
                : `Added ${summary.added} of the ${summary.found} projects Unreal Editor remembers.`,
        });
      }),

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

    remove: (...ids) =>
      attempt(async () => {
        try {
          for (const id of ids) await api.removeProject(id);
        } finally {
          await refresh();
        }
      }),

    reload: () => attempt(refresh),
    report: (error) => set({ error }),
    announce: (notice) => set({ notice }),
    dismissError: () => set({ error: null }),
    dismissSummary: () => set({ summary: null, notice: null }),
  };
});
