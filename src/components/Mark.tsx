/** The app mark: a U holding a block. The app icon (src-tauri/icons/icon.svg) is the same shapes. */
export function Mark({ className = "size-6" }: { className?: string }) {
  return (
    <svg viewBox="208 208 608 632" aria-hidden="true" className={className}>
      <path fill="currentColor" d="M208 208H368V536a144 144 0 0 0 288 0V208H816V536a304 304 0 0 1-608 0Z" />
      <rect x="436" y="208" width="152" height="224" fill="var(--c-primary)" />
    </svg>
  );
}
