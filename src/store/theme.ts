import { create } from "zustand";

export type Theme = "dark" | "light";

const KEY = "uemanager.theme";

function initial(): Theme {
  try {
    const saved = localStorage.getItem(KEY);
    if (saved === "dark" || saved === "light") return saved;
  } catch {
    // Storage can be unavailable, so the default applies.
  }
  // Light is the designed default. A saved choice always wins.
  return "light";
}

function apply(theme: Theme) {
  document.documentElement.dataset.theme = theme;
}

interface ThemeState {
  theme: Theme;
  set: (theme: Theme) => void;
}

export const useTheme = create<ThemeState>((set) => {
  const theme = initial();
  apply(theme);
  return {
    theme,
    set: (next) => {
      apply(next);
      try {
        localStorage.setItem(KEY, next);
      } catch {
        // The choice still applies for this session.
      }
      set({ theme: next });
    },
  };
});
