# UEManager plan

A development hub for Unreal Engine that detects, creates, organizes, configures, maintains,
optimizes and launches projects. Built with Tauri 2, Rust, React and TypeScript.

## Principles

- Epic Games Launcher is never required. Standalone installs, source builds, custom folders and
  projects created elsewhere all work.
- Each feature is a module, so adding a tool does not mean rewriting the core.
- Nothing deletes or rewrites a user's file without a preview and a backup.
- Long work (scans, backups, cleaning, builds) runs off the UI thread and reports progress.
- Show only what was actually checked. A project is not "healthy" until health is verified.
- Do not apply random INI tweaks. Every setting says what it does, which engine versions it applies
  to and which file it belongs in.
- Scanning is incremental. Keep a local index and refresh it, instead of walking every drive on
  each start.

The three priorities, in order: project management, configuration intelligence, project
maintenance.

## Milestones

| Phase | Area | Rust module | Priority | State |
| --- | --- | --- | --- | --- |
| 1 | Project discovery, library, launching | `projects` | Critical | Done, items left below |
| 2 | Engine detection and management | `engines` | Critical | Done, items left below |
| 3 | Project creation wizard | `projects` | Critical | Done, items left below |
| 4 | INI editor and optimization profiles | `config` | Critical | Done, items left below |
| 5 | Project health analyzer | `maintenance` | High | Not started |
| 6 | Cleaner and backup manager | `maintenance` | High | Not started |
| 7 | Plugin manager | `plugins` | High | Not started |
| 8 | Build and packaging manager | `builds` | High | Not started |
| 9 | Performance monitoring | `monitoring` | Medium | Not started |
| 10 | Automation center | `automation` | Medium | Not started |
| 11 | Migration assistant | `engines` | Medium | Not started |
| 12 | AI assistant | none yet | Optional | Not started |

## Phase 1: projects

Done:

- [x] Scan chosen folders for `.uproject` files, with progress and cancel
- [x] Skip generated folders and engine templates
- [x] Saved index, so startup does not walk the disk
- [x] Engine association, C++ or Blueprint, target platforms, enabled plugins
- [x] Status: unverified, needs attention, broken, missing
- [x] Open through the `.uproject` association, show in file manager, remove from library
- [x] Project size, counted in the background with progress and stop, and kept
- [x] Renderer, graphics API, packaging configuration and source control (Git, Perforce,
  Subversion), read from the project's own files and left out when a file does not say
- [x] Projects Unreal Editor remembers opening, imported from each installed editor's settings
- [x] Whole drives, including external ones, offered as scan folders
- [x] Projects that share a name are flagged, since they may be copies
- [x] Open the Visual Studio solution, shown only when one has been generated, and Rider or
  VS Code when they are installed
- [x] Copies of one project are recognised by the project id Unreal stores in `DefaultGame.ini`,
  which a copied folder keeps, as well as by a shared name
- [x] The library looks for new projects on its own: once at startup and when the window comes
  back after 15 minutes, quietly, and only reports when something new was found
- [x] Launching verified. The `.uproject` association resolves to an existing
  `UnrealVersionSelector.exe`, and a project made by the app opened in a real Unreal Editor 5.9
  window through the app's own launcher, loaded its default level and stayed responsive

Status meanings: **Healthy** looks valid after inspection, **Needs attention** has missing
dependencies or configuration issues, **Broken** has a missing engine or invalid structure,
**Unverified** has not been fully inspected. Until Phase 5 exists, nothing is shown as Healthy.

Left:

- [ ] Clicking Open in the finished UI was not exercised by hand. The pieces behind it were
- [ ] Near-copies that were edited apart. A copy is recognised only while it keeps the project id

## Phase 2: engines

Done:

- [x] Find engines from the install manifest and the registry (installed engines and source
  builds), without Epic Games Launcher. Stale registry entries on a present drive are dropped.
- [x] Add an engine folder by hand, remove it again
- [x] Show version, kind (prebuilt or source build), location and size of each engine
- [x] Report missing folders, a missing editor, an unbuilt source tree, a missing version file
- [x] Match each project's `EngineAssociation` to an engine, and say when none matches
- [x] Open a project with a chosen engine, by running that engine's editor directly
- [x] Detect Visual Studio, the C++ x64 build tools and Windows SDKs
- [x] Platform SDKs beyond Windows: Android (SDK, NDK, JDK) and the Linux cross-compile toolchain.
  Apple platforms need a Mac, so they are not listed
- [x] Repair a broken association: the `.uproject` change is previewed as a diff, the file is
  copied first, only the one value changes, and any copy can be restored
- [x] A compatibility check for a project and an engine: an older engine is blocked, a newer one
  is a caution that says to copy the project first, and a C++ project without build tools is noted
