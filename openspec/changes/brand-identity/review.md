---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-13T16:42:20+00:00
head: 02a90ebbe6a77bc9c2dc30c3ab4d02f078820857
round: 3
next_id: 46
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-22 | verify | blocker | in-change | The script reads the two font files from a fixed folder beside build.mjs, not from the --src folder. With --src and --out set to copies, it still reads docs/brand/fonts/ of the checkout, so it does not read only the source folder. The fonts are sources by the requirement Brand sources. | specs/brand/spec.md > Scenario: The script takes its folders — "it reads only the source folder and writes only into the output folder" | Read the fonts through the source option: for example a fonts folder beside the --src folder, or a --fonts option with the committed folder as default, and copy the fonts in srcCopy of the tests. Or change the scenario to name the font folder as a second input, and record it in D7. |  | severity? should-fix 0.69 | unmet-requirement |
| R-23 | verify | blocker | in-change | The test 'a fresh run writes each export' compares the written files with EXPORTS of build.mjs, the list of the code under test. If one export, such as brand.css or site.webmanifest, leaves both EXPORTS and buildAll, the test still passes, though the scenario names each of the 14 files. | docs/brand/test/build.test.mjs:204 — "assert.deepEqual(await listFiles(out), [...EXPORTS].sort());" | Write the expected paths of the scenario as a literal list in the test, and compare the written files with it. |  | severity? should-fix 0.69 | false-test |
| R-24 | verify | blocker | in-change | The check of the palette knows only the gray and accent colors. Starlight also reads the hue colors orange, green, blue, purple and red, each with -low and -high, in both modes, for asides and badges. The committed palette has none of them, and the script exits 0 and writes every file. | specs/brand/spec.md > Requirement: The palette holds every Starlight color token — "IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file" | Add the hue colors to palette.json, to the list of the script and to brand.css with brand values, or narrow the requirement to the gray and accent colors and list the hue colors under Not covered of design.md. |  |  | unmet-requirement |
| R-25 | verify | blocker | in-change | PAIRS misses text pairs that Starlight draws: body text on the inline code background (gray-2 on gray-5 in dark, gray-2 on gray-6 in light), and the text of asides on their -low backgrounds. A dark palette with gray-5 #8a8a8a puts gray-2 #ddd2c0 on it near 2.3:1, and the script exits 0. The committed palette passes the code pair today. | specs/brand/spec.md > Requirement: The palette passes WCAG 2 AA — "The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode." | Add 'text on inline code' to PAIRS in both modes, and the aside pairs if the hue colors join the palette (see ver-4). Record them in D7 and add a test that a low pair of each kind stops the script. |  | severity? should-fix 0.80 | unmet-requirement |
| R-26 | verify | blocker | in-change | Task 7.1 is not done. | tasks.md > 7. Integration — "- [ ] 7.1 Run the whole check, and run the rubric script on the branch." | Run docs:check and the rubric script on the branch, and tick 7.1 when both exit 0. |  | severity? should-fix 0.62 | unmet-requirement |
| R-27 | verify | blocker | in-change | Task 7.2 is not done. | tasks.md > 7. Integration — "- [ ] 7.2 Show the owner the built site in light and dark mode." | Show the owner the built site, the favicon and the touch icon, and tick 7.2 when the owner accepts the look. |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | The code-span test passes even if code spans are read as prose. MU_PORTAL_HOME never matches the name pattern: the trailing \\b fails between PORTAL and the underscore, so the pattern, not the code-span filter of prose_lines, gives the pass. | .agents/skills/brand-compliance/test_rubric.py:124 — "self.assertEqual(self.name_row("guides/a.md", "Set `MU_PORTAL_HOME` first.\\n")[0], "pass")" | Keep the MU_PORTAL_HOME case and add a code span whose text the pattern matches in prose, such as `Mu-Portal start`, and assert that the name row passes. |  |  | false-test |
| R-40 | verify | blocker | in-change | the requirement 'Brand sources' is PARTIAL: All five sources are in docs/brand/, and every build test reads the grids, the palette and the fonts. No test fails when OFL.txt, the license the scenario names, is missing. | review > requirement — "Brand sources" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-41 | verify | blocker | in-change | the requirement 'One script exports every file' is PARTIAL: The scenario says 'it reads only the source folder', but with --src set to a copy the script reads docs/brand/fonts/ of the checkout (ver-1). The fresh-run test takes its expected list from EXPORTS of the code (ver-2), and the folders test does not check that the committed folders get no write (ver-3). A second run changes nothing holds and is tested. | review > requirement — "One script exports every file" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-42 | verify | blocker | in-change | the requirement 'The palette passes WCAG 2 AA' is PARTIAL: 'The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode.' PAIRS leaves out body text on the inline code background and the aside pairs. A dark palette with gray-5 #8a8a8a gives gray-2 on it near 2.3:1, and the script exits 0 (ver-5). The six pairs it checks, the limit and the five scenarios hold and are tested. | review > requirement — "The palette passes WCAG 2 AA" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-43 | verify | blocker | in-change | the requirement 'The palette holds every Starlight color token' is PARTIAL: 'IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file'. The committed palette lacks orange, blue, green, purple and red with their -low and -high forms, which Starlight reads in both modes, and the script exits 0 (ver-4). The gray-7 scenario holds and is tested. | review > requirement — "The palette holds every Starlight color token" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-44 | verify | blocker | in-change | the requirement 'A stale export fails the check' is PARTIAL: The code meets the whole sentence: the check names stale and missing files, and docs:check runs brand:check (mise.toml line 101). The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review. The operator decides whether review is enough or a test reads mise.toml. | review > requirement — "A stale export fails the check" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-45 | verify | blocker | in-change | the requirement 'Spelling of the name' is PARTIAL: The code holds, but two scenarios lack a test that fails without their behavior: the only code-span test is masked by the word boundary of the name pattern (ver-1), and the wrong-spelling test does not assert exit status 1 (ver-2). | review > requirement — "Spelling of the name" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | should-fix | in-change | The test 'the script takes its folders' asserts what the output folder holds and that the source copy is unchanged, but not that nothing is written elsewhere. A script that also writes into the committed folders passes it. | docs/brand/test/build.test.mjs:36 — "assert.deepEqual(await listFiles(out), [...EXPORTS].sort());" | Take a snapshot of the committed export folders before the run and assert that it is unchanged after it. |  |  | false-test |
| R-30 | verify | should-fix | in-change | The scenario A wrong spelling fails the row says the script exits with status 1, but name_row discards the exit code, so no test fails if a failed name row stops setting the exit status. | .agents/skills/brand-compliance/test_rubric.py:115 — "_, out, _ = tree.run()" | Return the exit code from name_row and assert that it is 1 in test_a_wrong_spelling_fails_the_row. |  |  | false-test |
| R-31 | verify | should-fix | in-change | covered row 'The rubric table has each row' has no verification run | review > not-run — "The rubric table has each row" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-32 | verify | should-fix | in-change | covered row 'All mechanical rows pass' has no verification run | review > not-run — "All mechanical rows pass" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-33 | verify | should-fix | in-change | covered row 'A failed row sets the exit status' has no verification run | review > not-run — "A failed row sets the exit status" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-34 | verify | should-fix | in-change | covered row 'A stray color fails only its row' has no verification run | review > not-run — "A stray color fails only its row" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-35 | verify | should-fix | in-change | covered row 'A rubric table with no known row stops the script' has no verification run | review > not-run — "A rubric table with no known row stops the script" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-36 | verify | should-fix | in-change | covered row 'A code block does not count' has no verification run | review > not-run — "A code block does not count" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-37 | verify | should-fix | in-change | covered row 'Each separator form fails' has no verification run | review > not-run — "Each separator form fails" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-38 | verify | should-fix | in-change | covered row 'A link target does not count' has no verification run | review > not-run — "A link target does not count" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-39 | verify | should-fix | in-change | covered row 'An import line of an MDX page does not count' has no verification run | review > not-run — "An import line of an MDX page does not count" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-26 | blocker | accepted | The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  |
| R-27 | blocker | accepted | The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  |
| R-44 | blocker | accepted | The project configuration gives the scenario CI runs the check to review alone, and task 3.3 says so; mise.toml line 101 runs brand:check. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fbf5ed887f3e4fdfa424913caf67479038a34994 | 0800b45634de640318fac6b330c02329420281d4a493292fa43c41914823d671 | 2ae91839825a | changes-requested | 21 | 0 | 0 | 0 |  |
| 2 | plan | check | fe234f965585a138475c44c80c17ad3b61480761 | 9e0611b379a94c7b6fc303c951a74ddaab83af641ed21a1207ac893916cdef44 | d65bb48ca703 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 02a90ebbe6a77bc9c2dc30c3ab4d02f078820857 | c2487f789c434a5094ad8854dfcb345b35ce7f9da7210fd9096b77f8db52feb6 | adad019fc158 | changes-requested | 24 | 0 | 0 | 21 |  |

