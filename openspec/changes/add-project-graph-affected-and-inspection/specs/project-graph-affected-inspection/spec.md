# Project Graph, Affected Runs, and Inspection

## Requirements

### Requirement: Project Dependency Graph and Validation
Workspaces SHALL support optional `depends_on` lists on `[projects.<name>]` referencing other project names in the same workspace. Lazel SHALL validate the project graph separately from the task graph before expanding task dependencies, rejecting unknown project names, self-dependencies, and project dependency cycles.

#### Scenario: Project cycle is rejected before execution
- **WHEN** `project-a` depends on `project-b` and `project-b` depends on `project-a`
- **THEN** `Workspace::load` fails with a clear project dependency cycle error before launching any tasks

### Requirement: Task Dependency Expansion
Task `depends_on` entries SHALL support `^<task>`, `<project>:<task>`, and bare `<task>` (same-project shorthand). For `^<task>`, Lazel SHALL traverse direct project dependencies in declaration order, descending through intermediary projects that do not define `<task>` and stopping at projects that define `<task>`, deduplicating resulting edges. Expanded task graphs SHALL be validated with the existing task cycle and existence checks.

#### Scenario: Caret dependency traverses intermediary without matching task
- **WHEN** `app` depends on `mid`, `mid` depends on `core`, `app` and `core` define `build`, and `mid` does not define `build`
- **THEN** `app:build` with `depends_on = ["^build"]` expands to depend on `core:build`

#### Scenario: Caret dependency stops at defining dependency
- **WHEN** `app` depends on `mid`, `mid` depends on `core`, and all three define `build`, while `mid:build` has no `depends_on`
- **THEN** `app:build` with `depends_on = ["^build"]` expands to depend on `mid:build` only

### Requirement: Workspace Shared Root Inputs
Workspaces SHALL support an optional `[workspace]` table with `inputs = [...]` containing workspace-relative glob patterns. Shared root inputs SHALL be hashed into cacheable task fingerprints and SHALL mark all projects affected when matched by `--affected`. Changes to `lazel.toml` SHALL implicitly affect all projects.

#### Scenario: Shared root input affects all projects and invalidates cache
- **WHEN** a file matching `[workspace].inputs` changes
- **THEN** `--affected` selects all projects and cacheable tasks experience a cache miss

### Requirement: Affected Task Selection
`lazel run` SHALL support `--affected`, `--base <REF>`, and `--head <REF>` (`--base` requires `--affected`; `--head` requires `--base`).
- With neither `--base` nor `--head`, Lazel SHALL diff `HEAD` against the working tree plus untracked non-ignored files.
- With `--base` only, Lazel SHALL diff `<base>` against the working tree plus untracked non-ignored files.
- With both `--base` and `--head`, Lazel SHALL diff `<base>...<head>` (falling back to `<base>..<head>` when no merge-base exists).
- Renames SHALL consider both old and new paths; deletions SHALL map by deleted path.
- Directly affected projects SHALL expand to their reverse dependents in the project graph, intersect with `--filter` if present, select matching tasks, and pull in all task prerequisites needed to run them.
- When Git is unavailable, the workspace is not a Git repository, or the requested refs/history cannot be resolved, Lazel SHALL warn on stderr and conservatively treat all projects as affected.
- When `--affected` resolves cleanly to zero matching tasks, Lazel SHALL exit with status `0` without running commands.

#### Scenario: Changing a shared project selects its dependents but leaves unrelated projects idle
- **WHEN** a file inside `shared` changes, `app` depends on `shared`, and `other` is independent
- **THEN** `lazel run --affected build` runs `shared:build` and `app:build` and does not run `other:build`

### Requirement: Dry-Run and Graph Inspection
`lazel run` SHALL support `--dry[=text|json]` and `--graph[=PATH]` (mutually exclusive) using the exact same resolved plan as execution, launching no commands.
- `--dry=json` SHALL emit structured JSON on stdout containing selected tasks in execution order, their dependencies, cache/interactive metadata, and selection reasons.
- `--graph` SHALL emit Graphviz DOT to stdout (when no path or `-` is given) or write it to `<PATH>`.

#### Scenario: Dry-run JSON matches execution plan without running commands
- **WHEN** `lazel run --dry=json build` is invoked
- **THEN** no recipes are executed and stdout contains valid JSON listing the exact tasks, dependency edges, and selection reasons

### Requirement: Run Summary and Bounded Cached Log Replay
- Normal `lazel run` executions SHALL print a concise summary to stderr on completion, failure, or cancellation, reporting per-task durations and outcomes (passed, failed, skipped/canceled, cache hit/miss/bypass) and total wall time without printing environment values or secrets.
- Cacheable noninteractive tasks with `capture_logs = true` (the default) SHALL capture bounded stdout and stderr (up to 1 MiB per stream) while streaming live output unobstructed, store captured logs verified in `.lazel/cache/`, and replay them on cache hits.
- Tasks MAY set `capture_logs = false` to disable log capture and replay for sensitive output.

#### Scenario: Cache hit replays captured logs unless disabled
- **WHEN** a cacheable task prints to stdout and stderr and succeeds, and runs again as a cache hit
- **THEN** the second run replays the captured stdout and stderr unless `capture_logs = false` is configured
