import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AssociationBackup,
  AssociationPreview,
  Compatibility,
  ConfigApplied,
  ConfigBackup,
  ConfigChange,
  ConfigOverview,
  ConfigPlan,
  ConfigProfile,
  CreateProgress,
  CreateRequest,
  CreateResult,
  Engine,
  FilePlan,
  ImportSummary,
  Project,
  ProjectEngine,
  ProjectFacts,
  ProjectSizeProgress,
  ScanProgress,
  ScanRoot,
  ScanSummary,
  SizeProgress,
  TemplateInfo,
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

export const listTemplates = (engineId: number) =>
  invoke<TemplateInfo[]>("list_templates", { engineId });
export const templateMaps = (engineId: number, template: string, custom: boolean) =>
  invoke<string[]>("template_maps", { engineId, template, custom });
export const checkNewProject = (name: string, parentDir: string, cpp: boolean) =>
  invoke<string | null>("check_new_project", { name, parentDir, cpp });
export const createProject = (request: CreateRequest) =>
  invoke<CreateResult>("create_project", { request });
export const checkSaveTemplate = (projectId: number) =>
  invoke<string | null>("check_save_template", { projectId });
export const saveProjectAsTemplate = (projectId: number, displayName: string, description: string) =>
  invoke<CreateResult>("save_project_as_template", { projectId, displayName, description });
export const deleteCustomTemplate = (folder: string) =>
  invoke<void>("delete_custom_template", { folder });
export const cancelCreate = () => invoke<void>("cancel_create");

export const findCopies = () => invoke<number[][]>("find_copies");
export const openInIde = (id: number, ide: string) => invoke<void>("open_in_ide", { id, ide });
export const checkCompatibility = (projectId: number, engineId: number) =>
  invoke<Compatibility>("check_compatibility", { projectId, engineId });
export const launchEngineTool = (engineId: number, tool: "editor" | "frontend") =>
  invoke<void>("launch_engine_tool", { engineId, tool });
export const previewAssociation = (projectId: number, engineId: number) =>
  invoke<AssociationPreview>("preview_association", { projectId, engineId });
export const applyAssociation = (projectId: number, engineId: number) =>
  invoke<string>("apply_association", { projectId, engineId });
export const listAssociationBackups = (projectId: number) =>
  invoke<AssociationBackup[]>("list_association_backups", { projectId });
export const previewAssociationRestore = (projectId: number, backupId: string) =>
  invoke<AssociationPreview>("preview_association_restore", { projectId, backupId });
export const restoreAssociation = (projectId: number, backupId: string) =>
  invoke<string>("restore_association", { projectId, backupId });
export const projectFacts = (id: number) => invoke<ProjectFacts>("project_facts", { id });
export const projectPicture = (id: number) => invoke<string | null>("project_picture", { id });
export const templatePicture = (engineId: number, template: string, custom: boolean) =>
  invoke<string | null>("template_picture", { engineId, template, custom });
export const measureProject = (id: number) => invoke<Project[]>("measure_project", { id });
export const openSolution = (id: number) => invoke<void>("open_solution", { id });
export const importRecentProjects = () => invoke<ImportSummary>("import_recent_projects");
export const listDrives = () => invoke<string[]>("list_drives");
export const onProjectSizeProgress = (handler: (progress: ProjectSizeProgress) => void) =>
  listen<ProjectSizeProgress>("project-size-progress", (event) => handler(event.payload));

export const listConfigProfiles = () => invoke<ConfigProfile[]>("list_config_profiles");
export const configOverview = (id: number) => invoke<ConfigOverview>("config_overview", { id });
export const previewConfig = (id: number, changes: ConfigChange[]) =>
  invoke<ConfigPlan>("preview_config", { id, changes });
export const applyConfig = (id: number, changes: ConfigChange[]) =>
  invoke<ConfigApplied>("apply_config", { id, changes });
export const listConfigBackups = (id: number) =>
  invoke<ConfigBackup[]>("list_config_backups", { id });
export const previewConfigRestore = (id: number, backupId: string) =>
  invoke<FilePlan[]>("preview_config_restore", { id, backupId });
export const deleteConfigBackup = (id: number, backupId: string) =>
  invoke<void>("delete_config_backup", { id, backupId });
export const restoreConfig = (id: number, backupId: string) =>
  invoke<ConfigApplied>("restore_config", { id, backupId });

export const onCreateProgress = (handler: (progress: CreateProgress) => void) =>
  listen<CreateProgress>("create-progress", (event) => handler(event.payload));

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

export const pickProjectLocation = () =>
  open({ directory: true, multiple: false, title: "Choose where the project folder goes" });

// The window has no system title bar, so the app draws these three buttons itself.
export const minimizeWindow = () => getCurrentWindow().minimize();
export const toggleMaximizeWindow = () => getCurrentWindow().toggleMaximize();
export const closeWindow = () => getCurrentWindow().close();
/** The window closes once `before` has finished. */
export const onCloseRequested = (before: () => Promise<void>) =>
  getCurrentWindow().onCloseRequested(before);
