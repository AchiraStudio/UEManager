import type { CSSProperties } from "react";

// One colour per minor engine version, so neighbouring versions are told apart at a glance.
const COLORS = [
  "#e8683a",
  "#d99a12",
  "#5fa81f",
  "#23a874",
  "#2f9fd8",
  "#5f7dff",
  "#9a7bf5",
  "#e04c96",
  "#3d8bfd",
  "#17a99b",
];

/** Colours an `.art` tile for an engine version. Anything without a version number is grey. */
export function artStyle(version: string | null): CSSProperties {
  const minor = /^\d+\.(\d+)/.exec(version ?? "");
  return { "--art": minor ? COLORS[Number(minor[1]) % COLORS.length] : "#7d89a0" } as CSSProperties;
}
