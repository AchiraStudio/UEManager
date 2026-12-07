# UEManager

Unreal Engine development hub: Tauri 2 + Rust backend, React + TypeScript frontend.
Milestones and requirements are in `plan.md`. Visual direction is in `DESIGN.md`.

## Commands

```sh
pnpm install
pnpm tauri dev                              # run the app (npm run tauri dev also works)
pnpm build                                  # typecheck and build the frontend
pnpm tauri build --debug --no-bundle        # production-like build, applies the CSP
cd src-tauri && cargo test
cd src-tauri && cargo clippy --all-targets
cd src-tauri && cargo fmt --check
```

## Layout

- `src-tauri/src/<feature>/` one Rust module per feature, with its commands in `commands.rs`,
  registered in `src-tauri/src/lib.rs`. `projects/` is the working example.
- `src-tauri/src/app/` shared state and errors. It is not named `core`, which would clash with
  Rust's built-in crate.
- `src/features/<screen>/` screens, `src/store/` Zustand, `src/lib/api.ts` the only place that
  calls Tauri.
- `src/lib/types.ts` mirrors the serialized Rust structs. Change both together.

## Rules

- Stay on Tauri 2.
- Never edit an applied migration. Add a new file in `src-tauri/migrations/`.
- The frontend passes project ids to open or reveal things, never paths.
- Never delete or rewrite a user's project files without a preview and a backup.
- INI edits must preserve comments, formatting and unknown keys.
- Disk and process work runs off the async runtime and reports progress through events.
- Do not require Epic Games Launcher.
- A navigation entry or button appears only when it works.
- Do not use em dashes in UI text, docs or comments.

## Testing notes

- The library database is `%APPDATA%\com.uemanager.app\library.db`. It is real user data.
- Opening a project and showing it in the file manager act on the desktop. `invoke` in
  `window.__TAURI_INTERNALS__` is read-only, so it cannot be stubbed by assignment.
