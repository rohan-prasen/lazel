---
name: Lazel
description: A machinist’s routing plate for mixed-language builds.
colors:
  bg-bench: "#161a20"
  bg-plate: "#1c2127"
  bg-plate-alt: "#262d35"
  bg-well: "#0d1015"
  bg-row-hover: "#212833"
  ink: "#eef2f7"
  ink-secondary: "#b9c5d4"
  ink-muted: "#93a3b8"
  ink-on-signal: "#121519"
  rule: "#303840"
  rule-strong: "#39434e"
  signal: "#f2a900"
  signal-hover: "#ffbc1f"
  signal-tint: rgba(242, 169, 0, 0.13)
  cache-hit: "#34d399"
  cache-tint: rgba(52, 211, 153, 0.13)
typography:
  display:
    fontFamily: Barlow Semi Condensed, sans-serif
    fontSize: clamp(3rem, 5.45vw, 4.95rem)
    fontWeight: 600
    lineHeight: 1.02
    letterSpacing: "-0.025em"
  headline:
    fontFamily: Barlow Semi Condensed, sans-serif
    fontSize: clamp(2rem, 3.2vw, 2.85rem)
    fontWeight: 600
    lineHeight: 1.07
    letterSpacing: "-0.022em"
  title:
    fontFamily: Barlow Semi Condensed, sans-serif
    fontSize: clamp(1.22rem, 1.6vw, 1.42rem)
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.015em"
  body:
    fontFamily: Barlow, sans-serif
    fontSize: 1.0625rem
    fontWeight: 400
    lineHeight: 1.62
  trace:
    fontFamily: JetBrains Mono, monospace
    fontSize: 0.84rem
    fontWeight: 400
    lineHeight: 1.68
rounded:
  plate: 12px
  control: 8px
spacing:
  gutter: clamp(20px, 4vw, 40px)
  section: clamp(64px, 7vw, 96px)
  compact: 68px
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.ink-on-signal}"
    rounded: "{rounded.control}"
    padding: 0 20px
  button-secondary:
    backgroundColor: "{colors.bg-plate-alt}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: 0 20px
  copy:
    backgroundColor: "{colors.bg-plate-alt}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: 0 16px
  run-mode:
    textColor: "{colors.ink-muted}"
    padding: 4px 2px
  navigation:
    textColor: "{colors.ink-secondary}"
    padding: 8px 0
  trace:
    backgroundColor: "{colors.bg-well}"
    textColor: "{colors.ink-secondary}"
    typography: "{typography.trace}"
    padding: 16px
---

# Design System: Lazel

## Overview

**Creative North Star: "Machinist routing plate"**

A machinist’s routing plate shows where a part goes next. Lazel gives a build the same treatment. Follow the connections between tasks, then read the command and its output directly below the graph.

A dark bench surrounds lighter panels. Fine seams separate the controls from the work. Commands sit in recessed wells so a developer can distinguish the text to copy from the explanation beside it.

**Key Characteristics**

- Condensed headings and tabular figures
- Saffron routes and mint cache hits
- Dependency paths paired with terminal output

## Colors

Gunmetal surfaces make the active route easy to spot.

### Primary

- **Safety saffron** marks selected controls, active routes and the final task in the parallel trace. Use dark ink on solid saffron.

### Secondary

- **Mint** links cache hits in the trace to restored timings. It also distinguishes TOML strings from keys.

### Neutral

- **Bench**, **plate** and **well** separate the page, the instrument and the output. Use the lighter alternate plate for rails.
- **Ink** carries headings and values. Secondary ink carries explanations. Muted ink labels supporting details.

**The Linked Trace Rule.** When the selected run changes, update the graph, command and output together.

## Typography

Barlow Semi Condensed and Barlow fall back to sans-serif. JetBrains Mono falls back to monospace.

### Hierarchy

- **Display and headline** use tight tracking and weight 600. Keep the headline’s two lines together.
- **Title** introduces a single mechanism or milestone.
- **Body** runs to 66 characters per line at most. Shorter introductions leave space for the diagram.
- **Trace** uses monospaced text. Use tabular numbers for measured durations.

## Layout

Center content in a 1260px wrapper with fluid gutters. The wider side of the hero holds the graph. Below it, the configuration panel gives seven columns to TOML and five to its notes, with a 16px gap.

At 1040px the main grids stack. At 860px navigation moves into a menu. At 760px section padding contracts and durations move under their bars. At 560px the command and copy action stack. Keep horizontal scrolling local to the comparison table and code.

## Elevation & Depth

A one-pixel outline separates each plate from the bench. Finer internal rules divide rows. Use a light install button against the graphite background.

## Shapes

Round plate corners by 12px and action controls by 8px. Use plain text for repository links and release versions. Small circular pins connect configuration lines to their notes.

## Components

### Navigation and actions

Keep the diamond mark beside the wordmark. Underline navigation links on hover. The primary action jumps to the installer and turns saffron on hover. The documentation link uses an outlined plate and a stronger border on hover. Both actions depress by one pixel when pressed.

### Routing plate

Use a dotted field behind the SVG. An animated beam follows the dependency path between two mixed-language tasks or the branches of a parallel diamond. Keep the selected mode underlined and the trace readable with reduced motion.

### Configuration and timings

Match numbered pins in the TOML to their explanations. Align measured values at the right edge of the desktop timing rows. Keep the measurement note attached to the bars.

The homepage scroll reveal occupies 1.6 viewport heights before the benchmark. Skip it when visitors prefer reduced motion.

### Installer

Use a two-segment switch above the selectable command. A sliding inset highlights the remembered operating system. Keep the copy action adjacent and report its result in text. Use a two-pixel saffron focus outline with a three-pixel offset.

## Do's and Don'ts

### Do:

- **Do** pair each timing with its command and measurement conditions.
- **Do** preserve a visible focus outline when moving between run modes and operating systems.

### Don't:

- **Don't** rely on color alone to distinguish a cache hit from a fresh run.
- **Don't** let a long command widen the page.
