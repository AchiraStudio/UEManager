# UEManager

A desktop library for Unreal Engine projects, built with Tauri 2, Rust, React and TypeScript.

## What works now

- Choose folders (or whole drives) to scan for `.uproject` files, with progress and a stop button.
- A saved index, so startup does not walk the disk.
- Per project: engine association, C++ or Blueprint, target platforms, enabled plugins, status.
- Open a project through the `.uproject` file association, or show it in the file manager.
  If no program is registered for `.uproject`, the app says so instead of opening it.

Scanning only reads. Removing a project from the library leaves its files on disk.

Engine detection, configuration editing, cleanup, backups and the rest are planned in
[plan.md](plan.md).

## Develop

Needs Rust (stable, MSVC), Node.js, pnpm, Visual Studio C++ build tools and WebView2.

```sh
pnpm install
pnpm tauri dev     # run the app (npm run tauri dev also works)
pnpm build         # typecheck and build the frontend
pnpm tauri build   # build installers
cd src-tauri && cargo test
```

## Layout

```
src/                  React frontend
  features/           one folder per screen
  store/              Zustand state
  lib/                Tauri calls, types, formatting
src-tauri/src/
  app/                shared state and errors
  database/           SQLite connection
  projects/           scanner, descriptor reader, index, launcher, commands
  engines/ config/ maintenance/ plugins/ builds/ monitoring/ automation/   placeholders
src-tauri/migrations/ database schema
```

The library is stored in `%APPDATA%\com.uemanager.app\library.db`.

To add a feature, give it a Rust module with its own `commands.rs`, register the commands in
`src-tauri/src/lib.rs`, and add a folder under `src/features/`.

Design direction is in [DESIGN.md](DESIGN.md).
