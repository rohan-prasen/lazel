## Why

Today `lazel init` stops when it finds more than one ecosystem at the root and misses packages below it. A mixed Rust, Python, and JS/TS repository should get one reviewable starter config from its root without choosing a single ecosystem.

## What Changes

- Without `--lang`, discover project manifests at and below the target and write one root `lazel.toml` with project-relative working directories and ecosystem-specific starter tasks.
- Keep `--lang` as a single-template override that bypasses discovery. Preserve the root-only single-project starter, the no-project generic fallback, and existing overwrite protections.
- **Behavior change:** Multiple root markers no longer produce an ambiguity error. Discoverable child manifests are no longer ignored by default.
- Do not install tools, run scripts, infer dependency edges, or import Turborepo configuration.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace-init`: Replace root-only language detection with automatic mixed-language workspace discovery by default. The baseline is in the completed, unarchived `add-init-command` change.

## Impact

- `src/commands/init.rs`, CLI help in `src/main.rs`, `tests/init.rs`, `README.md`, and `CHANGELOG.md`.
- No native config schema or task execution changes. This improves onboarding independently of the JavaScript workspace import in `PLAN.md`.
