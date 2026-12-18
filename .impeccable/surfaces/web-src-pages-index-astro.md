---
version: 1
slug: "web-src-pages-index-astro"
primary_target: "web/src/pages/index.astro"
related_targets: ["web/src/style.css","web/src/Install.astro"]
---

# Lazel landing page

Mode: Persuade. Scope: full single-page static Astro landing surface for Lazel (`v0.1.6`), a Rust task runner for mixed-language monorepos (*lazy + Bazel*).

Audience & job: Polyglot systems, backend, and platform engineers coordinating Rust, Python, Go, C++, and TypeScript builds in one repository who want Bazel's dependency order, SHA-256 local caching, and bounded parallel execution without rewriting existing shell commands into Starlark. Primary action: copy and run the verified macOS/Linux or Windows installer command, or inspect the source and documentation on GitHub.

Proof & constraints: Keep the isolated `web/` Astro package, the supplied 4-node diamond DAG logo marks, the exact documented Unix and Windows installer commands from `README.md`, and the exact cold/warm stderr traces verified by `examples/mixed-language/verify.sh` (`web/tests/site.test.mjs`). Include Apple Silicon 4-task diamond timings from `MEMORY.md` (`323.5 ms` 1-job cold, `206.0 ms` 2-job cold, `6.6 ms` 2-job restored), honest comparison against Make, Turborepo, and Bazel, 6-target native binary & `lazel update` details, and clearly labeled upcoming roadmap milestones from `PLAN.md`.

## Direction contract

**THESIS** — Lazel is a stamped machinist routing traveler for your monorepo: keep the exact shell commands each project already runs, bolt them to one `lazel.toml` dependency plate, and get Bazel-grade ordering, verified cache restores, and bounded parallel execution without Starlark ceremony. Refuses generic neon-glow dark SaaS templates and unrelated fantasy illustration.

**OWN-WORLD** — Anodized gunmetal bench ground (`#161a20`) and brushed aluminum specification plates (`#1e242c`) over recessed inspection wells (`#0e1217`), ruled by crisp `#313b48` plate seams and corner registration marks. High-visibility safety saffron (`#f2a900`) drives primary controls and active DAG pins; verified-tolerance mint (`#34d399`) marks SHA-256 cache hits; DIN-lineage `Barlow Semi Condensed` and `Barlow` carry headings and prose while `JetBrains Mono` is reserved strictly for TOML, CLI commands, digests, and timings.

**STORY** — A developer immediately grasps why "lazy + Bazel" means zero build-script rewrites, toggles the live routing bench across Cold, Parallel (`--concurrency 2`), and Cached runs to see DAG deduplication and `323.5 ms` to `6.6 ms` cache restoration, audits the `lazel.toml` contract and tool comparison matrix (vs Make, Turborepo, Bazel), sees the transparent roadmap, and copies the SHA-256-verified installer for macOS/Linux or Windows.

**FIRST VIEWPORT** — At `1280x800` without scrolling: a compact 64px bolted specification masthead with the 4-node diamond mark, section anchors, and `v0.1.6` GitHub link; below it, an asymmetric two-bay workbench (`5fr / 7fr`). Left bay: tight `Barlow Semi Condensed` thesis headline, one crisp 18-word sentence explaining `lazel.toml` across languages, and a direct link to the Unix/Windows installer and a docs link. Right bay: a unified dual-well routing plate pairing the four-node parallel example or two-task fixture with its corresponding trace (`First run`, `Cached run`, `Parallel`). The annotated TOML follows immediately below.

**FORM** — Machinist routing plate (CNC shop-floor traveler), grounded candidate 6 on the ordered list, `seed:b821882f34f0c3cd`, raised with single-signal saffron discipline, mechanically linked DAG-to-stderr state switching, cataloged specification plates, and structural 4-node diamond geometry.

**FINISH** — "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
