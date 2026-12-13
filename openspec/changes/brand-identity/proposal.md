# Proposal

## Why

mu-portal has no visual identity. The documentation site shows the stock Starlight icon and colors, and nothing ties it to the project. The owner explored four directions and chose "Pixel door": an arched door drawn on a pixel grid, with amber lamplight and a pixel mu in the light. #259 tracks this change. This change makes the assets and gives the site its colors. It records the brand in the docs. It adds a skill that checks later work against the brand.

## What Changes

- A new folder `docs/brand/` holds the sources of the brand: the pixel grids of the door and of the mu, the outlined wordmark, the palette, and one script that writes every exported file from them.
- The script writes:
  - the mark as SVG, and the favicon as SVG that follows the light or dark setting of the system,
  - `favicon.ico` with 16 and 32 px images, for browsers that do not read an SVG favicon,
  - the touch icon of 180 px and the web app icons of 192 and 512 px,
  - the social image of 1280 by 640 px, as SVG and PNG, for the site and for the repository,
  - an app-icon master of 1024 px, full bleed, for the later desktop and phone clients,
  - the CSS of the site colors.
- The script checks the palette. If a text pair of the palette is below WCAG 2 AA contrast, the script fails.
- A check task compares the exported files with a fresh run of the script, and it fails on a difference. The task `docs:check` runs it, so CI runs it.
- The docs site gets the logo in its header, and the favicons and touch icons.
- The page meta of the site names the social image.
- The site gets the brand colors in light and dark mode.
- A decision page records the brand: the idea, the name treatment, the tone and the palette, with the reason for each.
- A Contributing page holds the brand rules and the rubric. The rubric has a mechanical part and a judgment part.
- A project skill, `brand-compliance`, applies the rubric to a branch. A script runs the mechanical rows. The agent reads the judgment rows: the voice of the docs and the voice of the text of the client. `AGENTS.md` lists the skill.

What you notice:

- The wordmark reads `mu▄portal`: `mu` in amber, a magenta block in place of the hyphen, then `portal`. Its letters are outlined from an open-licensed bold monospace font, so the wordmark does not depend on a font on the machine. In prose, code, the binary and the repository the name stays `mu-portal`.
- The favicon at 16 px shows the door and its light, with no mu. From 32 px up, the pixel mu stands in the light.
- The site colors change in both modes: warm ink and plum in dark mode, warm paper in light mode, amber links and accents, magenta as the second color.
- The site keeps the Starlight layout and fonts. Only the colors, the logo, the icons and the home page change. The home page gets a hero with a picture of a doorway.
- A pull request that changes a source in `docs/brand/` and does not run the script fails `docs:check`.
- The skill reports each row of the rubric as pass, fail or needs-review. It changes no file and posts nothing.

Not tested by an automated test:

- The look of the assets. A person reads the exported files once, in a browser tab and on a phone home screen.
- The voice rows of the rubric. They need judgment, so the skill reports them for a person or an agent to read.
- The social preview of the repository. GitHub takes it only as an upload in the repository settings, so the owner uploads the PNG by hand.

Differs from the convention of the field:

- Most projects keep their logo files as hand-edited SVG. Here a script writes every exported file from a few sources, so the sizes and the colors cannot drift apart.
- A pixel mark usually ships as a PNG. Here the mark stays vector: each pixel is a square in the SVG, so it scales without blur.

Not in this change:

- The built-in theme of the terminal client. #485 moves it to the brand palette, because it needs its own design of which color means what.
- A desktop or phone app icon in its platform format, such as `.icns` or an asset catalog. The later clients make them from the master.
- A new font for the text of the site.
- A brand kit page for people outside the project.

## Capabilities

### New Capabilities

- `brand`: the sources of the brand and the files that a script exports from them. It also holds the check that keeps the two equal, and the palette with its contrast check. It covers the use of the brand on the docs site, and the brand-compliance skill with its rubric.

### Modified Capabilities

None.

## Impact

New files:

- `docs/brand/`: the sources, the font file of the wordmark, the script and the exports.
- `docs/public/`: the favicons, the touch icons and the social image.
- A CSS file for the site colors.
- `docs/src/content/docs/decisions/brand.md` and `docs/src/content/docs/contributing/brand.md`.
- `.agents/skills/brand-compliance/`, with a link in `.claude/skills/`.

Changed files:

- `docs/astro.config.mjs`: the logo, the favicon, the head tags and the custom CSS.
- `docs/src/content/docs/index.md`: the hero of the home page, with `hero.png`.
- `docs/package.json`: the scripts for the brand build, the check and the tests.
- `mise.toml`: `docs:check` runs the brand check.
- `AGENTS.md`: the new project skill.

Removed: the stock Starlight `docs/public/favicon.svg`.

Dependencies: `opentype.js`, `sharp-ico` and `color-name` become dev dependencies of the docs. The script uses it to turn the letters of the wordmark into paths, from a font file under `docs/brand/` with its OFL license. `sharp` is already a dependency of the docs, and it writes the PNG files.
