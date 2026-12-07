import { getVersion } from "@tauri-apps/api/app";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { create } from "zustand";

type Phase =
  | "idle"
  | "checking"
  | "current"
  | "available"
  | "downloading"
  | "ready"
  | "failed";

interface UpdatesState {
  version: string | null;
  phase: Phase;
  /** The version on offer, with the release notes written for it. */
  next: { version: string; notes: string } | null;
  downloaded: number;
  total: number | null;
  error: string | null;

  loadVersion: () => Promise<void>;
  /** `quiet` hides "up to date" and failures, for the check at startup. */
  check: (quiet?: boolean) => Promise<void>;
  install: () => Promise<void>;
  restart: () => Promise<void>;
  dismiss: () => void;
}

// The plugin hands back an object that must be used to download, so it lives outside the store.
let pending: Update | null = null;

export const useUpdates = create<UpdatesState>((set, get) => ({
  version: null,
  phase: "idle",
  next: null,
  downloaded: 0,
  total: null,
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
      pending = await check();
      if (pending) {
        set({
          phase: "available",
          next: { version: pending.version, notes: pending.body ?? "" },
        });
      } else {
        set({ phase: quiet ? "idle" : "current", next: null });
      }
    } catch (error) {
      // No network, or no release published yet. Say so only when asked.
      set(quiet ? { phase: "idle" } : { phase: "failed", error: String(error) });
    }
  },

  install: async () => {
    if (!pending || get().phase !== "available") return;
    set({ phase: "downloading", downloaded: 0, total: null, error: null });
    try {
      await pending.downloadAndInstall((event) => {
        if (event.event === "Started") set({ total: event.data.contentLength ?? null });
        if (event.event === "Progress") {
          set((state) => ({ downloaded: state.downloaded + event.data.chunkLength }));
        }
      });
      set({ phase: "ready" });
    } catch (error) {
      set({ phase: "failed", error: String(error) });
    }
  },

  restart: () => relaunch(),

  dismiss: () => set({ phase: "idle", error: null }),
}));
