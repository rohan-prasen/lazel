# Tasks: Project dependency graph, affected runs, and inspection

## 1. Project graph & workspace shared inputs
- [x] 1.1 Add `[workspace].inputs`, `[projects.<name>].depends_on`, and `capture_logs` to `src/workspace.rs` with project-graph validation (unknown project, self-dependency, cycle).
- [x] 1.2 Implement `^task` expansion (traversing intermediaries lacking the task, stopping at defining projects) and same-project bare `task` shorthand, with unit tests.
- [x] 1.3 Hash `[workspace].inputs` into cache fingerprints in `src/cache.rs` (bumping fingerprint version to `lazel-task-v2`).

## 2. Affected runs
- [x] 2.1 Add `src/affected.rs` to compute changed paths from Git (`HEAD`/working tree, `--base`, `--base`+`--head`, untracked, renames, deletions, fallback).
- [x] 2.2 Wire `--affected`, `--base`, and `--head` into `src/main.rs`, `Workspace::plan`, and `commands::run::execute` (including zero-affected exit 0 and `--filter` intersection).

## 3. Inspection (`--dry` and `--graph`)
- [x] 3.1 Add `serde_json` direct dependency in `Cargo.toml` and track per-task `SelectionReason`s in `Plan`.
- [x] 3.2 Implement `--dry[=text|json]` and `--graph[=PATH]` on `lazel run` using the shared `Plan`.

## 4. Run summary & bounded cached log replay
- [x] 4.1 Add optional bounded stdout/stderr storage and SHA-256 verification to `src/cache/store.rs` (`VERSION = 2`).
- [x] 4.2 Tee live stdout/stderr into bounded buffers in serial and parallel cacheable runs, replay on cache hit, and respect `capture_logs = false`.
- [x] 4.3 Add stderr run summary with durations, cache outcomes, and accurate reporting on success, failure, and cancellation.

## 5. Verification & docs
- [x] 5.1 Add comprehensive unit and CLI integration tests for project graph, `^task`, `--affected`, `--dry=json`, `--graph`, run summary, and cached log replay.
- [x] 5.2 Update `README.md` and `CHANGELOG.md` to document the new configuration fields and CLI flags.
- [x] 5.3 Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked`, and `sh examples/mixed-language/verify.sh "$PWD/target/debug/lazel"`.
