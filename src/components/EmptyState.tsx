import type { ReactNode } from "react";

/** Says why a screen is empty and offers the one thing that fills it. */
export function EmptyState({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex flex-1 items-center overflow-y-auto px-10 py-12">
      <div className="flex w-full max-w-md flex-col items-start gap-3">
        <h2 className="text-xl font-semibold">{title}</h2>
        {children}
      </div>
    </div>
  );
}
