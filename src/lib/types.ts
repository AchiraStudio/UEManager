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
}

export type Renderer = "deferred" | "forward";

export interface CreateRequest {
  engineId: number;
  /** Folder name of a template in the engine's Templates folder. */
  template: string;
  name: string;
  parentDir: string;
  renderer: Renderer;
  rayTracing: boolean;
  initGit: boolean;
  writeReadme: boolean;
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
