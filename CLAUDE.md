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

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.

<!-- rtk-instructions v2 -->
# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.
<!-- /rtk-instructions -->