## Judge

judge: 18 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Brand sources | PARTIAL | docs/brand/src/door.txt:2 — ".....oooooo....."; docs/brand/fonts/OFL.txt:1 — "Copyright"; docs/brand/build.mjs:123 — "const door = readGrid(await readFile(path.join(src, 'door.txt'), 'utf8'), 'door.txt', 16, 16, 'ols.');" | All five sources are in docs/brand/, and every build test reads the grids, the palette and the fonts. No test fails when OFL.txt, the license the scenario names, is missing. | 3 |
| One script exports every file | PARTIAL | docs/brand/build.mjs:257 — "const b = await readFile(path.join(FONTS, f));"; docs/brand/test/build.test.mjs:204 — "assert.deepEqual(await listFiles(out), [...EXPORTS].sort());"; docs/brand/test/build.test.mjs:212 — "assert.deepEqual(await snapshot(out), first);" | The scenario says 'it reads only the source folder', but with --src set to a copy the script reads docs/brand/fonts/ of the checkout (ver-1). The fresh-run test takes its expected list from EXPORTS of the code (ver-2), and the folders test does not check that the committed folders get no write (ver-3). A second run changes nothing holds and is tested. | 3 |
| Sizes of the exported images | MET | docs/brand/build.mjs:153 — "const size = 16 * cell + 2 * margin;"; docs/brand/build.mjs:282 — "out.set('public/favicon.ico', ico.encode([ico16, ico32]));"; docs/brand/test/build.test.mjs:124 — "assert.deepEqual([m.width, m.height], [w, h], rel);"; docs/brand/test/build.test.mjs:130 — "assert.deepEqual(entries.map((e) => [e.width, e.height, e.type]), [" |  | 3 |
| The mu shows only from 32 px | MET | docs/brand/build.mjs:281 — "drawMark(noMu, light.mark, 1, 0, null), drawMark(withMu, light.mark, 2, 0, null)"; docs/brand/build.mjs:285 — "out.set('public/apple-touch-icon.png', await drawMark(withMu, dark.mark, 10, 10, bg));"; docs/brand/test/build.test.mjs:140 — "if (ch === 'l') assert.equal(hexAt(img, c, r).hex, palette.light.mark.light, `cell ${r},${c}`);"; docs/brand/test/build.test.mjs:154 — "assert.equal(hexAt(img, c * 2 + dx, r * 2 + dy).hex, want, `cell ${r},${c}`);" |  | 3 |
| One grid cell is one pixel at 16 px | MET | docs/brand/build.mjs:164 — "for (let x = 0; x < cell; x++) px.set(color, ((margin + r * cell + y) * size + margin + c * cell + x) * 4);"; docs/brand/test/build.test.mjs:171 — "else assert.deepEqual(px, { hex: want[ch], alpha: 255 }, `pixel ${x},${y}`);" |  | 3 |
| The SVG favicon follows the color scheme | MET | docs/brand/build.mjs:276 — "`<style>:root{${vars(light.mark)}}@media (prefers-color-scheme: dark){:root{${vars(dark.mark)}}}</style>"; docs/brand/test/build.test.mjs:181 — "assert.ok(svg.indexOf(vars(palette.dark.mark), media) > media);" |  | 3 |
| The wordmark needs no installed font | MET | docs/brand/build.mjs:236 — "svg: `<path fill="${colors.mu}" d="${pathOf('mu', x)}"/>${block}<path fill="${colors.word}""; docs/brand/test/build.test.mjs:192 — "assert.doesNotMatch(svg, /<text/, rel);"; docs/brand/test/build.test.mjs:193 — "assert.doesNotMatch(svg, /font-family/, rel);" |  | 3 |
| The app-icon master is full bleed | MET | docs/brand/build.mjs:157 — "for (let i = 0; i < size * size; i++) px.set(bg, i * 4);"; docs/brand/test/build.test.mjs:186 — "for (let i = 3; i < data.length; i += 4) assert.equal(data[i], 255);" |  | 3 |
| The palette passes WCAG 2 AA | PARTIAL | docs/brand/build.mjs:61 — "export const passesAA = (ratio) => ratio >= AA;"; docs/brand/build.mjs:116 — "if (!passesAA(r)) low.push(`${name} (${fg} on ${bg}) in ${mode}: ${r.toFixed(3)}:1, below ${AA}:1`);"; docs/brand/test/build.test.mjs:67 — "'muted on bg', 'dark', '2.998:1'" | 'The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode.' PAIRS leaves out body text on the inline code background and the aside pairs. A dark palette with gray-5 #8a8a8a gives gray-2 on it near 2.3:1, and the script exits 0 (ver-5). The six pairs it checks, the limit and the five scenarios hold and are tested. | 3 |
| The palette holds every Starlight color token | PARTIAL | docs/brand/build.mjs:101 — "if (!m.tokens?.[t]) throw new BrandError(`palette.json: token ${t} is missing in ${mode}`);"; docs/brand/test/build.test.mjs:62 — "await assertStops((src) => editPalette(src, (p) => delete p.light.tokens['gray-7']), 'gray-7', 'light');" | 'IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file'. The committed palette lacks orange, blue, green, purple and red with their -low and -high forms, which Starlight reads in both modes, and the script exits 0 (ver-4). The gray-7 scenario holds and is tested. | 3 |
| Exports stay equal to the sources | MET | docs/brand/check.mjs:36 — "if (differ > Math.floor(total * share)) return `${differ} of ${total} pixels differ, more than ${share * 100}%`;"; docs/brand/check.mjs:55 — "return fresh.equals(committed) ? null : 'bytes differ';"; docs/brand/test/check.test.mjs:88 — "assert.match(result.stderr, /public\\/social\\.png: 8193 of 819200 pixels differ/);"; docs/brand/test/check.test.mjs:110 — "assert.match(result.stderr, /public\\/favicon\\.ico: image 1/);" |  | 3 |
| A stale export fails the check | PARTIAL | docs/brand/check.mjs:63 — "problems.push(`${rel}: missing`);"; mise.toml:101 — "run = ["pnpm install --frozen-lockfile", "pnpm model:check", "pnpm brand:check", "pnpm build", "pnpm brand:test"]"; docs/brand/test/check.test.mjs:64 — "for (const rel of ['brand/masters/mark.svg', 'public/icon-192.png', 'public/favicon.svg']) assert.match(result.stderr, n"; docs/brand/test/check.test.mjs:73 — "assert.match(result.stderr, /public\\/icon-192\\.png: missing/);" | The code meets the whole sentence: the check names stale and missing files, and docs:check runs brand:check (mise.toml line 101). The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review. The operator decides whether review is enough or a test reads mise.toml. | 3 |
| Only palette colors in the brand files | MET | docs/brand/check.mjs:94 — "if (hex.length !== 7 \|\| !palette.has(hex)) stray.add(m[0]);"; docs/brand/check.mjs:97 — "if (NAMES.has(word.toLowerCase())) stray.add(word);"; docs/brand/check.mjs:113 — "if (SHAPES.has(tag) && !filled && !stack.some(Boolean)) out.push(`<${tag}${attrs.slice(0, 40)}`);"; docs/brand/test/check.test.mjs:133 — "assert.ok(result.stderr.includes(`brand/masters/mark.svg: ${value} is not a palette color`), result.stderr);"; docs/brand/test/check.test.mjs:145 — "assert.match(result.stderr, /brand\\/masters\\/mark\\.svg: a shape has no fill: <path/);" |  | 3 |
| The site uses the brand | MET | docs/astro.config.mjs:12 — "light: './src/assets/brand/logo-light.svg',"; docs/astro.config.mjs:21 — "{ tag: 'meta', attrs: { property: 'og:image', content: '/social.png' } },"; docs/astro.config.mjs:23 — "customCss: ['./src/styles/brand.css'],"; docs/brand/test/site.test.mjs:61 — "for (const color of [frame, light, step]) assert.match(svg, new RegExp(`<rect [^>]*fill="${color}"`), `${mode} logo: ${c"; docs/brand/test/site.test.mjs:74 — "assert.ok((await read('favicon.svg')).equals(brand));" |  | 3 |
| A decision page records the brand | MET | docs/src/content/docs/decisions/brand.md:29 — "## Consequences"; docs/brand/test/site.test.mjs:69 — "assert.deepEqual(headings.filter((h) => ['decision', 'reason', 'consequences'].includes(h)), ['decision', 'reason', 'con" |  | 3 |
| A Contributing page holds the rubric | MET | docs/src/content/docs/contributing/brand.md:61 — "\| `exports` \| mechanical \| `pnpm --dir docs brand:check --only drift` passes \|"; .agents/skills/brand-compliance/test_rubric.py:101 — "self.assertEqual(rows, rubric.KNOWN)" |  | 3 |
| Brand-compliance skill | MET | AGENTS.md:20 — "- `brand-compliance`: check a branch against the brand rubric, for the brand files, the colors, the name and the voice."; .agents/skills/brand-compliance/SKILL.md:8 — "This skill applies the rubric and reports. It changes no file and posts nothing."; .agents/skills/brand-compliance/test_rubric.py:108 — "self.assertEqual(tree.snapshot(), before)" |  | 3 |
| The rubric script reports each mechanical row | MET | .agents/skills/brand-compliance/rubric.py:133 — "ok, details = run_check(root, "drift" if row == "exports" else "colors")"; .agents/skills/brand-compliance/rubric.py:118 — "return 2"; .agents/skills/brand-compliance/test_rubric.py:83 — "self.assertEqual((row(out, "exports"), row(out, "colors")), ("fail", "pass"))"; .agents/skills/brand-compliance/test_rubric.py:97 — "self.assertIn("lacks the row name", err)" |  | 3 |
| Spelling of the name | PARTIAL | .agents/skills/brand-compliance/rubric.py:78 — "if child.type != "text" or not child.content:"; .agents/skills/brand-compliance/rubric.py:90 — "if m.group(0) != "mu-portal":"; .agents/skills/brand-compliance/test_rubric.py:124 — "self.assertEqual(self.name_row("guides/a.md", "Set `MU_PORTAL_HOME` first.\\n")[0], "pass")" | The code holds, but two scenarios lack a test that fails without their behavior: the only code-span test is masked by the word boundary of the name pattern (ver-1), and the wrong-spelling test does not assert exit status 1 (ver-2). | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The sources are in one folder | docs/brand/test/build.test.mjs: the export script (each test reads door.txt, mu.txt, palette.json and the fonts) | partial | pass | 3 |
| A fresh run writes each export | docs/brand/test/build.test.mjs: a fresh run writes each export | partial | pass | 3 |
| The script takes its folders | docs/brand/test/build.test.mjs: the script takes its folders | partial | pass | 3 |
| A second run changes nothing | docs/brand/test/build.test.mjs: a second run changes nothing | covered | pass | 3 |
| Each PNG has its size | docs/brand/test/build.test.mjs: each PNG has its size | covered | pass | 3 |
| The ICO holds two sizes | docs/brand/test/build.test.mjs: the ICO holds two sizes | covered | pass | 3 |
| No mu at 16 px | docs/brand/test/build.test.mjs: no mu at 16 px | covered | pass | 3 |
| The mu at 32 px | docs/brand/test/build.test.mjs: the mu at 32 px | covered | pass | 3 |
| Each pixel has a palette color | docs/brand/test/build.test.mjs: each pixel has a palette color | covered | pass | 3 |
| The favicon has both color sets | docs/brand/test/build.test.mjs: the favicon has both color sets | covered | pass | 3 |
| No text element in the wordmark | docs/brand/test/build.test.mjs: no text element in the wordmark | covered | pass | 3 |
| No transparent pixel in the master | docs/brand/test/build.test.mjs: no transparent pixel in the master | covered | pass | 3 |
| A pair below AA stops the script | docs/brand/test/build.test.mjs: a pair below AA stops the script | covered | pass | 3 |
| A pair at exactly 4.5:1 passes | docs/brand/test/build.test.mjs: a pair at exactly 4.5:1 passes | covered | pass | 3 |
| A pair just below 4.5:1 stops the script | docs/brand/test/build.test.mjs: a pair just below 4.5:1 stops the script | covered | pass | 3 |
| A link color is a text pair | docs/brand/test/build.test.mjs: a link color is a text pair | covered | pass | 3 |
| The committed palette passes | docs/brand/test/build.test.mjs: the committed palette passes; a fresh run writes each export | covered | pass | 3 |
| A missing token stops the script | docs/brand/test/build.test.mjs: a missing token stops the script | covered | pass | 3 |
| The check takes its folders | docs/brand/test/check.test.mjs: the check takes its folders | covered | pass | 3 |
| Font rendering at the tolerance passes | docs/brand/test/check.test.mjs: font rendering at the tolerance passes | covered | pass | 3 |
| One pixel past the tolerance fails | docs/brand/test/check.test.mjs: one pixel past the tolerance fails | covered | pass | 3 |
| One channel past the tolerance fails | docs/brand/test/check.test.mjs: one channel past the tolerance fails | covered | pass | 3 |
| A grid image one step off fails | docs/brand/test/check.test.mjs: a grid image one step off fails | covered | pass | 3 |
| A stale export fails the check | docs/brand/test/check.test.mjs: a stale export fails the check | covered | pass | 3 |
| A missing export fails the check | docs/brand/test/check.test.mjs: a missing export fails the check | covered | pass | 3 |
| CI runs the check | mise.toml: tasks."docs:check" (review only) | missing | not-run | 3 |
| A stray color fails the check | docs/brand/test/check.test.mjs: a stray color fails the check | covered | pass | 3 |
| Another color form fails the check | docs/brand/test/check.test.mjs: another color form fails the check | covered | pass | 3 |
| A palette color in upper case passes | docs/brand/test/check.test.mjs: a palette color in upper case passes | covered | pass | 3 |
| A shape with no fill fails the check | docs/brand/test/check.test.mjs: a shape with no fill fails the check | covered | pass | 3 |
| The head of a page links the icons | docs/brand/test/site.test.mjs: the head of a page links the icons | covered | pass | 3 |
| The manifest names the app icons | docs/brand/test/site.test.mjs: the manifest names the app icons | covered | pass | 3 |
| A page names the social image | docs/brand/test/site.test.mjs: a page names the social image | covered | pass | 3 |
| The header shows the logo | docs/brand/test/site.test.mjs: the header shows the logo | covered | pass | 3 |
| The stock icon is gone | docs/brand/test/site.test.mjs: the stock icon is gone | covered | pass | 3 |
| The decision page is built | docs/brand/test/site.test.mjs: the decision page is built | covered | pass | 3 |
| The rubric table has each row | .agents/skills/brand-compliance/test_rubric.py: Rows.test_the_rubric_table_has_each_row | covered | not-run | 3 |
| The skill is listed | review: AGENTS.md line 20 | missing | not-run | 3 |
| All mechanical rows pass | .agents/skills/brand-compliance/test_rubric.py: Rows.test_all_mechanical_rows_pass, RealTree.test_the_real_check_passes_and_changes_nothing | covered | not-run | 3 |
| A failed row sets the exit status | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_failed_row_sets_the_exit_status | covered | not-run | 3 |
| A stray color fails only its row | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_stray_color_fails_only_its_row | covered | not-run | 3 |
| A rubric table with no known row stops the script | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_rubric_table_with_no_known_row_stops_the_script | covered | not-run | 3 |
| A wrong spelling fails the row | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_wrong_spelling_fails_the_row | partial | not-run | 3 |
| A code span does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_code_span_does_not_count | partial | not-run | 3 |
| A code block does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_code_block_does_not_count | covered | not-run | 3 |
| Each separator form fails | .agents/skills/brand-compliance/test_rubric.py: Name.test_each_separator_form_fails | covered | not-run | 3 |
| A link target does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_link_target_does_not_count | covered | not-run | 3 |
| An import line of an MDX page does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_an_import_line_of_an_mdx_page_does_not_count | covered | not-run | 3 |

