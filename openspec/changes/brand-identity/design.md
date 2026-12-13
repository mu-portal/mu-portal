# Design

## Context

See proposal.md for the reason. The docs site is an Astro and Starlight project in `docs/`, with its own `package.json` and pnpm lockfile. `sharp` is already one of its dependencies. The site has no `customCss`, no logo and no `site` URL. `docs/public/favicon.svg` is the stock Starlight icon.

The task `docs:check` in `mise.toml` installs the packages, checks the architecture model and builds the site. CI runs it.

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
| `docs/brand/src/mu.txt` | the 6 by 8 grid of the mu, `X` for a cell |
| `docs/brand/src/palette.json` | the colors of the mark, and the Starlight tokens for each mode |
| `docs/brand/fonts/` | the two font files of the wordmark and `OFL.txt` |
| `docs/brand/build.mjs` | the script that writes every export |
| `docs/brand/check.mjs` | the drift check and the color check |
| `docs/brand/dist/` | `app-icon-1024.png`, `social.png` for the repository settings, `mark.svg`, `wordmark.svg`, `social.svg` |

The script also writes into the site: the favicons, the touch icon, the web app icons, `social.png` and `site.webmanifest` go to `docs/public/`. The logo files go to `docs/src/assets/brand/`. The CSS goes to `docs/src/styles/brand.css`.

The node project of the docs already has `sharp` and a lockfile that Renovate reads. A folder at the root needs a second Node project.

Alternative: `brand/` at the root of the repository. The owner chose `docs/brand/`.

### D2: The grids are text files

Each grid is a text file of characters, one row for each line. A person edits the door in a text editor and sees its shape. The same grids draw the SVG and the PNG files, so the vector and the raster images cannot differ.

Alternative: the grids as arrays in the script. Rejected: a change to the shape is then a change to code.

### D3: Grid images are drawn as raw pixels

The script draws each PNG and each ICO image of the mark from the grid into a raw RGBA buffer. `sharp` encodes the buffer as PNG with no resize. So a cell is an exact square of pixels, and no rasterizer blends two colors.

The cell size and the margin for each image:

| Image | Cell | Mark size | Margin and background |
|---|---|---|---|
| 16 px favicon | 1 | 16 | none, transparent |
| 32 px favicon | 2 | 32 | none, transparent |
| touch icon 180 | 10 | 160 | 10 px, dark background |
| icon 192 | 10 | 160 | 16 px, dark background |
| icon 512 | 26 | 416 | 48 px, dark background |
| app icon 1024 | 48 | 768 | 128 px, dark background |

The margins keep the door inside the safe area of a platform mask. The 16 px image leaves out the mu. Every other image has it.

The SVG files draw each cell as a `rect`, so they stay vector.

Alternative: draw the SVG and rasterize it with `sharp`. Rejected: the rasterizer smooths the edges of the cells at small sizes.

### D4: The ICO holds two PNG images

`favicon.ico` holds the 16 px and the 32 px PNG images. The ICO uses the light colors of the mark, because an ICO has no color scheme.

The script uses the `sharp-ico` package to write the file, and the tests use it to read the file. Task 1.2 reads its documentation before the work depends on it.

Alternative: write the ICO header by hand. Rejected by the rule to reuse open source first.

### D5: The wordmark is outlined from JetBrains Mono

The wordmark uses JetBrains Mono ExtraBold, and the line under it in the social image uses JetBrains Mono Regular. Both are under the SIL Open Font License 1.1, which allows their use in a logo. The two font files and `OFL.txt` are in `docs/brand/fonts/`.

At each run, the script reads the glyphs with `opentype.js` and writes them as SVG paths. The block between `mu` and `portal` is a `rect` in the magenta of the palette, with the width of one letter. So no exported SVG holds a `text` element or names a font.

Alternatives: IBM Plex Mono, which is also OFL, and has a softer shape that fits the pixel door less well. A pixel font drawn on the grid, which the owner did not choose.

### D6: The palette holds every Starlight token

Starlight builds its colors from these tokens: `--sl-color-white`, `--sl-color-gray-1` to `--sl-color-gray-6`, `--sl-color-black`, and `--sl-color-accent-low`, `--sl-color-accent` and `--sl-color-accent-high`. Each mode has its own set. `palette.json` holds a value for each token in each mode, and the colors of the mark.

