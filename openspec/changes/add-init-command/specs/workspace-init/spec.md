## Purpose

Initialize a valid, language-tailored starter `lazel.toml` in a project root directory so teams can adopt Lazel with `lazel.toml` as the single source of truth without hand-authoring boilerplate from scratch.

## ADDED Requirements

### Requirement: Target directory resolution and minimal side effects

`lazel init [PATH] [--lang <LANG>] [--force]` SHALL execute non-interactively and target `[PATH]` when provided or the current working directory when omitted. The target SHALL resolve to an existing directory before any write occurs. `lazel init` SHALL write only `lazel.toml` inside the target directory and SHALL NOT create or modify `.gitignore` or any other file.

#### Scenario: Initialize current working directory by default

- **WHEN** `lazel init` runs with no `[PATH]` argument in an existing directory without `lazel.toml`
- **THEN** it writes `lazel.toml` in that directory, exits with status `0`, and prints a concise summary of the created file and template

#### Scenario: Initialize an explicit target directory

- **WHEN** `lazel init ./services/api` runs and `./services/api` is an existing directory
- **THEN** it inspects markers in `./services/api`, writes `./services/api/lazel.toml`, and leaves the caller's current directory untouched

#### Scenario: Missing or non-directory target path

- **WHEN** `lazel init` is invoked with a `[PATH]` that does not exist or points to a regular file
- **THEN** it exits with status `1`, reports an error on stderr, and creates no files or directories

#### Scenario: Existing `.gitignore` is untouched

- **WHEN** `lazel init` runs in a directory with or without a `.gitignore` file
- **THEN** `.gitignore` is neither created nor modified

### Requirement: Root-only language and toolchain detection

When `--lang` is omitted, `lazel init` SHALL inspect only direct entries of the target root directory (ignoring subdirectories) for supported language markers:
- Rust: `Cargo.toml`
- JavaScript/TypeScript (`js`): `package.json`
- Python (`python`): `pyproject.toml`, `setup.py`, or `requirements.txt`
- Go (`go`): `go.mod`

When exactly one language matches, `lazel init` SHALL select it. When more than one supported language matches and `--lang` is omitted, `lazel init` SHALL fail with status `1`, list the detected languages on stderr, advise passing `--lang`, and write no file. When no supported language matches and `--lang` is omitted, `lazel init` SHALL fall back to the `generic` template and emit a notice on stderr.

When `--lang <LANG>` is supplied, `lazel init` SHALL accept `rust`, `js` (aliases `ts`, `javascript`, `typescript`, `node`), `python` (alias `py`), `go`, and `generic`, bypassing language-marker ambiguity and fallback detection.

For `js`, `lazel init` SHALL detect the package manager from root lockfiles using deterministic precedence: `pnpm-lock.yaml` (`pnpm`), `yarn.lock` (`yarn`), `bun.lock` or `bun.lockb` (`bun`), defaulting to `npm`. For `python`, `lazel init` SHALL detect the runner from root lockfiles using deterministic precedence: `uv.lock` (`uv run`), `poetry.lock` (`poetry run`), defaulting to invoking tools directly.

#### Scenario: Detect a single root language and ignore subdirectories

- **WHEN** the target root contains `Cargo.toml` and a subdirectory contains `package.json`
- **THEN** `lazel init` detects only Rust and writes the Rust starter `lazel.toml`

#### Scenario: Fail on multiple root language markers

- **WHEN** the target root contains both `Cargo.toml` and `package.json` and `--lang` is omitted
- **THEN** `lazel init` exits with status `1`, lists both detected languages on stderr with a `--lang` hint, and does not create `lazel.toml`

#### Scenario: Explicit language override disambiguates multiple markers

- **WHEN** the target root contains both `Cargo.toml` and `package.json` and `lazel init --lang ts` runs
- **THEN** `lazel init` selects the JavaScript/TypeScript template (using any root JS lockfile) and writes `lazel.toml`

#### Scenario: Fall back to generic template when no marker matches

- **WHEN** the target root contains no supported language markers and `--lang` is omitted
- **THEN** `lazel init` writes the `generic` starter `lazel.toml`, prints a fallback notice on stderr, and exits with status `0`

#### Scenario: Select JavaScript package manager from root lockfile

- **WHEN** `lazel init` runs for a JavaScript/TypeScript project containing `pnpm-lock.yaml`
- **THEN** the generated tasks use `pnpm` commands (`pnpm run build`, `pnpm test`, `pnpm run lint`)

#### Scenario: Select Python runner from root lockfile

- **WHEN** `lazel init` runs for a Python project containing `uv.lock`
- **THEN** the generated tasks use `uv run` commands (`uv run pytest`, `uv run ruff check .`)