### Not run

- CI runs the check: Task 3.3 assigns it to review. mise.toml line 101 runs pnpm brand:check, but no test fails without it.
- The rubric table has each row: no verification run names this row
- The skill is listed: No test touches it. The Tests rule of openspec/config.yaml and task 6.2 give it to review alone; AGENTS.md:20 lists brand-compliance under Project skills at head.
- All mechanical rows pass: no verification run names Rows.test_all_mechanical_rows_pass
- A failed row sets the exit status: no verification run names this row
- A stray color fails only its row: no verification run names this row
- A rubric table with no known row stops the script: no verification run names this row
- A wrong spelling fails the row: Asserts fail and the file and line, but not the exit status 1 (ver-2).
- A code span does not count: The input never matches the name pattern, so the test passes with code spans read as prose (ver-1).
- A code block does not count: no verification run names this row
- Each separator form fails: no verification run names this row
- A link target does not count: no verification run names this row
- An import line of an MDX page does not count: no verification run names this row

## Verification runs

- exit 0: `openspec validate brand-identity --strict`
- exit 0: `pnpm --dir docs install --frozen-lockfile`
- exit 0: `mise run docs:check`
- exit 0: `pnpm --dir docs brand:test`
- exit 0: `uv run --with markdown-it-py python -m unittest discover .agents/skills/brand-compliance`
- exit 0: `uv run --script .agents/skills/brand-compliance/rubric.py`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Name.test_a_code_block_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Name.test_a_code_span_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Name.test_a_link_target_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Name.test_a_wrong_spelling_fails_the_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Name.test_an_import_line_of_an_mdx_page_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Name.test_each_separator_form_fails`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.RealTree.test_the_real_check_passes_and_changes_nothing`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Rows.test_a_failed_row_sets_the_exit_status`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Rows.test_a_rubric_table_with_no_known_row_stops_the_script`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Rows.test_a_stray_color_fails_only_its_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Rows.test_all_mechanical_rows_pass`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python -m unittest test_rubric.Rows.test_the_rubric_table_has_each_row`
- exit 0: `cd docs && node --test --test-name-pattern='^a fresh run writes each export$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a link color is a text pair$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a missing token stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair at exactly 4.5:1 passes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair below AA stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair just below 4.5:1 stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a second run changes nothing$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^each PNG has its size$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^each pixel has a palette color$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no mu at 16 px$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no text element in the wordmark$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no transparent pixel in the master$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the ICO holds two sizes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the committed palette passes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the favicon has both color sets$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the mu at 32 px$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the script takes its folders$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a grid image one step off fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a missing export fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a palette color in upper case passes$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a shape with no fill fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a stale export fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a stray color fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^another color form fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^font rendering at the tolerance passes$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^one channel past the tolerance fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^one pixel past the tolerance fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the check takes its folders$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a page names the social image$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the decision page is built$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the head of a page links the icons$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the header shows the logo$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the manifest names the app icons$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the stock icon is gone$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the export script$' brand/test/build.test.mjs`

