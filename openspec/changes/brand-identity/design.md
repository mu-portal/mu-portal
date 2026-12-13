# Design

## Context

See proposal.md for the reason. The docs site is an Astro and Starlight project in `docs/`, with its own `package.json` and pnpm lockfile. `sharp` is already one of its dependencies. The site has no `customCss`, no logo and no `site` URL. `docs/public/favicon.svg` is the stock Starlight icon.

The task `docs:check` in `mise.toml` installs the packages, checks the architecture model and builds the site. CI runs it.

The installed Starlight, at the version of the lockfile, sets its colors in `props.css`. Both modes set `white`, `gray-1` to `gray-6`, `black`, `accent-low`, `accent` and `accent-high`. Light mode also sets `gray-7`, which the navigation background uses. Text comes from `text`, which is `gray-2`, and from `text-accent` and `text-invert`. In dark mode, `text-accent` is `accent-high`, and `text-invert` is `accent-low` on `accent-high`. In light mode, `text-accent` is `accent`, and `text-invert` is `black` on `accent`. These facts come from `docs/node_modules/@astrojs/starlight/dist/style/props.css`, read on 2026-12-13.

The Starlight documentation, read with Context7 on the same day, shows `logo` with `light` and `dark` files and `replacesTitle`. It shows `favicon` with a file in `public/`, and an ICO fallback added through `head`.

The brand comes from the exploration of #259. The owner chose B2, "Pixel door". The sketches are in a local folder that git ignores, and this change does not commit them. Engram record `qnw8mb4p93` holds the chosen marks, grids and palette values.

## Goals / Non-Goals

**Goals:**

- A person changes a grid, a color or the font in one place, runs one command, and every export follows.
- Each image that the grid draws is exact at its size, with no blur and no blend.
- A check in CI catches an export that no longer matches its source.

**Non-Goals:**

- A generator for platform icon formats such as `.icns`.
- A design system for the site beyond the color tokens of Starlight.

## Decisions

### D1: The brand lives in `docs/brand/`

The layout of the folder:

| Path | Holds |
|---|---|
| `docs/brand/src/door.txt` | the 16 by 16 grid of the door: `o` frame, `l` light, `s` step, `.` empty |
| `docs/brand/src/mu.txt` | the 6 by 8 grid of the mu: `X` a cell, `.` empty |
| `docs/brand/src/palette.json` | the colors of the mark for each mode, and each Starlight token for each mode |
| `docs/brand/src/fonts/` | the two font files of the wordmark and `OFL.txt` |
| `docs/brand/src/hero.png` | the picture of the hero on the home page |
| `docs/brand/build.mjs` | the script that writes every export |
| `docs/brand/check.mjs` | the drift check and the color check |
| `docs/brand/masters/` | `app-icon-1024.png`, `social.png` for the repository settings, `mark.svg`, `wordmark.svg`, `social.svg` |

The script also writes into the site. The favicons, the touch icon, the web app icons, `social.png` and `site.webmanifest` go to `docs/public/`. `logo-light.svg` and `logo-dark.svg` go to `docs/src/assets/brand/`. The CSS goes to `docs/src/styles/brand.css`.

The node project of the docs already has `sharp` and a lockfile that Renovate reads. A folder at the root needs a second Node project.

Alternative: `brand/` at the root of the repository. The owner chose `docs/brand/`.

### D2: The grids are text files

Each grid is a text file of characters, one row for each line. A person edits the door in a text editor and sees its shape. The same grids draw the SVG and the PNG files, so the vector and the raster images cannot differ.

The script checks the shape of each grid before it writes. `door.txt` has 16 rows of 16 characters from `o`, `l`, `s` and `.`. `mu.txt` has 8 rows of 6 characters from `X` and `.`. Each cell of the mu lies on a light cell of the door. If a grid breaks a rule, the script names the file, the row and the column, and writes no file.

Alternative: the grids as arrays in the script. Rejected: a change to the shape is then a change to code.

### D3: Grid images are drawn as raw pixels

The script draws each PNG and each ICO image of the mark from the grid into a raw RGBA buffer. `sharp` encodes the buffer as PNG with no resize. So a cell is an exact square of pixels, and no rasterizer blends two colors.

