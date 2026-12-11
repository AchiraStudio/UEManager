import type { ReactNode } from "react";

/** The top of a screen: its name, one line of context, and the actions. */
export function ScreenHeader({
  title,
  sub,
  children,
}: {
  title: string;
  sub?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <header className="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-3 px-6 py-4">
      <div>
        <h1 className="text-2xl leading-tight font-bold">{title}</h1>
        {sub && <p className="mt-0.5 text-muted">{sub}</p>}
      </div>
      {children && (
        <div className="flex min-h-10 min-w-0 flex-1 flex-wrap items-center justify-end gap-2">{children}</div>
      )}
    </header>
  );
}