## Dropped

None.

## Lens notes

- verify: The test 'the mu at 32 px' places the mu with MU_AT imported from build.mjs. A shift of MU_AT by one column still lies on light cells and passes both readSources and the test. D3 says columns 5 to 10 and rows 6 to 13, which matches MU_AT read as 0-based.
- verify: check.mjs builds the exports in memory with buildAll, not into a temporary folder as the requirement sentence of Exports stay equal to the sources says. D8 records the in-memory build, and the result is the same, so no finding.
- verify: I4 is enforced by construction in build.mjs, which writes letters only as paths; no code in build.mjs rejects a text element. The test of I4 exists.
- verify: The open-task findings ver-6 and ver-7 are change-wide; the apply instruction places group 7 after this review.
- verify: Tasks 7.1 and 7.2 are open. They are the final task group, which the apply instruction places after this review, so this batch writes no open-task finding for them.
- verify: All six verification runs exited 0.
- verify: The skill is listed: review alone covers it by the Tests rule of openspec/config.yaml. AGENTS.md:20 lists the skill, and .claude/skills/brand-compliance resolves to the SKILL.md of the skill. Graded MET on that read and on the I5 test test_the_script_changes_no_file.
- verify: unlisted-edge: a color in a var() fallback, such as fill="var(--frame, #ff0000)", passes the color check, because check.mjs:91 removes the whole var(...) before the scan. D8 states that var(...) is not a color.
- verify: unlisted-edge: a multi-line import of an .mdx page keeps its later lines, so a line such as '  MuPortal,' inside import { ... } counts as prose. MDX_SKIP at rubric.py:39 drops only the line that starts with import or export, as D11 states.
- verify: unlisted-edge: a page row with an unknown id and the kind mechanical prints needs-review (unknown row) and is not run. SKILL.md line 16 says a new row reaches the script with no change to the script, which holds only for judgment rows.
- verify: unlisted-edge: a name split by emphasis or a soft line break, such as **Mu** Portal, falls into two text tokens and is not reported.
- verify: Prior rows R-1, R-2, R-3, R-16, R-17, R-18, R-19 and R-20 (fixed) were read against head: their defects are gone, so no finding raises them again.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A decision page records the brand: the idea, the name treatment, the tone and the palette, with the reason for each."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.73 | The decision page of the brand, an item of What Changes and the 'docs' part of the goal, has no requirement in the delta spec, and its task covers none. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A Contributing page holds the brand rules and the rubric. The rubric has a mechanical part and a judgment part."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.70 | The Contributing page with the brand rules and the rubric, an item of What Changes and the 'docs' part of the goal, has no requirement in the delta spec. |
| R-3 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/brand/spec.md","Requirement: The site uses the brand"],"The header SHALL show the mark and the wordmark."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.75 | The requirement puts the mark and the wordmark in the header, but D10 sets the logo to a wordmark file only, and D5 defines the wordmark as letters with no door, so the header shows no mark. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Requirement: The SVG favicon follows the color scheme"],"The SVG favicon SHALL hold a `prefers-color-scheme: dark` rule that sets the dark colors of the mark."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  | severity? should-fix 0.70 | The requirement map names D3 and D6 for the color-scheme rule of favicon.svg, but neither decision states a prefers-color-scheme rule, nor that the palette holds mark colors for each mode. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: Each PNG has its size"],"`social.png`: 1280 by 640"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | No decision says how social.png is drawn or that it is 1280 by 640: the row maps the sizes to D3 and D4, and D3 covers only images of the mark drawn from the grid. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: The mu at 32 px"],"the pixels at the cells of the mu grid have the frame color, and the other pixels inside the light have the light color"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The scenario tests the pixels at the cells of the mu grid, but no decision says where the 6 by 8 mu grid stands in the 16 by 16 door grid, or how many pixels one mu cell takes. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: A pair below AA stops the script"],"the script runs with a palette whose muted text on the dark background has a ratio of 3:1"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The scenario runs the script with a failing palette and checks that it writes no file, but D7 reads the committed palette.json and no decision gives the script a source or output folder for a test. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: A stale export fails the check"],"a source changes and the committed exports do not"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The stale and missing export scenarios change a source or delete an export, but D8 compares with the committed files only and gives the check no source or committed folder that a test can point at a copy. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/brand/spec.md","Requirement: The rubric script reports each mechanical row"],"The script SHALL print one line for each row, with the row id and `pass` or `fail`."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | D11 runs one brand:check command for both the exports row and the colors row, and states no way to tell a drift failure from a color failure, so one stale export can fail both rows. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Requirement: Exports stay equal to the sources"],"`social.png` SHALL differ in at most 1% of its pixels, each by at most 8 of 255 per channel."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The only planned tolerance test for social.png asserts 0.5% of pixels at 4/255, inside the 1% and 8/255 limits, so an off-by-one or a wrong operator at either limit passes. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The sources and the export script"],"write `wordmark.svg`, the light and dark logo files, `social.svg` and `social.png`"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | Task 2.4 writes light and dark logo SVGs, but the fresh-run list and the I4 test leave them out. A missing logo or a `<text>` element in one passes every planned test. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Requirement: The palette passes WCAG 2 AA"],"IF a text pair of the palette has a contrast ratio below 4.5:1 in a mode, THEN the script SHALL write no file"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The contrast check of I2 is tested at 3:1 and on the committed palette only; no test passes a pair at exactly 4.5:1 or just below it, so a `<=` in place of `<` or a rounded ratio passes. |
| R-13 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The contrast check runs before any write"],"checks four pairs in each mode: text on background, muted text on background, accent on background, and high accent on low accent"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | D7 names its four pairs by role, not by Starlight token. Starlight colors dark-mode links with accent-high and button text with text-invert on bg-accent, so those text colors can ship below AA unchecked. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The palette holds every Starlight token"],"`palette.json` holds a value for each token in each mode, and the colors of the mark."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | D6 says palette.json holds every Starlight token in each mode, but no task checks it. Light mode also reads --sl-color-gray-7, which D6 omits. A missing token falls back to Starlight's stock color, and the color check passes. |
| R-15 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["dependency",["opentype.js@2.0.0","dist/opentype.js"],822] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The color check of I3 scans the color values in a file, but opentype.js leaves out the fill of a glyph path that keeps its default black. That path renders black, holds no color string, and passes the check. |
| R-16 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/brand/spec.md","Requirement: Only palette colors in the brand files"],"Each color in an exported SVG and in the CSS of the site colors SHALL be a value of the palette."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The stray-color test uses only a lowercase six-digit hex. A check that matches only `#rrggbb` lets `#F00`, `rgb()`, `hsl()` or `red` through, and a case-sensitive compare fails a palette color written in upper case. |
| R-17 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Scenario: The stock icon is gone"],"no page links the stock Starlight favicon"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The brand favicon replaces the stock file under the same name, `/favicon.svg`, so every page links the same href before and after. A test that reads the links cannot prove the stock icon is gone. |
| R-18 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D11: The rubric is on a Contributing page, and the skill runs it"],"It runs `pnpm --dir docs brand:check` for the first two rows."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The exports and colors rows both come from one `brand:check` run, and no test has a stale export with clean colors. A rubric that marks both rows fail when brand:check exits non-zero passes every planned test. |
| R-19 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/brand/spec.md","Requirement: Spelling of the name"],"Text in a code span or a code block SHALL not count."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The name row is tested with one case variant and one code span. No test covers a fenced code block, the separator variants the pattern targets, or a link target, so a code-span-only filter or a hyphen-only pattern passes. |
| R-20 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Risks / Trade-offs"],"The rubric rows on the page and in the script can drift apart."] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | The rubric rows live twice, in the Contributing page table and in rubric.py, and the design accepts review as the only guard against drift. The script can read the page table instead. |
| R-21 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-approach partial"] | resolved | resolved in round 3 from fixed 9515ee1878e3bc38d2ef49d51053814d7ab27ac3 | 1 |  |  | lens plan-approach reported partial, gaps: 1 |
| R-22 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: The script takes its folders"],"it reads only the source folder and writes only into the output folder"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  | severity? should-fix 0.69 | The script reads the two font files from a fixed folder beside build.mjs, not from the --src folder. With --src and --out set to copies, it still reads docs/brand/fonts/ of the checkout, so it does not read only the source folder. The fonts are sources by the requirement Brand sources. |
| R-23 | 3 | 3 | blocker | in-change | false-test | ["path","docs/brand/test/build.test.mjs",204] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  | severity? should-fix 0.69 | The test 'a fresh run writes each export' compares the written files with EXPORTS of build.mjs, the list of the code under test. If one export, such as brand.css or site.webmanifest, leaves both EXPORTS and buildAll, the test still passes, though the scenario names each of the 14 files. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Requirement: The palette holds every Starlight color token"],"IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The check of the palette knows only the gray and accent colors. Starlight also reads the hue colors orange, green, blue, purple and red, each with -low and -high, in both modes, for asides and badges. The committed palette has none of them, and the script exits 0 and writes every file. |
| R-25 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Requirement: The palette passes WCAG 2 AA"],"The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode."] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  | severity? should-fix 0.80 | PAIRS misses text pairs that Starlight draws: body text on the inline code background (gray-2 on gray-5 in dark, gray-2 on gray-6 in light), and the text of asides on their -low backgrounds. A dark palette with gray-5 #8a8a8a puts gray-2 #ddd2c0 on it near 2.3:1, and the script exits 0. The committed palette passes the code pair today. |
| R-26 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Integration"],"- [ ] 7.1 Run the whole check, and run the rubric script on the branch."] | accepted | ticket: none; reason: The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  | operator override | severity? should-fix 0.62 | Task 7.1 is not done. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Integration"],"- [ ] 7.2 Show the owner the built site in light and dark mode."] | accepted | ticket: none; reason: The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  | operator override |  | Task 7.2 is not done. |
| R-28 | 3 | 3 | blocker | in-change | false-test | ["path",".agents/skills/brand-compliance/test_rubric.py",124] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The code-span test passes even if code spans are read as prose. MU_PORTAL_HOME never matches the name pattern: the trailing \\b fails between PORTAL and the underscore, so the pattern, not the code-span filter of prose_lines, gives the pass. |
| R-29 | 3 | 3 | should-fix | in-change | false-test | ["path","docs/brand/test/build.test.mjs",36] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The test 'the script takes its folders' asserts what the output folder holds and that the source copy is unchanged, but not that nothing is written elsewhere. A script that also writes into the committed folders passes it. |
| R-30 | 3 | 3 | should-fix | in-change | false-test | ["path",".agents/skills/brand-compliance/test_rubric.py",115] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The scenario A wrong spelling fails the row says the script exits with status 1, but name_row discards the exit code, so no test fails if a failed name row stops setting the exit status. |
| R-31 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The rubric table has each row"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'The rubric table has each row' has no verification run |
| R-32 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"All mechanical rows pass"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'All mechanical rows pass' has no verification run |
| R-33 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed row sets the exit status"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A failed row sets the exit status' has no verification run |
| R-34 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A stray color fails only its row"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A stray color fails only its row' has no verification run |
| R-35 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rubric table with no known row stops the script"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A rubric table with no known row stops the script' has no verification run |
| R-36 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A code block does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A code block does not count' has no verification run |
| R-37 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Each separator form fails"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'Each separator form fails' has no verification run |
| R-38 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A link target does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A link target does not count' has no verification run |
| R-39 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"An import line of an MDX page does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'An import line of an MDX page does not count' has no verification run |
| R-40 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Brand sources"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'Brand sources' is PARTIAL: All five sources are in docs/brand/, and every build test reads the grids, the palette and the fonts. No test fails when OFL.txt, the license the scenario names, is missing. |
| R-41 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One script exports every file"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'One script exports every file' is PARTIAL: The scenario says 'it reads only the source folder', but with --src set to a copy the script reads docs/brand/fonts/ of the checkout (ver-1). The fresh-run test takes its expected list from EXPORTS of the code (ver-2), and the folders test does not check that the committed folders get no write (ver-3). A second run changes nothing holds and is tested. |
| R-42 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The palette passes WCAG 2 AA"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'The palette passes WCAG 2 AA' is PARTIAL: 'The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode.' PAIRS leaves out body text on the inline code background and the aside pairs. A dark palette with gray-5 #8a8a8a gives gray-2 on it near 2.3:1, and the script exits 0 (ver-5). The six pairs it checks, the limit and the five scenarios hold and are tested. |
| R-43 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The palette holds every Starlight color token"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'The palette holds every Starlight color token' is PARTIAL: 'IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file'. The committed palette lacks orange, blue, green, purple and red with their -low and -high forms, which Starlight reads in both modes, and the script exits 0 (ver-4). The gray-7 scenario holds and is tested. |
| R-44 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stale export fails the check"] | accepted | ticket: none; reason: The project configuration gives the scenario CI runs the check to review alone, and task 3.3 says so; mise.toml line 101 runs brand:check. |  | operator override |  | the requirement 'A stale export fails the check' is PARTIAL: The code meets the whole sentence: the check names stale and missing files, and docs:check runs brand:check (mise.toml line 101). The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review. The operator decides whether review is enough or a test reads mise.toml. |
| R-45 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Spelling of the name"] | fixed | b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'Spelling of the name' is PARTIAL: The code holds, but two scenarios lack a test that fails without their behavior: the only code-span test is masked by the word boundary of the name pattern (ver-1), and the wrong-spelling test does not assert exit status 1 (ver-2). |

