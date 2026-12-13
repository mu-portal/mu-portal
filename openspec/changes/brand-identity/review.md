---
verdict: approve
phase: plan
reviewed_at: 2026-12-13T16:20:20+00:00
head: fe234f965585a138475c44c80c17ad3b61480761
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fbf5ed887f3e4fdfa424913caf67479038a34994 | 0800b45634de640318fac6b330c02329420281d4a493292fa43c41914823d671 | 2ae91839825a | changes-requested | 21 | 0 | 0 | 0 |  |
| 2 | plan | check | fe234f965585a138475c44c80c17ad3b61480761 | 9e0611b379a94c7b6fc303c951a74ddaab83af641ed21a1207ac893916cdef44 | d65bb48ca703 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
