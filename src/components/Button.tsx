import type { ButtonHTMLAttributes } from "react";

const VARIANTS = {
  primary: "bg-accent text-on-accent font-semibold enabled:hover:brightness-110",
  secondary: "border border-line bg-raised text-text enabled:hover:border-muted",
  quiet: "text-muted enabled:hover:bg-raised enabled:hover:text-text",
};

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: keyof typeof VARIANTS;
}

export function Button({ variant = "secondary", className = "", ...props }: Props) {
  return (
    <button
      type="button"
      className={`inline-flex h-9 shrink-0 items-center justify-center rounded-md px-3.5 transition-[filter,background-color,border-color] enabled:cursor-pointer disabled:opacity-45 ${VARIANTS[variant]} ${className}`}
      {...props}
    />
  );
}
