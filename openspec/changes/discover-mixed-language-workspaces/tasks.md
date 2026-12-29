## 1. Discover projects and resolve tooling

- [x] 1.1 Implement the default discovery walk in `src/commands/init.rs`. Test one record per directory/ecosystem pair, root and descendant markers, a manifest-free root, excluded trees, nested workspaces, and link/reparse-point pruning on supported test platforms.
- [x] 1.2 Resolve JS/TS managers and Python runners from the nearest recognized lockfile within the selected target. Test local npm overriding ancestor pnpm, inherited pnpm and uv, and the target boundary.

## 2. Generate one workspace

- [x] 2.1 Refactor the template renderer to write one header, escaped project paths, and unique deterministic identifiers. Test repeated generation with colliding basenames, multiple ecosystems per directory, and paths containing spaces or Unicode.
- [x] 2.2 Wire automatic discovery into init while keeping the explicit override, generic fallback, and single protected write. Verify `--lang ts` and `--lang generic` bypass discovery and the existing destination, force, and ancestor-warning tests still pass.
- [x] 2.3 Replace the expected mixed-root failure in `tests/init.rs` with an isolated fixture modeled on the reported repository. Check that one config contains Rust, Python, JS, and TS project paths and that `lazel run test --dry=json` or `lazel run build --dry=json` resolves generated tasks without executing them. Assert no child config or other files were written.

## 3. Document and verify

- [x] 3.1 Update CLI help, `README.md`, and `CHANGELOG.md` for automatic discovery, exclusions, lockfile precedence, the override, and reviewing starter commands. Verify the documented CLI syntax against `lazel init --help`.
- [x] 3.2 Run formatting, locked Clippy with warnings denied, locked tests and build, and the mixed-language example. Record platform coverage and any checks not run.
