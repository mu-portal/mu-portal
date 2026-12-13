---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-13T16:12:01+00:00
head: fbf5ed887f3e4fdfa424913caf67479038a34994
round: 1
next_id: 22
lenses:
  spec-lint: ok
  plan-approach: partial
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Incomplete lenses

- plan-approach: partial, gaps: 1
  - D6: the list of Starlight color tokens is not checked against the Starlight source. No node_modules exists at head and this agent has no documentation tool.

The verdict covers only what the lenses checked. While the `ctl-lens` row of an incomplete lens is open, the verdict cannot be `approve`.

## Questions

- osr-plan-edges: Does the name row of the rubric read the four .mdx pages under docs/src/content/docs/architecture/, whose import lines markdown-it-py would parse as prose?

## Intent

| item | source | requirements |
|---|---|---|
| we'll need to get this written up as a change | goal | Brand sources; One script exports every file; Sizes of the exported images; The mu shows only from 32 px; One grid cell is one pixel at 16 px; The SVG favicon follows the color scheme; The wordmark needs no installed font; The app-icon master is full bleed; The palette passes WCAG 2 AA; Exports stay equal to the sources; A stale export fails the check; The site uses the brand |
| we'll need docs | goal | none |
| a brand compliance skill | goal | Brand-compliance skill; The rubric script reports each mechanical row |
| and rubric | goal | The rubric script reports each mechanical row; Spelling of the name; Only palette colors in the brand files |
| A new folder `docs/brand/` holds the sources of the brand: the pixel grids of the door and of the mu, the outlined wordmark, the palette, and one script that writes every exported file from them. | what-changes | Brand sources; One script exports every file |
| The script writes: the mark as SVG and the favicon as SVG that follows the light or dark setting of the system; favicon.ico with 16 and 32 px images; the touch icon of 180 px and the web app icons of 192 and 512 px; the social image of 1280 by 640 px as SVG and PNG; an app-icon master of 1024 px, full bleed; the CSS of the site colors. | what-changes | One script exports every file; Sizes of the exported images; The SVG favicon follows the color scheme; The app-icon master is full bleed; The mu shows only from 32 px; One grid cell is one pixel at 16 px |
| The script checks the palette. If a text pair of the palette is below WCAG 2 AA contrast, the script fails. | what-changes | The palette passes WCAG 2 AA |
| A check task compares the exported files with a fresh run of the script, and it fails on a difference. The task `docs:check` runs it, so CI runs it. | what-changes | Exports stay equal to the sources; A stale export fails the check |
| The docs site gets the logo in its header, and the favicons and touch icons. | what-changes | The site uses the brand |
| The page meta of the site names the social image. | what-changes | The site uses the brand |
| The site gets the brand colors in light and dark mode. | what-changes | The site uses the brand |
| A decision page records the brand: the idea, the name treatment, the tone and the palette, with the reason for each. | what-changes | none |
| A Contributing page holds the brand rules and the rubric. The rubric has a mechanical part and a judgment part. | what-changes | none |
| A project skill, `brand-compliance`, applies the rubric to a branch. A script runs the mechanical rows. The agent reads the judgment rows: the voice of the docs and the voice of the text of the client. `AGENTS.md` lists the skill. | what-changes | Brand-compliance skill; The rubric script reports each mechanical row; Spelling of the name |
| The wordmark reads `mu▄portal`: `mu` in amber, a magenta block in place of the hyphen, then `portal`. Its letters are outlined from an open-licensed bold monospace font, so the wordmark does not depend on a font on the machine. | what-changes | The wordmark needs no installed font; Brand sources |
| The favicon at 16 px shows the door and its light, with no mu. From 32 px up, the pixel mu stands in the light. | what-changes | The mu shows only from 32 px; One grid cell is one pixel at 16 px |
| The site colors change in both modes: warm ink and plum in dark mode, warm paper in light mode, amber links and accents, magenta as the second color. | what-changes | The site uses the brand; The palette passes WCAG 2 AA |
| The site keeps the Starlight layout and fonts. Only the colors, the logo and the icons change. | what-changes | The site uses the brand |
| A pull request that changes a source in `docs/brand/` and does not run the script fails `docs:check`. | what-changes | A stale export fails the check; Exports stay equal to the sources |
| The skill reports each row of the rubric as pass, fail or needs-review. It changes no file and posts nothing. | what-changes | Brand-compliance skill; The rubric script reports each mechanical row |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The decision page of the brand, an item of What Changes and the 'docs' part of the goal, has no requirement in the delta spec, and its task covers none. | proposal.md > What Changes — "A decision page records the brand: the idea, the name treatment, the tone and the palette, with the reason for each." | Add a requirement for the decision page with a scenario that review alone decides (it records the mark, the name treatment, the tone and the palette, each with its reason), map it to D12, and let task 5.1 cover it. |  | severity? should-fix 0.73 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The Contributing page with the brand rules and the rubric, an item of What Changes and the 'docs' part of the goal, has no requirement in the delta spec. | proposal.md > What Changes — "A Contributing page holds the brand rules and the rubric. The rubric has a mechanical part and a judgment part." | Add a requirement for the page contributing/brand.md with a review-only scenario (it holds the brand rules, the voice rules and the rubric rows exports, colors, name, voice-docs and voice-client), map it to D11, and let task 5.2 cover it. |  | severity? should-fix 0.70 | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The requirement puts the mark and the wordmark in the header, but D10 sets the logo to a wordmark file only, and D5 defines the wordmark as letters with no door, so the header shows no mark. | specs/brand/spec.md > Requirement: The site uses the brand — "The header SHALL show the mark and the wordmark." | State in D10 and task 2.4 that the light and dark logo files are a lockup of the mark and the wordmark, or drop the mark from the requirement. |  | severity? should-fix 0.75 | wrong-behaviour |
| R-4 | plan-approach | blocker | in-change | The requirement map names D3 and D6 for the color-scheme rule of favicon.svg, but neither decision states a prefers-color-scheme rule, nor that the palette holds mark colors for each mode. | specs/brand/spec.md > Requirement: The SVG favicon follows the color scheme — "The SVG favicon SHALL hold a `prefers-color-scheme: dark` rule that sets the dark colors of the mark." | Add to D3 that favicon.svg colors its cells through a style element with the light colors and an @media (prefers-color-scheme: dark) block with the dark ones, and to D6 that palette.json holds the mark colors for each mode. |  | severity? should-fix 0.70 | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | No decision says how social.png is drawn or that it is 1280 by 640: the row maps the sizes to D3 and D4, and D3 covers only images of the mark drawn from the grid. | specs/brand/spec.md > Scenario: Each PNG has its size — "`social.png`: 1280 by 640" | State in D5 that social.svg has a 1280 by 640 view box and that the script rasterizes it with sharp at that size, with no resize, and add D5 to the row of the sizes. |  |  | unmet-requirement |
| R-6 | plan-approach | should-fix | in-change | The scenario tests the pixels at the cells of the mu grid, but no decision says where the 6 by 8 mu grid stands in the 16 by 16 door grid, or how many pixels one mu cell takes. | specs/brand/spec.md > Scenario: The mu at 32 px — "the pixels at the cells of the mu grid have the frame color, and the other pixels inside the light have the light color" | State in D1 or D3 the offset of the mu grid in the door grid and that one mu cell is one door cell, or mark the mu cells in door.txt with their own character. |  |  | unmet-requirement |
| R-7 | plan-approach | should-fix | in-change | The scenario runs the script with a failing palette and checks that it writes no file, but D7 reads the committed palette.json and no decision gives the script a source or output folder for a test. | specs/brand/spec.md > Scenario: A pair below AA stops the script — "the script runs with a palette whose muted text on the dark background has a ratio of 3:1" | State in D7 that build.mjs takes the source folder and the output root as arguments, with the committed folders as defaults, so a test runs it on a temporary copy. |  |  | unmet-requirement |
| R-8 | plan-approach | should-fix | in-change | The stale and missing export scenarios change a source or delete an export, but D8 compares with the committed files only and gives the check no source or committed folder that a test can point at a copy. | specs/brand/spec.md > Scenario: A stale export fails the check — "a source changes and the committed exports do not" | State in D8 that check.mjs takes the source folder and the folder of the committed exports as arguments, so the tests of task 3.1 run on a temporary copy of the tree. |  |  | unmet-requirement |
| R-9 | plan-approach | should-fix | in-change | D11 runs one brand:check command for both the exports row and the colors row, and states no way to tell a drift failure from a color failure, so one stale export can fail both rows. | specs/brand/spec.md > Requirement: The rubric script reports each mechanical row — "The script SHALL print one line for each row, with the row id and `pass` or `fail`." | Give check.mjs a flag for each part, or one result line for each part, and state in D11 which one rubric.py reads for the exports row and which for the colors row. |  |  | wrong-behaviour |
| R-21 | plan-approach | should-fix | in-change | lens plan-approach reported partial, gaps: 1 | review > lens-status — "plan-approach partial" | rerun the lens or accept the gap in the review |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | The only planned tolerance test for social.png asserts 0.5% of pixels at 4/255, inside the 1% and 8/255 limits, so an off-by-one or a wrong operator at either limit passes. | specs/brand/spec.md > Requirement: Exports stay equal to the sources — "`social.png` SHALL differ in at most 1% of its pixels, each by at most 8 of 255 per channel." | In task 3.1 add to docs/brand/test/check.test.mjs: exactly 1% of the pixels at a delta of 8 passes; 1% plus one pixel fails; one pixel at a delta of 9 fails. Run with `pnpm --dir docs brand:test`. |  |  | false-test |
| R-11 | plan-edges | should-fix | in-change | Task 2.4 writes light and dark logo SVGs, but the fresh-run list and the I4 test leave them out. A missing logo or a `<text>` element in one passes every planned test. | tasks.md > 2. The sources and the export script — "write `wordmark.svg`, the light and dark logo files, `social.svg` and `social.png`" | In tasks 2.4 and 2.5, have `a fresh run writes each export` list the two logo files of docs/src/assets/brand/. Have `no text element in the wordmark` read every `.svg` the build writes, and match `font:` and `font-family`. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | The contrast check of I2 is tested at 3:1 and on the committed palette only; no test passes a pair at exactly 4.5:1 or just below it, so a `<=` in place of `<` or a rounded ratio passes. | specs/brand/spec.md > Requirement: The palette passes WCAG 2 AA — "IF a text pair of the palette has a contrast ratio below 4.5:1 in a mode, THEN the script SHALL write no file" | In task 2.2 add to docs/brand/test/build.test.mjs a palette whose pair is exactly 4.5:1 (exits 0) and one at 4.49:1 (exits non-zero and writes no file). Compare the unrounded WCAG ratio. |  |  | false-test |
| R-13 | plan-edges | should-fix | in-change | D7 names its four pairs by role, not by Starlight token. Starlight colors dark-mode links with accent-high and button text with text-invert on bg-accent, so those text colors can ship below AA unchecked. | design.md > D7: The contrast check runs before any write — "checks four pairs in each mode: text on background, muted text on background, accent on background, and high accent on l" | In D7 and task 2.2, define each pair by Starlight token per mode: --sl-color-text, --sl-color-gray-3 and --sl-color-text-accent on --sl-color-bg, and --sl-color-text-invert on --sl-color-bg-accent. Add to build.test.mjs a dark palette with accent-high on black at 3:1 that must fail. |  |  | wrong-behaviour |
| R-14 | plan-edges | should-fix | in-change | D6 says palette.json holds every Starlight token in each mode, but no task checks it. Light mode also reads --sl-color-gray-7, which D6 omits. A missing token falls back to Starlight's stock color, and the color check passes. | design.md > D6: The palette holds every Starlight token — "`palette.json` holds a value for each token in each mode, and the colors of the mark." | In task 2.2 make build.mjs exit non-zero when palette.json lacks a token of the D6 list in either mode, and add gray-7 to the light list after task 1.1. Add `a palette without a token stops the script` to docs/brand/test/build.test.mjs. |  |  | wrong-behaviour |
| R-15 | plan-edges | should-fix | in-change | The color check of I3 scans the color values in a file, but opentype.js leaves out the fill of a glyph path that keeps its default black. That path renders black, holds no color string, and passes the check. | opentype.js@2.0.0:dist/opentype.js:822 — "if (this.fill !== void 0 && this.fill !== "black") {" | In task 3.2 make check.mjs fail a shape whose fill is set neither on the shape nor on an ancestor. Add `a shape with no fill fails the check` to docs/brand/test/check.test.mjs, with an SVG of one bare `<path d="M0 0h1v1z"/>`. |  |  | wrong-behaviour |
| R-16 | plan-edges | should-fix | in-change | The stray-color test uses only a lowercase six-digit hex. A check that matches only `#rrggbb` lets `#F00`, `rgb()`, `hsl()` or `red` through, and a case-sensitive compare fails a palette color written in upper case. | specs/brand/spec.md > Requirement: Only palette colors in the brand files — "Each color in an exported SVG and in the CSS of the site colors SHALL be a value of the palette." | In task 3.2 add cases to docs/brand/test/check.test.mjs: `#F00`, `rgb(255 0 0)`, `hsl(0 100% 50%)` and `red` each fail, and an upper-case palette value passes. State in D8 how `none`, `transparent` and `currentColor` count. |  |  | wrong-behaviour |
| R-17 | plan-edges | should-fix | in-change | The brand favicon replaces the stock file under the same name, `/favicon.svg`, so every page links the same href before and after. A test that reads the links cannot prove the stock icon is gone. | specs/brand/spec.md > Scenario: The stock icon is gone — "no page links the stock Starlight favicon" | In task 4.1, make `the stock icon is gone` in docs/brand/test/site.test.mjs assert that docs/dist/favicon.svg equals the brand export byte for byte and holds no stock path data (`M81 36 64 0`). |  |  | false-test |
| R-18 | plan-edges | should-fix | in-change | The exports and colors rows both come from one `brand:check` run, and no test has a stale export with clean colors. A rubric that marks both rows fail when brand:check exits non-zero passes every planned test. | design.md > D11: The rubric is on a Contributing page, and the skill runs it — "It runs `pnpm --dir docs brand:check` for the first two rows." | In task 3.1 make check.mjs report the drift part and the color part apart, through tagged lines or distinct exit codes. In task 6.1 add to test_rubric.py `a stale export leaves the colors row passing`, which asserts `colors pass`, and the converse. |  |  | wrong-behaviour |
| R-19 | plan-edges | should-fix | in-change | The name row is tested with one case variant and one code span. No test covers a fenced code block, the separator variants the pattern targets, or a link target, so a code-span-only filter or a hyphen-only pattern passes. | specs/brand/spec.md > Requirement: Spelling of the name — "Text in a code span or a code block SHALL not count." | In task 6.1 add test_rubric.py cases: `MU_PORTAL_HOME` in a fenced block passes; prose `mu portal`, `muportal` and `mu_portal` fail; `[x](https://e/Mu-Portal)` passes; prose `mu-portal` passes. |  |  | false-test |
| R-20 | plan-fit | should-fix | in-change | The rubric rows live twice, in the Contributing page table and in rubric.py, and the design accepts review as the only guard against drift. The script can read the page table instead. | design.md > Risks / Trade-offs — "The rubric rows on the page and in the script can drift apart." | Have rubric.py parse the row ids, kinds and checks from the table in contributing/brand.md (it already parses Markdown with markdown-it-py). The page then stays the one source and the drift risk goes away. |  |  | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fbf5ed887f3e4fdfa424913caf67479038a34994 | 0800b45634de640318fac6b330c02329420281d4a493292fa43c41914823d671 | 2ae91839825a | changes-requested | 21 | 0 | 0 | 0 |  |

