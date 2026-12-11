# UEManager

A desktop hub for Unreal Engine projects and engines on Windows. It does not need the Epic Games
Launcher.

![The Home screen with the last opened project, recent projects and installed engines](docs/screenshot.png)

*Sample data. In the app, projects show the screenshot Unreal saved for them.*

## Download

Get the file ending in `-setup.exe` from the
[latest release](https://github.com/AchiraStudio/UEManager/releases/latest). It installs for your
user only, so it needs no administrator rights.

The installer is not code signed, so Windows SmartScreen asks first: choose **More info**, then
**Run anyway**.

After that it updates itself. A new release downloads in the background and installs when you close
the app.

## What it does

**Projects**
- Finds `.uproject` files in the folders or drives you choose, and imports the ones Unreal Editor
  opened recently.
- Opens a project with its own engine, or with another one after checking compatibility.
- Shows size on disk, renderer, source control, and copies of the same project.
- Selects several at once to calculate their sizes or remove them from the library.
- Repairs a broken engine association, showing the change first and keeping a backup.

**Engines**
- Finds installed and source-built engines, or takes a folder you point it at.
- Starts the editor or Unreal Frontend, and checks the C++ toolchain.

**New projects**
- Creates Blueprint or C++ projects from an engine's templates without opening the editor.
- Saves one of your projects as a template.

**Configuration**
- Edits common settings with profiles. Every change is previewed as a diff and backed up first.
  Comments and keys it does not know are left as they are.

Scanning only reads. Removing a project from the library leaves its files on disk.

What comes next is in [plan.md](plan.md).

## Build it

Needs Rust (stable, MSVC), Node.js, pnpm, the Visual Studio C++ build tools and WebView2.

```sh
pnpm install
pnpm tauri dev              # run the app
pnpm build                  # typecheck and build the frontend
cd src-tauri && cargo test
```

`pnpm tauri build` also signs the update package, so it needs a signing key in
`TAURI_SIGNING_PRIVATE_KEY`. To build without one, add `--no-bundle`.

## Release

```sh
pnpm version:set 0.3.0
cargo build --manifest-path src-tauri/Cargo.toml    # refreshes Cargo.lock
git commit -am "Release 0.3.0"
git tag v0.3.0
git push origin main v0.3.0
```

The [release workflow](.github/workflows/release.yml) runs the tests, builds and signs the
installer, writes release notes from the commit subjects and publishes the release. Installed
copies pick it up from there.

## Layout

```
src/                  React and TypeScript frontend
  features/           one folder per screen
  store/              Zustand state
  lib/                Tauri calls, types, formatting
src-tauri/src/        Rust backend, one module per feature
src-tauri/migrations/ database schema
```

The library is stored in `%APPDATA%\com.uemanager.app\library.db`.

Design direction is in [DESIGN.md](DESIGN.md).
