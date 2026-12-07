import { create } from "zustand";

export type View = "overview" | "projects" | "create" | "engines" | "config" | "folders";

interface NavState {
  view: View;
  /** A project another screen wants shown when Projects opens. */
  focusProjectId: number | null;
  go: (view: View) => void;
  showProject: (id: number) => void;
  clearFocus: () => void;
}

export const useNav = create<NavState>((set) => ({
  view: "overview",
  focusProjectId: null,
  go: (view) => set({ view }),
  showProject: (id) => set({ view: "projects", focusProjectId: id }),
  clearFocus: () => set({ focusProjectId: null }),
}));
