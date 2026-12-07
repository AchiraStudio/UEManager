import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  Engine,
  Project,
  ProjectEngine,
  ScanProgress,
  ScanRoot,
  ScanSummary,
  SizeProgress,
  Toolchain,
} from "./types";

export const listProjects = () => invoke<Project[]>("list_projects");
export const listScanRoots = () => invoke<ScanRoot[]>("list_scan_roots");
export const addScanRoot = (path: string) => invoke<void>("add_scan_root", { path });
export const removeScanRoot = (id: number) => invoke<void>("remove_scan_root", { id });
export const scanProjects = () => invoke<ScanSummary>("scan_projects");
export const cancelScan = () => invoke<void>("cancel_scan");
export const launchProject = (id: number) => invoke<void>("launch_project", { id });
export const revealProject = (id: number) => invoke<void>("reveal_project", { id });
export const removeProject = (id: number) => invoke<void>("remove_project", { id });

export const listEngines = () => invoke<Engine[]>("list_engines");
export const refreshEngines = () => invoke<Engine[]>("refresh_engines");
export const addEngine = (path: string) => invoke<Engine[]>("add_engine", { path });
export const removeEngine = (id: number) => invoke<Engine[]>("remove_engine", { id });
export const measureEngine = (id: number) => invoke<Engine[]>("measure_engine", { id });
export const cancelMeasure = () => invoke<void>("cancel_measure");
export const revealEngine = (id: number) => invoke<void>("reveal_engine", { id });
export const projectEngines = () => invoke<ProjectEngine[]>("project_engines");
export const launchProjectWithEngine = (projectId: number, engineId: number) =>
  invoke<void>("launch_project_with_engine", { projectId, engineId });
export const detectToolchain = () => invoke<Toolchain>("detect_toolchain");

export const onSizeProgress = (handler: (progress: SizeProgress) => void) =>
  listen<SizeProgress>("engine-size-progress", (event) => handler(event.payload));

export const onScanProgress = (handler: (progress: ScanProgress) => void) =>
  listen<ScanProgress>("scan-progress", (event) => handler(event.payload));

/** Resolves to null when the person closes the picker. */
export const pickFolder = () =>
  open({ directory: true, multiple: false, title: "Choose a folder to scan" });

/** Resolves to null when the person closes the picker. */
export const pickEngineFolder = () =>
  open({ directory: true, multiple: false, title: "Choose an engine folder (the one containing Engine)" });