The script writes `brand.css` with the dark tokens on `:root` and the light tokens on `:root[data-theme='light']`. `astro.config.mjs` adds the file to `customCss`. Task 1.1 reads the current Starlight documentation on its color tokens before the work depends on them.

The values come from the B2 sketch. The gray steps between the background and the text are new, and each one passes the contrast check where it holds text.

### D7: The contrast check runs before any write

The script reads `palette.json` and checks four pairs in each mode: text on background, muted text on background, accent on background, and high accent on low accent. Each pair needs at least 4.5:1, by the WCAG 2 formula. A pair below the limit stops the script before it writes a file.

### D8: The drift check compares by kind

`check.mjs` runs the script into a temporary folder and compares each export with the committed file:

- SVG, CSS and JSON: equal bytes.
- PNG and ICO images from a grid: equal decoded pixels. This allows a different PNG encoder version.
- `social.png`: at most 1% of the pixels differ, each by at most 8 of 255 per channel. The outlines of the letters are rasterized, and anti-aliasing can differ between macOS and the Linux of CI.

The same script also reads each export SVG and `brand.css`, and it fails on a color that is not in the palette.

### D9: The checks run in `docs:check`

`docs/package.json` gets three scripts: `brand:build` runs the export script, `brand:check` runs the drift and color check, and `brand:test` runs the tests with `node --test`. The task `docs:check` runs `brand:check` before the build, and `brand:test` after the build, because the tests of the site read `docs/dist/`.

The tests use only the test runner of Node, so they add no dependency.

### D10: The site configuration

`astro.config.mjs` sets:

- `logo` with a light and a dark wordmark file, and `replacesTitle: true`, because the wordmark holds the name,
- `favicon: '/favicon.svg'`,
- `head` entries for `favicon.ico`, `apple-touch-icon.png`, `site.webmanifest` and the `og:image` meta,
- `customCss: ['./src/styles/brand.css']`.

The `og:image` URL is relative, because the site has no host yet. Task 1.1 also reads the Starlight documentation on `logo`, `favicon` and `head`.

### D11: The rubric is on a Contributing page, and the skill runs it

The page `contributing/brand.md` states the brand rules and the rubric. Each row of the rubric has an id, a check and a kind, mechanical or judgment. The skill does not restate the rules. It reads the page.

| Row | Kind | Check |
|---|---|---|
| `exports` | mechanical | `brand:check` passes its drift part |
| `colors` | mechanical | `brand:check` passes its color part |
| `name` | mechanical | prose spells the name `mu-portal` |
| `voice-docs` | judgment | changed docs prose follows the brand voice |
| `voice-client` | judgment | changed notice and error text of `mu` follows the brand voice |

The script `.agents/skills/brand-compliance/rubric.py` runs with `uv run --script`, as the audit of `tracking-audit` does. It runs `pnpm --dir docs brand:check` for the first two rows. For the `name` row, it parses the Markdown with `markdown-it-py` and reads only the text tokens. So code spans, code blocks and link targets do not count. A match of `mu[-_ ]?portal` in any case that is not exactly `mu-portal` fails the row.

For the judgment rows, the script prints `needs-review` and the files of the branch that each row covers. `SKILL.md` tells the agent to read those changes against the voice rules of the page and to report each finding with its file and line.

### D12: A decision page records the brand

`decisions/brand.md` follows the shape of the other decision pages: Decision, Reason and Consequences. It records the mark, the name treatment, the tone and the palette, with the reason for each. It names no issue, by the rule for pages under `docs/`.

## Risks / Trade-offs

- [Renovate does not see a new release of the vendored font files.] → A new font release changes nothing that the brand needs. If the brand changes, a person updates the files by hand.
- [The tolerance of `social.png` can hide a real change of a few pixels.] → `social.svg` is compared in bytes. A real change of the design changes the SVG first.
- [The rubric rows on the page and in the script can drift apart.] → No test reads the prose of a page. So review alone keeps them in step. The script prints each row id, and a missing row shows in its output.
- [The ICO uses the light colors. Its frame is dark on a dark browser tab.] → The amber light still shows on a dark tab. A browser that reads the SVG favicon gets the dark colors.

