---
name: Lazel
description: Vercel-inspired monochrome engineering workbench for polyglot monorepo builds.
themeSource: https://21st.dev/@serafimcloud/themes/vercel
colors:
  light:
    background: "oklch(0.99 0 0)"
    foreground: "oklch(0 0 0)"
    card: "oklch(1 0 0)"
    popover: "oklch(0.99 0 0)"
    primary: "oklch(0 0 0)"
    primary-foreground: "oklch(1 0 0)"
    secondary: "oklch(0.94 0 0)"
    muted: "oklch(0.97 0 0)"
    muted-foreground: "oklch(0.44 0 0)"
    border: "oklch(0.92 0 0)"
    input: "oklch(0.94 0 0)"
    ring: "oklch(0 0 0)"
    chart-1: "oklch(0.81 0.17 75.35)"
    chart-2: "oklch(0.55 0.22 264.53)"
    cache-hit: "oklch(0.47 0.14 155)"
  dark:
    background: "oklch(0 0 0)"
    foreground: "oklch(1 0 0)"
    card: "oklch(0.14 0 0)"
    popover: "oklch(0.18 0 0)"
    primary: "oklch(1 0 0)"
    primary-foreground: "oklch(0 0 0)"
    secondary: "oklch(0.25 0 0)"
    muted: "oklch(0.23 0 0)"
    muted-foreground: "oklch(0.72 0 0)"
    border: "oklch(0.26 0 0)"
    input: "oklch(0.32 0 0)"
    ring: "oklch(0.72 0 0)"
    chart-1: "oklch(0.81 0.17 75.35)"
    chart-2: "oklch(0.58 0.21 260.84)"
    cache-hit: "oklch(0.75 0.16 155)"
typography:
  sans:
    fontFamily: "Geist Variable, -apple-system, BlinkMacSystemFont, sans-serif"
  mono:
    fontFamily: "Geist Mono Variable, ui-monospace, SFMono-Regular, monospace"
  display:
    fontSize: clamp(2.45rem, 4.3vw, 3.65rem)
    fontWeight: 600
    lineHeight: 1.04
    letterSpacing: "-0.04em"
  headline:
    fontSize: clamp(1.75rem, 3vw, 2.45rem)
    fontWeight: 600
    lineHeight: 1.1
    letterSpacing: "-0.035em"
  body:
    fontSize: 1rem
    fontWeight: 400
    lineHeight: 1.6
rounded:
  default: 0.5rem
spacing:
  railMax: 1200px
  gutter: clamp(20px, 3.5vw, 40px)
  section: clamp(72px, 8vw, 108px)
---

# Design System: Lazel

## Overview

Lazel's web presence adopts the **21st.dev Vercel OKLCH theme** (`@serafimcloud/themes/vercel`) paired with a Swiss 1px hairline rail layout and self-hosted **Geist** and **Geist Mono** variable typography.

Light and dark modes are both first-class and default to the visitor's system preference (`auto`) via a shared `starlight-theme` preference synced across the landing page (`/`) and Starlight documentation (`/docs`).

## Color Discipline

- **Monochrome canvas and chrome**: Pure high-contrast light (`oklch(0.99 0 0)`) and pure black dark (`oklch(0 0 0)`) backgrounds with crisp 1px hairline borders (`oklch(0.92 0 0)` light / `oklch(0.26 0 0)` dark). Primary and secondary CTAs remain strictly monochrome.
- **Semantic accents only**:
  - **Emerald (`--cache-hit`)**: Reserved for cache hits, restored timing bars, and TOML string literals.
  - **Amber (`--chart-1` / `--signal-amber`)**: Reserved for active cold/parallel DAG beams and terminal task markers.
  - **Blue (`--chart-2` / `--signal-blue`)**: Reserved for TOML section headers and `--affected` diagnostics.

## Layout & Grid

- The sections below the hero share a `1200px` centered architectural rail (`.rail-frame`) with 1px vertical outer borders on viewports `>= 1220px` and subtle `+` corner crosshairs at horizontal section seams.
- Horizontal container padding (`padding-inline`) is kept strictly separate from vertical section spacing (`padding-block`) so rhythm stays consistent across breakpoints.
- The hero and demo share a grainy neutral gradient. The installer, graph and terminal occupy one panel with replay and copy controls. At widths below 900px, Graph and Output share the same space.

## Components

- The sticky masthead centers six links in a recessed monochrome bar with curved shoulders. Below 861px, Menu takes their place. Workbench remains the primary action beside theme and GitHub controls.

- **Task graph & trace**: Light/dark-native dotted SVG stage with animated beams, synced mode tabs (`First run`, `Cached run`, `Parallel`), and a recessed monospace trace well matching `examples/mixed-language/verify.sh`.
- **Configuration ledger**: `lazel init` quickstart strip above a 7/5 hairline split pairing an annotated `lazel.toml` (`[workspace].inputs`, `depends_on`, `^build`, `cache = true`, `interactive = true`) with bidirectional pin cross-highlighting.
- **Benchmarks & mechanics**: Click-to-copy Apple Silicon timing rows above a 2x2 hairline bento covering `--affected`, `--dry=json` / `--graph`, `--filter` + cached log replay, and clean process-tree teardown.
- **Comparison spec sheet**: Bordered tabular matrix comparing Lazel, GNU Make, Turborepo, and Bazel with thin horizontal rules, no zebra striping, and row hover tracking.
- **Workbench drawer & Installer**: Vaul drawer (`⌘K` / `Ctrl K`) synced with the showcase and `#install` OS switchers via `localStorage` and custom DOM events.

## Accessibility & Motion

- Focus rings use `--ring` (`2px solid`, `2px` offset) across all interactive controls and hidden radio tabs.
- All animations, beam pulses, and smooth scrolling honor `prefers-reduced-motion: reduce`.
