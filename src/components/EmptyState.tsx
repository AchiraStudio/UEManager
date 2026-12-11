import type { ReactNode } from "react";

/** Says why a screen is empty and offers the one thing that fills it. */
export function EmptyState({
  title,
  inList = false,
  children,
}: {
  title: string;
  /** Set when the screen around it already has its main heading. */
  inList?: boolean;
  children: ReactNode;
}) {
  const Heading = inList ? "h2" : "h1";
  return (
    <div className="flex flex-1 items-center overflow-y-auto px-10 py-12">
      <div className="flex w-full max-w-md flex-col items-start gap-3">
        <Heading className="text-xl font-semibold">{title}</Heading>
        {children}
      </div>
    </div>
  );
}
