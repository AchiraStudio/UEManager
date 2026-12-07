import { create } from "zustand";
import * as api from "../lib/api";
import type {
  ConfigBackup,
  ConfigOverview,
  ConfigPlan,
  ConfigProfile,
  FilePlan,
} from "../lib/types";
import { useLibrary } from "./library";

interface RestorePreview {
  backupId: string;
  files: FilePlan[];
}

interface ConfigState {
  projectId: number | null;
  overview: ConfigOverview | null;
  backups: ConfigBackup[];
  /** Setting id to the value the person chose. Nothing is written until it is reviewed. */
  staged: Record<string, string>;
  plan: ConfigPlan | null;
  /** A preview that could not be built, such as a value outside its range. */
  planError: string | null;
  restorePreview: RestorePreview | null;
  /** The profile last loaded into the staged values, for the label above the list. */
  profileName: string | null;
  loading: boolean;
  busy: boolean;
  /** Said after a write, with the backup that holds the previous files. */
  done: string | null;

  select: (projectId: number) => Promise<void>;
  stage: (id: string, value: string | null) => void;
  stageProfile: (profile: ConfigProfile) => void;
  clearStaged: () => void;
  review: () => Promise<void>;
  closeReview: () => void;
  apply: () => Promise<void>;
  previewRestore: (backupId: string) => Promise<void>;
  closeRestore: () => void;
  restore: (backupId: string) => Promise<void>;
  deleteBackup: (backupId: string) => Promise<void>;
}

export const useConfig = create<ConfigState>((set, get) => {
  const report = (error: unknown) => useLibrary.getState().report(String(error));

  const load = async (projectId: number) => {
    const [overview, backups] = await Promise.all([
      api.configOverview(projectId),
      api.listConfigBackups(projectId),
    ]);
    // Ignore an answer for a project that is no longer the one on screen.
    if (get().projectId === projectId) set({ overview, backups });
  };

  const changes = () =>
    Object.entries(get().staged).map(([id, value]) => ({ id, value }));

  return {
    projectId: null,
    overview: null,
    backups: [],
    staged: {},
    plan: null,
    planError: null,
    restorePreview: null,
    profileName: null,
    loading: false,
    busy: false,
    done: null,

    select: async (projectId) => {
      set({
        projectId,
        overview: null,
        backups: [],
        staged: {},
        plan: null,
        planError: null,
        restorePreview: null,
        profileName: null,
        done: null,
        loading: true,
      });
      try {
        await load(projectId);
      } catch (error) {
        report(error);
      }
      if (get().projectId === projectId) set({ loading: false });
    },

    stage: (id, value) => {
      const staged = { ...get().staged };
      if (value === null) delete staged[id];
      else staged[id] = value;
      set({ staged, profileName: null, done: null });
    },

    stageProfile: (profile) => {
      const overview = get().overview;
      if (!overview) return;
      const known = new Set(
        overview.settings.filter((s) => s.applicable).map((s) => s.id),
      );
      const staged: Record<string, string> = {};
      for (const { id, value } of profile.values) {
        if (known.has(id)) staged[id] = value;
      }
      set({ staged, profileName: profile.name, done: null });
    },

    clearStaged: () => set({ staged: {}, profileName: null }),

    review: async () => {
      const projectId = get().projectId;
      if (projectId === null || get().busy) return;
      set({ busy: true, plan: null, planError: null });
      try {
        const plan = await api.previewConfig(projectId, changes());
        if (get().projectId === projectId) set({ plan });
      } catch (error) {
        set({ planError: String(error) });
      }
      set({ busy: false });
    },

    closeReview: () => set({ plan: null, planError: null }),

    apply: async () => {
      const projectId = get().projectId;
      if (projectId === null || get().busy) return;
      set({ busy: true });
      try {
        const applied = await api.applyConfig(projectId, changes());
        set({
          plan: null,
          planError: null,
          staged: {},
          profileName: null,
          done: applied.plan.restartNeeded
            ? "Applied. A backup was saved. Restart the editor for the changes to take effect."
            : "Applied. A backup was saved.",
        });
        await load(projectId);
      } catch (error) {
        set({ planError: String(error) });
      }
      set({ busy: false });
    },

    previewRestore: async (backupId) => {
      const projectId = get().projectId;
      if (projectId === null || get().busy) return;
      set({ busy: true, restorePreview: null });
      try {
        const files = await api.previewConfigRestore(projectId, backupId);
        set({ restorePreview: { backupId, files } });
      } catch (error) {
        report(error);
      }
      set({ busy: false });
    },

    closeRestore: () => set({ restorePreview: null }),

    restore: async (backupId) => {
      const projectId = get().projectId;
      if (projectId === null || get().busy) return;
      set({ busy: true });
      try {
        await api.restoreConfig(projectId, backupId);
        set({
          restorePreview: null,
          staged: {},
          done: "Restored. The files you replaced were backed up first.",
        });
        await load(projectId);
      } catch (error) {
        report(error);
      }
      set({ busy: false });
    },

    deleteBackup: async (backupId) => {
      const projectId = get().projectId;
      if (projectId === null || get().busy) return;
      set({ busy: true });
      try {
        await api.deleteConfigBackup(projectId, backupId);
        if (get().restorePreview?.backupId === backupId) set({ restorePreview: null });
        await load(projectId);
      } catch (error) {
        report(error);
      }
      set({ busy: false });
    },
  };
});
