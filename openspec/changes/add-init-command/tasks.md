## 1. CLI wiring and shared validation

- [x] 1.1 Expose `pub(crate) fn valid_name` in `src/workspace.rs`, wire `Commands::Init { path, lang, force }` with `InitLanguage` (`clap::ValueEnum` supporting `rust`, `js` + aliases `ts`/`javascript`/`typescript`/`node`, `python` + alias `py`, `go`, `generic`) in `src/main.rs`, and export `pub mod init` in `src/commands/mod.rs`. Verify `cargo build --locked` succeeds and `cargo run --locked -- init --help` prints the expected usage, flags, and language options.

## 2. Detection, naming, and template rendering

- [x] 2.1 Implement root-only language detection (`Cargo.toml`, `package.json`, `pyproject.toml`/`setup.py`/`requirements.txt`, `go.mod`) and lockfile precedence (`pnpm-lock.yaml`, `yarn.lock`, `bun.lock`/`bun.lockb`, default `npm`; `uv.lock`, `poetry.lock`, default direct commands) in `src/commands/init.rs`, plus directory-basename sanitization reusing `workspace::valid_name` with `"app"` fallback. Verify with unit tests in `tests/unit/init.rs` covering single markers, subdirectory isolation, ambiguity errors, generic fallback, all lockfile combinations, and edge-case directory names.
- [x] 2.2 Implement cross-platform starter TOML template rendering for Rust, JS/TS (all four package managers), Python (all three runners), Go, and Generic with uncached tasks, language-tailored commented caching hints, and the `.lazel/` `.gitignore` reminder. Verify in `tests/unit/init.rs` that every rendered template variant loads cleanly through `Workspace::load` with no unknown fields or validation errors.

## 3. Safe file writing, diagnostics, and CLI integration tests

- [x] 3.1 Implement target directory resolution, exclusive creation (`create_new`), `--force` safe atomic replacement (rejecting directories, symlinks, and Windows reparse points), ancestor `lazel.toml` warning on stderr, and stdout confirmation summary in `src/commands/init.rs`. Verify `.gitignore` and other files are never touched.
- [x] 3.2 Add cross-platform CLI integration tests in `tests/init.rs` verifying default CWD and explicit `[PATH]` targets, missing/non-directory `[PATH]` errors, root-only detection vs subdirectory markers, multi-marker errors and `--lang` overrides/aliases, zero-marker generic fallback notice, lockfile runner selection, overwrite refusal without `--force`, regular-file overwrite with `--force`, symlink/directory refusal even with `--force`, ancestor `lazel.toml` warning, untouched `.gitignore`, and end-to-end execution of `lazel run build` on a generated generic workspace. Run `cargo test --locked --test init` and confirm all scenarios pass.

## 4. Documentation and full verification

- [x] 4.1 Document `lazel init` usage, supported languages, lockfile detection, flags (`[PATH]`, `--lang`, `--force`), and `.lazel/` caching notes in `README.md`, and add an entry in `CHANGELOG.md`. Confirm the documented commands and examples match `lazel init --help`.
- [x] 4.2 Run the full local verification suite: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked`, and `sh examples/mixed-language/verify.sh "$PWD/target/debug/lazel"`, confirming all checks pass cleanly.
