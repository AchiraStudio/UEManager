import type { ButtonHTMLAttributes } from "react";

const VARIANTS = {
  primary: "btn-primary",
  secondary: "btn-secondary",
  quiet: "btn-quiet",
};

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: keyof typeof VARIANTS;
  small?: boolean;
  /** For the one main action of a screen. */
  large?: boolean;
}

export function Button({ variant = "secondary", small = false, large = false, className = "", ...props }: Props) {
  return (
    <button
      type="button"
      className={`btn ${VARIANTS[variant]} ${small ? "btn-sm" : ""} ${large ? "btn-lg" : ""} ${className}`}
      {...props}
    />
  );
}
