import type { ReactNode } from "react";

export function EmptyState({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex flex-1 flex-col items-start justify-center gap-3 px-10 py-12">
      <h2 className="text-lg font-semibold">{title}</h2>
      {children}
    </div>
  );
}
