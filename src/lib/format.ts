import type { EngineOrigin, EngineStatus, Project, ProjectKind, Status } from "./types";

export interface EngineLabel {
  /** Short form for the fixed-width tag in the list. */
  tag: string;
  full: string;
}

/**
 * EngineAssociation holds a version for launcher installs, a GUID for source builds,
 * or a custom identifier.
 */
export function engineLabel(association: string): EngineLabel {
  if (!association) return { tag: "none", full: "Not set" };
  if (/^\d+\.\d+/.test(association)) {
    return { tag: association, full: `Unreal Engine ${association}` };
  }
  if (association.startsWith("{")) {
    return { tag: "src", full: `Source build ${association}` };
  }
  return { tag: "custom", full: association };
}

/** The short form set large in lists: "5.8", or a word for engines without a number. */
export function versionMark(association: string): string {
  const { tag } = engineLabel(association);
  return tag === "none" ? "?" : tag;
}

/** An installed engine's major and minor version. */
export const shortVersion = (version: string | null) =>
  version ? version.split(".").slice(0, 2).join(".") : "?";

export const kindLabel: Record<ProjectKind, string> = {
  cpp: "C++",
  blueprint: "Blueprint",
  unknown: "Unknown",
};

export const statusInfo: Record<
  Status,
  { label: string; tone: string; detail: string }
> = {
  unverified: {
    label: "Unverified",
    tone: "text-muted",
    detail: "The descriptor reads correctly. The engine install and plugins are not checked yet.",
  },
  needsAttention: {
    label: "Needs attention",
    tone: "text-warn",
    detail: "No engine is associated with this project. Unreal may ask you to choose one.",
  },
  broken: {
    label: "Broken",
    tone: "text-danger",
    detail: "The project descriptor could not be read.",
  },
  missing: {
    label: "Missing",
    tone: "text-danger",
    detail: "The project file is no longer at this location. Reconnect the drive or remove the entry.",
  },
};

export const canLaunch = (project: Project) =>
  project.status !== "broken" && project.status !== "missing";

const relative = new Intl.RelativeTimeFormat("en", { numeric: "auto" });

const UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["year", 31_536_000],
  ["month", 2_592_000],
  ["day", 86_400],
  ["hour", 3_600],
  ["minute", 60],
];

export function timeAgo(unixSeconds: number | null, fallback: string): string {
  if (unixSeconds === null) return fallback;
  const elapsed = Date.now() / 1000 - unixSeconds;
  for (const [unit, size] of UNITS) {
    if (elapsed >= size) return relative.format(-Math.floor(elapsed / size), unit);
  }
  return "just now";
}

export const plural = (count: number, word: string) =>
  `${count} ${word}${count === 1 ? "" : "s"}`;

export const originLabel: Record<EngineOrigin, string> = {
  installed: "Prebuilt install",
  source: "Source build",
  unknown: "Unrecognized layout",
};

export const engineStatusInfo: Record<EngineStatus, { label: string; tone: string }> = {
  ready: { label: "Ready", tone: "text-muted" },
  incomplete: { label: "Needs attention", tone: "text-warn" },
  missing: { label: "Missing", tone: "text-danger" },
};

export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${unit === 0 ? value : value.toFixed(value >= 100 ? 0 : 1)} ${units[unit]}`;
}
