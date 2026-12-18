## Why

Starting a Lazel workspace currently requires writing `lazel.toml` by hand and remembering its strict schema and task conventions. Adding `lazel init` gives developers a fast, predictable way to scaffold a valid starter `lazel.toml` tailored to the language at the repository root while keeping `lazel.toml` as the single source of truth.

## What Changes

- Add a non-interactive `lazel init [PATH] [--lang <LANG>] [--force]` subcommand that inspects an existing target directory (defaulting to the current working directory) and writes a starter `lazel.toml`.
- Detect the root language from standard root markers for Rust (`Cargo.toml`), JavaScript/TypeScript (`package.json`), Python (`pyproject.toml`, `setup.py`, `requirements.txt`), and Go (`go.mod`), and refine JS/TS and Python starter commands using lockfile presence (`pnpm-lock.yaml`, `yarn.lock`, `bun.lock`/`bun.lockb`, `uv.lock`, `poetry.lock`).
- Fail without writing when multiple supported language markers exist in the target directory unless `--lang` is supplied, and fall back to a valid `generic` starter template (with a stderr notice) when no supported marker is present.
- Emit a single `[projects.<name>]` entry with `dir = "."` whose project name is derived and sanitized from the target directory basename (falling back to `app`), cross-platform starter tasks that work uncached by default, and language-tailored commented caching hints (including a `.lazel/` ignore reminder).
- Preserve any existing `lazel.toml` unless `--force` is passed (refusing to overwrite directories, symlinks, or Windows reparse points), leave `.gitignore` and all other files untouched, and warn on stderr if an ancestor directory already contains a `lazel.toml`.

## Capabilities

### New Capabilities

- `workspace-init`: CLI interface, root-only language and lockfile detection, project-name sanitization, cross-platform boilerplate generation, overwrite safety, and ancestor-workspace warnings for `lazel init`.

### Modified Capabilities

## Impact

- Add the `Init` subcommand in `src/main.rs`, export `init` in `src/commands/mod.rs`, and implement initialization in `src/commands/init.rs` (sharing identifier validation with `src/workspace.rs` and validating generated configs against `Workspace::load` in tests).
- No new crate dependencies in `Cargo.toml` or `Cargo.lock`, and no breaking changes to existing `lazel.toml` files, `lazel run`, or `lazel update`.
- Add unit tests under `tests/unit/` and cross-platform CLI integration tests under `tests/`, and document `lazel init` in `README.md` and `CHANGELOG.md`.