## Requirement map

| Requirement | Decision |
|---|---|
| Brand sources | D1, D2, D5 |
| One script exports every file | D1, D3, D4, D5, D6 |
| Sizes of the exported images | D3, D4 |
| The mu shows only from 32 px | D3 |
| One grid cell is one pixel at 16 px | D3 |
| The SVG favicon follows the color scheme | D3, D6 |
| The wordmark needs no installed font | D5 |
| The app-icon master is full bleed | D3 |
| The palette passes WCAG 2 AA | D7 |
| Exports stay equal to the sources | D8, D9 |
| A stale export fails the check | D8, D9 |
| Only palette colors in the brand files | D8 |
| The site uses the brand | D6, D10 |
| Brand-compliance skill | D11 |
| The rubric script reports each mechanical row | D11 |
| Spelling of the name | D11 |

## Reuse

- The export script follows the build scripts of the docs project, `docs/package.json`, and uses `sharp` from it. `docs/brand/build.mjs` (new).
- The drift and color check uses the same project. `docs/brand/check.mjs` (new).
- The tests use the test runner of Node, as no test of the docs exists yet. `docs/brand/test/build.test.mjs` (new), `docs/brand/test/check.test.mjs` (new), `docs/brand/test/site.test.mjs` (new).
- The site configuration extends `docs/astro.config.mjs`.
- The CSS follows the custom CSS of Starlight. `docs/src/styles/brand.css` (new).
- The stock icon goes away. `docs/public/favicon.svg` is replaced by the brand file of the same name.
- The skill follows the layout of `tracking-audit`: `.agents/skills/tracking-audit/SKILL.md`, `.agents/skills/tracking-audit/audit.py` and `.agents/skills/tracking-audit/test_audit.py`. New: `.agents/skills/brand-compliance/SKILL.md` (new), `.agents/skills/brand-compliance/rubric.py` (new), `.agents/skills/brand-compliance/test_rubric.py` (new).
- The link of the skill follows `.claude/skills/tracking-audit`. `.claude/skills/brand-compliance` (new).
- The decision page follows `docs/src/content/docs/decisions/client-chrome.md`. `docs/src/content/docs/decisions/brand.md` (new).
- The Contributing page follows `docs/src/content/docs/contributing/tui-style.md`. `docs/src/content/docs/contributing/brand.md` (new).
- The check task extends the task `docs:check` in `mise.toml`.

## Invariants

- I1: Each committed export equals a fresh run of the script, within the tolerance of its kind. Enforced: `docs/brand/check.mjs`. Test: `docs/brand/test/check.test.mjs`, "a stale export fails the check".
- I2: Each text pair of the palette passes 4.5:1 in both modes. Enforced: `docs/brand/build.mjs`. Test: `docs/brand/test/build.test.mjs`, "a pair below AA stops the script".
- I3: Each color in an exported SVG and in `brand.css` is a palette value. Enforced: `docs/brand/check.mjs`. Test: `docs/brand/test/check.test.mjs`, "a stray color fails the check".
- I4: No exported SVG holds a `text` element or a font name. Enforced: `docs/brand/build.mjs`. Test: `docs/brand/test/build.test.mjs`, "no text element in the wordmark".
- I5: The rubric script changes no file. Enforced: `.agents/skills/brand-compliance/rubric.py`. Test: `.agents/skills/brand-compliance/test_rubric.py`, which compares the tree before and after a run.

## Not covered

- The look of the assets. No test can judge it, so the owner reads them once in a browser tab and on a phone home screen.
- An absolute `og:image` URL. The site has no host yet. A social card on another site needs the absolute URL, so it waits for the host.
- The social preview of the repository. GitHub takes it only as an upload in the settings.
- A misspelling of the name in a code comment, a Rust string or a file that is not Markdown. The `name` row reads only the Markdown prose. The `voice-client` row covers the text of `mu` by review.
- A misspelling that the pattern does not catch, such as "muportl". The pattern catches the spellings that differ in case or separator.
- The rubric of the judgment rows. Review alone enforces it.
- Whether the rows of the page and of the script agree. No test reads the prose of a page, so review alone enforces it.
