# Lazel repository memory

This snapshot records Lazel's development through 2026-11-16. Lazel (*lazy + Bazel*) is a Rust CLI that coordinates existing commands across projects in a monorepo, regardless of the languages or frameworks those projects use.

## Starting point

Work began at `d95e4b8`. The Rust 2024 package used Clap for argument parsing and `anyhow` for errors. `lazel run <task>` printed the selected task and a placeholder. Workspace discovery, configuration, dependency planning, and command execution were still to be implemented. The test directory contained only `.gitkeep`. OpenSpec, pre-commit, a dev container, and a Copilot setup workflow were already in place.

## How Lazel reached v0.1.1

1. **Defined the first milestone.** The project chose one root TOML file, shell command strings, sequential dependency execution, and support for macOS and Linux. A Python app that uses the output of a Rust generator became the acceptance example. The [approved design](docs/superpowers/specs/2026-11-15-lazel-design.md), [implementation plan](docs/superpowers/plans/2026-11-15-lazel-implementation.md), and [OpenSpec requirements](openspec/changes/v0-1-task-runner/specs/task-runner/spec.md) record the decisions.
2. **Implemented the runner at `fa4d28d`, tagged `v0.1.0`.** Added TOML loading with Serde, nearest-ancestor workspace discovery, preflight validation, and iterative depth-first dependency planning. The CLI runs selected tasks through `/bin/sh -c` in their project directories. Added 13 CLI integration tests, the [mixed-language example](examples/mixed-language/lazel.toml), and a macOS and Linux [Rust CI workflow](.github/workflows/rust-ci.yml).
3. **Published binaries at `935f980`, tagged `v0.1.1`.** Added the [original root installer](https://github.com/rohan-prasen/lazel/blob/v0.1.1/install.sh), [README installation instructions](README.md#install), and a [tag-triggered release workflow](.github/workflows/release.yml). Preserved the original `v0.1.0` tag. The workflow built and smoke-tested four targets, checked the binary version against the tag, and published an archive and SHA-256 checksum for each target. [GitHub release](https://github.com/rohan-prasen/lazel/releases/tag/v0.1.1) · [Successful release run](https://github.com/rohan-prasen/lazel/actions/runs/43711826812).

## Current behavior

- `lazel run <project>:<task>` finds the nearest `lazel.toml` by walking upwards, including across Git boundaries. Projects declare a relative directory inside the workspace. Tasks declare a shell command and optional fully qualified dependencies.
- Lazel validates the whole workspace before launching commands. It visits dependencies in declaration order, runs each shared prerequisite once, and aborts at the first failure. Shell commands inherit the caller's environment and standard streams. Lazel sends its own progress and errors to stderr.
- The Unix installer lives at `script/install.sh`. Release `v0.1.3` includes native Windows x86-64 and ARM64 ZIPs for `script/install.ps1`. Windows tasks use Command Prompt syntax and require a local-drive project directory. Both installers verify the release checksum before replacing Lazel. [Windows OpenSpec change](openspec/changes/add-native-windows-support/proposal.md) · [v0.1.3 release](https://github.com/rohan-prasen/lazel/releases/tag/v0.1.3)

## Verification and next work

- On Apple Silicon, formatting, Clippy, the locked build, all 13 integration tests, and the mixed-language example passed. The live installer installed `v0.1.1` into a temporary home directory and the installed binary ran the example. A local installer test confirmed that a corrupt archive leaves the previous executable intact.
- All four release targets passed their CI binary smoke checks. The published release contained all four archives and their four checksum files. [Release workflow run](https://github.com/rohan-prasen/lazel/actions/runs/43711826812).
- The next milestone is opt-in local caching with declared inputs, outputs, and environment. The acceptance case is a repeat build that skips eligible work, restores missing outputs, and invalidates affected tasks when an input or prerequisite changes. Bounded parallel execution follows. [Approved roadmap](docs/superpowers/specs/2026-11-15-lazel-design.md).

## 2026-11-16 — v0.1.2 release failure

- **Failure.** Release eligibility passed for tag `v0.1.2` at `53bbc8a`. Linux and macOS checks passed. On `windows-2025`, `cargo clippy --locked --all-targets -- -D warnings` stopped with `E0658` in `src/workspace.rs` while compiling the binary and its test target. The Windows ARM64 job was canceled by matrix fail-fast. All six packaging jobs and publication were skipped, so this run produced no Windows release assets. [Failed release run](https://github.com/rohan-prasen/lazel/actions/runs/43806336427)
- **Root cause.** The Windows-only `cmd_directory` helper used `OsStr::slice_encoded_bytes` to remove the four-character `\\?\` prefix from a canonical local drive path. Rust 1.100.0 still gates this method behind `os_str_slice`. The local macOS checks could not catch the error because `#[cfg(windows)]` excludes the helper from compilation there. [Rust tracking issue](https://github.com/rust-lang/rust/issues/118485)
- **Fix.** The helper now removes the prefix using the stable Windows `OsStrExt::encode_wide` and `OsStringExt::from_wide` APIs. The UTF-16 round trip preserves the original path code units. The helper still verifies that the ordinary drive path resolves to the same directory before passing it to `cmd.exe`. The Windows CLI fixture now uses a project path with both a space and a non-ASCII character. [Rust Windows string extensions](https://doc.rust-lang.org/std/os/windows/ffi/trait.OsStrExt.html)
- **Verification.** The local macOS run passed formatting, Clippy, the locked build, 13 CLI tests, six release eligibility tests, both OpenSpec changes, and the mixed Rust/Python example. Hosted Rust CI for fix commit `c0895b2` passed on Linux, macOS, Windows x86-64, and Windows ARM64. The logs confirm native MSVC Rust 1.100.0 and a passing `runs_quoted_cmd_recipes_in_project_directory_and_stops_on_failure` test on each Windows architecture. [Passing Rust CI run](https://github.com/rohan-prasen/lazel/actions/runs/43806886710)
- **Pre-release checks and recovery.** Rust CI can now be dispatched on a branch before tagging. Matrix jobs finish independently so a failure on one platform still yields results for the other three. `v0.1.2` points to the original source, and rerunning its workflow checks the same commit. A new release tag is needed to verify all six packages and installer fixtures and publish the corrected binaries. [GitHub Actions rerun behavior](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)
- **Published fix.** `v0.1.3` passed all four CI jobs and all six packaging jobs, including installer fixtures on Windows PowerShell 5.1 and PowerShell 7 for both Windows targets. Downloads of all six published archives matched their checksums, and both Windows PE headers matched their advertised architectures. The live Bash installer returned `lazel 0.1.3` on Apple Silicon. The live Windows bootstrap remains unverified. [Release workflow](https://github.com/rohan-prasen/lazel/actions/runs/43807283695) · [Published assets](https://github.com/rohan-prasen/lazel/releases/tag/v0.1.3)

## Change log

- 2026-11-15 — Added a rule in `AGENTS.md` to log every project-changing tool call or edit here as a short, dated entry.
- 2026-11-15 — Polished the README introduction and added release, CI, license, and stars badges and a link to star the repository.
- 2026-11-15 — Updated the README badges to show release build status and link directly to the repository's Star button.
- 2026-11-15 — Moved Rust checks behind version tags and added a release eligibility check for a newer crate version and source or dependency changes.
- 2026-11-15 — Added release eligibility regression tests for skipped and qualifying releases.
- 2026-11-16 — Added native Windows task execution with Command Prompt and a regression test for quoting, project directories, and exit codes.
- 2026-11-16 — Moved the Unix installer into `script/` and added a PowerShell installer with checksum verification, upgrade protection, and PATH guidance.
- 2026-11-16 — Expanded CI and the release matrix to Windows x86-64 and ARM64, and added fixture-based installer checks for the packaged binaries.
- 2026-11-16 — Documented both installer commands, Windows task configuration, and the six-target release process.
- 2026-11-16 — Formatted the Rust changes and preserved executable permissions on the relocated Bash installer.
- 2026-11-16 — Fixed the PowerShell installer fixture so it resolves its archive independently of the installer scope.
- 2026-11-16 — Enabled TLS 1.2 for the Windows PowerShell bootstrap download in the README.
- 2026-11-16 — Scaffolded the OpenSpec change for native Windows support and release installers.
- 2026-11-16 — Recorded the Windows release, installer paths, and task-runner scope in the OpenSpec proposal.
- 2026-11-16 — Documented the Windows design and added OpenSpec requirements for native task execution, release assets, and verified installation.
- 2026-11-16 — Recorded completed Windows implementation tasks and the remaining hosted and live-release checks in OpenSpec.
- 2026-11-16 — Bumped the crate and lockfile to `0.1.2` for the first Windows release.
- 2026-11-16 — Replaced the unstable Windows path API, added manual Rust CI with independent matrix jobs, and documented the release failure and recovery workflow.
- 2026-11-16 — Recorded the passing four-platform Rust CI run and both native Windows regression test results.
- 2026-11-16 — Prepared `v0.1.3` with the verified Windows fix while preserving the earlier `v0.1.2` tag.
- 2026-11-16 — Switched the README's PowerShell bootstrap to the requested one-line `irm | iex` command.
- 2026-11-16 — Recorded the successful `v0.1.3` release, checksums, Windows architecture checks, and live macOS install.
- 2026-11-16 — Replaced the generic Zed template with a Lazel dev container for stable Rust and Python, and added an opt-in firewall helper.
- 2026-11-16 — Linked the dev container ignore file to the root `.gitignore` and made the firewall helper executable.
- 2026-11-16 — Verified the dev container on Docker Desktop for Linux ARM64 with formatting, Clippy, 13 CLI tests, a locked build, the Rust/Python example, and two successful applications of the opt-in firewall in a disposable container.
- 2026-11-19 — Added a CLI regression test for both self-update command names and the official installation path boundary.
- 2026-11-19 — Added native release discovery, verified downloads, and platform-specific replacement for the `update` and `upgrade` commands, and bumped the package to `0.1.4`.
- 2026-11-19 — Updated the Cargo lockfile for Lazel 0.1.4 and its native updater dependencies.
- 2026-11-19 — Documented updater behavior and release history, linked the changelog in generated release notes, and added updater test coverage to the six-target packaging workflow.
- 2026-11-19 — Locked a maintained ZIP release for the Windows updater.
- 2026-11-19 — Added offline updater fixtures for release selection, verification failures, concurrent updates, and replacing a running executable.
- 2026-11-19 — Formatted the updater implementation and its regression tests.
- 2026-11-19 — Matched Windows archive entries against the ZIP crate's exact filename bytes.
- 2026-11-19 — Isolated failure fixtures and added a regression test for duplicate Windows archive entries.
- 2026-11-19 — Rejected duplicate ZIP paths before extracting the Windows executable and shared the release build flags between build and test steps.
- 2026-11-19 — Selected static Windows build flags from the release matrix target and clarified errors reading the executable entry from a ZIP.
- 2026-11-19 — Formatted the ZIP validation and isolated updater fixtures after review.
- 2026-11-19 — Fixed Windows ZIP extraction to decompress the exact matched executable and included exit status in version-check failures.
- 2026-11-19 — Kept the musl C compiler for Rustls dependencies and restored Rust's default linker after the x86-64 musl linker override produced a crashing dynamic executable.
- 2026-11-19 — Moved the updater unit tests under `tests/`, added an ignore rule for the local release eligibility test, and documented the test layout.
- 2026-11-19 — Removed the release eligibility test from Git tracking while preserving its local copy and verified the cleanup with the local Rust and Python checks.
- 2026-11-19 — Renamed the updater CLI test to `tests/update_cli.rs` to distinguish it from the updater unit tests.
- 2026-11-19 — Verified that the renamed CLI test and the updater unit tests both run in the locked test suite.
- 2026-11-20 — Added a root roadmap for Turborepo feature parity, starting with opt-in local caching and bounded parallel execution.
- 2026-11-20 — Created the Lazel project in Linear's Solo team for engineering work.
- 2026-11-20 — Added the four missing default triage labels to Lazel's GitHub issue tracker.
- 2026-11-20 — Added the five default triage labels to Linear's Solo team.
- 2026-11-20 — Configured the Matt Pocock engineering skills for GitHub Issues, Linear, shared triage labels, and single-context domain docs.
- 2026-11-20 — Scaffolded the OpenSpec change for opt-in local task caching.
- 2026-11-20 — Wrote the proposal for opt-in local task caching and its CLI and compatibility scope.
- 2026-11-20 — Specified cache configuration, invalidation, output recovery, concurrency, and ordered execution behavior.
- 2026-11-20 — Documented the local cache design for environment isolation, deterministic keys, coordinated writes, and verified output rollback.
- 2026-11-20 — Added the implementation checklist and cross-platform verification steps for local task caching.
- 2026-11-20 — Added cross-platform cache regression tests before implementing the runner changes.
- 2026-11-20 — Added strict cache configuration and workspace-wide output ownership preflight.
- 2026-11-20 — Exposed the shared filesystem path comparison for cache preflight.
- 2026-11-20 — Locked the glob matcher used for cache input declarations.
- 2026-11-20 — Selected the locally available glob 0.3.3 for locked offline verification.
- 2026-11-20 — Verified cache preflight and all thirteen legacy Unix runner tests.
- 2026-11-20 — Added the cache bypass flag and isolated task environments through the shared shell launcher.
- 2026-11-20 — Verified that an explicit cache bypass preserves shell output, environment, and exit status locally.
- 2026-11-20 — Added safe project input expansion and versioned fingerprints for task inputs, environment, and prerequisite results.
- 2026-11-20 — Fixed the fingerprint test to accept independent environment snapshots.
- 2026-11-20 — Verified fingerprint changes for task inputs, declared toolchains, and prerequisite results.
- 2026-11-20 — Implemented locked cache storage, verified staging, and rollback when an output restore fails.
- 2026-11-20 — Wired cache hits, misses, bypasses, and prerequisite fingerprints into the sequential runner.
- 2026-11-20 — Added regression coverage for corrupt artifacts, unsafe outputs, changing inputs, and dependency restoration.
- 2026-11-20 — Verified cache publication, workspace serialization, empty results, and skipped writes after failure or input changes.
- 2026-11-20 — Verified corrupt-entry detection, unsafe output protection, and staged restore rollback.
- 2026-11-20 — Verified cache status, dependency restoration, and explicit bypass through CLI fixtures.
- 2026-11-20 — Documented opt-in caching and added cold, warm, restore, and invalidation checks to the Rust/Python example.
- 2026-11-20 — Recorded the project in restore recovery manifests and made the example verifier tolerate toolchain warnings.
- 2026-11-20 — Formatted the cache implementation and regression tests.
- 2026-11-20 — Split portable and Windows-specific path validation to satisfy strict Clippy checks.
- 2026-11-20 — Applied Rust formatting to the revised path checks.
- 2026-11-20 — Passed formatting, strict Clippy, all 36 local tests, a locked build, and the Rust/Python cache example on Apple Silicon.
- 2026-11-20 — Confirmed native Windows x86-64 and ARM64 fixtures for cache restoration, concurrent locking, path conflicts, and shell quoting.
- 2026-11-20 — Recorded the passing four-platform Rust CI run for pull request #2 and completed the local caching checklist. [Rust CI run](https://github.com/rohan-prasen/lazel/actions/runs/44701753961)
- 2026-11-20 — Bumped the manifest and lockfile to 0.1.5 after merging opt-in local caching in pull request #2.
- 2026-11-20 — Verified that the cache fingerprint distinguishes missing and empty environment values.
- 2026-11-21 — Documented how to build and preserve a stack of small commits and choose a commit type in `AGENTS.md`.
- 2026-11-26 — Scaffolded the OpenSpec change for bounded parallel execution and task selection.
- 2026-11-26 — Wrote the OpenSpec proposal for multi-target selection, bounded scheduling, and parallel task lifecycle.
- 2026-11-26 — Specified selector order, cache-aware scheduling, foreground streams, parallel cleanup, and declared output conflicts.
- 2026-11-26 — Documented how the scheduler reuses graph traversal, shell launch behavior, and serialized cache transactions.
- 2026-11-26 — Added the implementation checklist and native verification cases for the bounded parallel execution milestone.
- 2026-11-26 — Clarified when interactive task validation lands and how output readers stop if a descendant escapes its process group.
- 2026-11-26 — Added multi-target CLI selection, project glob filtering, and concurrency argument validation with selection fixtures.
- 2026-11-26 — Sorted bare-task matches by project name so a project precedes names that extend it.
- 2026-11-26 — Verified multi-target selection and the legacy serial runner fixtures, and completed OpenSpec task 1.1.
- 2026-11-26 — Built a ready queue and reverse dependency edges from the validated task order, with a diamond graph regression test.
- 2026-11-26 — Formatted the new workspace plan and scheduling fixture.
- 2026-11-26 — Verified the diamond plan, repeated edges, and the locked local test suite, and completed OpenSpec task 1.2.
- 2026-11-26 — Added interactive task validation and checked declared output ownership across selected parallel recipes.
- 2026-11-26 — Formatted the parallel output validation and its fixtures.
- 2026-11-26 — Verified declared output conflicts, serial compatibility, and the existing cache checks, and completed OpenSpec task 1.3.
- 2026-11-26 — Extracted shared recipe preparation, shell construction, status handling, and cache result publication.
- 2026-11-26 — Formatted the shared recipe and cache execution path.
- 2026-11-26 — Added bounded ready-task scheduling and a synchronized diamond fixture that verifies overlap, slot limits, and dependent ordering.
- 2026-11-26 — Formatted the bounded scheduler and the parallel fixture.
- 2026-11-26 — Made the extra diamond fixture task become ready at the same time as both branches.
- 2026-11-26 — Verified bounded overlap and dependent ordering with synchronized tasks, and completed OpenSpec task 2.2.
- 2026-11-26 — Added parallel cache fixtures for independent restores, dependent fingerprints, bypass, and failed recipes.
- 2026-11-26 — Formatted the parallel cache verification fixture.
- 2026-11-26 — Verified the shared cache lock and parallel cache outcomes, and completed OpenSpec task 2.3.
- 2026-11-26 — Added synchronized parallel failure-drain and fatal launch regression fixtures.
- 2026-11-26 — Formatted the parallel failure fixtures.
- 2026-11-26 — Verified first-failure status, active sibling drain, and fatal launch handling, and completed OpenSpec task 2.4.
- 2026-11-26 — Added bounded byte-preserving labels on parallel output and disconnected ordinary parallel recipes from stdin.
- 2026-11-26 — Formatted the parallel stream handling and its tests.
- 2026-11-26 — Corrected the byte-stream fixture to parse framed records without converting them to text.
- 2026-11-26 — Verified parallel stream labels, stdin EOF, record bounds, and raw byte handling, and completed OpenSpec task 3.1.
- 2026-11-26 — Gave interactive recipes exclusive access to inherited streams and added a synchronized stdin fixture.
- 2026-11-26 — Formatted foreground slot scheduling and its fixture.
- 2026-11-26 — Added Unix process-group cleanup, terminal interrupt forwarding, and cancellation-aware parallel output draining.
- 2026-11-26 — Formatted Unix process lifecycle handling and its scheduler integration.
- 2026-11-26 — Added Unix fixtures for real terminal Ctrl-C, descendant cleanup, and interruption during failure drain.
- 2026-11-26 — Formatted the native Unix lifecycle tests.
- 2026-11-26 — Matched the terminal fixture's ioctl request to the platform ABI.
- 2026-11-26 — Improved the pseudo-terminal fixture's diagnostics and drained terminal output during its barriers.
- 2026-11-26 — Formatted the pseudo-terminal fixture diagnostics.
- 2026-11-26 — Added managed Windows launches with Job Object containment at process creation and console interrupt handling.
- 2026-11-26 — Formatted the Windows process adapter and shared shell description.
- 2026-11-26 — Verified exclusive foreground scheduling, inherited stdin, and real terminal handoff, and completed OpenSpec task 3.2.
- 2026-11-26 — Verified macOS Ctrl-C, terminal restoration, descendant cleanup, and interruption during failure drain, and completed OpenSpec task 3.3.
- 2026-11-26 — Added Windows fixtures for isolated-console Ctrl-C, descendant cleanup, and serial and managed shell quoting.
- 2026-11-26 — Formatted the Windows console fixtures.
- 2026-11-26 — Made waiting for the workspace cache lock interruptible and added cancellation fixtures for a held lock, a running recipe, and an active restore.
- 2026-11-26 — Formatted cache cancellation handling and Unix fixtures.
- 2026-11-26 — Documented selection, scheduler behavior, streams, output conflicts, and cancellation in the README and changelog.
- 2026-11-26 — Applied strict Clippy's byte-string suggestions in the Unix terminal relay.
- 2026-11-26 — Verified cache lock cancellation, skipped publication for an interrupted recipe, and clean completion of an active restore, and completed OpenSpec task 3.5.
- 2026-11-26 — Verified the new CLI and configuration documentation, and completed OpenSpec task 4.1.
- 2026-11-26 — Created the candidate branch for native bounded parallel execution verification.
- 2026-11-26 — Made Unix output draining preserve queued bytes even when output delivery is slow.
- 2026-11-26 — Formatted the updated Unix output drain.
- 2026-11-26 — Measured a four-task diamond over three trials per limit on Apple Silicon, with one- and two-job medians of 323.5 ms and 206.0 ms cold, 7.0 ms and 7.4 ms warm, and 7.1 ms and 6.6 ms restored, plus four verified hits on every warm or restore run, completing OpenSpec task 4.3.
- 2026-11-26 — Pushed the source candidate branch for hosted native verification.
- 2026-11-26 — Fixed Windows fixture conditionals after hosted CI showed that successful branches skipped their marker commands.
- 2026-11-26 — Opened a temporary feature branch checkout to record hosted verification.
- 2026-11-26 — Verified the shared shell launch and cache path in the legacy Unix, native Windows, and cache test suites, and completed OpenSpec task 2.1.
- 2026-11-26 — Verified Job Object cleanup, isolated-console Ctrl-C, exit status, and quoting on Windows x86-64 and ARM64, and completed OpenSpec task 3.4.
- 2026-11-26 — Passed local formatting, strict Clippy, 52 tests, the locked build, and the Rust/Python verifier, then passed all four native CI jobs and completed OpenSpec task 4.2. [Rust CI run](https://github.com/rohan-prasen/lazel/actions/runs/45814064399)
- 2026-11-26 — Opened the release candidate checkout for v0.1.6 preparation.
- 2026-11-26 — Made installer fixtures mock the latest-release lookup and verify the candidate tag before packaging.
- 2026-11-26 — Prepared v0.1.6 by updating the manifest, lockfile, and changelog.
- 2026-11-26 — Verified the v0.1.6 version, formatting, strict Clippy, 52 tests, the locked build, the Rust/Python example, and the local installer fixture.
- 2026-11-26 — Fast-forwarded main to the candidate that passed all four native CI jobs and pushed the v0.1.6 tag.
- 2026-11-26 — Published v0.1.6 after all six release targets passed their installer checks, verified the published archives against their SHA-256 checksums and architectures, and confirmed a live Apple Silicon install and update from v0.1.5. [Release](https://github.com/rohan-prasen/lazel/releases/tag/v0.1.6) · [Release workflow](https://github.com/rohan-prasen/lazel/actions/runs/45816032437)
- 2026-12-15 — Recorded the CLI capabilities, supplied identity and assumptions for the Lazel landing page.
- 2026-12-15 — Recorded the initial Impeccable direction for the landing page in its local session files.
- 2026-12-15 — Loaded the design comparisons for the landing page and retained the same direction.
- 2026-12-15 — Opened the local Impeccable design comparison for Lazel.
- 2026-12-15 — Confirmed the developer audience, Astro stack and code-first default for new showcase pages.
- 2026-12-15 — Sketched three first-screen layouts for the code-first comparison.
- 2026-12-15 — Defined the landing page in OpenSpec for SOLO-6 and isolated the Astro package under web/.
- 2026-12-15 — Installed Astro and locked the web dependencies for reproducible builds.
- 2026-12-15 — Bundled Hanken Grotesk locally for the alpine layout.
- 2026-12-15 — Captured the chosen Mountain trails layout, palette and build comparison in the landing page brief.
- 2026-12-15 — Isolated the website work on the local feat/landing-page branch.
- 2026-12-15 — Prepared lightweight web versions of both supplied marks and the pixel art valley with embedded source information.
- 2026-12-15 — Implemented the Astro page, linked documentation, build comparison and two copyable platform installers.
- 2026-12-15 — Styled the alpine hero, terminal controls, installation commands and responsive navigation.
- 2026-12-15 — Tuned the mobile panorama and command wrapping and added checks against the documented installers and fixture output.
- 2026-12-15 — Prevented stale copy notifications across platform changes, checked the exact build trace order and documented site development.
- 2026-12-15 — Verified the production page at 11 Chromium sizes, including keyboard, clipboard races, fallback behavior and no-script use.
- 2026-12-15 — Linked installation back to the example build after review and confirmed formatting, Clippy and all 52 local Rust tests passed.
- 2026-12-15 — Documented the Mountain trails palette, typography, responsive layouts and component previews in DESIGN.md and the Impeccable design sidecar.
- 2026-12-15 — Normalized the artwork metadata file ending and passed the review of navigation back to the build example.
- 2026-12-15 — Archived the completed landing page change and synchronized the landing-page specification.
- 2026-12-15 — Documented the landing page purpose in the synchronized specification.
- 2026-12-18 — Scrapped the previous Mountain trails design system, surface brief, and review mocks to start a fresh Impeccable landing page redesign.
- 2026-12-18 — Updated Impeccable globally to the latest release and installed its repository hook manifest.
- 2026-12-18 — Recorded the Machinist routing plate direction contract and v0.1.6 showcase scope in the Impeccable surface brief.
- 2026-12-18 — Bundled self-hosted Barlow Semi Condensed, Barlow, and JetBrains Mono WOFF2 fonts and removed the abandoned valley illustration.
- 2026-12-18 — Removed the unused Hanken Grotesk font package from the web dependencies.
- 2026-12-18 — Rebuilt the website stylesheet around the Machinist routing plate tokens, self-hosted fonts, responsive specification plates, and accessible interactive states.
- 2026-12-18 — Expanded the installer component with SHA-256 verification details, PATH guidance, and self-update documentation while preserving the exact documented commands.
- 2026-12-18 — Rebuilt the Astro landing page with an interactive TOML-and-DAG workbench, annotated configuration ledger, Apple Silicon parallel cache timings, tool comparison matrix, and release roadmap.
- 2026-12-18 — Aligned trace selectors with attribute-free `<samp>` elements for fixture verification and removed middle-dot punctuation from the installer bar.
- 2026-12-18 — Resolved mobile first-viewport density and container inset padding across specification plates, updated web documentation, and added regression assertions for the v0.1.6 showcase sections.
- 2026-12-18 — Tightened the hero specification strip labels so all three capabilities align on a single line across desktop and mobile viewports.
- 2026-12-18 — Prevented hyphenated CLI flag line breaks, eliminated TOML horizontal clipping in the hero plate, and widened the benchmark command column.
- 2026-12-18 — Adapted 21st Animated Beam to distinguish the parallel diamond example from the verified two-task traces and clarified the comparison and benchmark scope.
- 2026-12-18 — Adapted the 21st GooseUI installer switcher with remembered OS selection, exclusive command visibility, and resettable copy feedback.
- 2026-12-18 — Documented the Machinist routing plate design system and generated Impeccable palette ramps and seven component previews from the Astro styles.
- 2026-12-18 — Included the font licenses, fixed the concurrency flag and copyable TOML, and added regression checks for both Node and Vite+.
- 2026-12-18 — Rebalanced all five comparison columns, kept flags intact, and added mobile scroll guidance and routing plate registration marks after visual review.
- 2026-12-18 — Documented setup for the local pnpm and original npm checkouts and verified platform persistence, clipboard fallback, and the final responsive layouts.
- 2026-12-18 — Recorded the reviewed routing plate design alongside the landing page after the final Impeccable verdict cleared all four fixes.
- 2026-12-18 — Installed React, Astro integration, Tailwind, TypeScript and shadcn class utilities in the website package.
- 2026-12-18 — Configured Astro React islands, Tailwind, TypeScript aliases, and the shadcn UI directory with the shared cn utility.
- 2026-12-18 — Added both supplied WebGL components and their demos at /demo/, with keyboard replay and the upstream MIT notice.
- 2026-12-18 — Integrated a saffron scroll transition before the benchmarks and a replayable Lazel glass mark at installation, with lazy loading and reduced motion.
- 2026-12-18 — Verified shadcn paths, documented setup, and improved the gradient and static logo fallbacks for browsers without WebGL.
- 2026-12-18 — Applied the approved Unslop pass to the navigation, task graph, typography, benchmark and roadmap, and shortened the homepage reveal to 1.6 screens.
- 2026-12-18 — Clarified worker and per-task caching choices, simplified release descriptions, and covered mobile navigation parity in the site tests.
- 2026-12-18 — Aligned design tokens and component examples with the reviewed landing page and recorded reduced-motion behavior.
- 2026-12-18 — Configured Astro to serve and emit `script/install.sh` and `script/install.ps1` at the site root and added `web/vercel.json` `text/plain` headers.
- 2026-12-18 — Updated `web/src/Install.astro`, `README.md`, `web/README.md`, and `web/tests/site.test.mjs` to use the hosted `lazel.rohanprasenkedari.dev` installer URLs and verify emitted script parity.
- 2026-12-18 — Scaffolded the OpenSpec change for the `lazel init` workspace initialization command.
- 2026-12-18 — Wrote the OpenSpec proposal for `lazel init` covering root language detection, boilerplate generation, and overwrite safety.
- 2026-12-18 — Specified `workspace-init` behavior for target resolution, root language and lockfile detection, starter TOML generation, and overwrite protection.
- 2026-12-18 — Documented the `lazel init` technical design covering Clap ValueEnum parsing, root metadata detection, shared identifier validation, and atomic file writes.
- 2026-12-18 — Added the OpenSpec implementation checklist and verification tasks for `lazel init`.
- 2026-12-18 — Exposed `workspace::valid_name`, exported `commands::init`, and started wiring the `lazel init` CLI subcommand.
- 2026-12-18 — Wired the `Commands::Init` subcommand and dispatch in `src/main.rs`.
- 2026-12-18 — Verified `lazel init --help` and completed OpenSpec task 1.1.
- 2026-12-18 — Implemented root-only language and lockfile detection, project-name sanitization, and unit tests for `lazel init`.
- 2026-12-18 — Verified the 8 detection and naming unit tests and completed OpenSpec task 2.1.
- 2026-12-18 — Implemented cross-platform TOML boilerplate rendering for all supported templates and added `Workspace::load` validation unit tests.
- 2026-12-18 — Verified all template rendering and validation unit tests and completed OpenSpec task 2.2.
- 2026-12-18 — Implemented target resolution, exclusive and atomic `--force` writes, ancestor `lazel.toml` warnings, and summary output in `src/commands/init.rs`.
- 2026-12-18 — Verified strict Clippy and unit tests for `lazel init` and completed OpenSpec task 3.1.
- 2026-12-18 — Added cross-platform CLI integration tests for `lazel init` in `tests/init.rs`.
- 2026-12-18 — Verified all 10 `lazel init` CLI integration tests and completed OpenSpec task 3.2.
- 2026-12-18 — Documented `lazel init` usage, flags, language and lockfile detection, and safety behavior in `README.md` and `CHANGELOG.md`.
- 2026-12-18 — Completed OpenSpec task 4.1 and formatted the `lazel init` implementation and tests with `cargo fmt`.
- 2026-12-18 — Passed formatting, strict Clippy, all 71 local tests, the locked build, and the Rust/Python example verifier on macOS, completing OpenSpec task 4.2 for `add-init-command`.
- 2026-12-18 — Bumped `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` to `0.1.7` to prepare the `v0.1.7` release candidate.
- 2026-12-19 — Created the OpenSpec change (`add-project-graph-affected-and-inspection`) with proposal, spec, design, and tasks for Milestone 3.
- 2026-12-19 — Added `serde_json` as a direct dependency in `Cargo.toml` (already locked via `ureq`) for `--dry=json` output.
- 2026-12-19 — Added shared glob validation, `capture_logs` config, and `[workspace].inputs` hashing (`lazel-task-v2`) to `src/cache.rs`.
- 2026-12-19 — Added project dependency graph validation, `^task` and same-project `depends_on` expansion, `[workspace].inputs`, and plan selection reasons to `src/workspace.rs`.
- 2026-12-19 — Implemented Git-based `--affected` change detection, path-to-project mapping, reverse-dependent expansion, and conservative fallback in `src/affected.rs`.
- 2026-12-19 — Added `--dry[=text|json]`, `--graph[=PATH]`, `--affected`, `--base`, and `--head` CLI wiring and inspection renderer in `src/main.rs` and `src/commands/run/inspect.rs`.
- 2026-12-19 — Added SHA-256 verified bounded log storage (`VERSION = 2`) to `src/cache/store.rs` and required `=` on `--graph` in `src/main.rs`.
- 2026-12-19 — Wired `--affected`, `--dry`, `--graph`, bounded log capture and cache replay, and the stderr run summary into `src/commands/run.rs` and `src/commands/run/streams.rs`.
- 2026-12-19 — Updated unit test call sites in `tests/unit/workspace.rs` and `tests/unit/cache.rs` for the new `plan` and `fingerprint` signatures.
- 2026-12-19 — Updated `Cargo.lock` offline for direct `serde_json` usage and fixed the `add_reason` helper lifetime in `src/workspace.rs`.
- 2026-12-19 — Updated `Workspace::plan` call sites in `tests/unit/init.rs` for the new `affected` parameter.
- 2026-12-19 — Added unit and integration tests for project graph validation, `^task` expansion, `[workspace].inputs`, `--affected`, `--dry=json`, `--graph`, run summaries, and cached log replay.
- 2026-12-19 — Documented project dependencies, `^task`, `[workspace].inputs`, `--affected`, `--dry`, `--graph`, run summaries, and `capture_logs` in `README.md` and `CHANGELOG.md`.
- 2026-12-19 — Updated `examples/mixed-language/verify.sh` to verify the new `lazel: summary` line alongside cache hit/miss events.
- 2026-12-19 — Passed `cargo fmt --check`, strict Clippy, all 78 locked tests, `cargo build --locked`, and `examples/mixed-language/verify.sh` on macOS, completing Milestone 3 (`add-project-graph-affected-and-inspection`).
- 2026-12-19 — Added regression tests for tampered cached logs, `--dry` text output with `--affected --filter`, and secret redaction in `--dry=json`.
- 2026-12-19 — Bumped `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` to `0.1.8` to prepare the `v0.1.8` release.

- 2026-12-19 — Installed self-hosted Geist and Geist Mono variable fonts in `web/` and removed the unused Barlow and JetBrains Mono packages.

- 2026-12-19 — Removed unused WebGL, gradient, halftone footer, `/demo`, and legacy font files from `web/`.

- 2026-12-19 — Synced Starlight docs styles and Sonner toasts to Geist fonts and Vercel monochrome OKLCH tokens.

- 2026-12-19 — Replaced `web/src/style.css` with a 21st.dev Vercel OKLCH theme stylesheet using Geist fonts and 1px hairline rails.

- 2026-12-19 — Updated `TaskGraph.astro`, `Install.astro`, `releases.ts`, and `experience-events.ts` for the Vercel monochrome theme and v0.1.7/v0.1.8 releases.

- 2026-12-19 — Rebuilt `web/src/pages/index.astro` and `web/src/components/lazel-experience.tsx` with the Vercel hairline grid, unclipped hero installer, v0.1.7/v0.1.8 showcase, spec-sheet comparison table, and clean footer.

- 2026-12-19 — Updated `DESIGN.md` and `web/tests/site.test.mjs` for the Vercel OKLCH design system, v0.1.8 showcase assertions, and removed WebGL demos.

- 2026-12-19 — Tightened the hero install command sizing and added nowrap flag styling after visual review in `agent-browser`.

- 2026-12-19 — Resolved Impeccable polish findings by eliminating nested snippet card borders, raising micro-label and body-meta type floors to 12px/13px, and removing heading eyebrows.

- 2026-12-19 — Darkened light-mode amber and emerald tokens past WCAG AA contrast, added heading balance and paragraph pretty wrapping, and enlarged compact mobile DAG node text.

- 2026-12-19 — Integrated the responsive halftone Lazel footer with theme-aware dots, reduced-motion support, and server-rendered link checks.

- 2026-12-19 — Tuned the crop and mobile license row after screenshot review and confined print grain to the wordmark dots.

- 2026-12-19 — Added the requested Tailwind animation stylesheet dependency for the hero.

- 2026-12-19 — Added the theme-aware Aurora hero background, visibility hook, reduced-motion styles, demo, and hero placement test.

- 2026-12-19 — Observed the inset light layer directly so React can forward the outer Aurora ref without a custom merger.

- 2026-12-19 — Added Lucide icons and the Radix Slot primitive for accessible hero CTA links.

- 2026-12-19 — Replaced the split Aurora hero with a centered release announcement, grid and horizon, and moved the installer and interactive graph into a responsive showcase with regression coverage.

- 2026-12-19 — Refined headline spacing and the mobile curve, adjusted the trace breakpoint, and kept the unused Aurora animation scoped to its component.

- 2026-12-19 — Avoided applying the sticky-header offset twice on graph navigation and aligned wrapped mobile commands with their prompt.

- 2026-12-19 — Centered navigation in a recessed desktop bar and mobile Menu notch, with compact theme and GitHub controls and a prominent Workbench shortcut.

- 2026-12-19 — Reserved equal space around the navigation for wider Ctrl K labels and documented the mobile and desktop header treatments.

- 2026-12-19 — Replaced the hero grid and announcement with grain, combined installation and execution in one responsive demo, and added replay, copy feedback and mobile output controls.

- 2026-12-19 — Improved short-screen sizing and graph labels, cleared stale copy feedback on mode changes, and hid replay when reduced motion is enabled.

- 2026-12-19 — Used the first subtitle sentence and tighter panel spacing on short phones so long Windows commands and trace controls fit together.

- 2026-12-19 — Extended the grain behind the sticky navigation, added a header entrance and curved horizon, and made the white comet track native scrolling in both motion modes.

- 2026-12-19 — Masked the header logo to remove its opaque backing, refined the horizon and kept the comet luminous over dark sections.

- 2026-12-19 — Scoped the Vercel and Linear motion comparison and ignored local Reanimate captures.

- 2026-12-19 — Added the backlit Lazel entrance and a layered interactive workspace with run modes, scroll-linked terminal, and installer.

- 2026-12-19 — Reverted the Linear and Vercel hero experiment to restore the centered grainy hero, horizon and interactive demo.

- 2026-12-19 — Made Lenis an optional idle-loaded fine-pointer enhancement with lighter easing, adaptive big-scroll catch-up, non-locking anchor jumps, and rAF-throttled scroll progress updates.

- 2026-12-19 — Seated the hero interactive showcase cleanly inside the curved planet horizon and restyled the 4-column metrics strip into elevated hero-matched cards.

- 2026-12-19 — Removed outer rail borders and crosshairs, dissolved the hero grain seamlessly into the page background, and moved the 4 metric cards inside the hero hemisphere directly below the task graph.

- 2026-12-19 — Restored outer vertical rail borders, section borders, and corner crosshairs on all sections below the open hero stage.

- 2026-12-19 — Matched `gyotaku.app`'s Lenis smooth-scroll configuration (`lerp: 0.12`, native `anchors`, `stopInertiaOnNavigate`, `lenis.css`) while keeping idle fine-pointer lazy loading.

- 2026-12-19 — Reviewed and choreographed the hero entrance into three GPU-composited beats (text, planet rise, then rim glow + interactive showcase and metrics), gated hover lift behind fine pointers, and added tactile CTA press feedback.

- 2026-12-19 — Removed leftover aurora files and hero grain noise, and matched the reference radial-gradient moon crescent and sky glow without eyebrow pill or grid boxes.

- 2026-12-19 — Replaced gradient text on `#intro` with solid `var(--foreground)` to clear the Impeccable gradient-text finding.

- 2026-12-19 — Implemented Linear-style word-by-word blur drop-in followed by planet rise, expanding sky/crescent glow, and lower card reveal, and increased hero gap so the card clears the inner radial glow.

- 2026-12-19 — Updated the hero headline assertion in `web/tests/site.test.mjs` to match visible text across word-level animation spans.

- 2026-12-19 — Prolonged the hero sky/crescent gradient expansion and showcase/metrics card entrance durations in `web/src/style.css`.

- 2026-12-19 — Scaled all four hero entrance beats uniformly to 0.5x speed (2x durations and delays) in `web/src/style.css`.

- 2026-12-19 — Adjusted the hero entrance animation pacing from 0.5x to 0.65x speed in `web/src/style.css`.

- 2026-12-19 — Replaced the dash in the homepage `<title>` with a pipe separator in `web/src/pages/index.astro`.

- 2026-12-19 — Added one-shot scroll-revealed footer choreography (staggered text columns and colophon first, followed by the interactive halftone wordmark canvas) plus Back-to-top hover/press feedback.

- 2026-12-19 — Fixed mobile hero animation stalls by deferring `LazelExperience` to `client:idle`, switching mobile hero entrances and `.showcase` to composite-only `transform`/`opacity`, tightening the sky layer to `100vw`, and eliminating the dead visual gap before the planet glow.

- 2026-12-19 — Switched `HalftoneWordmarkFooter` to `client:idle` with forced layout flush so its scroll reveal always triggers, and updated every copy button across the page and Workbench to swap its icon to a checkmark tick on copy.

- 2026-12-19 — Highlighted the hero install command inside a recessed bordered well with emerald prompt/copied ring, and simplified copy toasts to concise single-line confirmations.

- 2026-12-19 — Matched the `#install` command box to the hero's highlighted recessed command well with emerald `$` prompt and copied ring.

- 2026-12-19 — Applied tactile press scale (`0.97`), fine-pointer directional arrow nudges, Replay icon spin, segmented tab transitions, benchmark row press response, and active pin scale across clickable components.


- 2026-12-19 — Stripped `#section` hashes cleanly on page reload while preserving the user's exact scroll position via `sessionStorage` in `web/src/pages/index.astro` and `web/src/components/ui/lenis-scroll.tsx`.

- 2026-12-19 — Codified 11 session taste rules in `DESIGN.md`, pointed `AGENTS.md` to `DESIGN.md`, and added automated design-taste regression checks in `web/tests/site.test.mjs`.

- 2026-12-29 — Added a sliding highlight cursor to the masthead's `.main-nav` pill bar (CSS `transform`/`opacity` transition plus a small inline script, no new dependency) in `web/src/pages/index.astro` and `web/src/style.css`.

- 2026-12-29 — Added `.impeccable/config.json` to the web app, waiving the `em-dash-overuse` advisory: it was flagging the project's own `--flag` CLI syntax (`--affected`, `--filter`, etc.), not real em-dashes.

- 2026-12-29 — Tried a WebGL "Waves" shader background behind `HalftoneWordmarkFooter`; reverted after it washed out link/legal text contrast and looked bad against the monochrome theme even after dimming. No shader in the footer.

- 2026-12-29 — Scaffolded the OpenSpec change for automatic mixed-language workspace initialization.

- 2026-12-29 — Wrote the proposal for one root config with automatic project discovery and a single-template override.

- 2026-12-29 — Specified workspace discovery boundaries, tooling precedence, starter output, and compatibility behavior.

- 2026-12-29 — Documented deterministic project discovery, template reuse, and safe one-file publishing for mixed init.

- 2026-12-29 — Added implementation tasks and an isolated mixed-repository regression and dry-run verification plan.

- 2026-12-29 — Implemented mixed-project discovery, per-project tooling, deterministic rendering, and single-config generation.

- 2026-12-29 — Added unit coverage for discovery boundaries, manifest deduplication, and nearest-lockfile precedence.

- 2026-12-29 — Added a mixed-root CLI regression with nested JS and TS projects, stable output, and recipe-free plan verification.

- 2026-12-29 — Formatted the mixed-workspace init implementation and tests.

- 2026-12-29 — Updated init help to describe root config generation and the single-template override.

- 2026-12-29 — Documented automatic init discovery, tooling hints, and config review before running tasks.

- 2026-12-29 — Added the mixed-language init behavior to the changelog.

- 2026-12-29 — Verified mixed init implementation task 1.1 with the focused tests and updated its OpenSpec status.

- 2026-12-29 — Verified mixed init implementation task 1.2 with the focused tests and updated its OpenSpec status.

- 2026-12-29 — Verified mixed init implementation task 2.1 with the focused tests and updated its OpenSpec status.

- 2026-12-29 — Verified mixed init implementation task 2.2 with the focused tests and updated its OpenSpec status.

- 2026-12-29 — Verified mixed init implementation task 2.3 with the focused tests and updated its OpenSpec status.

- 2026-12-29 — Checked the rebuilt init help against the updated README and changelog.

- 2026-12-29 — Verified formatting, locked Clippy, tests, build, and the mixed-language example on macOS; native Linux and Windows checks were not run.

- 2026-12-29 — Constrained release tag triggers to minor and patch components from 0 through 99.

- 2026-12-29 — Bumped the Lazel package version to 0.1.9.

- 2026-12-29 — Aligned the lockfile package version with 0.1.9.

- 2026-12-29 — Recorded the mixed-language init changes under release 0.1.9.
