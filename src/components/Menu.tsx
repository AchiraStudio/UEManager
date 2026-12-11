import { useEffect, useRef, useState, type ReactNode } from "react";

/** A button that opens a short list of actions. Escape or a click elsewhere closes it. */
export function Menu({
  label,
  button,
  buttonClass,
  menuClass,
  children,
}: {
  label: string;
  button: ReactNode;
  buttonClass: string;
  menuClass: string;
  children: (close: () => void) => ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const away = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) setOpen(false);
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    window.addEventListener("pointerdown", away);
    window.addEventListener("keydown", escape);
    return () => {
      window.removeEventListener("pointerdown", away);
      window.removeEventListener("keydown", escape);
    };
  }, [open]);

  return (
    <div ref={root} className="relative">
      <button
        type="button"
        aria-label={label}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className={buttonClass}
      >
        {button}
      </button>
      {open && <div className={`menu ${menuClass}`}>{children(() => setOpen(false))}</div>}
    </div>
  );
}