The mu stands at columns 5 to 10 and rows 6 to 13 of the door grid. One cell of the mu is one cell of the door. A mu cell takes the frame color.

The cell size and the margin for each image:

| Image | Cell | Mark size | Margin and background |
|---|---|---|---|
| 16 px favicon | 1 | 16 | none, transparent, no mu |
| 32 px favicon | 2 | 32 | none, transparent |
| touch icon 180 | 10 | 160 | 10 px, dark background |
| icon 192 | 10 | 160 | 16 px, dark background |
| icon 512 | 26 | 416 | 48 px, dark background |
| app icon 1024 | 48 | 768 | 128 px, dark background |

The margins keep the door inside the safe area of a platform mask.

The SVG files draw each cell as a `rect` with its own `fill`, so they stay vector and no shape falls back to black. `favicon.svg` shows no mu, because a browser tab draws it at 16 px. It names its three colors as CSS variables: `--frame`, `--light` and `--step`. A `style` element sets the light values on the root, and a `@media (prefers-color-scheme: dark)` block sets the dark values. Each `rect` has `fill="var(--frame)"` or one of the others.

Alternative: draw the SVG and rasterize it with `sharp`. Rejected: the rasterizer smooths the edges of the cells at small sizes.

### D4: The ICO holds two PNG images

`favicon.ico` holds the 16 px and the 32 px PNG images. The ICO uses the light colors of the mark, because an ICO has no color scheme.

The script uses `encode` of the `sharp-ico` package, which takes the PNG buffers as they are. The tests read the file with `decode` of the same package. The script does not use `sharpsToIco`, because it resizes the images when it gets options.

Alternative: write the ICO header by hand. Rejected by the project rule to reuse open source first.

### D5: The wordmark is outlined from JetBrains Mono

The wordmark uses JetBrains Mono ExtraBold. The line under it in the social image uses JetBrains Mono Regular. Both are under the SIL Open Font License 1.1, which allows their use in a logo. The two font files and `OFL.txt` are in `docs/brand/src/fonts/`, so `--src` holds every source.

At each run, the script reads the glyphs with `opentype.js` and writes them as SVG paths. It gives each path an explicit `fill`, because `opentype.js` leaves out a black fill. The block between `mu` and `portal` is a `rect` in the magenta of the palette, with the width of one letter. So no exported SVG holds a `text` element or names a font.

The three files with the wordmark:

- `wordmark.svg`: the letters alone, in the dark colors.
- `logo-light.svg` and `logo-dark.svg`: the mark at 32 units, then the letters, in the colors of their mode. The site header shows them, so the header holds the mark and the name.
- `hero.png`: a copy of the source `docs/brand/src/hero.png`, for the hero of the home page. The picture is a lit doorway in a stone arch, drawn as pixel art. It came from a Google image model, through fal.ai, during the exploration of the brand, and its metadata records that origin. It shows the B2 idea, a door to the worlds. It is a painted picture with many colors, so it is outside the color rule of D6, which covers the SVG and CSS exports. The script copies its bytes and draws nothing.
- `social.svg`: a view box of 1280 by 640 on the dark background. The mark stands at the left with a cell of 16 units. The wordmark and the line "A client and server for MU* text games" stand at its right, as paths.

The script turns `social.svg` into `social.png` with `sharp`, at the density that gives 1280 by 640 pixels.

Alternatives: IBM Plex Mono, which is also OFL, and has a softer shape that fits the pixel door less well. A pixel font drawn on the grid, which the owner did not choose.

### D6: The palette holds every Starlight token

`palette.json` holds, for each mode, a value for each token of the Context: `white`, `gray-1` to `gray-6`, `black`, `accent-low`, `accent` and `accent-high`, and `gray-7` in light mode. It also holds the hues `orange`, `green`, `blue`, `purple` and `red`, each with its `-low` and `-high` form, because the asides and the badges of Starlight read them. It also holds the mark colors of each mode, `frame`, `light` and `step`, and the `second` color. The mu takes the frame color.

If a mode lacks a token, the script names the token and the mode, and writes no file.

