## MODIFIED Requirements

### Requirement: Root-only language and toolchain detection

When `--lang` is omitted, `lazel init` SHALL discover supported ecosystems in the target and its descendant directories using regular manifest files:
- Rust: `Cargo.toml`
- JavaScript/TypeScript (`js`): `package.json`
- Python: `pyproject.toml`, `setup.py`, or `requirements.txt`
- Go: `go.mod`

Each directory and ecosystem pair SHALL contribute at most one project. Multiple matches at the root or in a descendant SHALL NOT cause an ambiguity error. Discovery SHALL skip hidden descendant directories, `node_modules`, `target`, `venv`, `__pycache__`, `dist`, `build`, and descendants rooted at their own Git checkout or `lazel.toml`. Discovery SHALL NOT follow directory symlinks or Windows directory reparse points. If no supported project is found, Lazel SHALL use the generic starter and emit a notice on stderr.

When `--lang <LANG>` is supplied, `lazel init` SHALL accept `rust`, `js` (aliases `ts`, `javascript`, `typescript`, `node`), `python` (alias `py`), `go`, and `generic`, bypass discovery, and generate just the selected template at `dir = "."`, without requiring a marker.

For discovered JS/TS and Python projects, Lazel SHALL choose tools from the closest directory with a recognized ecosystem lockfile, starting at the project and stopping at the target root. Within a directory, JS/TS precedence SHALL be `pnpm-lock.yaml`, `yarn.lock`, then `bun.lock`/`bun.lockb`, then `package-lock.json`; Python precedence SHALL be `uv.lock`, then `poetry.lock`. If no lockfile matches, JS/TS SHALL default to npm and Python SHALL invoke tools directly. Overrides SHALL consider lockfiles only in the target directory.

#### Scenario: Discover root and nested projects across ecosystems

- **WHEN** the target contains `Cargo.toml` and `pyproject.toml`, with `package.json` files under `apps/web` and `apps/ui` and a Python manifest under `packages/api`
- **THEN** init writes one root config with separate Rust and Python projects at `.` and projects at all three child paths, and creates no child configs

#### Scenario: Discover projects below a manifest-free root

- **WHEN** the target has no root markers but contains `apps/web/package.json`
- **THEN** init configures the JS/TS project in `apps/web` and does not generate a generic root project

#### Scenario: Skip unrelated trees

- **WHEN** markers occur only in excluded directories, linked directories, nested Git checkouts, or directories with their own Lazel config
- **THEN** none of them become projects and init emits the generic fallback notice

#### Scenario: Keep the explicit override

- **WHEN** init runs with `--lang ts` in a mixed repository
- **THEN** it generates only one root JS/TS starter and does not discover descendants

#### Scenario: Prefer local tooling before workspace tooling

- **WHEN** the target contains `pnpm-lock.yaml` and `uv.lock`, two JS projects have respectively no lockfile and their own `package-lock.json`, and a Python child has no lockfile
- **THEN** the first JS project uses pnpm, the second uses npm, and the Python project uses `uv run`

### Requirement: Valid, cross-platform starter configuration

Every generated `lazel.toml` SHALL be accepted by Lazel's workspace loader. It SHALL have a deterministic project table for each discovered project or a single table for an override or generic fallback. Working directories SHALL be relative to the target, with `.` used for the target itself. Project IDs SHALL use the existing directory basename sanitization and `app` fallback; collisions SHALL be resolved deterministically in a way that yields valid, unique IDs.

Generated tasks SHALL use the existing ecosystem starter commands (Rust, JS/TS, and Go: build/test/lint; Python: test/lint; generic: build/test placeholders). They SHALL be uncached by default, use commands compatible with the supported platform shells, and include commented caching hints and the existing `.lazel/` ignore reminder. Init SHALL NOT execute any generated command or infer any task or project dependencies.

#### Scenario: Preserve the single root starter

- **WHEN** init finds only a Rust marker at the target root named `My.Cool App`
- **THEN** the config contains one project named `my-cool-app` with `dir = "."` and the Rust starter tasks

#### Scenario: Generate stable IDs and valid paths

- **WHEN** detected directories have colliding sanitized names or contain spaces or Unicode, or one directory has multiple ecosystems
- **THEN** repeated initialization produces byte-identical configs with distinct valid project IDs, and Lazel's dry run resolves each selected task without executing it

#### Scenario: Keep the generated config uncached

- **WHEN** init generates a config for any supported ecosystem
- **THEN** no task has caching enabled, and commented hints and the ignore reminder remain available