- [x] Engine shortcuts: start the editor with no project, and Unreal Frontend

Left:

- [ ] Verify launching with a source build. This machine has none
- [ ] Platform SDK versions are not checked against what each engine expects, only that the
  pieces exist

Launcher engines and source builds are different kinds. A source build needs a build step and has
no install manifest entry.

## Phase 3: creation wizard

Projects are made from the templates an engine ships in its `Templates` folder, by following each
template's own `Config/TemplateDefs.ini` (what to skip, which folders and files to rename, which
text to replace, which shared content packs to merge). Nothing needs Unreal Editor or Epic Games
Launcher.

Done:

- [x] Templates read from the chosen engine, Blueprint and C++ versions paired, grouped by the
  engine's own categories (Games, Architecture, Simulation, and so on)
- [x] Name, location and engine, with the name and path rules checked by the backend
- [x] Blueprint or C++, deferred or forward rendering, hardware ray tracing
- [x] `.uproject` written with the engine association, tab indented like Unreal's own
- [x] Git repository with an Unreal `.gitignore`, and a README
- [x] Progress, cancel, and rollback: a failed or stopped creation removes exactly what it wrote
- [x] The new project is added to the library and can open straight away
- [x] Custom templates: save a library project as a template (Content, Config, Source and
  Plugins, without Binaries, Intermediate, Saved and DerivedDataCache) and start new projects from
  it. Saved templates live in UEManager's data folder in Epic's layout, so creation uses the same
  code. A C++ template renames the module through the source, with the redirect Unreal needs for
  its Blueprints, so a common name such as Game is refused. Each project made from a template gets
  its own project id
- [x] Starting level: a template's levels are listed and one can be chosen, which is how a
  template's variants are picked. The First Person template ships a level per variant, and each
  level names its own game mode
- [x] Target platforms, written to the descriptor, and an empty Content folder for templates
  without content
- [x] A Perforce ignore file (`.p4ignore`), with what is left for the person to do
- [x] A configuration profile can be applied to the new project. It goes through the Phase 4
  service, so it is backed up and previewable later, and the renderer and ray tracing choices on
  the form win over it
- [x] Renaming a C++ module writes the `ActiveGameNameRedirects` that keep Blueprint parent
  classes working, as Unreal Editor does

Left:

- [ ] Starter Content. This engine ships no Starter Content pack, so no option is shown
- [ ] Creating a Perforce depot. A depot cannot be initialised from here

## Phase 4: configuration center

Settings live in `DefaultEngine.ini`, `DefaultGame.ini` and `DefaultEditor.ini`. The registry lists 42 settings, and
each one was checked against Unreal Engine 5.9: the key exists in the engine, the section matches
Epic's own `Base*.ini` and templates, and the choices match the engine's help text. Anything not
in the registry is never written.

Done:

- [x] A line-preserving INI document (`config/ini.rs`) that changes single keys and keeps
  comments, order, line endings, the byte order mark and unknown keys
- [x] A settings registry (`config/registry.rs`): file, section, key, type, valid range, first
  engine version, whether a restart is needed, engine default where `Base*.ini` states one, and an
  explanation. Categories: rendering, graphics, performance, memory, physics, audio, networking,
  packaging
- [x] Profiles (`config/profiles.rs`): Cinematic Quality, Balanced, Performance, Development.
  A test checks every profile value against its setting's range and that no profile selects Lumen
  with distance fields off
- [x] Current values read from the project, shown with the explanation and a staged new value
- [x] Compatibility: a setting newer than the project's engine is disabled, and a combination
  that cannot work (Lumen without distance fields or ray tracing, MSAA without forward shading,
  substep settings without substepping) is flagged before applying
- [x] Preview with a line diff of each file. Applying is built from the same preview, so what is
  shown is what is written, and a file that changed in between stops the write
- [x] Backup before every write (both files, with a record of which existed), atomic writes, and
  restore with its own preview. A restore is backed up first, so it can be undone
- [x] The Configuration Center screen, with profiles, grouped settings, review and backups

- [x] `DefaultEditor.ini` settings, default levels, and a graphics API choice
- [x] A hardware-aware suggestion: memory and the best graphics card are read, and the suggested
  profile comes with the reason
- [x] A warning when Unreal Editor has the project open, since it can overwrite changed files
- [x] Backups can be deleted, after a confirmation. Phase 6 will add retention rules

Left:

- [ ] `ConsoleVariables.ini` and per-platform files. A project has no `ConsoleVariables.ini` of
  its own, so cvars go in `[SystemSettings]`, and per-platform settings are not in the registry
