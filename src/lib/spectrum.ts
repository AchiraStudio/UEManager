/**
 * One spectrum, used wherever the app shows an engine version. Each minor version takes the next
 * step along it, so 5.2, 5.3 and 5.4 are neighbours and a library sorts by colour. A step has a
 * pastel tint for cards (defined per theme in styles.css) and a stronger colour for charts.
 */
const BASE = [
  "#ff8a5c",
  "#ffc43d",
  "#8fd13f",
  "#2fc58a",
  "#2fb0e8",
  "#5f7dff",
  "#9a7bf5",
  "#ee5fa6",
  "#d9d23c",
  "#25c3b3",
];

const QUIET_BASE = "#8e9bb0";

const step = (association: string): number | null => {
  const match = /^(\d+)\.(\d+)/.exec(association);
  return match ? Number(match[2]) % BASE.length : null;
};

/** The card fill for an engine version. Source builds, custom engines and unopenable projects are grey. */
export function engineTint(association: string, receded = false): string {
  const at = receded ? null : step(association);
  return at === null ? "var(--tint-q)" : `var(--tint-${at})`;
}

/** The stronger colour for the same step, for chart marks that sit beside a text label. */
export function engineColor(association: string): string {
  const at = step(association);
  return at === null ? QUIET_BASE : BASE[at];
}

/** A step of the ramp by position, for things that are not an engine version. */
export function stepTint(position: number): string {
  return `var(--tint-${position % BASE.length})`;
}
