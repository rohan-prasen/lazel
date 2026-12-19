# Design: Project dependency graph, affected runs, and inspection

## Overview

Milestone 3 extends `Workspace`, `Plan`, `LocalCache`, and `commands::run` cleanly without duplicating graph resolution or breaking existing `lazel.toml` files.

## Configuration & Graph (`src/workspace.rs`)

- `Config` gains an optional `workspace: WorkspaceConfig` (`inputs: Vec<String>`) and `ProjectConfig` gains `depends_on: Vec<String>`.
- `TaskConfig` gains `capture_logs: bool` (defaults to `true`).
- `Workspace::load` validates:
  1. `[workspace].inputs` as safe workspace-relative globs (reusing `cache::parse_glob` helpers; disallowing `.git` / `.lazel`).
  2. Project graph: every `depends_on` entry exists, no self-dependencies, and no cycles in the project graph (DFS with 3-state coloring).
  3. Task dependency expansion: for each task, expand each entry in `depends_on`:
     - `^<name>`: BFS/DFS in declaration order through project dependencies; if a dependency project defines `<name>`, record `<dep>:<name>` and do not descend through it; otherwise continue into its dependencies. Deduplicate while preserving first-seen order.
     - `<project>:<name>`: keep as-is (validated during task graph traversal).
     - `<name>`: rewrite to `<this_project>:<name>`.
  4. Project reverse-dependent index (`project_dependents`) and project relative directories (`projects: BTreeMap<String, ProjectInfo>`) are stored on `Workspace` for `--affected`.

## Affected Detection (`src/affected.rs`)

- Uses `std::process::Command::new("git")` in `workspace.root` (no new external crate needed).
- Resolves `git rev-parse --show-toplevel` to compute the prefix from Git repo root to `workspace.root` so monorepos in subdirectories work too.
- Collects changed paths with `-z` (NUL-delimited) to handle spaces and non-ASCII paths safely:
  - `--base` + `--head`: `git diff --name-status -M -z <base>...<head>` (fallback to `<base>..<head>` on merge-base failure).
  - `--base` only: `git diff --name-status -M -z <base>` + `git ls-files --others --exclude-standard -z`.
  - Neither: `git diff --name-status -M -z HEAD` + `git ls-files --others --exclude-standard -z`.
- For renames (`R...`) and copies (`C...`), both source and destination paths are recorded.
- Maps workspace-relative paths:
  - `lazel.toml` or matching `[workspace].inputs` -> marks all projects affected with reason `affected:shared-input`.
  - Otherwise finds the most-specific owning project(s) whose `dir` is a prefix of the path (with `.` matching files not claimed by a more specific nested project) -> `affected:direct`.
  - Expands directly affected projects via reverse project edges -> `affected:dependent`.
- On any Git error (not a repo, missing ref, unborn HEAD, shallow missing history), warns on stderr and returns all projects with reason `affected:fallback`.

## Planning & Inspection (`src/workspace.rs`, `src/commands/run/inspect.rs`)

- `Plan` carries `selection_reasons: Vec<Vec<SelectionReason>>` alongside `tasks`, `dependents`, `remaining`, `ready`, plus optional `AffectedReport`.
- `--dry[=text|json]` and `--graph[=PATH]` execute right after `workspace.plan(...)` (and parallel output check if applicable) without acquiring the cache lock or spawning any recipes.
- Uses `serde_json` (already in `Cargo.lock` via `ureq`) for `--dry=json`.

## Run Summary & Bounded Cached Log Replay (`src/cache/store.rs`, `src/commands/run.rs`, `src/commands/run/streams.rs`)

- Cache manifest version bumps to `2` (or adds optional `logs` metadata in `Manifest` with `stdout`/`stderr` SHA-256 + `truncated` flags; keeping `VERSION = 2` ensures clean separation from v1 entries and treats old entries as misses cleanly).
- `CacheConfig` stores `capture_logs: bool`; `fingerprint` hashes `[workspace].inputs` (paths + contents) and `capture_logs` (or keeps `capture_logs` out of fingerprint? Actually, if `capture_logs` flips `false -> true`, not replaying absent logs is fine, and if `true -> false`, we simply don't replay or store logs! Hashing `workspace_inputs` in `lazel-task-v2` ensures shared root input changes invalidate cache keys!).
- Bounded capture: `LOG_LIMIT = 1024 * 1024` (1 MiB per stream).
  - In parallel mode, `streams::start` tees each chunk into an optional bounded `Vec<u8>` buffer while writing labeled lines to stdout/stderr.
  - In serial mode (`concurrency == 1`), when a task is cacheable, `capture_logs == true`, and `!no_cache`, spawn with piped stdout/stderr and tee raw bytes live to stdout/stderr + bounded buffers. Non-cacheable / `--no-cache` / `capture_logs = false` tasks still inherit stdio directly.
  - On cache hit, if `capture_logs == true` and stored logs exist, replay stdout to stdout and stderr to stderr (with `[name] ` prefix in parallel mode, raw bytes in serial mode).
- `RunSummary` tracks wall start time, per-task start/duration/status (`passed`, `failed`, `canceled`, `skipped`, `cache_hit`) and prints a concise summary to stderr before returning (including on failure and Ctrl-C).
