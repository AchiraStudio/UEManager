import { create } from "zustand";

export type View = "overview" | "projects" | "create" | "engines" | "config" | "folders";

interface NavState {
  view: View;
  /** Screens visited before this one, newest last, and the ones stepped back from. */
  past: View[];
  future: View[];
  /** A project another screen wants shown when Projects opens. */
  focusProjectId: number | null;
  go: (view: View) => void;
  back: () => void;
  forward: () => void;
  showProject: (id: number) => void;
  clearFocus: () => void;
}

const visit = (state: NavState, view: View) =>
  view === state.view ? {} : { view, past: [...state.past, state.view].slice(-30), future: [] };

export const useNav = create<NavState>((set) => ({
  view: "overview",
  past: [],
  future: [],
  focusProjectId: null,
  go: (view) => set((state) => visit(state, view)),
  back: () =>
    set((state) => {
      const view = state.past[state.past.length - 1];
      if (!view) return {};
      return { view, past: state.past.slice(0, -1), future: [state.view, ...state.future] };
    }),
  forward: () =>
    set((state) => {
      const [view, ...future] = state.future;
      if (!view) return {};
      return { view, future, past: [...state.past, state.view] };
    }),
  showProject: (id) => set((state) => ({ ...visit(state, "projects"), focusProjectId: id })),
  clearFocus: () => set({ focusProjectId: null }),
}));
