# Change: Project dependency graph, affected runs, and inspection

## Why

Lazel currently requires every cross-project task edge to be written out by hand as `project:task`, has no way to select only projects impacted by Git changes, offers no dry-run or graph export to inspect a plan before execution, and neither summarizes run outcomes nor replays captured output for cached tasks.

## What Changes

- Add explicit project dependencies (`[projects.<name>].depends_on`) and validate the project graph independently of the task graph (rejecting unknown projects, self-dependencies, and project cycles).
- Expand `^task` dependencies across project dependencies in declaration order, traversing intermediary projects that lack the matching task, alongside existing `project:task` edges and same-project bare `task` shorthand.
- Add optional `[workspace].inputs` for workspace-relative shared root inputs that trigger all projects in `--affected` and feed into cacheable task fingerprints (with `lazel.toml` implicitly affecting all projects).
- Add `--affected`, `--base <REF>`, and `--head <REF>` to `lazel run` to map Git changes (including renames, deletions, and untracked files when diffing against the working tree) to owning projects, expand to reverse dependents, intersect with `--filter`, and include all prerequisites, falling back conservatively to all projects when Git history or range cannot be resolved.
- Add `--dry[=text|json]` and `--graph[=PATH]` to `lazel run` using the exact same validated plan as execution, including selected tasks, dependencies, and selection reasons.
- Add a concise run summary on stderr (durations, cache outcomes, and counts, including on failing or canceled runs, without leaking environment secrets).
- Add bounded stdout/stderr log capture and replay for cacheable noninteractive tasks, with `capture_logs = false` opt-out for tasks with sensitive logs.

## Impact

- Affected specs: `project-graph-affected-inspection` (new)
- Affected code: `Cargo.toml`, `src/main.rs`, `src/workspace.rs`, `src/cache.rs`, `src/cache/store.rs`, `src/commands/run.rs`, `src/commands/run/streams.rs`, new modules for affected/inspection/summary, and tests under `tests/`.
- Compatibility: Existing `lazel.toml` files remain valid; existing serial exit status, environment, and stdout streams are preserved.