## Reviewed files

| path | content |
|---|---|
| .agents/skills/brand-compliance/SKILL.md | 1be6a488827015a7e12d813ddc8b969f8dd7e356 |
| .agents/skills/brand-compliance/rubric.py | 404862e1a369304be54dae806a3866f690ac55ec |
| .agents/skills/brand-compliance/test_rubric.py | 78975187e0c76d12ef17176ecaba97efa10ea120 |
| .claude/skills/brand-compliance | db97cfe0f18b147559702ffab6c4665af642de58 |
| AGENTS.md | 4d533e8e2f8c5c6e448d0b40453b7170dcbb8a3b |
| docs/astro.config.mjs | 22e30890338394d5be1c7a9d0919c32b49564fca |
| docs/brand/build.mjs | 09a2066137153376a69d2c3628460f2ce6aa39eb |
| docs/brand/check.mjs | bece3a4797cad23256eaf513bf8d54a94967446c |
| docs/brand/fonts/JetBrainsMono-ExtraBold.ttf | 435d7a726594da71e23b360e4c040d918b5943b6 |
| docs/brand/fonts/JetBrainsMono-Regular.ttf | dff66cc50702c75abd025dcf49f62a4dcc2d72de |
| docs/brand/fonts/OFL.txt | 8bee4148c1d54dbf5dae6d6c117fc80414266abb |
| docs/brand/masters/app-icon-1024.png | 21fe0e189044ef2e80ba8e2b3f57023f114b5062 |
| docs/brand/masters/mark.svg | 5e0e74169c940dc89e0fe2586829de6e69458afb |
| docs/brand/masters/social.png | 2e44d4dc8a0c6776f5cea2f9ea32ba01426463fd |
| docs/brand/masters/social.svg | 8bc19534626d1a03b48dd214c3f3afe3f8470057 |
| docs/brand/masters/wordmark.svg | 42ba4c2a5356a573e1104fad9ea1c327700ccb15 |
| docs/brand/src/door.txt | 41de4de06d176084c726fb5f90dd6da21bc57881 |
| docs/brand/src/mu.txt | b7ba5f6b478203c1cb23164a7ae7d6122aa98666 |
| docs/brand/src/palette.json | 5e8a38ce1f5800f73121b347eb0c8c047642adbe |
| docs/brand/test/build.test.mjs | 52bf15dd483a565ecdc0d25547ef547899ba622f |
| docs/brand/test/check.test.mjs | f1fb03113591f7556e74568fe9c43d4b89a225fc |
| docs/brand/test/helpers.mjs | cd29315d3761ed12471cd828475075665026d3f0 |
| docs/brand/test/site.test.mjs | 1660dc1a321dcde22c799aeee743115784681213 |
| docs/package.json | 6207e30c0a1795d8c8e8829938f2a27fb19d463c |
| docs/pnpm-lock.yaml | 2d5f6f931f8912f2a34c58210b004857ec7455b8 |
| docs/public/apple-touch-icon.png | 78b825111cee06358e220fbff794e40c7b9b855c |
| docs/public/favicon.ico | 54e1b7e42ad1bf5619f719bd4bbf18db215e5879 |
| docs/public/favicon.svg | 25470a6a0395e3dd4780e868e415a328dedb2370 |
| docs/public/icon-192.png | a71e7550584357e07d717e8470d57836889587f2 |
| docs/public/icon-512.png | b4ea49072aaed8f807335af3e2d3703f10f3d30a |
| docs/public/site.webmanifest | 880a81109cd9b85c5fafcbcb88f38934de3e84f3 |
| docs/public/social.png | 2e44d4dc8a0c6776f5cea2f9ea32ba01426463fd |
| docs/src/assets/brand/logo-dark.svg | d0f6799599f3c57c20bb8cda9a9f559eec7ac83e |
| docs/src/assets/brand/logo-light.svg | 0e590114a263dab8f88543c9349388aeac640daf |
| docs/src/content/docs/contributing/brand.md | f601ced24afc1dda50e568ad677807538545cdf5 |
| docs/src/content/docs/decisions/brand.md | dcedda0af8d8a94ff4717f3ee917ca1fdd033dcc |
| docs/src/styles/brand.css | fb722f0fb7e6a6f0e0ac372765bc3db8b4ded69a |
| mise.toml | 05f6ba178128c1dc51a37c5b26c03bdf41102e91 |
| openspec/changes/brand-identity/.openspec.yaml | a401571e1cb5f1b777a7ff0880fef2fea87af89b |
| openspec/changes/brand-identity/clarify.md | f1f4a90a999c276f726a1d86291664037242ba29 |
| openspec/changes/brand-identity/design.md | 6c00caf605af8b4866400d74d029ca93d7e8f4c0 |
| openspec/changes/brand-identity/proposal.md | 152acde3402057dd7da2e35e7ce8c32f353c5da9 |
| openspec/changes/brand-identity/specs/brand/spec.md | 5d793d6fe14786670bb14c0e1abb23d0b133bd0d |
| openspec/changes/brand-identity/tasks.md | sha256:72f1b368382bdac26e0ecb9dd2bbab3933f54fb67587dde8d6bbae41bbab0ecf |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head fe234f965585a138475c44c80c17ad3b61480761.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