## Judge

judge: 40 questions, 0.002 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The goal part about the default client theme is not an intent entry: the goal gives it its own issue, and proposal.md lists it under Not in this change as #485.
- plan-approach: The goal part 'we'll need docs' maps to no requirement. pap-1 and pap-2 quote it, and their fix covers it.
- plan-approach: D6 names --sl-color-gray-1 to --sl-color-gray-6 for each mode. From memory, the light theme of Starlight also sets --sl-color-gray-7. Task 1.1 should confirm the list; not checked at head.
- plan-approach: D4 cites a rule to reuse open source first, and D12 cites a rule for pages under docs/ that name no issue. Neither rule is in openspec/config.yaml or the Contributing pages at head.
- plan-edges: I1: Each committed export equals a fresh run within the tolerance of its kind \| enforced at docs/brand/check.mjs (new) \| boundary test none at the 1% / 8 of 255 limit; grid images have no one-pixel-off test (ped-1)
- plan-edges: I2: Each text pair passes 4.5:1 in both modes \| enforced at docs/brand/build.mjs (new) \| boundary test none at 4.5:1 (ped-2); the pairs do not map to the Starlight tokens that draw text (ped-3)
- plan-edges: I3: Each color in an exported SVG and brand.css is a palette value \| enforced at docs/brand/check.mjs (new) \| boundary test none for other color formats (ped-6) or for an absent fill (ped-5)
- plan-edges: I4: No exported SVG holds a text element or a font name \| enforced at docs/brand/build.mjs (new) \| boundary test reads wordmark.svg and social.svg only (ped-10)
- plan-edges: I5: The rubric script changes no file \| enforced at .agents/skills/brand-compliance/rubric.py (new) \| boundary test test_rubric.py before/after compare, which proves the real check only if it runs brand:check unstubbed
- plan-edges: I6: palette.json holds every Starlight token in each mode (D6) \| enforced at none \| boundary test none (ped-4)
- plan-edges: I7: door.txt is 16 by 16 over `o l s .` and mu.txt is 6 by 8 over `X .` (D1) \| enforced at none \| boundary test none
- plan-edges: I8: A second build gives the same bytes (idempotency) \| enforced at docs/brand/build.mjs (new) \| boundary test `a second run changes nothing`; the domain is the fixed source set, so no property test
- plan-edges: I9: The check leaves the committed exports alone (task 3.1) \| enforced at docs/brand/check.mjs (new) \| boundary test none
- plan-edges: No enforcement point exists yet as a script; build.mjs, check.mjs and rubric.py are all new, so no edge probe was run.
- plan-edges: Past 10 findings, these were left out at should-fix or below: I7 grid shape and charset unenforced; I9 no test that the check leaves committed files unchanged; no grid PNG/ICO test that is one pixel off by 1 of 255; site.test.mjs on an absent or stale docs/dist must fail, not skip; unlisted-edge: the four .mdx pages under docs/src/content/docs/architecture/ are not named as in or out of the name row.
- plan-edges: D3 does not state the offset or the scale of the 6 by 8 mu inside the door at 32 px and above, so `the mu at 32 px` can only derive its expected cells from the code under test.
- plan-edges: Property-test library: the repository uses proptest in Rust only, and D9 adds no dependency to the docs project. No invariant here has an unbounded domain that needs one.
- plan-fit: The Reuse rows match the repository: tracking-audit has SKILL.md, audit.py and test_audit.py with a uv script header; sharp and the pnpm lockfile are in docs/package.json.
- plan-fit: D7 writes the WCAG contrast formula by hand and D8 writes a pixel-tolerance compare. A small library could do either (a color library for contrast, pixelmatch for the compare). The design does not name either option. Both are small, so this is a note and no finding.
- plan-fit: The repository has no library rows beyond crate versions in openspec/config.yaml.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A decision page records the brand: the idea, the name treatment, the tone and the palette, with the reason for each."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.73 | The decision page of the brand, an item of What Changes and the 'docs' part of the goal, has no requirement in the delta spec, and its task covers none. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A Contributing page holds the brand rules and the rubric. The rubric has a mechanical part and a judgment part."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.70 | The Contributing page with the brand rules and the rubric, an item of What Changes and the 'docs' part of the goal, has no requirement in the delta spec. |
| R-3 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/brand/spec.md","Requirement: The site uses the brand"],"The header SHALL show the mark and the wordmark."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.75 | The requirement puts the mark and the wordmark in the header, but D10 sets the logo to a wordmark file only, and D5 defines the wordmark as letters with no door, so the header shows no mark. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Requirement: The SVG favicon follows the color scheme"],"The SVG favicon SHALL hold a `prefers-color-scheme: dark` rule that sets the dark colors of the mark."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.70 | The requirement map names D3 and D6 for the color-scheme rule of favicon.svg, but neither decision states a prefers-color-scheme rule, nor that the palette holds mark colors for each mode. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: Each PNG has its size"],"`social.png`: 1280 by 640"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | No decision says how social.png is drawn or that it is 1280 by 640: the row maps the sizes to D3 and D4, and D3 covers only images of the mark drawn from the grid. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: The mu at 32 px"],"the pixels at the cells of the mu grid have the frame color, and the other pixels inside the light have the light color"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The scenario tests the pixels at the cells of the mu grid, but no decision says where the 6 by 8 mu grid stands in the 16 by 16 door grid, or how many pixels one mu cell takes. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: A pair below AA stops the script"],"the script runs with a palette whose muted text on the dark background has a ratio of 3:1"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The scenario runs the script with a failing palette and checks that it writes no file, but D7 reads the committed palette.json and no decision gives the script a source or output folder for a test. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: A stale export fails the check"],"a source changes and the committed exports do not"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The stale and missing export scenarios change a source or delete an export, but D8 compares with the committed files only and gives the check no source or committed folder that a test can point at a copy. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/brand/spec.md","Requirement: The rubric script reports each mechanical row"],"The script SHALL print one line for each row, with the row id and `pass` or `fail`."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | D11 runs one brand:check command for both the exports row and the colors row, and states no way to tell a drift failure from a color failure, so one stale export can fail both rows. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Requirement: Exports stay equal to the sources"],"`social.png` SHALL differ in at most 1% of its pixels, each by at most 8 of 255 per channel."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The only planned tolerance test for social.png asserts 0.5% of pixels at 4/255, inside the 1% and 8/255 limits, so an off-by-one or a wrong operator at either limit passes. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The sources and the export script"],"write `wordmark.svg`, the light and dark logo files, `social.svg` and `social.png`"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | Task 2.4 writes light and dark logo SVGs, but the fresh-run list and the I4 test leave them out. A missing logo or a `<text>` element in one passes every planned test. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Requirement: The palette passes WCAG 2 AA"],"IF a text pair of the palette has a contrast ratio below 4.5:1 in a mode, THEN the script SHALL write no file"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The contrast check of I2 is tested at 3:1 and on the committed palette only; no test passes a pair at exactly 4.5:1 or just below it, so a `<=` in place of `<` or a rounded ratio passes. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The contrast check runs before any write"],"checks four pairs in each mode: text on background, muted text on background, accent on background, and high accent on low accent"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | D7 names its four pairs by role, not by Starlight token. Starlight colors dark-mode links with accent-high and button text with text-invert on bg-accent, so those text colors can ship below AA unchecked. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The palette holds every Starlight token"],"`palette.json` holds a value for each token in each mode, and the colors of the mark."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | D6 says palette.json holds every Starlight token in each mode, but no task checks it. Light mode also reads --sl-color-gray-7, which D6 omits. A missing token falls back to Starlight's stock color, and the color check passes. |
| R-15 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["dependency",["opentype.js@2.0.0","dist/opentype.js"],822] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The color check of I3 scans the color values in a file, but opentype.js leaves out the fill of a glyph path that keeps its default black. That path renders black, holds no color string, and passes the check. |
| R-16 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/brand/spec.md","Requirement: Only palette colors in the brand files"],"Each color in an exported SVG and in the CSS of the site colors SHALL be a value of the palette."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The stray-color test uses only a lowercase six-digit hex. A check that matches only `#rrggbb` lets `#F00`, `rgb()`, `hsl()` or `red` through, and a case-sensitive compare fails a palette color written in upper case. |
| R-17 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Scenario: The stock icon is gone"],"no page links the stock Starlight favicon"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The brand favicon replaces the stock file under the same name, `/favicon.svg`, so every page links the same href before and after. A test that reads the links cannot prove the stock icon is gone. |
| R-18 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D11: The rubric is on a Contributing page, and the skill runs it"],"It runs `pnpm --dir docs brand:check` for the first two rows."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The exports and colors rows both come from one `brand:check` run, and no test has a stale export with clean colors. A rubric that marks both rows fail when brand:check exits non-zero passes every planned test. |
| R-19 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Requirement: Spelling of the name"],"Text in a code span or a code block SHALL not count."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The name row is tested with one case variant and one code span. No test covers a fenced code block, the separator variants the pattern targets, or a link target, so a code-span-only filter or a hyphen-only pattern passes. |
| R-20 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Risks / Trade-offs"],"The rubric rows on the page and in the script can drift apart."] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The rubric rows live twice, in the Contributing page table and in rubric.py, and the design accepts review as the only guard against drift. The script can read the page table instead. |
| R-21 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-approach partial"] | fixed | 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | lens plan-approach reported partial, gaps: 1 |