- [ ] Every setting is checked before it is added, so the registry has 42 settings and grows only
  as each one is verified against the engine

## Phases 5 and 6: health, cleaning, backups

**Health report** with a score out of 100, a status and a recommended action per finding. The
score is only shown once the checks behind it have run. It covers: missing plugins or engine,
invalid descriptor, missing sources, broken asset references where detectable, bad configuration, missing SDKs, outdated
settings, oversized or excessive intermediate folders, missing Git LFS, risky plugins.

**Cleaner** with a preview: `Intermediate`, `Saved`, `DerivedDataCache`, `Binaries`, temporary
build files, shader caches, crash reports, old packaged builds. Classify files first. Assets,
source, configuration and user content are never removed automatically.

**Backups:** full, incremental and scheduled; automatic before config changes and migration;
restore single files or whole projects; compression, verification, exclusion rules, external and
custom destinations.

## Phases 7 to 11

- **Plugins:** list project and engine plugins, enable or disable, metadata, versions,
  compatibility, missing dependencies, import, backup.
- **File explorer:** an Unreal-aware view of Content, Config, Source, Plugins, Build, docs, Saved
  and Intermediate, with folder sizes and logs.
- **Build and packaging:** compile, cook and package through UnrealBuildTool and AutomationTool;
  configurations, architectures, output folders, logs, durations, failures, profiles, build
  comparison.
- **Monitoring:** CPU, GPU, temperatures, RAM, VRAM, disk, editor memory, build and shader
  progress, history.
- **Automation:** triggers and actions such as check health before launch, back up before
  migration, init Git after creation, weekly cleanup, validate before packaging. A visual editor
  later.
- **Migration:** compare versions, check plugins and deprecated settings, back up, open with the
  target engine, track status. Unreal's own upgrade process converts the assets.

## Phase 12: AI assistant (optional)

Explains settings, build errors and crash logs, recommends changes for the hardware and game type,
and drafts documentation. It explains each recommendation and never rewrites configuration without
approval.

## Later ideas

Project snapshots (configuration, engine association, plugins, metadata), hardware profiles from
the detected CPU, GPU, RAM and VRAM, genre presets, multi-project workspace (project plus IDE,
docs and reference folders), engine compatibility matrix, storage analyzer, command palette,
portable mode, light and custom themes, a community plugin catalog.

## Overview dashboard

Built once the screens behind it exist, and customizable. Sections: recent projects, installed
engines, project health, disk usage, recent activity, quick actions, background tasks.

## Releases and updates

- Releases are built by GitHub Actions (`.github/workflows/release.yml`) when a tag such as
  `v0.2.0` is pushed. It checks that the tag matches the version in `package.json`,
  `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, runs the tests, builds the Windows
  installer, signs the update and publishes the release with `latest.json`. A tag containing a
  dash, such as `v0.2.0-beta.1`, is a pre-release and is not offered to stable installs.
- `pnpm version:set 0.2.0` sets the version in all three files.
- Updates are silent. The app checks `releases/latest/download/latest.json` at startup and every
  four hours, downloads a newer release in the background, verifies it against the public key in
  `tauri.conf.json`, and installs it without windows or prompts when the app is closed. The bottom
  bar also offers "Restart now". Nothing is said when a check fails, unless the person asked for
  the check from the app menu.
- Two repository secrets are needed: `TAURI_SIGNING_PRIVATE_KEY` (the contents of the private key
  file) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (empty for the key made here). Losing the
  private key means installed copies can no longer be updated, so keep a copy.
- `.github/workflows/ci.yml` runs the frontend build, `cargo fmt --check`, clippy and the tests on
  every push to `main` and every pull request.
- The installers are not code signed, so Windows SmartScreen warns on first run. Update packages
  are signed with the updater key, which is separate.

## Architecture

```
React + TypeScript   UI, state (Zustand), styling (Tailwind)
        | Tauri commands and events
Rust + Tauri 2       filesystem, SQLite (SQLx), processes, INI, Git, monitoring
```

Tables today: `scan_roots`, `projects`, `engines`. Configuration backups are files under the app
data folder (`config-backups/<project id>/`), not rows. Schema changes go in new files under
`src-tauri/migrations/`.

Planned additions when their phase needs them: shadcn/ui, Motion, Recharts, a background task
manager shared by scans, backups, cleaning and builds.

Planned navigation, in three groups. An entry appears only once its screen works.

- Workspace: Overview, Projects, Create Project, Engine Manager.
- Development: Configuration Center, Performance, Plugins, Build and Packaging.
- Maintenance: Project Health, Storage Cleaner, Backup and Restore, Automation.
- Settings sits apart from the groups.

Visual direction is in [DESIGN.md](DESIGN.md).
