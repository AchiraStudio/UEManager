import type { SettingCategory, SettingState } from "../../lib/types";

export const CATEGORY_ORDER: SettingCategory[] = [
  "rendering",
  "graphics",
  "performance",
  "memory",
  "physics",
  "audio",
  "networking",
  "packaging",
  "maps",
  "editor",
];

export const categoryLabel: Record<SettingCategory, string> = {
  rendering: "Rendering",
  graphics: "Graphics",
  performance: "Performance",
  memory: "Memory",
  physics: "Physics",
  audio: "Audio",
  networking: "Networking",
  packaging: "Packaging",
  maps: "Default levels",
  editor: "Editor",
};

const isTrue = (raw: string) => /^(true|1)$/i.test(raw.trim());
const isFalse = (raw: string) => /^(false|0)$/i.test(raw.trim());

/** A value as a person reads it: On, Off, a choice's name, or the number itself. */
export function readable(setting: Pick<SettingState, "kind">, raw: string | null): string {
  if (raw === null) return "Not set";
  const kind = setting.kind;
  if (kind.type === "bool") {
    if (isTrue(raw)) return "On";
    if (isFalse(raw)) return "Off";
  }
  if (kind.type === "map") return raw.split(".")[0].split("/").pop() ?? raw;
  if (kind.type === "choice") {
    return kind.options.find((o) => o.value === raw.trim())?.label ?? raw;
  }
  return raw;
}

/** Whether a staged value equals what the file has, so choosing it again is not a change. */
export function sameAsCurrent(setting: SettingState, value: string): boolean {
  if (setting.current === null) return false;
  if (setting.kind.type === "bool") {
    return (isTrue(setting.current) && isTrue(value)) || (isFalse(setting.current) && isFalse(value));
  }
  if (setting.kind.type === "float" || setting.kind.type === "int") {
    const now = Number(setting.current);
    const next = Number(value);
    return Number.isFinite(now) && now === next;
  }
  return setting.current.trim() === value.trim();
}

export function rangeHint(kind: SettingState["kind"]): string | null {
  if (kind.type === "int" || kind.type === "float") return `${kind.min} to ${kind.max}`;
  return null;
}
