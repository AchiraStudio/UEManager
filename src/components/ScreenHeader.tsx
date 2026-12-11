import type { ReactNode } from "react";

/**
 * The toolbar at the top of a screen: one line of context and the actions. The tab above already
 * names the screen, so the heading is only read out unless `showTitle` asks for it.
 */
export function ScreenHeader({
  title,
  sub,
  showTitle = false,
  children,
}: {
  title: string;
  sub?: ReactNode;
  showTitle?: boolean;
  children?: ReactNode;
}) {
  return (
    <header className="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-5 py-3">
      <h1 className={showTitle ? "text-lg font-semibold" : "sr-only"}>{title}</h1>
      {sub && <p className="text-muted">{sub}</p>}
      {children && (
        <div className="flex min-h-9 min-w-0 flex-1 flex-wrap items-center justify-end gap-2">{children}</div>
      )}
    </header>
  );
}
