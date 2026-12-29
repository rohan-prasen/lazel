## Context

`execute` in `src/commands/init.rs` resolves the destination, selects one template, and writes it using the existing protected write path. `detect_languages` checks only that directory; `render_config` emits a header and one project at `.`. The regression is covered today by a test that deliberately expects mixed roots to fail. The reported repository has root Cargo and Python manifests, child Cargo and Python projects, and JS/TS manifests under `apps/`; one Rust/Python template per root cannot describe it.

## Goals / Non-Goals

**Goals:** Default to one deterministic, loadable root config for mixed and nested projects; keep `--lang`, standalone root names, generic fallback, overwrite safety, and ancestor warnings.

**Non-Goals:** Parse workspace memberships or scripts, read Git ignore rules, infer dependency edges, verify installed tools, run recipes, import Turborepo, or change the loader schema.

## Decisions

1. **Bound discovery by directory ownership, not layout conventions.** Walk real directories from the canonical target and prune the exclusions and nested workspace boundaries in the spec before inspecting their markers. Don't follow links or reparse points; use entry metadata and keep inspection within the selected tree. A nested project may live outside `apps/`, `packages/`, or `crates/`. Report traversal errors with the failing path and stop before writing instead of silently publishing incomplete results. Use the standard library and existing platform metadata checks.
2. **Represent each directory/ecosystem pair separately.** Dedupe same-ecosystem markers such as `pyproject.toml` and `requirements.txt`. A Cargo workspace manifest at the root can have root commands while discovered member crates have their own commands. Sort by root-relative path and a fixed ecosystem order. Reserve the sanitized name for the first matching project, use an ecosystem suffix for collisions, and add a numeric suffix as needed. IDs, task ordering, and paths must not depend on directory enumeration order or absolute checkout paths.
3. **Reuse the starter, resolve tools per project.** Split root header from project rendering and accept a project ID and escaped relative TOML path. Reuse the existing command and hint blocks; add npm lockfile recognition so a local npm project does not inherit an ancestor pnpm lock. For automatic discovery, select the nearest lockfile directory within the target; explicit overrides consult only the target. Keep one header and make clear that commands and cache hints are starting points, not verified scripts or dependencies.
4. **Keep destination policy separate.** Check the destination before discovery, precompute and render the full result before writing, then call the existing protected writer once. Do not touch manifests or child files. Use the existing graph dry run in acceptance tests to validate the generated config without invoking ecosystem tools.
5. **Preserve OpenSpec history.** This is a delta against `add-init-command`'s `workspace-init` capability. The baseline must be synced or archived before syncing or archiving this follow-up; do not change the prior spec during this proposal.

## Risks / Trade-offs

- Marker-based discovery can include examples or Cargo members that overlap a root workspace's commands and can miss projects that lack supported markers. Keep the output editable, document exclusions, and avoid duplicate tasks for multiple markers of the same ecosystem.
- Package scripts and Python tools may not exist, and ancestor lockfiles only provide a runner hint. Explicitly direct users to review starter commands before running them; do not claim installation or workspace import support.
- Discovery is broader than root-only checks. The documented exclusions avoid common high-volume trees; manual config and `--lang` remain available when the scan is not the right fit.
