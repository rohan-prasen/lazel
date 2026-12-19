# Repository Guide

## Agent workflow

- If the Ponytail plugin is installed in your agent configuration, always
  activate and follow it at the start of every task in this repository. Use
  `ponytail:ponytail` when the host exposes the skill under that name.
- Read [MEMORY.md](MEMORY.md) for the project history, release verification,
  and decisions that shape the current roadmap.
- Before building or changing UI, read [DESIGN.md](DESIGN.md).
- After each tool call or edit that changes the project, append one dated,
  high-level bullet to the `Change log` in root `MEMORY.md` before continuing.
  Summarize what changed in one sentence. An editing tool call and its log
  entry count as one operation.

## Agent skills

### Issue tracker

Use GitHub Issues for public reports and the Lazel project in Linear for planned engineering work. See [issue-tracker.md](docs/agents/issue-tracker.md).

### Triage labels

Use the five default triage labels in both trackers. See [triage-labels.md](docs/agents/triage-labels.md).

### Domain docs

Lazel uses a single-context glossary and ADR directory. See [domain.md](docs/agents/domain.md).

## Project status

Lazel is a Rust CLI for a language-agnostic monorepo task orchestrator.
`lazel run <project>:<task>` finds a `lazel.toml`, validates its configuration
and task graph, and runs the requested task and its prerequisites sequentially.
The installers distribute prebuilt binaries for macOS, Linux, and Windows on
x86-64 and ARM64. Opt-in local caching is the next milestone, followed by bounded
parallel execution.

## Layout

- `Cargo.toml`: Rust 2024 binary package; `clap` with derive handles argument
  parsing and `anyhow` handles fallible command results.
- `src/main.rs`: CLI arguments, subcommands, and dispatch.
- `src/commands/mod.rs`: command module exports.
- `src/commands/run.rs`: shell execution and task exit status.
- `src/workspace.rs`: workspace discovery, config validation, and execution order.
- `tests/`: Rust unit tests, CLI integration tests, and installer fixtures.
- `examples/mixed-language/`: Rust and Python build example and verification.
- `script/install.sh` and `script/install.ps1` verify and install the latest
  release for macOS/Linux and Windows, respectively.
- `.github/workflows/rust-ci.yml` checks builds, tests, and the example.
- `.github/workflows/release.yml` builds and publishes binaries on version tags.
- `README.md` documents installation, workspace configuration, and example usage.
- `Cargo.lock`: committed dependency lockfile.
- `target/`: generated build output, ignored by Git.

## Development commands

Run commands from the repository root with stable Rust. The example also
requires Python 3.

```sh
cargo build --locked
cargo run --locked -- --help
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
sh examples/mixed-language/verify.sh "$PWD/target/debug/lazel"
```

Use `cargo fmt` to apply formatting.

## Git commit workflow

1. Break the work into small, coherent changes that each serve one purpose.
2. Commit each change during development once its relevant checks pass. Stage
   only the files or hunks for that change and review `git diff --cached`.
3. Order commits so prerequisites come first and each commit can be reviewed
   and tested on its own. Keep a change and its regression tests together if
   splitting them would leave a failing commit.
4. Use a merge method that preserves the individual commits in the project history.

Use `type: summary` or `type(scope): summary`. Write a short imperative summary
that describes the change, such as `feat(cache): restore declared outputs`.

- `feat` — Introduce a feature.
- `fix` — Fix a bug.
- `chore` — Do routine maintenance unrelated to a feature or fix and outside
  source and test files, such as updating a development tool dependency.
- `refactor` — Restructure code without adding a feature or fixing a bug.
- `docs` — Update documentation such as the README or this guide.
- `style` — Adjust formatting, whitespace, or punctuation without changing behavior.
- `test` — Add or correct tests.
- `perf` — Improve performance.
- `ci` — Change continuous integration configuration or workflows.
- `build` — Change the build system or external build dependencies.
- `revert` — Revert a previous commit.

## Build and release workflow

1. Run the local development checks. For platform-specific changes, push the
   candidate branch and run `gh workflow run rust-ci.yml --ref main`, replacing
   `main` with the candidate branch when needed. Rust CI runs formatting,
   Clippy with warnings denied, locked tests, and a locked build on Linux,
   macOS, Windows x86-64, and Windows ARM64. The mixed-language example runs on
   Linux and macOS. Wait for all checks before tagging platform changes.
2. When source or dependency changes are ready to ship, update both `Cargo.toml`
   and `Cargo.lock`. Commit the bump, confirm `lazel --version`, and run
   `python3 .github/scripts/check-release.py CANDIDATE_TAG PREVIOUS_RELEASE_TAG`
   against the release commit. Use the latest published release as the baseline.
3. Push the release commit and matching `vX.Y.Z` tag. The tag triggers
   `release.yml`, which checks eligibility and calls Rust CI before building
   x86-64 and ARM64 on macOS, Linux, and Windows. The build verifies the binary
   version, packages the binaries and licenses, generates SHA-256 checksums,
   and exercises the installers with fixtures. Publication waits for all six
   builds. Check the Actions conclusion and the published release assets.
4. If a release fails, inspect the first failed step with
   `gh run view RUN_ID --log-failed`. Record the failure, fix, and verification
   in `MEMORY.md`. A rerun uses the original commit, so source fixes need a new
   release commit and tag after the hosted checks pass.

When changing the release eligibility check, run
`python3 .github/scripts/test_check_release.py` if the local fixtures are available.

## Change conventions

- Keep argument parsing and dispatch in `main.rs`, with command behavior in
  `src/commands/`. Wire new commands through both the module exports and CLI.
- Follow existing Rust formatting and naming. Reuse `clap` and `anyhow` rather
  than adding parallel parsing or error-handling mechanisms.
- Propagate failures with `Result` and `?`; avoid panics for user input or
  operational errors. Validate input before filesystem or process side effects.
- Keep changes scoped to the requested behavior. Check callers before changing
  a handler's signature or CLI behavior, and update affected documentation.
- Add focused unit tests or CLI integration tests in `tests/`
  when implementing behavior. Keep placeholder output distinct from real work.
- Prefer verbose diagnostics during development; keep diagnostic output separate
  from normal command output and avoid logging secrets.
- Update `Cargo.lock` when dependencies change. Do not edit generated build
  output or unrelated local agent state.
- When preparing a release, keep the package version, lockfile, and `vX.Y.Z`
  tag aligned. Keep installer download names in sync with the release matrix.
- Run formatting, Clippy, and relevant tests for code changes. Report which
  checks ran and any missing coverage; do not claim unrun checks passed.
