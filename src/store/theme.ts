import { create } from "zustand";

export type Theme = "dark" | "light";

// A new key, so a choice made under the old light design does not hide the new default.
const KEY = "uemanager.theme.v2";

function initial(): Theme {
  try {
    const saved = localStorage.getItem(KEY);
    if (saved === "dark" || saved === "light") return saved;
  } catch {
    // Storage can be unavailable, so the default applies.
  }
  // Dark is the designed default. A saved choice always wins.
  return "dark";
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
