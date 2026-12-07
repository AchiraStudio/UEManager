import { create } from "zustand";
import * as api from "../lib/api";
import type { Engine, SizeProgress, Toolchain } from "../lib/types";
import { useLibrary } from "./library";

interface EnginesState {
  engines: Engine[];
  /** Project id to the id of the engine it resolves to, or null when none matches. */
  projectEngines: Record<number, number | null>;
  loaded: boolean;
  refreshing: boolean;
  measuringId: number | null;
  measureProgress: SizeProgress | null;
  toolchain: Toolchain | null;
  toolchainChecked: boolean;

  /** Finds engines from the registry and install manifest, then matches projects to them. */
  refresh: () => Promise<void>;
  loadProjectEngines: () => Promise<void>;
  addEngine: () => Promise<void>;
  removeEngine: (id: number) => Promise<void>;
  reveal: (id: number) => Promise<void>;
  measure: (id: number) => Promise<void>;
  cancelMeasure: () => Promise<void>;
  setMeasureProgress: (progress: SizeProgress) => void;
  openWith: (projectId: number, engine: Engine, projectName: string) => Promise<void>;
  checkToolchain: () => Promise<void>;
}

export const useEngines = create<EnginesState>((set, get) => {
  const report = (error: unknown) => useLibrary.getState().report(String(error));

  /** Runs an action and shows its failure in the shared error banner. */
  const attempt = async (action: () => Promise<void>) => {
    try {
      await action();
    } catch (error) {
      report(error);
    }
  };

  return {
    engines: [],
    projectEngines: {},
    loaded: false,
    refreshing: false,
    measuringId: null,
    measureProgress: null,
    toolchain: null,
    toolchainChecked: false,

    refresh: async () => {
      if (get().refreshing) return;
      set({ refreshing: true });
      await attempt(async () => {
        set({ engines: await api.refreshEngines(), loaded: true });
        await get().loadProjectEngines();
      });
      set({ refreshing: false });
    },

    loadProjectEngines: () =>
      attempt(async () => {
        const matches = await api.projectEngines();
        set({ projectEngines: Object.fromEntries(matches.map((m) => [m.projectId, m.engineId])) });
      }),

    addEngine: () =>
      attempt(async () => {
        const path = await api.pickEngineFolder();
        if (!path) return;
        set({ engines: await api.addEngine(path) });
        await get().loadProjectEngines();
      }),

    removeEngine: (id) =>
      attempt(async () => {
        set({ engines: await api.removeEngine(id) });
        await get().loadProjectEngines();
      }),

    reveal: (id) => attempt(() => api.revealEngine(id)),

    measure: async (id) => {
      if (get().measuringId !== null) return;
      set({ measuringId: id, measureProgress: null });
      await attempt(async () => {
        set({ engines: await api.measureEngine(id) });
      });
      set({ measuringId: null, measureProgress: null });
    },

    cancelMeasure: () => attempt(api.cancelMeasure),

    setMeasureProgress: (measureProgress) => set({ measureProgress }),

    openWith: (projectId, engine, projectName) =>
      attempt(async () => {
        await api.launchProjectWithEngine(projectId, engine.id);
        useLibrary
          .getState()
          .announce(
            `Opening ${projectName} with Unreal Engine ${engine.version ?? engine.path}. Unreal Editor can take a while to appear.`,
          );
        await useLibrary.getState().reload();
      }),

    checkToolchain: () =>
      attempt(async () => {
        set({ toolchain: await api.detectToolchain(), toolchainChecked: true });
      }),
  };
});
