/**
 * Window buttons, history arrows, and one mark beside each main section and panel tab. Square ends
 * and sharp corners match the app mark.
 */
const PATHS = {
  home: "M4 11 12 4l8 7M6.5 9.5V20h11V9.5",
  library: "M5 4v16M10 4v16M14 5l5 14",
  code: "m9 7-5 5 5 5M15 7l5 5-5 5",
  clock: "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16ZM12 8v4.5l3 2",
  plus: "M12 5v14M5 12h14",
  back: "m14 6-6 6 6 6",
  forward: "m10 6 6 6-6 6",
  down: "m7 10 5 5 5-5",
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
