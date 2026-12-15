---
name: Lazel
description: Mountain trails for the Lazel website
colors:
  ink: "#141d4a"
  sky: "#b5ccfc"
  night: "#07183d"
  line: "#34446a"
  peach: "#ffccaa"
  terminal: "#040f2a"
  snow: "#f6f8ff"
  muted: "#c4d1f2"
  cache: "#aaeadd"
  primary: "#192354"
  secondary: "#fffdf9ed"
typography:
  display:
    fontFamily: "Hanken Grotesk Variable, sans-serif"
    fontSize: "clamp(4rem, min(7.25vw, 11.3svh), 6rem)"
    fontWeight: 740
    lineHeight: 1.02
    letterSpacing: "-.04em"
  headline:
    fontFamily: "Hanken Grotesk Variable, sans-serif"
    fontSize: "clamp(2.5rem, 4.2vw, 4rem)"
    fontWeight: 740
    lineHeight: 1.02
    letterSpacing: "-.04em"
  body:
    fontFamily: "Hanken Grotesk Variable, sans-serif"
    fontSize: "1.15rem"
    lineHeight: 1.6
  action:
    fontFamily: "Hanken Grotesk Variable, sans-serif"
    fontSize: "1.1rem"
    fontWeight: 680
  code:
    fontFamily: "SFMono-Regular, Consolas, Liberation Mono, monospace"
    lineHeight: 1.9
rounded:
  inline: "4px"
  copy: "8px"
  action: "10px"
  terminal: "14px"
spacing:
  icon: "8px"
  choices: "1.5rem"
  section: "clamp(76px, 9vw, 144px)"
components:
  install:
    backgroundColor: "{colors.primary}"
    textColor: "#ffffff"
    typography: "{typography.action}"
    rounded: "{rounded.action}"
    padding: "0 24px"
  docs:
    backgroundColor: "{colors.secondary}"
    textColor: "{colors.ink}"
    typography: "{typography.action}"
    rounded: "{rounded.action}"
    padding: "0 24px"
  choice-selected:
    textColor: "{colors.peach}"
  terminal:
    backgroundColor: "{colors.terminal}"
    textColor: "{colors.snow}"
    rounded: "{rounded.terminal}"
    typography: "{typography.code}"
  copy:
    backgroundColor: "#1b315c"
    textColor: "#ffffff"
    rounded: "{rounded.copy}"
    size: "44px"
  navigation:
    textColor: "{colors.ink}"
---

# Design System: Lazel

## Overview

**Creative North Star: "Mountain trails"**

The pixel landscape gives Lazel a sense of scale. The sky leaves room for a short headline, while the dark foreground leads into the terminal.

The river catches the dawn light. The same apricot draws attention to a prompt, a link or the current choice.

**Key Characteristics:**

- Open sky above a full-width valley
- Tight headings and spacious command output
- Underlined choices on deep navy

## Colors

### Primary

Use indigo for the main action, ink for text on sky and apricot for interactive details on night. Reserve mint for cache hits.

### Neutral

Snow marks headings and commands. Muted blue carries paragraphs and first-run output. A slate line separates the darker terminal from the page.

## Typography

Hanken Grotesk Variable carries headings, prose and controls. Balance headings over short lines. Keep introductory copy within 30em on desktop and 24em on phones. Use the monospace stack for commands, output and filenames.

## Layout

Center content at 84% width up to 1216px. The example pairs prose and output in a 1fr / 1.12fr grid with a 7% gap. At 940px and below, use 90% width and stack the example with 40px between parts. At 690px and below, tighten navigation and crop the valley around the river and lookout.

## Elevation & Depth

The ridges provide depth. Only the main action casts a shadow (`0 4px 9px #16234923`). Use a darker fill and a single fine border around commands and output.

## Shapes

The supplied diamond mark sits beside the wordmark. Rounded corners increase from inline code through controls to terminal panels. Keep the illustration flush with the viewport edges.

## Components

- **Navigation** pairs the dark mark on sky with the light mark in the footer. Text links underline on hover.
- **Actions** pair a leading terminal icon with Install and a trailing arrow with Docs. Both lighten on hover and have a minimum height of 56px on desktop and 50px on mobile.
- **Run and platform choices** use radio inputs with a 2px underline on the selected label. Keyboard focus uses a 3px outline with a 4px offset.
- **Terminal** holds the command in place as output changes. Reveal lines in sequence only when the reader allows motion.
- **Installer** wraps long commands beside a square copy button. Reserve space below for confirmation or manual copy instructions.

## Do's and Don'ts

### Do:

- **Do** keep the heading and actions against clear sky.
- **Do** keep commands selectable as text.

### Don't:

- **Don't** rely on color alone to identify the selected run or platform.
- **Don't** animate terminal output when reduced motion is requested.
