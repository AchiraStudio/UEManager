import type { ButtonHTMLAttributes } from "react";

const VARIANTS = {
  primary: "btn-primary",
  secondary: "btn-secondary",
  quiet: "btn-quiet",
  /** On a spectrum fill: near-black. */
  dark: "btn-dark",
  /** On a spectrum fill: a light, see-through button. */
  glass: "btn-glass",
};

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: keyof typeof VARIANTS;
  small?: boolean;
}

export function Button({ variant = "secondary", small = false, className = "", ...props }: Props) {
  return (
    <button
      type="button"
      className={`btn ${VARIANTS[variant]} ${small ? "btn-sm" : ""} ${className}`}
      {...props}
    />
  );
}