The script writes `brand.css` with the dark tokens on `:root` and the light tokens on `:root[data-theme='light']`. `astro.config.mjs` adds the file to `customCss`.

The values come from the B2 sketch. The gray steps between the background and the text are new. The hues are warm forms of the stock hues of Starlight. Caution uses the amber of the accent.

### D7: The contrast check runs before any write

The script reads the palette and checks each pair of tokens that Starlight uses to draw text, in each mode:

| Pair | Dark mode | Light mode |
|---|---|---|
| heading on background | `white` on `black` | `white` on `black` |
| text on background | `gray-2` on `black` | `gray-2` on `black` |
| muted text on background | `gray-3` on `black` | `gray-3` on `black` |
| text on the sidebar | `gray-2` on `gray-6` | `gray-2` on `gray-7` |
| link on background | `accent-high` on `black` | `accent` on `black` |
| current page in the sidebar | `accent-low` on `accent-high` | `black` on `accent` |
| text of the primary button | `black` on `accent-high` | `black` on `accent` |
| text on inline code | `gray-2` on `gray-5` | `gray-2` on `gray-6` |
| text of an aside | `white` on the low hue | `white` on the low hue |
| title and links of an aside | the high hue on the low hue | the high hue on the low hue |

The asides are note in blue, tip in purple, caution in orange and danger in red. Green is used only by badges.

Each pair needs at least 4.5:1, by the WCAG 2 formula. The script compares the ratio with no rounding, so 4.5 passes and 4.49 fails. No pair of hex colors gives exactly 4.5:1 in floating point, so the test of 4.5 calls the compare function of the script. A pair below the limit stops the script before it writes a file.

The script takes `--src <folder>` and `--out <folder>`. Their defaults are the committed folders. A test points them at a copy, so it can run the script with a bad palette.

### D8: The drift check compares by kind

`check.mjs` takes `--src <folder>` and `--exports <folder>`, with the committed folders as defaults. It builds the exports in memory with the functions of the script, and compares each one with the file in the export folder:

- SVG, CSS and JSON: equal bytes.
- PNG and ICO images from a grid: equal decoded pixels. This allows a different PNG encoder version.
- `social.png`: at most 1% of the pixels differ, and no channel differs by more than 8 of 255. Exactly 1% at 8 of 255 passes. The outlines of the letters are rasterized, and anti-aliasing can differ between macOS and the Linux of CI.

The color check reads each export SVG and `brand.css`. It finds each color in any CSS form. The forms are a hex of 3, 4, 6 or 8 digits, the functions `rgb()`, `rgba()`, `hsl()` and `hsla()`, and the CSS color names. The names come from the `color-name` package. If the six-digit form of a hex color is a palette value, in any case, the color passes. Every other form fails. `none` and `var(...)` are not colors. The check also fails a `rect`, `path`, `circle` or `polygon` that has no `fill` and no parent with a `fill`.

`--only drift` and `--only colors` run one half of the check. With no flag, the check runs both. If a check fails, it exits with status 1. It changes no file in either folder.

### D9: The checks run in `docs:check`

`docs/package.json` gets three scripts. `brand:build` runs the export script, `brand:check` runs the drift and color check, and `brand:test` runs the tests with `node --test`. The task `docs:check` runs `brand:check` before the build, and `brand:test` after the build, because the tests of the site read `docs/dist/`. If `docs/dist/` is missing, a site test fails.

The tests use only the test runner of Node, so they add no test dependency.

### D10: The site configuration

`astro.config.mjs` sets:

- `logo` with `light: './src/assets/brand/logo-light.svg'`, `dark: './src/assets/brand/logo-dark.svg'` and `replacesTitle: true`, because the logo holds the name,
- `favicon: '/favicon.svg'`,
- `head` entries for `favicon.ico`, `apple-touch-icon.png`, `site.webmanifest` and the `og:image` meta,
- `customCss: ['./src/styles/brand.css']`.

The home page, `index.md`, uses the `splash` template of Starlight. Its `hero` holds `hero.png` for both modes, the tagline "A client and server for MU* text games" and one action, a link to the first-run guide. The page links no repository, because pages under `docs/` link only to other documentation.

