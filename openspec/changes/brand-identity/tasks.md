# Tasks

The tests of the export script, the check and the site are in `docs/brand/test/` and run with `node --test`. A test name below is the name of its scenario. The tests of the rubric script are in `.agents/skills/brand-compliance/test_rubric.py` and run with `unittest`.

## 1. Facts about the tools

- [x] 1.1 Read `docs/node_modules/@astrojs/starlight/dist/style/props.css` again after `pnpm install`. If its tokens or its text pairs differ from the Context of design.md, change D6 and D7 first. Make sure that the token list and the pairs match the installed Starlight. Verify with `openspec validate brand-identity --strict`. Covers: none
- [x] 1.2 Read the current documentation of `sharp-ico`, `opentype.js` and `color-name`. Find how `sharp-ico` writes and reads an ICO of PNG images. Find how `opentype.js` loads a TTF file in Node and gives the path of a glyph. If a fact differs from D4, D5 or D8, change the design first. Make sure that design.md names only calls that the documentation states. Verify with `openspec validate brand-identity --strict`. Covers: none

## 2. The sources and the export script

- [x] 2.1 Add `opentype.js`, `sharp-ico` and `color-name` as dev dependencies of `docs/package.json`. Add the JetBrains Mono ExtraBold and Regular TTF files and `OFL.txt` to `docs/brand/src/fonts/`. Write `docs/brand/src/door.txt`, `docs/brand/src/mu.txt` and `docs/brand/src/palette.json` from engram record `qnw8mb4p93`, D2 and D6. Make sure that the grids and the mark colors match the B2 sketch. Verify with `pnpm --dir docs install --frozen-lockfile`. Covers: Brand sources
- [x] 2.2 Write the start of `docs/brand/build.mjs`: the options `--src` and `--out`, the grid check of D2, the token check of D6 and the contrast check of D7. Add these tests to `docs/brand/test/build.test.mjs`: `the script takes its folders`, `a bad grid stops the script`, `a missing token stops the script`, `a pair below AA stops the script`, `a pair at exactly 4.5:1 passes`, `a pair just below 4.5:1 stops the script`, `a link color is a text pair` and `the committed palette passes`. Make sure that a failed check leaves the output folder empty. Verify with `pnpm --dir docs brand:test`. Covers: The palette passes WCAG 2 AA; The palette holds every Starlight color token; One script exports every file
- [x] 2.3 Draw the grids as D3 and D4 say: `mark.svg`, `favicon.svg`, `favicon.ico`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png` and `app-icon-1024.png`. Add these tests: `each PNG has its size`, `the ICO holds two sizes`, `no mu at 16 px`, `the mu at 32 px`, `each pixel has a palette color`, `the favicon has both color sets` and `no transparent pixel in the master`. Make sure that no PNG of the mark passes through a resize. Verify with `pnpm --dir docs brand:test`. Covers: One script exports every file; Sizes of the exported images; The mu shows only from 32 px; One grid cell is one pixel at 16 px; The SVG favicon follows the color scheme; The app-icon master is full bleed
- [x] 2.4 Outline the wordmark as D5 says. Write `wordmark.svg`, `logo-light.svg`, `logo-dark.svg`, `social.svg` and `social.png`. Add the test `no text element in the wordmark`, which reads all four SVG files. Make sure that each path has its own `fill`. The block between `mu` and `portal` is a `rect` in the magenta of the palette. Verify with `pnpm --dir docs brand:test`. Covers: The wordmark needs no installed font; One script exports every file; Sizes of the exported images
- [x] 2.5 Write `brand.css` and `site.webmanifest` as D6 and D10 say. Add the tests `a fresh run writes each export` and `a second run changes nothing`. Run `pnpm --dir docs brand:build` and commit the exports. Make sure that each export of D1 is in its folder. Verify with `pnpm --dir docs brand:test`. Covers: One script exports every file

## 3. The checks

- [x] 3.1 Write the drift check of D8 in `docs/brand/check.mjs`, with the options `--src`, `--exports` and `--only`. Add these tests to `docs/brand/test/check.test.mjs`: `the check takes its folders`, `a stale export fails the check`, `a missing export fails the check`, `font rendering at the tolerance passes`, `one pixel past the tolerance fails`, `one channel past the tolerance fails` and `a grid image one step off fails`. Make sure that the check changes no file in either folder. Verify with `pnpm --dir docs brand:test`. Covers: Exports stay equal to the sources; A stale export fails the check
- [x] 3.2 Add the color check of D8 to `check.mjs`. Add the tests `a stray color fails the check`, `a stray color in a gray token fails the check`, `another color form fails the check`, `a palette color in upper case passes` and `a shape with no fill fails the check`. Make sure that the check names the file and the color. Verify with `pnpm --dir docs brand:test`. Covers: Only palette colors in the brand files
- [x] 3.3 Add the scripts `brand:build`, `brand:check` and `brand:test` to `docs/package.json`. Run `brand:check` and `brand:test` in the task `docs:check` of `mise.toml`, as D9 says. Review alone covers the scenario `CI runs the check`. Make sure that `docs:check` runs `brand:test` after the build. Verify with `mise run docs:check`. Covers: A stale export fails the check

## 4. The site

- [x] 4.1 Set `logo`, `favicon`, `head` and `customCss` in `docs/astro.config.mjs` as D10 says, and replace the stock icon. Add `docs/brand/test/site.test.mjs`, which reads `docs/dist/` and fails if it is missing. Its tests are `the head of a page links the icons`, `the manifest names the app icons`, `a page names the social image`, `the header shows the logo` and `the stock icon is gone`. Make sure that the site builds with no warning about the logo or the favicon. Verify with `mise run docs:check`. Covers: The site uses the brand

## 5. The documentation

- [x] 5.1 Write `docs/src/content/docs/decisions/brand.md` as D12 says. Add the test `the decision page is built` to `site.test.mjs`. Make sure that the page names no issue and follows the simple-english rules. Verify with `mise run docs:check` and by review. Covers: A decision page records the brand
- [x] 5.2 Write `docs/src/content/docs/contributing/brand.md` with the brand rules and the voice rules. It also states the home of the sources and how to change them. It holds the rubric table of D11. Make sure that the page states each rule once and that the decision page links to it. Verify with `mise run docs:check` and by review. Covers: A Contributing page holds the rubric

## 6. The brand-compliance skill

- [x] 6.1 Write `.agents/skills/brand-compliance/rubric.py` as D11 says. Add these tests to `test_rubric.py`: `all mechanical rows pass`, `a failed row sets the exit status`, `a stray color fails only its row`, `a rubric table with no known row stops the script`, `the rubric table has each row`, `a wrong spelling fails the row`, `a code span does not count`, `a code block does not count`, `each separator form fails`, `a link target does not count`, `a link target in the front matter does not count`, `a title in the front matter counts` and `an import line of an MDX page does not count`. Add a test that compares the files of the tree before and after a run, for I5. Make sure that the script reads the rows from the page and runs each mechanical row alone. Verify with `uv run --with markdown-it-py python -m unittest discover .agents/skills/brand-compliance`. Covers: The rubric script reports each mechanical row; Spelling of the name; A Contributing page holds the rubric
- [x] 6.2 Write `.agents/skills/brand-compliance/SKILL.md`. It states when to use the skill and how to run the script. It tells how to read the judgment rows against the page `contributing/brand.md`. Add the link `.claude/skills/brand-compliance`, and list the skill in `AGENTS.md`. Review alone covers the scenario `the skill is listed`. Make sure that the skill restates no rule of the page. Verify with `uv run --script .agents/skills/brand-compliance/rubric.py`. Covers: Brand-compliance skill
- [x] 6.3 Add the hero of the home page as D5 and D10 say. Add the source `hero.png` and export its copy, add the pair of the primary button to the contrast check, and give `index.md` the `splash` template and the `hero`. Add the test `the home page shows the hero`. Verify with `mise run docs:check`. Covers: One script exports every file, The palette passes WCAG 2 AA, The site uses the brand

## 7. Integration

- [x] 7.1 Run the whole check, and run the rubric script on the branch. Make sure that every mechanical row passes and that the judgment rows name the changed docs files. Verify with `mise run docs:check` and `uv run --script .agents/skills/brand-compliance/rubric.py`. Covers: none
- [x] 7.2 Show the owner the built site in light and dark mode. Also show the favicon in a browser tab and the touch icon on a phone home screen. Make sure that the owner accepts the look. Verify with `pnpm --dir docs preview` and the owner's word. Covers: none

## Workflow follow-up

- The owner uploads `docs/brand/masters/social.png` as the social preview in the settings of the repository.
- After the archive, #485 can start: the built-in client theme follows the brand palette.
