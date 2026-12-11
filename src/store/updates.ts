import { getVersion } from "@tauri-apps/api/app";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { create } from "zustand";

type Phase = "idle" | "checking" | "current" | "downloading" | "ready" | "failed";

interface UpdatesState {
  version: string | null;
  phase: Phase;
  /** The version being fetched or waiting to be installed. */
  next: string | null;
  error: string | null;

  loadVersion: () => Promise<void>;
  /**
   * Looks for a newer release and downloads it. `quiet` is for the automatic checks, which say
   * nothing unless an update ends up waiting.
   */
  check: (quiet?: boolean) => Promise<void>;
  /** Runs the downloaded installer, which ends the app. Does nothing when none is waiting. */
  install: (restart: boolean) => Promise<void>;
}

// The plugin hands back an object that holds the download, so it lives outside the store.
let downloaded: Update | null = null;

export const useUpdates = create<UpdatesState>((set, get) => ({
  version: null,
  phase: "idle",
  next: null,
  error: null,

  loadVersion: async () => {
    try {
      set({ version: await getVersion() });
    } catch {
      // The version is a label only.
    }
  },

  check: async (quiet = false) => {
    const { phase } = get();
    if (phase === "checking" || phase === "downloading" || phase === "ready") return;
    set({ phase: "checking", error: null });
    try {
      const update = await check();
      if (!update) {
        set({ phase: quiet ? "idle" : "current" });
        return;
      }
      set({ phase: "downloading", next: update.version });
      await update.download();
      downloaded = update;
      set({ phase: "ready" });
    } catch (error) {
      // No network, or no release published yet. Say so only when asked.
      set(quiet ? { phase: "idle" } : { phase: "failed", error: String(error) });
    }
  },

  install: async (restart) => {
    if (!downloaded) return;
    try {
      await downloaded.install({ restartAfterInstall: restart });
    } catch (error) {
      set({ phase: "failed", error: String(error) });
    }
  },
}));
