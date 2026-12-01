// Mirrors the serialized structs in src-tauri/src/projects.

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