### Requirement: Valid, cross-platform starter configuration

Every generated `lazel.toml` SHALL be accepted without error by Lazel's workspace loader, define a single `[projects.<name>]` table with `dir = "."`, and use cross-platform commands compatible with `/bin/sh` on Unix and `cmd.exe` on Windows.

The project identifier `<name>` SHALL be derived from the canonical target directory basename by converting ASCII letters to lowercase, collapsing runs of characters outside `[a-z0-9_-]` into `-`, and trimming leading and trailing `-` or `_` characters. If the resulting string is empty or does not start with an ASCII lowercase letter, `<name>` SHALL fall back to `app`.

Generated tasks SHALL be uncached by default and match the selected template:
- Rust: `build` (`cargo build`), `test` (`cargo test`), `lint` (`cargo clippy --all-targets`)
- JavaScript/TypeScript: `build`, `test`, `lint` for `pnpm` (`pnpm run build`, `pnpm test`, `pnpm run lint`), `yarn` (`yarn build`, `yarn test`, `yarn lint`), `bun` (`bun run build`, `bun test`, `bun run lint`), or `npm` (`npm run build`, `npm test`, `npm run lint`)
- Python: `test` and `lint` using `uv run pytest` / `uv run ruff check .`, `poetry run pytest` / `poetry run ruff check .`, or `pytest` / `ruff check .`
- Go: `build` (`go build ./...`), `test` (`go test ./...`), `lint` (`go vet ./...`)
- Generic: `build` and `test` placeholder `echo` commands plus a commented `depends_on` example

Each generated `lazel.toml` SHALL include language-tailored commented caching hints (`# cache = true`, `# inputs`, `# outputs`, `# env`) and a comment reminding users to add `.lazel/` to `.gitignore` when caching is enabled.

#### Scenario: Generated configuration validates and runs in Lazel

- **WHEN** `lazel init --lang generic` writes `lazel.toml` in a temporary directory and `lazel run build` executes in that directory
- **THEN** `lazel run` loads the generated workspace without error and executes the `build` task cleanly

#### Scenario: Sanitize directory name into a valid project identifier

- **WHEN** `lazel init` runs in a directory named `My.Cool App`
- **THEN** the generated `lazel.toml` defines `[projects.my-cool-app]` with `dir = "."`

#### Scenario: Fall back to `app` for non-identifier directory names

- **WHEN** `lazel init` runs in a directory named `123-demo`
- **THEN** the generated `lazel.toml` defines `[projects.app]` with `dir = "."`

#### Scenario: Tasks default to uncached with commented caching hints

- **WHEN** `lazel init` generates `lazel.toml` for any supported language
- **THEN** no task enables `cache = true` by default, and the file includes commented caching field hints and a `.lazel/` `.gitignore` reminder

### Requirement: Overwrite protection and ancestor workspace diagnostics

If `lazel.toml` already exists in the target directory and `--force` is not set, `lazel init` SHALL fail with status `1`, report that `lazel.toml` already exists, and leave the existing entry untouched.

When `--force` is set, `lazel init` SHALL replace an existing regular `lazel.toml` file safely. If the existing `lazel.toml` entry is a directory, symlink, or Windows reparse point, `lazel init` SHALL fail with status `1` and leave it untouched even when `--force` is passed.

If any strict ancestor directory of the target directory already contains a `lazel.toml` entry, `lazel init` SHALL still write the target `lazel.toml` and emit a warning on stderr identifying the ancestor `lazel.toml` path.

#### Scenario: Refuse to overwrite existing `lazel.toml` without `--force`

- **WHEN** `lazel.toml` already exists in the target directory and `lazel init` runs without `--force`
- **THEN** it exits with status `1`, prints an error naming the existing file, and preserves the original contents

#### Scenario: Overwrite existing regular `lazel.toml` with `--force`

- **WHEN** a regular `lazel.toml` file exists in the target directory and `lazel init --force` runs
- **THEN** it replaces `lazel.toml` with the newly generated configuration and exits with status `0`

#### Scenario: Reject symlink or directory at `lazel.toml` even with `--force`

- **WHEN** `lazel.toml` in the target directory is a symlink or directory and `lazel init --force` runs
- **THEN** it exits with status `1`, reports an error on stderr, and leaves the symlink or directory untouched

#### Scenario: Warn when an ancestor directory already has `lazel.toml`

- **WHEN** a parent directory contains `lazel.toml` and `lazel init` runs in a nested child directory without its own `lazel.toml`
- **THEN** it creates `lazel.toml` in the child directory, emits a stderr warning naming the parent `lazel.toml`, and exits with status `0`