The brand `favicon.svg` replaces the stock file with the same name. So the test of the stock icon compares the bytes of the built file with the brand export.

The `og:image` URL is relative, because the site has no host yet.

### D11: The rubric is on a Contributing page, and the skill runs it

The page `contributing/brand.md` states the brand rules and holds the rubric as one table. Each row has an id, a kind and a check:

| Row | Kind | Check |
|---|---|---|
| `exports` | mechanical | `brand:check --only drift` passes |
| `colors` | mechanical | `brand:check --only colors` passes |
| `name` | mechanical | prose spells the name `mu-portal` |
| `voice-docs` | judgment | changed docs prose follows the brand voice |
| `voice-client` | judgment | changed notice and error text of `mu` follows the brand voice |

The script `.agents/skills/brand-compliance/rubric.py` runs with `uv run --script`, as the audit of `tracking-audit` does. It reads the rubric table from the page, so the rows live in one place. If a known row id is missing, it names it and exits with status 2. It runs each mechanical row alone, so a stale export fails `exports` and leaves `colors` to its own result.

For the `name` row, the script reads the `.md` and `.mdx` files of `docs/src/content/docs/`, `README.md` and `CONTRIBUTING.md`. In an `.mdx` file, it first drops the import and export lines and the lines of JSX tags. It parses the rest with `markdown-it-py` and reads only the text tokens. So code spans, code blocks and link targets do not count. A match of `mu[-_ ]?portal` in any case that is not exactly `mu-portal` fails the row.

For the judgment rows, the script prints `needs-review` and the files of the branch that each row covers. `SKILL.md` tells the agent to read those changes against the voice rules of the page. The agent reports each finding with its file and line.

### D12: A decision page records the brand

`decisions/brand.md` follows the shape of the other decision pages: Decision, Reason and Consequences. It records the mark, the name treatment, the tone and the palette, with the reason for each. It names no issue, by the rule for pages under `docs/`. A site test reads the built page and checks the order of its three headings.

## Risks / Trade-offs

- [Renovate does not see a new release of the vendored font files.] → A new font release changes nothing that the brand needs. If the brand changes, a person updates the files by hand.
- [The tolerance of `social.png` can hide a real change of a few pixels.] → `social.svg` is compared in bytes. A real change of the design changes the SVG first.
- [The ICO uses the light colors. Its frame is dark on a dark browser tab.] → The amber light still shows on a dark tab. A browser that reads the SVG favicon gets the dark colors.
- [A new Starlight release can add a color token.] → The token list of D6 is in the script. A new token falls back to the stock color of Starlight until a person adds it. If Starlight changes how it draws text, the pairs of D7 change too.

## Requirement map

| Requirement | Decision |
|---|---|
| Brand sources | D1, D2, D5 |
| One script exports every file | D1, D3, D4, D5, D6, D7 |
| Sizes of the exported images | D3, D4, D5 |
| The mu shows only from 32 px | D2, D3 |
| One grid cell is one pixel at 16 px | D3 |
| The SVG favicon follows the color scheme | D3, D6 |
| The wordmark needs no installed font | D5 |
| The app-icon master is full bleed | D3 |
| The palette passes WCAG 2 AA | D7 |
| The palette holds every Starlight color token | D6 |
| Exports stay equal to the sources | D8, D9 |
| A stale export fails the check | D8, D9 |
| Only palette colors in the brand files | D3, D5, D8 |
| The site uses the brand | D5, D6, D10 |
| A decision page records the brand | D12 |
| A Contributing page holds the rubric | D11 |
| Brand-compliance skill | D11 |
| The rubric script reports each mechanical row | D8, D11 |
| Spelling of the name | D11 |

## Reuse

