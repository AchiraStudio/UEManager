import { create } from "zustand";
import * as api from "../lib/api";
import type { CreateProgress, CreateRequest, CreateResult } from "../lib/types";
import { useLibrary } from "./library";

interface CreatorState {
  creating: boolean;
  progress: CreateProgress | null;
  /** The last finished creation, kept until it is dismissed. */
  result: (CreateResult & { name: string; engineId: number }) | null;

  create: (request: CreateRequest, openAfter: boolean) => Promise<void>;
  cancel: () => Promise<void>;
  setProgress: (progress: CreateProgress) => void;
  open: () => Promise<void>;
  dismissResult: () => void;
}

export const useCreator = create<CreatorState>((set, get) => ({
  creating: false,
  progress: null,
  result: null,

  create: async (request, openAfter) => {
    if (get().creating) return;
    set({ creating: true, progress: null, result: null });
    const library = useLibrary.getState();
    try {
      const result = await api.createProject(request);
      set({ result: { ...result, name: request.name, engineId: request.engineId } });
      if (!result.cancelled) {
        await library.reload();
        if (openAfter) await get().open();
      }
    } catch (error) {
      library.report(String(error));
    }
    set({ creating: false, progress: null });
  },

  cancel: async () => {
    try {
      await api.cancelCreate();
    } catch (error) {
      useLibrary.getState().report(String(error));
    }
  },

  setProgress: (progress) => set({ progress }),

  /** Opens the project that was just made with the engine it was made for. */
  open: async () => {
    const { result } = get();
    if (!result || result.projectId === null) return;
    try {
      await api.launchProjectWithEngine(result.projectId, result.engineId);
      useLibrary
        .getState()
        .announce(`Opening ${result.name}. Unreal Editor can take a while to appear.`);
      await useLibrary.getState().reload();
    } catch (error) {
      useLibrary.getState().report(String(error));
    }
  },

  dismissResult: () => set({ result: null }),
}));
