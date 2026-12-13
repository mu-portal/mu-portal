# Tasks

The tests of the export script, the check and the site are in `docs/brand/test/` and run with `node --test`. A test name below is the name of its scenario. The tests of the rubric script are in `.agents/skills/brand-compliance/test_rubric.py` and run with `unittest`.

## 1. Facts about the tools

- [ ] 1.1 Read the current Starlight documentation with Context7 on the color tokens and `customCss`. Also read the options `logo`, `replacesTitle`, `favicon` and `head`. If a fact differs from D6 or D10, change the design before the work depends on it. Make sure that design.md names only options that the documentation states. Verify with `openspec validate brand-identity --strict`. Covers: none
- [ ] 1.2 Read the current documentation of `sharp-ico` and `opentype.js`. Find how `sharp-ico` writes and reads an ICO of PNG images. Find how `opentype.js` loads a TTF file in Node and gives the path of a glyph. If a fact differs from D4 or D5, change the design first. Make sure that design.md names only calls that the documentation states. Verify with `openspec validate brand-identity --strict`. Covers: none

## 2. The sources and the export script

- [ ] 2.1 Add `opentype.js` and `sharp-ico` as dev dependencies of `docs/package.json`. Add the JetBrains Mono ExtraBold and Regular TTF files and `OFL.txt` to `docs/brand/fonts/`. Write `docs/brand/src/door.txt`, `docs/brand/src/mu.txt` and `docs/brand/src/palette.json` from engram record `qnw8mb4p93` and D6. Make sure that the grids and the palette match the B2 sketch. Verify with `pnpm --dir docs install --frozen-lockfile`. Covers: Brand sources
- [ ] 2.2 Write the contrast check of D7 in `docs/brand/build.mjs`, with the tests `a pair below AA stops the script` and `the committed palette passes` in `docs/brand/test/build.test.mjs`. Make sure that, if the check fails, the script writes no file. Verify with `pnpm --dir docs brand:test`. Covers: The palette passes WCAG 2 AA
- [ ] 2.3 Draw the grids as D3 and D4 say: `mark.svg`, `favicon.svg`, `favicon.ico`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png` and `app-icon-1024.png`. Add the tests `each PNG has its size`, `the ICO holds two sizes`, `no mu at 16 px`, `the mu at 32 px`, `each pixel has a palette color`, `the favicon has both color sets` and `no transparent pixel in the master`. Make sure that no PNG of the mark passes through a resize. Verify with `pnpm --dir docs brand:test`. Covers: One script exports every file; Sizes of the exported images; The mu shows only from 32 px; One grid cell is one pixel at 16 px; The SVG favicon follows the color scheme; The app-icon master is full bleed
- [ ] 2.4 Outline the wordmark as D5 says, and write `wordmark.svg`, the light and dark logo files, `social.svg` and `social.png`. Add the test `no text element in the wordmark`. Make sure that the block between `mu` and `portal` is a `rect` in the magenta of the palette. Verify with `pnpm --dir docs brand:test`. Covers: The wordmark needs no installed font; One script exports every file
- [ ] 2.5 Write `brand.css` and `site.webmanifest` as D6 and D10 say. Add the tests `a fresh run writes each export` and `a second run changes nothing`. Run `pnpm --dir docs brand:build` and commit the exports. Make sure that each export of D1 is in its folder. Verify with `pnpm --dir docs brand:test`. Covers: One script exports every file

## 3. The checks

- [ ] 3.1 Write the drift check of D8 in `docs/brand/check.mjs`, with the tests `a stale export fails the check`, `a missing export fails the check` and `font rendering inside the tolerance passes` in `docs/brand/test/check.test.mjs`. Make sure that the check runs the script into a temporary folder and leaves the committed files alone. Verify with `pnpm --dir docs brand:test`. Covers: Exports stay equal to the sources; A stale export fails the check
- [ ] 3.2 Add the color check of D8 to `check.mjs`, with the test `a stray color fails the check`. Make sure that the check names the file and the color. Verify with `pnpm --dir docs brand:test`. Covers: Only palette colors in the brand files
- [ ] 3.3 Add the scripts `brand:build`, `brand:check` and `brand:test` to `docs/package.json`. Run `brand:check` and `brand:test` in the task `docs:check` of `mise.toml`, as D9 says. Review alone covers the scenario `CI runs the check`. Make sure that `docs:check` runs `brand:test` after the build. Verify with `mise run docs:check`. Covers: A stale export fails the check

## 4. The site

- [ ] 4.1 Set `logo`, `favicon`, `head` and `customCss` in `docs/astro.config.mjs` as D10 says, and remove the stock icon. Add `docs/brand/test/site.test.mjs` with the tests `the head of a page links the icons`, `a page names the social image`, `the stock icon is gone` and `the manifest names the app icons`, which read `docs/dist/`. Make sure that the site builds with no warning about the logo or the favicon. Verify with `mise run docs:check`. Covers: The site uses the brand

## 5. The documentation

- [ ] 5.1 Write `docs/src/content/docs/decisions/brand.md` as D12 says: the mark, the name treatment, the tone and the palette, with the reason for each. Make sure that the page names no issue and follows the simple-english rules. Verify with `mise run docs:check` and by review. Covers: none
- [ ] 5.2 Write `docs/src/content/docs/contributing/brand.md` with the brand rules and the voice rules. It also states the home of the sources and how to change them. It holds the rubric table of D11 with its row ids. Make sure that the page states each rule once and that the decision page links to it. Verify with `mise run docs:check` and by review. Covers: none

## 6. The brand-compliance skill

- [ ] 6.1 Write `.agents/skills/brand-compliance/rubric.py` as D11 says, with the tests `all mechanical rows pass`, `a failed row sets the exit status`, `a wrong spelling fails the row` and `a code span does not count` in `test_rubric.py`. Add a test that compares the files of the tree before and after a run, for I5. Make sure that the script prints one line for each row id of D11. Verify with `uv run --with markdown-it-py python -m unittest discover .agents/skills/brand-compliance`. Covers: The rubric script reports each mechanical row; Spelling of the name
- [ ] 6.2 Write `.agents/skills/brand-compliance/SKILL.md`. It states when to use the skill and how to run the script. It tells how to read the judgment rows against the page `contributing/brand.md`. Add the link `.claude/skills/brand-compliance`, and list the skill in `AGENTS.md`. Review alone covers the scenario `the skill is listed`. Make sure that the skill restates no rule of the page. Verify with `uv run --script .agents/skills/brand-compliance/rubric.py`. Covers: Brand-compliance skill

## 7. Integration

- [ ] 7.1 Run the whole check, and run the rubric script on the branch. Make sure that every mechanical row passes and that the judgment rows name the changed docs files. Verify with `mise run docs:check` and `uv run --script .agents/skills/brand-compliance/rubric.py`. Covers: none
- [ ] 7.2 Show the owner the built site in light and dark mode. Also show the favicon in a browser tab and the touch icon on a phone home screen. Make sure that the owner accepts the look. Verify with `pnpm --dir docs preview` and the owner's word. Covers: none

## Workflow follow-up

- The owner uploads `docs/brand/dist/social.png` as the social preview in the settings of the repository.
- After the archive, #485 can start: the built-in client theme follows the brand palette.
