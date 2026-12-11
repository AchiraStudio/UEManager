/**
 * Only the marks that are quicker to read than a word: window buttons, history arrows, a menu
 * chevron and the search field. Square ends and sharp corners match the app mark.
 */
const PATHS = {
  back: "m14 6-6 6 6 6",
  forward: "m10 6 6 6-6 6",
  down: "m7 10 5 5 5-5",
  search: "M11 17a6 6 0 1 0 0-12 6 6 0 0 0 0 12Zm4.5-1.5L20 20",
  minimize: "M6 12h12",
  maximize: "M6 6h12v12H6Z",
  close: "m6 6 12 12M18 6 6 18",
};

export type IconName = keyof typeof PATHS;

export function Icon({ name, className = "size-4" }: { name: IconName; className?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="square"
      aria-hidden="true"
      className={`shrink-0 ${className}`}
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
