---
title: The brand
description: The rules of the brand and the home of its sources. The page also gives the voice and the rubric that checks a change.
sidebar:
  order: 7
---

This page is the only place that states the rules of the brand. The decision [The brand](/decisions/brand/) gives the reason for each part.

## The sources and the exports

The sources of the brand are in `docs/brand/`:

| Path | Holds |
|---|---|
| `src/door.txt` | the grid of the door: `o` frame, `l` light, `s` step, `.` empty |
| `src/mu.txt` | the grid of the mu: `X` a cell, `.` empty |
| `src/palette.json` | the colors of the mark and every Starlight color token, for each mode |
| `src/fonts/` | the font files of the wordmark and their license |
| `src/hero.png` | the picture of the hero on the home page, a painted picture outside the palette rule |
| `build.mjs` | the script that writes every export |
| `check.mjs` | the check of the exports |

To change the brand, change a source and run `pnpm --dir docs brand:build`. Commit the sources and the exports together. Never edit an exported file by hand. The script writes these folders:

- the masters to `docs/brand/masters/`
- the icons and the social image to `docs/public/`
- the logos to `docs/src/assets/brand/`
- the colors to `docs/src/styles/brand.css`

If a pair of colors that draws text has a contrast below 4.5:1, the script stops and names the pair. If a color token of Starlight is missing from the palette, the script stops and names the token.

## The rules of the mark and the name

- Use only the exported files. Do not draw the mark again, stretch it, turn it or add a shadow.
- Show the mark at a whole number of pixels for each cell. At 16 pixels, use the door with no mu.
- Leave clear space around the mark of at least two cells on each side.
- In prose, in commands and in file names, write the name as `mu-portal`, in lower case with a hyphen. An identifier in code follows the rules of its language, such as `MU_PORTAL_HOME`. The block glyph `▄` belongs only to the wordmark.
- The binary is `mu`. Write `mu` for the command and `mu-portal` for the project.

## The rules of color

- Use only the colors of `palette.json`. Each exported SVG file and the site CSS hold no other color.
- Amber is the accent: links, the current page and the focus. Magenta is the second color: the step of the door and the block of the wordmark. Use magenta for small marks only, never for text.
- Each new pair of colors that draws text passes 4.5:1 in both modes.

## The voice

The voice is that of a player who writes for other players.

- In the docs, write plain English by the simple-english rules. Speak to the reader as "you". Use the words of the games, such as world, pose, page and character, where they fit.
- A small nod to the old ANSI screens is welcome in a title or a tagline. It never replaces a fact.
- In the text of `mu`, a notice says what happened in one line. An error says what failed, then what to do. It names the world, the file or the port. It makes no joke and uses no exclamation mark.
- Write no marketing words. State the fact instead.

## The rubric

The skill `brand-compliance` applies this rubric to a branch. Its script reads this table. A mechanical row has a script check. A judgment row needs a reader.

| Row | Kind | Check |
|---|---|---|
| `exports` | mechanical | `pnpm --dir docs brand:check --only drift` passes |
| `colors` | mechanical | `pnpm --dir docs brand:check --only colors` passes |
| `name` | mechanical | prose of the docs, `README.md` and `CONTRIBUTING.md` spells the name `mu-portal` |
| `voice-docs` | judgment | each changed docs page follows the voice of the docs |
| `voice-client` | judgment | each changed notice and error text of `mu` follows the voice of the client |
