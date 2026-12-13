---
title: The brand
description: The mark is a pixel door, and the name is set in bold monospace. The palette is warm, and the tone is that of a player.
sidebar:
  order: 31
---

## Decision

The brand of mu-portal has four parts.

1. The mark is a door with an arch, drawn on a grid of 16 by 16 cells. The frame is plum, the light inside the door is amber, and a step of magenta lies under it. From 32 pixels up, a pixel mu stands in the light. At 16 pixels, the door shows with no mu.
2. The wordmark reads `mu▄portal` in a bold monospace font. `mu` is amber, and a magenta block stands in place of the hyphen. The letters are outlines of JetBrains Mono ExtraBold, so the wordmark needs no font on the machine. In prose, in code and in commands, the name stays `mu-portal`.
3. The palette is warm. Dark mode is ink and plum with cream text. Light mode is warm paper with dark ink. Amber is the accent for links and for the current page, and magenta is the second color. Each pair of colors that draws text passes the WCAG 2 AA contrast of 4.5:1 in both modes.
4. The tone is that of a player who writes for other players. It is warm and plain, with a small nod to the ANSI screens of old games. An error message stays plain and says what happened and what to do.

The page [The brand](/contributing/brand/) holds the rules for the use of the brand and the rubric that checks a change.

## Reason

mu-portal is a door to many worlds. A player opens one client and walks into each game through it. A door says that idea without words, and it reads at the size of a browser tab.

A grid of 16 cells matches the favicon of 16 pixels cell for cell. So the smallest icon is exact, with no blur. The pixels also recall the blocks that a MUSH uses to draw a room banner in ANSI. The mu is the first part of the name and the letter of the game type. It needs room to read, so it shows only from 32 pixels up.

A monospace font matches the terminal, where a player spends the time. The block in the wordmark repeats the step under the door, and it is a block glyph of the terminal too. Outlines keep the wordmark the same on each machine and in each image.

Warm colors set mu-portal apart from the cold blue of most developer tools. Amber reads as lamplight in the door. Magenta is a color of the ANSI table, so the brand also fits a terminal.

## Consequences

- One script draws every icon, image and color file from the grids, the palette and the font. A change to the brand is a change to a source file and a run of the script.
- If an exported file does not match its source, a check fails. If a file holds a color outside the palette, the check also fails.
- The docs site shows the logo and uses the brand colors in light and dark mode. It keeps the layout and the fonts of Starlight.
- The built-in theme of the terminal client keeps its colors for now. A later change moves it to the brand palette.
- The ICO favicon uses the light colors, because an ICO has no color scheme. A browser that reads the SVG favicon gets the colors of its mode.
