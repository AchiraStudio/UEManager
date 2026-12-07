import type { ReactNode } from "react";

/** The title block every screen starts with, on the ground: a small line, the title, and actions. */
export function ScreenHeader({
  title,
  sub,
  children,
}: {
  title: ReactNode;
  sub?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <header className="flex flex-wrap items-end gap-x-4 gap-y-3 px-6 pt-5 pb-4">
      <div className="min-w-0">
        {sub && <p className="text-xs text-muted">{sub}</p>}
        <h1 className="text-[1.75rem] leading-tight font-bold tracking-tight">{title}</h1>
      </div>
      {children && (
        <div className="flex min-w-0 flex-1 flex-wrap items-center justify-end gap-2">{children}</div>
      )}
    </header>
  );
}
