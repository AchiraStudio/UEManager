import { create } from "zustand";
import * as api from "../lib/api";
import type { CreateProgress, CreateRequest, CreateResult } from "../lib/types";
import { useLibrary } from "./library";

export interface Finished extends CreateResult {
  kind: "project" | "template";
  name: string;
  engineId: number | null;
}

interface CreatorState {
  creating: boolean;
  progress: CreateProgress | null;
  /** The last finished creation or template save, kept until it is dismissed. */
  result: Finished | null;
  /** Bumped when saved templates change, so a template list knows to read again. */
  templatesVersion: number;

  create: (request: CreateRequest, openAfter: boolean) => Promise<void>;
  saveTemplate: (projectId: number, name: string, displayName: string, description: string) => Promise<void>;
  deleteTemplate: (folder: string) => Promise<void>;
  cancel: () => Promise<void>;
  setProgress: (progress: CreateProgress) => void;
  open: () => Promise<void>;
  dismissResult: () => void;
}

export const useCreator = create<CreatorState>((set, get) => {
  const report = (error: unknown) => useLibrary.getState().report(String(error));

  /** Runs one long operation at a time, with progress, and shows its failure in the banner. */
  const run = async (work: () => Promise<Finished>) => {
    if (get().creating) return;
    set({ creating: true, progress: null, result: null });
    try {
      const result = await work();
      set({ result });
      if (!result.cancelled && result.kind === "template") {
        set({ templatesVersion: get().templatesVersion + 1 });
      }
    } catch (error) {
      report(error);
    }
    set({ creating: false, progress: null });
  };

  return {
    creating: false,
    progress: null,
    result: null,
    templatesVersion: 0,

    create: async (request, openAfter) => {
      await run(async () => ({
        ...(await api.createProject(request)),
        kind: "project",
        name: request.name,
        engineId: request.engineId,
      }));
      const { result } = get();
      if (result && !result.cancelled && result.kind === "project") {
        await useLibrary.getState().reload();
        if (openAfter) await get().open();
      }
    },

    saveTemplate: (projectId, name, displayName, description) =>
      run(async () => ({
        ...(await api.saveProjectAsTemplate(projectId, displayName, description)),
        kind: "template",
        name: displayName || name,
        engineId: null,
      })),

    deleteTemplate: async (folder) => {
      try {
        await api.deleteCustomTemplate(folder);
        set({ templatesVersion: get().templatesVersion + 1 });
      } catch (error) {
        report(error);
      }
    },

    cancel: async () => {
      try {
        await api.cancelCreate();
      } catch (error) {
        report(error);
      }
    },

    setProgress: (progress) => set({ progress }),

    /** Opens the project that was just made with the engine it was made for. */
    open: async () => {
      const { result } = get();
      if (!result || result.projectId === null || result.engineId === null) return;
      try {
        await api.launchProjectWithEngine(result.projectId, result.engineId);
        useLibrary
          .getState()
          .announce(`Opening ${result.name}. Unreal Editor can take a while to appear.`);
        await useLibrary.getState().reload();
      } catch (error) {
        report(error);
      }
    },

    dismissResult: () => set({ result: null }),
  };
});