- The export script follows the build scripts of the docs project, `docs/package.json`, and uses `sharp` from it. `docs/brand/build.mjs` (new).
- The drift and color check uses the same project. `docs/brand/check.mjs` (new).
- The tests use the test runner of Node, as no test of the docs exists yet. `docs/brand/test/build.test.mjs` (new), `docs/brand/test/check.test.mjs` (new), `docs/brand/test/site.test.mjs` (new).
- The configuration of the site extends `docs/astro.config.mjs`.
- The CSS follows the custom CSS of Starlight. `docs/src/styles/brand.css` (new).
- The logo files follow the light and dark logo of Starlight. `docs/src/assets/brand/logo-light.svg` (new), `docs/src/assets/brand/logo-dark.svg` (new). The hero follows the `hero` front matter of Starlight. `docs/brand/src/hero.png` (new), `docs/src/assets/brand/hero.png` (new), `docs/src/content/docs/index.md`.
- The stock icon goes away. `docs/public/favicon.svg` is replaced by the brand file of the same name.
- The CSS color names come from the `color-name` package, a new dev dependency of the docs.
- The skill follows the layout of `tracking-audit`: `.agents/skills/tracking-audit/SKILL.md`, `.agents/skills/tracking-audit/audit.py` and `.agents/skills/tracking-audit/test_audit.py`. New: `.agents/skills/brand-compliance/SKILL.md` (new), `.agents/skills/brand-compliance/rubric.py` (new), `.agents/skills/brand-compliance/test_rubric.py` (new).
- The link of the skill follows `.claude/skills/tracking-audit`. `.claude/skills/brand-compliance` (new).
- The decision page follows `docs/src/content/docs/decisions/client-chrome.md`. `docs/src/content/docs/decisions/brand.md` (new).
- The Contributing page follows `docs/src/content/docs/contributing/tui-style.md`. `docs/src/content/docs/contributing/brand.md` (new).
- The check task extends the task `docs:check` in `mise.toml`.

## Invariants

- I1: Each committed export equals a fresh run of the script, within the tolerance of its kind. Enforced: `docs/brand/check.mjs`. Test: `docs/brand/test/check.test.mjs`, "a stale export fails the check" and the tolerance boundary tests.
- I2: Each text pair of D7 passes 4.5:1 in both modes. Enforced: `docs/brand/build.mjs`. Test: `docs/brand/test/build.test.mjs`, "a pair at exactly 4.5:1 passes" and "a pair just below 4.5:1 stops the script".
- I3: Each color in an exported SVG and in `brand.css` is a palette value, and each shape names its fill. Enforced: `docs/brand/check.mjs`. Test: `docs/brand/test/check.test.mjs`, "another color form fails the check" and "a shape with no fill fails the check".
- I4: No exported SVG holds a `text` element or a font name. Enforced: `docs/brand/build.mjs`. Test: `docs/brand/test/build.test.mjs`, "no text element in the wordmark".
- I5: The rubric script changes no file. Enforced: `.agents/skills/brand-compliance/rubric.py`. Test: `.agents/skills/brand-compliance/test_rubric.py`, which compares the tree before and after a run.
- I6: The palette holds every Starlight token of each mode. Enforced: `docs/brand/build.mjs`. Test: `docs/brand/test/build.test.mjs`, "a missing token stops the script".
- I7: The grids have their shape and their characters, and the mu lies on light cells. Enforced: `docs/brand/build.mjs`. Test: `docs/brand/test/build.test.mjs`, "a bad grid stops the script".
- I8: The check changes no file in its source or export folder. Enforced: `docs/brand/check.mjs`. Test: `docs/brand/test/check.test.mjs`, "the check takes its folders".

## Not covered

- The text of a badge. Starlight draws it in a fixed `#fff`, which no token sets. The docs use no badge.

- The look of the assets. No test can judge it, so the owner reads them once in a browser tab and on a phone home screen.
- An absolute `og:image` URL. The site has no host yet. A social card on another site needs the absolute URL, so it waits for the host.
- The social preview of the repository. GitHub takes it only as an upload in the settings.
- A misspelling of the name in a code comment, a Rust string or a file that is neither `.md` nor `.mdx`. The `voice-client` row covers the text of `mu` by review.
- A misspelling that the pattern does not catch, such as "muportl". The pattern catches the spellings that differ in case or separator.
- Prose inside a JSX element of an `.mdx` page. The script drops each line of a JSX tag.
- The judgment rows of the rubric. Review alone enforces them.
- A Starlight token that a later release adds. See Risks.
