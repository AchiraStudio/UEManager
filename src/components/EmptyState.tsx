import type { ReactNode } from "react";

/** Says why a screen is empty and offers the one thing that fills it. */
export function EmptyState({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex flex-1 items-center justify-center overflow-y-auto px-8 py-12">
      <div className="card flex w-full max-w-xl flex-col items-start gap-3 p-8">
        <h2 className="text-2xl font-bold tracking-tight">{title}</h2>
        {children}
      </div>
    </div>
  );
}
