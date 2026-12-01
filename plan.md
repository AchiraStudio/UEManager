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

The three priorities, in order: project management, configuration intelligence, project
maintenance.

## Milestones

| Phase | Area | Rust module | Priority | State |
| --- | --- | --- | --- | --- |
| 1 | Project discovery, library, launching | `projects` | Critical | In progress |
| 2 | Engine detection and management | `engines` | Critical | Next |
| 3 | Project creation wizard | `projects` | Critical | Not started |
| 4 | INI editor and optimization profiles | `config` | Critical | Not started |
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

Left:

- [ ] Verify opening a project on a machine with Unreal installed
- [ ] Detect all drives
- [ ] Project size, calculated in the background
- [ ] Renderer, rendering API, build configuration, source control
- [ ] Projects recorded by Epic Games Launcher and recently opened projects
- [ ] Duplicate project detection
- [ ] Periodic incremental refresh of the index
- [ ] Open a project in an IDE

## Phase 2: engines

- [ ] Find launcher installs and source builds, and add custom locations
- [ ] Show location, version and size of each engine
- [ ] Associate projects with engines and repair broken associations
- [ ] Launch with a chosen engine, without relying on the file association
- [ ] Report missing engines and installation problems
- [ ] Detect Visual Studio, C++ toolchains and platform SDKs
- [ ] Custom engine build shortcuts and a compatibility checker

## Phase 3: creation wizard

- Templates: Blank, First Person, Third Person, Top Down, Vehicle, VR, Architecture, Simulation,
  custom.
- Options: name, location, engine, Blueprint or C++, target platforms, deferred or forward
  rendering, ray tracing, starter content, Git, Perforce or none.
- Generate folders, `.gitignore`, README and a configuration profile, set default maps, then open
  the project.
- Custom templates carry a person's own input, weapon, character, material and config setup.

## Phase 4: configuration center

- Categories: rendering, performance, graphics, memory, physics, audio, networking, packaging.
- Profiles: Cinematic Quality, Balanced (default), Performance, Development.
- Settings live in different files (`DefaultEngine.ini`, `DefaultGame.ini`, `DefaultEditor.ini`,
  `ConsoleVariables.ini`) and depend on the engine version.
- Apply flow: detect version, read config, find applicable settings, explain each one, show current
  and proposed values, check compatibility, back up, apply, allow restore.
- Preserve comments, formatting and unknown keys. A parse and rewrite of the whole file is not
  acceptable.
- Include a diff viewer.

## Phases 5 and 6: health, cleaning, backups

**Health report** with a score and actions: missing plugins or engine, invalid descriptor, missing
sources, broken asset references where detectable, bad configuration, missing SDKs, outdated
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

Project snapshots, hardware profiles, genre presets, multi-project workspace, engine
compatibility matrix, storage analyzer, command palette, portable mode, light and custom themes,
a customizable overview dashboard, a community plugin catalog.

## Architecture

```
React + TypeScript   UI, state (Zustand), styling (Tailwind)
        | Tauri commands and events
Rust + Tauri 2       filesystem, SQLite (SQLx), processes, INI, Git, monitoring
```

Tables today: `scan_roots`, `projects`. Schema changes go in new files under
`src-tauri/migrations/`.

Planned additions when their phase needs them: shadcn/ui, Motion, Recharts, a background task
manager shared by scans, backups, cleaning and builds.

Planned navigation: Overview, Projects, Create Project, Engine Manager, Configuration Center,
Performance, Plugins, Build and Packaging, Project Health, Storage Cleaner, Backup and Restore,
Automation, Settings. An entry appears only once its screen works.

Visual direction is in [DESIGN.md](DESIGN.md).
