## Context

Lazel's CLI lives in [`src/main.rs`](../../../src/main.rs) (`clap` derive subcommands) with command handlers in [`src/commands/`](../../../src/commands/mod.rs). Workspace discovery and strict TOML validation (`#[serde(deny_unknown_fields)]`, `valid_name`, upward `find_root`) live in [`src/workspace.rs`](../../../src/workspace.rs), and cross-platform filesystem safety checks (regular files, symlinks, Windows reparse points, atomic temp-file staging with `tempfile`) are established in [`src/cache.rs`](../../../src/cache.rs) and [`src/commands/update.rs`](../../../src/commands/update.rs).

See [proposal.md](proposal.md) for motivation and [specs/workspace-init/spec.md](specs/workspace-init/spec.md) for the full behavioral contract.

## Goals / Non-Goals

**Goals:**
- Implement `lazel init` with zero new crate dependencies in `Cargo.toml` / `Cargo.lock`.
- Guarantee every generated `lazel.toml` passes `Workspace::load` without error on macOS, Linux, and Windows.
- Keep detection deterministic, root-only, and fast (direct filesystem metadata checks only).
- Ensure writes never clobber existing configs without `--force`, never follow symlinks or Windows reparse points, and never leave a partially written `lazel.toml`.

**Non-Goals:**
- Discovering sub-projects or expanding Cargo/JS workspace members (multi-project discovery belongs to roadmap milestone #6 in `PLAN.md`).
- Parsing `package.json`, `Cargo.toml`, or `pyproject.toml` contents to import user-defined scripts or metadata.
- Interactive terminal prompts or modifying `.gitignore` or other repository files.

## Decisions

### Wire `Init` with `clap::ValueEnum` in `src/main.rs` and `src/commands/init.rs`

Add `Commands::Init { path: Option<PathBuf>, lang: Option<InitLanguage>, force: bool }` in `src/main.rs` and export `pub mod init;` from `src/commands/mod.rs`. Model `--lang` with `#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]` using canonical values `rust`, `js`, `python`, `go`, and `generic`, with Clap `#[value(alias = "...")]` for `ts`, `javascript`, `typescript`, `node`, and `py`.

*Alternative considered:* Parsing `--lang` manually from a `String`. Rejected because `ValueEnum` provides built-in `--help` documentation, case-insensitive/alias handling, clear invalid-value diagnostics, and exhaustive matching.

### Detect languages and lockfiles via direct root metadata checks

Inspect only immediate paths under the resolved target directory using `fs::metadata(dir.join(name)).is_ok_and(|m| m.is_file())` (accepting symlinked marker files while rejecting directories that happen to share a marker filename):
- Evaluate markers for `rust`, `js`, `python`, and `go` in a fixed order and collect all matches.
- When `--lang` is omitted: `1` match selects that language; `> 1` matches return an error listing the detected canonical language names and suggesting `--lang`; `0` matches fall back to `generic` with a stderr notice (`lazel: no supported language detected; using generic template`).
- When `--lang` is specified (including `generic`): use it directly without marker-ambiguity failure.
- For `js` and `python`, inspect root lockfiles using deterministic precedence (`pnpm-lock.yaml` → `pnpm`, `yarn.lock` → `yarn`, `bun.lock` or `bun.lockb` → `bun`, else `npm`; `uv.lock` → `uv run`, `poetry.lock` → `poetry run`, else direct tool commands).

*Alternative considered:* Parsing manifests (`package.json` scripts via `serde_json`, `pyproject.toml` via `toml`). Rejected to avoid adding a JSON dependency, avoid coupling boilerplate to fragile project-specific scripts, and keep `lazel.toml` as an explicit, human-owned source of truth.

### Resolve target canonically and share `workspace::valid_name`

Resolve the target directory (`path` or `env::current_dir()`), verify it exists and is a directory via `fs::metadata`, and canonicalize it before deriving the project name or walking ancestors. Canonicalizing ensures invocations like `lazel init .` or `lazel init ../my-service` derive the real folder name rather than `.` or `..`.

Expose `pub(crate) fn valid_name(name: &str) -> bool` in `src/workspace.rs` and reuse it in `src/commands/init.rs`. Sanitize the directory basename by lowercasing ASCII letters, replacing contiguous characters outside `[a-z0-9_-]` with a single `-`, trimming leading/trailing `-` and `_`, and falling back to `"app"` whenever `!workspace::valid_name(&candidate)`.

*Alternative considered:* Duplicating identifier checks or hardcoding `app`. Sharing `valid_name` guarantees zero drift with `Workspace::load`, while deriving from the directory name yields readable selectors (`<repo>:test`) out of the box.

### Render hand-formatted TOML templates and validate every variant in tests

Emit readable, hand-formatted TOML strings rather than `toml::to_string_pretty`, because serialized structs cannot preserve the per-language commented caching hints (`# cache = true`, `# inputs`, `# outputs`, `# env`) or the `.lazel/` `.gitignore` reminder. Since `project` is guaranteed to satisfy `valid_name` (`[a-z][a-z0-9_-]*`), bare TOML table headers (`[projects.{project}]`, `[projects.{project}.tasks.{task}]`) are always syntactically valid without quoting.

Keep all tasks uncached by default because enabling `cache = true` clears the task environment down to `PATH` (and Windows system defaults), which breaks common toolchains (`cargo`, `go`, `uv`, `npm`) until per-repo `env` and non-overlapping `outputs` are declared.

Every `(Language, Toolchain)` template variant will be parsed and validated via `Workspace::load` in unit tests so future changes to `Config` or `TaskConfig` cannot silently break `lazel init`.

### Write `lazel.toml` with exclusive creation and safe atomic overwrite

Validate the target destination `lazel.toml` before writing:
- Inspect `fs::symlink_metadata(&dest)`.
- If an entry exists and `--force` is false: return an error naming the existing file without touching it.
- If an entry exists and `--force` is true: verify `metadata.is_file()` (rejecting directories and symlinks) and, on Windows, reject reparse points (`metadata.file_attributes() & 0x400 == 0`, matching `src/commands/update.rs` and `src/cache.rs`).
- Without `--force`: create the file with `File::options().write(true).create_new(true)` (closing TOCTOU races and preventing symlink following), write contents, and sync.
- With `--force`: stage contents into a `tempfile::NamedTempFile::new_in(&target_dir)`, sync, and atomically replace `dest` via `persist(&dest)`.

After writing (or before final summary), check `canonical_target.ancestors().skip(1)` with `fs::symlink_metadata(ancestor.join("lazel.toml"))`. If any ancestor contains `lazel.toml`, emit a stderr warning naming the nearest ancestor path. Print progress/notices/warnings to stderr (`lazel: ...`) and the concise completion line to stdout (consistent with `src/commands/update.rs`).

## Risks / Trade-offs

- **Default commands assume ecosystem tools are installed** → `cargo clippy`, `ruff`, or `pytest` may not be installed in every repo, so starter tasks are intentionally simple, uncached, and easy to edit directly in `lazel.toml`.
- **Multiple lockfiles for the same language** (e.g., stale `package-lock.json` beside `pnpm-lock.yaml`) → Deterministic precedence favors dedicated lockfiles (`pnpm` > `yarn` > `bun` > `npm`; `uv` > `poetry` > direct) and the summary names the chosen template/runner so users notice immediately if they want to adjust it.
- **Schema drift between templates and `Workspace::load`** → Covered directly by unit tests loading every rendered template variant through `Workspace::load`.
- **Windows replacement semantics under file locks** → Using `tempfile::NamedTempFile::new_in` + `persist` keeps the original `lazel.toml` intact if replacement fails and surfaces an `anyhow` error on stderr.
