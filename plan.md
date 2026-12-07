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
| 1 | Project discovery, library, launching | `projects` | Critical | In progress |
| 2 | Engine detection and management | `engines` | Critical | In progress |
| 3 | Project creation wizard | `projects` | Critical | In progress |
| 4 | INI editor and optimization profiles | `config` | Critical | In progress |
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

Status meanings: **Healthy** looks valid after inspection, **Needs attention** has missing
dependencies or configuration issues, **Broken** has a missing engine or invalid structure,
**Unverified** has not been fully inspected. Until Phase 5 exists, nothing is shown as Healthy.

Left:

- [ ] Verify opening a project on a machine with Unreal installed
- [ ] Detect all drives, including external drives and custom folders
- [ ] Project size, calculated in the background
- [ ] Renderer, rendering API, build configuration, source control
- [ ] Projects recorded by Epic Games Launcher and recently opened projects
- [ ] Duplicate project detection, then near-identical copies
- [ ] Flag missing or invalid project references in the library
- [ ] Periodic incremental refresh of the index
- [ ] Open a project in an IDE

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

Left:

- [ ] Repair a broken association. This edits the `.uproject`, so it needs a preview and a backup
- [ ] Platform SDKs beyond Windows
- [ ] Custom engine build shortcuts and a compatibility checker
- [ ] Verify launching with a source build, which this machine does not have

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
- [x] Renaming a C++ module writes the `ActiveGameNameRedirects` that keep Blueprint parent
  classes working, as Unreal Editor does

Left:

- [ ] Template variants, such as the First Person arena shooter
- [ ] Starter Content. This engine ships no Starter Content pack, so no option is shown
- [ ] Perforce. A depot cannot be initialised from here, so only Git is offered
- [ ] Target platform choices, a configuration profile and default maps, once Phase 4 exists
- [ ] Open a created project in a real editor window. A headless run (`UnrealEditor-Cmd -nullrhi`)
  initialised a generated project exactly as it did an unmodified copy of Epic's template, and
  both then crashed on the first tick inside the engine, so that run proves loading but not more

## Phase 4: configuration center

Done: a line-preserving INI document (`config/ini.rs`) that changes single keys and keeps
comments, order, line endings and unknown keys. Phase 3 uses it for rendering options.

- Categories: rendering, performance, graphics, memory, physics, audio, networking, packaging.
- Profiles: Cinematic Quality, Balanced (default), Performance, Development.
- Settings live in different files (`DefaultEngine.ini`, `DefaultGame.ini`, `DefaultEditor.ini`,
  `ConsoleVariables.ini`) and depend on the engine version.
- Apply flow: detect version, read config, find applicable settings, explain each one, show current
  and proposed values, check compatibility, back up, apply, allow restore.
- Preserve comments, formatting and unknown keys. A parse and rewrite of the whole file is not
  acceptable.
- Include a diff viewer.
- A settings registry describes each setting: file, section, key, type, valid range, applicable
  engine versions, an explanation and the profiles that set it. Unknown keys are left alone.
- Restore returns a file to a previous backup.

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

## Architecture

```
React + TypeScript   UI, state (Zustand), styling (Tailwind)
        | Tauri commands and events
Rust + Tauri 2       filesystem, SQLite (SQLx), processes, INI, Git, monitoring
```

Tables today: `scan_roots`, `projects`, `engines`. Schema changes go in new files under
`src-tauri/migrations/`.

Planned additions when their phase needs them: shadcn/ui, Motion, Recharts, a background task
manager shared by scans, backups, cleaning and builds.

Planned navigation, in three groups. An entry appears only once its screen works.

- Workspace: Overview, Projects, Create Project, Engine Manager.
- Development: Configuration Center, Performance, Plugins, Build and Packaging.
- Maintenance: Project Health, Storage Cleaner, Backup and Restore, Automation.
- Settings sits apart from the groups.

Visual direction is in [DESIGN.md](DESIGN.md).
