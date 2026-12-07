// Mirrors the serialized structs in src-tauri/src/projects and src-tauri/src/engines.

export type Status = "unverified" | "needsAttention" | "broken" | "missing";

export type ProjectKind = "cpp" | "blueprint" | "unknown";

export interface Project {
  id: number;
  path: string;
  name: string;
  engineAssociation: string;
  kind: ProjectKind;
  description: string;
  category: string;
  targetPlatforms: string[];
  enabledPlugins: number;
  parseError: string | null;
  modifiedAt: number | null;
  lastLaunchedAt: number | null;
  sizeBytes: number | null;
  sizeMeasuredAt: number | null;
  status: Status;
}

export interface ScanRoot {
  id: number;
  path: string;
}

export interface ScanProgress {
  foldersVisited: number;
  projectsFound: number;
  currentFolder: string;
}

export interface ScanSummary {
  found: number;
  added: number;
  unreadableFolders: number;
  missingRoots: string[];
  cancelled: boolean;
}

export type EngineOrigin = "installed" | "source" | "unknown";

export type EngineStatus = "ready" | "incomplete" | "missing";

export interface Engine {
  id: number;
  path: string;
  origin: EngineOrigin;
  custom: boolean;
  associationKey: string | null;
  version: string | null;
  branch: string | null;
  status: EngineStatus;
  editorReady: boolean;
  problems: string[];
  sizeBytes: number | null;
  sizeMeasuredAt: number | null;
}

export interface ProjectEngine {
  projectId: number;
  engineId: number | null;
}

export interface SizeProgress {
  engineId: number;
  bytes: number;
  files: number;
}

export interface VisualStudio {
  name: string;
  version: string;
  path: string;
  hasCppTools: boolean;
}

export interface Toolchain {
  installerFound: boolean;
  visualStudio: VisualStudio[];
  windowsSdks: string[];
  platformSdks: { platform: string; found: boolean; detail: string }[];
}

export interface TemplateInfo {
  key: string;
  displayName: string;
  description: string;
  /** A key from the engine's TemplateCategories.ini, such as "Games". */
  category: string;
  sortKey: string;
  /** Folder names, null when the engine has no version of that kind. */
  blueprint: string | null;
  cpp: string | null;
  /** Saved from one of the person's own projects. */
  custom: boolean;
}

export type Renderer = "deferred" | "forward";

export interface CreateRequest {
  engineId: number;
  /** Folder name of a template, in the engine's Templates folder or the saved templates. */
  template: string;
  custom: boolean;
  name: string;
  parentDir: string;
  renderer: Renderer;
  rayTracing: boolean;
  initGit: boolean;
  writeReadme: boolean;
  /** A configuration profile id, applied after the project exists. */
  profile: string | null;
  /** A level from the template, as /Game/Folder/Name.Name. Null keeps the template's own. */
  startMap: string | null;
  /** Empty keeps the template's own list. */
  targetPlatforms: string[];
  perforce: boolean;
}

export interface CreateResult {
  cancelled: boolean;
  projectId: number | null;
  path: string;
  warnings: string[];
}

export interface CreateProgress {
  filesDone: number;
  filesTotal: number;
  bytesDone: number;
  bytesTotal: number;
}

export type SettingCategory =
  | "rendering"
  | "graphics"
  | "performance"
  | "memory"
  | "physics"
  | "audio"
  | "networking"
  | "packaging"
  | "maps"
  | "editor";

export type SettingKind =
  | { type: "bool"; oneZero: boolean }
  | { type: "int"; min: number; max: number }
  | { type: "float"; min: number; max: number }
  | { type: "choice"; options: { value: string; label: string }[] }
  | { type: "map" };

export interface SettingState {
  id: string;
  category: SettingCategory;
  file: "DefaultEngine.ini" | "DefaultGame.ini" | "DefaultEditor.ini";
  section: string;
  key: string;
  kind: SettingKind;
  label: string;
  summary: string;
  since: [number, number];
  restart: boolean;
  engineDefault: string | null;
  /** What the project's file says now, or null when the key is not set there. */
  current: string | null;
  applicable: boolean;
}

export interface ConfigProfile {
  id: string;
  name: string;
  tagline: string;
  summary: string;
  values: { id: string; value: string }[];
}

export interface ConfigOverview {
  engineAssociation: string;
  engineVersion: string | null;
  settings: SettingState[];
  profiles: ConfigProfile[];
  /** Levels in the project, as /Game/Folder/Name.Name. */
  maps: string[];
  hardware: { ramGb: number | null; gpus: { name: string; vramGb: number | null }[] };
  recommendation: { profileId: string; reason: string };
  /** Unreal Editor is running with this project open. */
  editorOpen: boolean;
}

export interface ConfigChange {
  id: string;
  value: string;
}

export interface ChangePlan {
  id: string;
  label: string;
  category: SettingCategory;
  file: string;
  section: string;
  key: string;
  before: string | null;
  after: string;
  unchanged: boolean;
  restart: boolean;
}

export interface DiffLine {
  kind: "context" | "added" | "removed" | "gap";
  text: string;
  oldNumber: number | null;
  newNumber: number | null;
}

export interface FilePlan {
  file: string;
  creates: boolean;
  diff: DiffLine[];
}

export interface ConfigPlan {
  changes: ChangePlan[];
  files: FilePlan[];
  notes: string[];
  restartNeeded: boolean;
}

export interface ConfigApplied {
  backupId: string;
  plan: ConfigPlan;
}

export interface ConfigBackup {
  id: string;
  /** Milliseconds since the Unix epoch. */
  createdAt: number;
  reason: "apply" | "restore";
  summary: string[];
  files: { name: string; existed: boolean }[];
}

export interface ProjectFacts {
  renderer: "Deferred" | "Forward" | null;
  graphicsApi: string | null;
  buildConfiguration: string | null;
  sourceControl: string[];
  solution: boolean;
  ides: { id: string; label: string; needsSolution: boolean }[];
}

export interface ProjectSizeProgress {
  projectId: number;
  bytes: number;
  files: number;
}

export interface ImportSummary {
  found: number;
  added: number;
}

export interface Compatibility {
  level: "ok" | "caution" | "blocked";
  notes: string[];
}

export interface AssociationPreview {
  before: string;
  after: string;
  diff: DiffLine[];
}

export interface AssociationBackup {
  id: string;
  /** Milliseconds since the Unix epoch. */
  createdAt: number;
  /** What the project's association was in this copy. */
  association: string;
}
