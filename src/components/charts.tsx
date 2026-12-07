/** Two small SVG charts. Both are drawn from real numbers and carry their own text labels. */

export interface Slice {
  label: string;
  value: number;
  color: string;
}

export function Donut({ slices, centre, caption }: { slices: Slice[]; centre: string; caption: string }) {
  const total = slices.reduce((sum, s) => sum + s.value, 0);
  const radius = 15.9155; // a circle with a circumference of 100
  let offset = 0;
  return (
    <svg viewBox="0 0 42 42" role="img" aria-label={`${caption}: ${slices.map((s) => `${s.label} ${s.value}`).join(", ")}`} className="size-36 shrink-0">
      <circle cx="21" cy="21" r={radius} fill="none" stroke="var(--c-raised)" strokeWidth="5.5" />
      {total > 0 &&
        slices.map((slice) => {
          const share = (slice.value / total) * 100;
          const gap = slices.length > 1 ? 1.2 : 0;
          const el = (
            <circle
              key={slice.label}
              cx="21"
              cy="21"
              r={radius}
              fill="none"
              stroke={slice.color}
              strokeWidth="5.5"
              strokeLinecap="round"
              strokeDasharray={`${Math.max(share - gap, 0.5)} ${100 - Math.max(share - gap, 0.5)}`}
              strokeDashoffset={-offset}
              transform="rotate(-90 21 21)"
            />
          );
          offset += share;
          return el;
        })}
      <text x="21" y="21.5" textAnchor="middle" fontSize="8" fontWeight="700" fill="var(--c-text)" style={{ fontFamily: "var(--font-num)" }}>
        {centre}
      </text>
      <text x="21" y="27" textAnchor="middle" fontSize="3.2" fill="var(--c-muted)">
        {caption}
      </text>
    </svg>
  );
}

export interface Bar {
  label: string;
  detail: string;
  value: number;
  color: string;
}

/** Horizontal bars on a shared scale, each with its own label and value in text. */
export function Bars({ bars, max }: { bars: Bar[]; max?: number }) {
  const top = max ?? Math.max(...bars.map((b) => b.value), 1);
  return (
    <ul className="flex flex-col gap-3.5">
      {bars.map((bar, index) => (
        <li key={bar.label} className="flex flex-col gap-1.5">
          <p className="flex items-baseline justify-between gap-3">
            <span className="min-w-0 truncate font-semibold">{bar.label}</span>
            <span className="shrink-0 text-xs text-muted">{bar.detail}</span>
          </p>
          <div className="h-3 overflow-hidden rounded-full bg-raised">
            <div
              style={{ width: `${Math.max((bar.value / top) * 100, bar.value > 0 ? 3 : 0)}%`, background: bar.color, "--i": index } as React.CSSProperties}
              className="grow h-full rounded-full"
            />
          </div>
        </li>
      ))}
    </ul>
  );
}
