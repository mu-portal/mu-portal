---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-13T17:47:45+00:00
head: cc62bca68cd2ca6121116fce090b25c2c0af561e
round: 7
next_id: 55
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
| R-49 | verify | blocker | in-change | the requirement 'Only palette colors in the brand files' is PARTIAL: 'IF a file holds another color in any CSS form, THEN the check SHALL name the file and the color and SHALL fail.' An exported SVG with <rect fill="#<palette>" stroke='red'/> passes: colorValues reads only double-quoted attributes (ver-1). The var fallback of R-46 is fixed and tested, and the four scenarios hold and are tested. | review > requirement — "Only palette colors in the brand files" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-51 | verify | blocker | in-change | The color check reads only attributes in double quotes. An exported SVG with <rect fill="#<palette>" stroke='red'/> or <rect style='fill:red'/> holds red and the check passes: no value is read, and the shape counts as filled. | docs/brand/check.mjs:80 — "for (const m of text.matchAll(/\\b(?:fill\|stroke\|stop-color\|flood-color\|lighting-color\|color)="([^"]*)"/g)) values.push(m" | Accept either quote in the attribute patterns of colorValues and unfilledShapes, for example =\\s*(["'])(.*?)\\1, and add a test with a single-quoted stroke or style that holds red. |  | severity? should-fix 0.76 | unmet-requirement |
| R-52 | verify | blocker | in-change | The name row parses with the commonmark preset, which does not linkify. A bare URL such as https://example.com/Mu-Portal/ stays a text token and fails the row, though the site's Astro Markdown (GFM on by default) renders it as a link to that URL. | .agents/skills/brand-compliance/rubric.py:71 — "md = MarkdownIt("commonmark").enable("table")" | Enable linkify in the parser (linkify-it-py in the script dependencies), and treat a link_open with markup linkify like an autolink. Add a bare-URL case to test_a_link_target_does_not_count. |  | scope? beyond-scope 0.85; severity? should-fix 0.87 | unmet-requirement |
| R-53 | verify | blocker | in-change | Line numbers count only softbreak and hardbreak tokens. A code span or inline HTML that spans a line break adds no newline, so with 'Run `mu' then 'start` and Mu-Portal.' the script names line 1, but the name is on line 2. | .agents/skills/brand-compliance/rubric.py:86 — "elif child.type in ("code_inline", "html_inline", "image", "text"):" | For a code_inline, html_inline or image child, add one newline for each line break in its source (or its markup and content), so the count stays in step. Add a test with a code span that wraps before the misspelling. |  | scope? beyond-scope 0.60; severity? should-fix 0.79 | wrong-behaviour |
| R-54 | verify | blocker | in-change | Step 3 of SKILL.md tells the agent to change a source and run brand:build on a failed exports or colors row. An agent that follows the skill then writes files, though the skill must change no file, and line 8 of the same file says so. | .agents/skills/brand-compliance/SKILL.md:28 — "For a failed `exports` or `colors` row, change a source and run `pnpm --dir docs brand:build`. Never edit an export." | Write line 28 as advice for the report: the report tells the author to change a source and run pnpm --dir docs brand:build, and the skill runs neither. |  |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-44 | verify | blocker | the requirement 'A stale export fails the check' is PARTIAL: The code meets the whole sentence, and the stale and missing scenarios have tests that fail without their behavior. The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 gives it to review, as R-44 (accepted) records. | review > requirement — "A stale export fails the check" |
| R-50 | verify | blocker | the requirement 'Brand-compliance skill' is PARTIAL: 'It SHALL change no file and post nothing.' On a branch with a stale export, the skill tells the agent to change a source and run brand:build, which writes the exports (ver-4). The skill lives in .agents/skills/brand-compliance/, .claude/skills/brand-compliance resolves to it, and the script changes no file (tested). The scenario 'The skill is listed' has no test; task 6.2 gives it to review, as R-50 (accepted) records. | review > requirement — "Brand-compliance skill" |
| R-45 | verify | blocker | the requirement 'Spelling of the name' is PARTIAL: 'Text in a code span, a code block or a link target SHALL not count.' A page with the bare URL https://example.com/Mu-Portal/, which the GFM site renders as a link to that URL, fails the row (ver-2). The scenario 'A wrong spelling fails the row' names the line, but after a code span that wraps a line the script names one line too early (ver-3). The R-47 cases, the line break and the angle-bracket autolink, are fixed and tested, and the six scenarios have tests that fail without their behavior. | review > requirement — "Spelling of the name" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-26 | blocker | accepted | The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  |
| R-27 | blocker | accepted | The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  |
| R-44 | blocker | accepted | The project configuration gives the scenario CI runs the check to review alone, and task 3.3 says so; mise.toml line 101 runs brand:check. |  |
| R-49 | blocker | deferred | Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. | https://github.com/seanb4t/mu-portal/issues/493 |
| R-50 | blocker | accepted | The scenario The skill is listed is checked by review: AGENTS.md lists the skill and the link resolves, and the project keeps such a listing to review. |  |
| R-51 | blocker | deferred | Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. | https://github.com/seanb4t/mu-portal/issues/493 |
| R-52 | blocker | deferred | Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. | https://github.com/seanb4t/mu-portal/issues/493 |
| R-53 | blocker | deferred | Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. | https://github.com/seanb4t/mu-portal/issues/493 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fbf5ed887f3e4fdfa424913caf67479038a34994 | 0800b45634de640318fac6b330c02329420281d4a493292fa43c41914823d671 | 2ae91839825a | changes-requested | 21 | 0 | 0 | 0 |  |
| 2 | plan | check | fe234f965585a138475c44c80c17ad3b61480761 | 9e0611b379a94c7b6fc303c951a74ddaab83af641ed21a1207ac893916cdef44 | d65bb48ca703 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 02a90ebbe6a77bc9c2dc30c3ab4d02f078820857 | c2487f789c434a5094ad8854dfcb345b35ce7f9da7210fd9096b77f8db52feb6 | adad019fc158 | changes-requested | 24 | 0 | 0 | 21 |  |
| 4 | implementation | retry | f5f64b6a7916db8dad248b3201dbf6aeaae2114f | 16547fe511bb593681291d4b38aa5a2f352b1387a1e8e90c4edeb7e9853d9c1c | adad019fc158 | changes-requested | 0 | 1 | 1 | 11 |  |
| 5 | implementation | retry | 662bbb4caaa6bc036801ac42172a865fc199186d | 16547fe511bb593681291d4b38aa5a2f352b1387a1e8e90c4edeb7e9853d9c1c | adad019fc158 | approve-with-notes | 0 | 1 | 0 | 1 |  |
| 6 | implementation | pass | 77c4fa42c6edbf7ebf2a10c859e06d9206c46f64 | 0832ec657fb346ea916da4eb146f2c4540b8828bba01ffe5917e84ac38d93f95 | 3e44c5c8fd1f | changes-requested | 5 | 2 | 0 | 0 |  |
| 7 | implementation | retry | cc62bca68cd2ca6121116fce090b25c2c0af561e | 0832ec657fb346ea916da4eb146f2c4540b8828bba01ffe5917e84ac38d93f95 | 3e44c5c8fd1f | changes-requested | 4 | 3 | 1 | 3 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Brand sources | MET | docs/brand/build.mjs:140 — "const door = readGrid(await readFile(path.join(src, 'door.txt'), 'utf8'), 'door.txt', 16, 16, 'ols.');"; docs/brand/test/build.test.mjs:51 — "for (const f of ['door.txt', 'hero.png', 'mu.txt', 'palette.json', 'fonts/JetBrainsMono-ExtraBold.ttf', 'fonts/JetBrains"; docs/brand/test/build.test.mjs:53 — "assert.match(await readFile(path.join(SRC, 'fonts/OFL.txt'), 'utf8'), /SIL OPEN FONT LICENSE/);" |  | 6 |
| One script exports every file | MET | docs/brand/build.mjs:274 — "const b = await readFile(path.join(src, 'fonts', f));"; docs/brand/build.mjs:376 — "await writeAll(files, opts.out ?? DEFAULT_OUT);"; docs/brand/test/build.test.mjs:248 — "assert.deepEqual(await listFiles(out), SPEC_EXPORTS);"; docs/brand/test/build.test.mjs:73 — "assert.deepEqual(await committedSnapshot(), committed);"; docs/brand/test/build.test.mjs:256 — "assert.deepEqual(await snapshot(out), first);" |  | 6 |
| Sizes of the exported images | MET | docs/brand/build.mjs:302 — "out.set('public/apple-touch-icon.png', await drawMark(withMu, dark.mark, 10, 10, bg));"; docs/brand/build.mjs:299 — "out.set('public/favicon.ico', ico.encode([ico16, ico32]));"; docs/brand/test/build.test.mjs:168 — "assert.deepEqual([m.width, m.height], [w, h], rel);"; docs/brand/test/build.test.mjs:174 — "assert.deepEqual(entries.map((e) => [e.width, e.height, e.type]), [" |  | 6 |
| The mu shows only from 32 px | MET | docs/brand/build.mjs:298 — "drawMark(noMu, light.mark, 1, 0, null), drawMark(withMu, light.mark, 2, 0, null)"; docs/brand/test/build.test.mjs:184 — "if (ch === 'l') assert.equal(hexAt(img, c, r).hex, palette.light.mark.light, `cell ${r},${c}`);"; docs/brand/test/build.test.mjs:203 — "assert.equal(muPixels, mu.join('').match(/X/g).length * 4);" |  | 6 |
| One grid cell is one pixel at 16 px | MET | docs/brand/build.mjs:181 — "for (let x = 0; x < cell; x++) px.set(color, ((margin + r * cell + y) * size + margin + c * cell + x) * 4);"; docs/brand/test/build.test.mjs:215 — "else assert.deepEqual(px, { hex: want[ch], alpha: 255 }, `pixel ${x},${y}`);" |  | 6 |
| The SVG favicon follows the color scheme | MET | docs/brand/build.mjs:293 — "`<style>:root{${vars(light.mark)}}@media (prefers-color-scheme: dark){:root{${vars(dark.mark)}}}</style>"; docs/brand/test/build.test.mjs:224 — "assert.ok(svg.indexOf(vars(palette.light.mark)) < media);"; docs/brand/test/build.test.mjs:225 — "assert.ok(svg.indexOf(vars(palette.dark.mark), media) > media);" |  | 6 |
| The wordmark needs no installed font | MET | docs/brand/build.mjs:238 — "const d = pathData(glyph.getPath(at, baseline, size));"; docs/brand/test/build.test.mjs:236 — "assert.doesNotMatch(svg, /<text/, rel);"; docs/brand/test/build.test.mjs:237 — "assert.doesNotMatch(svg, /font-family/, rel);" |  | 6 |
| The app-icon master is full bleed | MET | docs/brand/build.mjs:174 — "for (let i = 0; i < size * size; i++) px.set(bg, i * 4);"; docs/brand/test/build.test.mjs:230 — "for (let i = 3; i < data.length; i += 4) assert.equal(data[i], 255);" |  | 6 |
| The palette passes WCAG 2 AA | MET | docs/brand/build.mjs:78 — "export const passesAA = (ratio) => ratio >= AA;"; docs/brand/build.mjs:133 — "if (!passesAA(r)) low.push(`${name} (${fg} on ${bg}) in ${mode}: ${r.toFixed(3)}:1, below ${AA}:1`);"; docs/brand/test/build.test.mjs:102 — "await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['gray-3'] = '#6c6151')), 'muted on bg', 'dark', '2.998"; docs/brand/test/build.test.mjs:106 — "assert.equal(passesAA(4.5), true);"; docs/brand/test/build.test.mjs:117 — "await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['accent-high'] = '#6c6151')), 'link on bg', 'dark');" |  | 6 |
| The palette holds every Starlight color token | MET | docs/brand/build.mjs:118 — "if (!m.tokens?.[t]) throw new BrandError(`palette.json: token ${t} is missing in ${mode}`);"; docs/brand/build.mjs:39 — "...HUES.flatMap((h) => [`${h}-low`, h, `${h}-high`]),"; docs/brand/test/build.test.mjs:97 — "await assertStops((src) => editPalette(src, (p) => delete p.light.tokens['gray-7']), 'gray-7', 'light');" |  | 6 |
| Exports stay equal to the sources | MET | docs/brand/check.mjs:35 — "if (worst > step) return `a channel differs by ${worst} of 255, more than ${step}`;"; docs/brand/check.mjs:36 — "if (differ > Math.floor(total * share)) return `${differ} of ${total} pixels differ, more than ${share * 100}%`;"; docs/brand/check.mjs:55 — "return fresh.equals(committed) ? null : 'bytes differ';"; docs/brand/test/check.test.mjs:53 — "assert.deepEqual([await snapshot(src), await snapshot(dir)], before);"; docs/brand/test/check.test.mjs:96 — "assert.match(result.stderr, /public\\/social\\.png: a channel differs by 9 of 255/);"; docs/brand/test/check.test.mjs:110 — "assert.match(result.stderr, /public\\/favicon\\.ico: image 1/);" |  | 6 |
| A stale export fails the check | PARTIAL | docs/brand/check.mjs:63 — "problems.push(`${rel}: missing`);"; docs/brand/check.mjs:67 — "if (why) problems.push(`${rel}: ${why}, run pnpm brand:build`);"; mise.toml:101 — "run = ["pnpm install --frozen-lockfile", "pnpm model:check", "pnpm brand:check", "pnpm build", "pnpm brand:test"]"; docs/brand/test/check.test.mjs:72 — "for (const rel of ['brand/masters/mark.svg', 'public/icon-192.png', 'public/favicon.svg']) assert.match(result.stderr, n"; docs/brand/test/check.test.mjs:81 — "assert.match(result.stderr, /public\\/icon-192\\.png: missing/);" | The code meets the whole sentence, and the stale and missing scenarios have tests that fail without their behavior. The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 gives it to review, as R-44 (accepted) records. | 7 |
| Only palette colors in the brand files | PARTIAL | docs/brand/check.mjs:92 — "const value = raw.replace(/var\\(\\s*--[\\w-]+\\s*,?/g, ' ');"; docs/brand/check.mjs:80 — "for (const m of text.matchAll(/\\b(?:fill\|stroke\|stop-color\|flood-color\|lighting-color\|color)="([^"]*)"/g)) values.push(m"; docs/brand/test/check.test.mjs:145 — "test('a var() fallback color fails the check', async () => {"; docs/brand/test/check.test.mjs:141 — "assert.ok(result.stderr.includes(`brand/masters/mark.svg: ${value} is not a palette color`), result.stderr);" | 'IF a file holds another color in any CSS form, THEN the check SHALL name the file and the color and SHALL fail.' An exported SVG with <rect fill="#<palette>" stroke='red'/> passes: colorValues reads only double-quoted attributes (ver-1). The var fallback of R-46 is fixed and tested, and the four scenarios hold and are tested. | 7 |
| The site uses the brand | MET | docs/astro.config.mjs:21 — "{ tag: 'meta', attrs: { property: 'og:image', content: '/social.png' } },"; docs/astro.config.mjs:23 — "customCss: ['./src/styles/brand.css'],"; docs/src/content/docs/index.md:6 — "tagline: A client and server for MU* text games."; docs/brand/test/site.test.mjs:61 — "for (const color of [frame, light, step]) assert.match(svg, new RegExp(`<rect [^>]*fill="${color}"`), `${mode} logo: ${c"; docs/brand/test/site.test.mjs:71 — "assert.match(hero, /<img [^>]*src="\\/_astro\\/hero\\.[^"]+"[^>]*alt="[^"]+"/);" |  | 6 |
| A decision page records the brand | MET | docs/src/content/docs/decisions/brand.md:29 — "## Consequences"; docs/brand/test/site.test.mjs:79 — "assert.deepEqual(headings.filter((h) => ['decision', 'reason', 'consequences'].includes(h)), ['decision', 'reason', 'con" |  | 6 |
| A Contributing page holds the rubric | MET | docs/src/content/docs/contributing/brand.md:64 — "\| `name` \| mechanical \| prose of the docs, `README.md` and `CONTRIBUTING.md` spells the name `mu-portal` \|"; .agents/skills/brand-compliance/test_rubric.py:101 — "self.assertEqual(rows, rubric.KNOWN)" |  | 6 |
| Brand-compliance skill | PARTIAL | AGENTS.md:20 — "- `brand-compliance`: check a branch against the brand rubric, for the brand files, the colors, the name and the voice."; .agents/skills/brand-compliance/SKILL.md:28 — "For a failed `exports` or `colors` row, change a source and run `pnpm --dir docs brand:build`. Never edit an export."; .agents/skills/brand-compliance/test_rubric.py:108 — "self.assertEqual(tree.snapshot(), before)" | 'It SHALL change no file and post nothing.' On a branch with a stale export, the skill tells the agent to change a source and run brand:build, which writes the exports (ver-4). The skill lives in .agents/skills/brand-compliance/, .claude/skills/brand-compliance resolves to it, and the script changes no file (tested). The scenario 'The skill is listed' has no test; task 6.2 gives it to review, as R-50 (accepted) records. | 7 |
| The rubric script reports each mechanical row | MET | .agents/skills/brand-compliance/rubric.py:133 — "ok, details = run_check(root, "drift" if row == "exports" else "colors")"; .agents/skills/brand-compliance/rubric.py:141 — "return 1 if failed else 0"; .agents/skills/brand-compliance/test_rubric.py:83 — "self.assertEqual((row(out, "exports"), row(out, "colors")), ("fail", "pass"))"; .agents/skills/brand-compliance/test_rubric.py:96 — "self.assertEqual(code, 2)" |  | 6 |
| Spelling of the name | PARTIAL | .agents/skills/brand-compliance/rubric.py:38 — "NAME = re.compile(r"\\bmu[-_ \\n]?portal\\b", re.IGNORECASE)"; .agents/skills/brand-compliance/rubric.py:71 — "md = MarkdownIt("commonmark").enable("table")"; .agents/skills/brand-compliance/test_rubric.py:122 — "self.assertIn("docs/src/content/docs/guides/a.md:7: 'Mu-Portal'", out)"; .agents/skills/brand-compliance/test_rubric.py:150 — "self.assertEqual(self.name_row("guides/a.md", "See <https://example.com/Mu-Portal/>.\\n")[0], "pass")" | 'Text in a code span, a code block or a link target SHALL not count.' A page with the bare URL https://example.com/Mu-Portal/, which the GFM site renders as a link to that URL, fails the row (ver-2). The scenario 'A wrong spelling fails the row' names the line, but after a code span that wraps a line the script names one line too early (ver-3). The R-47 cases, the line break and the angle-bracket autolink, are fixed and tested, and the six scenarios have tests that fail without their behavior. | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The sources are in one folder | docs/brand/test/build.test.mjs: the sources are in one folder | covered | pass | 6 |
| A fresh run writes each export | docs/brand/test/build.test.mjs: a fresh run writes each export | covered | pass | 6 |
| The script takes its folders | docs/brand/test/build.test.mjs: the script takes its folders | covered | pass | 6 |
| A second run changes nothing | docs/brand/test/build.test.mjs: a second run changes nothing | covered | pass | 6 |
| Each PNG has its size | docs/brand/test/build.test.mjs: each PNG has its size | covered | pass | 6 |
| The ICO holds two sizes | docs/brand/test/build.test.mjs: the ICO holds two sizes | covered | pass | 6 |
| No mu at 16 px | docs/brand/test/build.test.mjs: no mu at 16 px | covered | pass | 6 |
| The mu at 32 px | docs/brand/test/build.test.mjs: the mu at 32 px | covered | pass | 6 |
| Each pixel has a palette color | docs/brand/test/build.test.mjs: each pixel has a palette color | covered | pass | 6 |
| The favicon has both color sets | docs/brand/test/build.test.mjs: the favicon has both color sets | covered | pass | 6 |
| No text element in the wordmark | docs/brand/test/build.test.mjs: no text element in the wordmark | covered | pass | 6 |
| No transparent pixel in the master | docs/brand/test/build.test.mjs: no transparent pixel in the master | covered | pass | 6 |
| A pair below AA stops the script | docs/brand/test/build.test.mjs: a pair below AA stops the script | covered | pass | 6 |
| A pair at exactly 4.5:1 passes | docs/brand/test/build.test.mjs: a pair at exactly 4.5:1 passes | covered | pass | 6 |
| A pair just below 4.5:1 stops the script | docs/brand/test/build.test.mjs: a pair just below 4.5:1 stops the script | covered | pass | 6 |
| A link color is a text pair | docs/brand/test/build.test.mjs: a link color is a text pair | covered | pass | 6 |
| The committed palette passes | docs/brand/test/build.test.mjs: the committed palette passes | covered | pass | 6 |
| A missing token stops the script | docs/brand/test/build.test.mjs: a missing token stops the script | covered | pass | 6 |
| The check takes its folders | docs/brand/test/check.test.mjs: the check takes its folders | covered | pass | 6 |
| Font rendering at the tolerance passes | docs/brand/test/check.test.mjs: font rendering at the tolerance passes | covered | pass | 6 |
| One pixel past the tolerance fails | docs/brand/test/check.test.mjs: one pixel past the tolerance fails | covered | pass | 6 |
| One channel past the tolerance fails | docs/brand/test/check.test.mjs: one channel past the tolerance fails | covered | pass | 6 |
| A grid image one step off fails | docs/brand/test/check.test.mjs: a grid image one step off fails | covered | pass | 6 |
| A stale export fails the check | docs/brand/test/check.test.mjs: a stale export fails the check | covered | pass | 7 |
| A missing export fails the check | docs/brand/test/check.test.mjs: a missing export fails the check | covered | pass | 7 |
| CI runs the check | none (review alone, task 3.3) | missing | not-run | 7 |
| A stray color fails the check | docs/brand/test/check.test.mjs: a stray color fails the check | covered | pass | 7 |
| Another color form fails the check | docs/brand/test/check.test.mjs: another color form fails the check | covered | pass | 7 |
| A palette color in upper case passes | docs/brand/test/check.test.mjs: a palette color in upper case passes | covered | pass | 7 |
| A shape with no fill fails the check | docs/brand/test/check.test.mjs: a shape with no fill fails the check | covered | pass | 7 |
| The head of a page links the icons | docs/brand/test/site.test.mjs: the head of a page links the icons | covered | pass | 6 |
| The manifest names the app icons | docs/brand/test/site.test.mjs: the manifest names the app icons | covered | pass | 6 |
| A page names the social image | docs/brand/test/site.test.mjs: a page names the social image | covered | pass | 6 |
| The header shows the logo | docs/brand/test/site.test.mjs: the header shows the logo | covered | pass | 6 |
| The home page shows the hero | docs/brand/test/site.test.mjs: the home page shows the hero | covered | pass | 6 |
| The stock icon is gone | docs/brand/test/site.test.mjs: the stock icon is gone | covered | pass | 6 |
| The decision page is built | docs/brand/test/site.test.mjs: the decision page is built | covered | pass | 6 |
| The rubric table has each row | .agents/skills/brand-compliance/test_rubric.py: Rows.test_the_rubric_table_has_each_row | covered | pass | 6 |
| The skill is listed | none (review alone, task 6.2) | missing | not-run | 7 |
| All mechanical rows pass | .agents/skills/brand-compliance/test_rubric.py: Rows.test_all_mechanical_rows_pass | covered | pass | 6 |
| A failed row sets the exit status | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_failed_row_sets_the_exit_status | covered | pass | 6 |
| A stray color fails only its row | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_stray_color_fails_only_its_row | covered | pass | 6 |
| A rubric table with no known row stops the script | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_rubric_table_with_no_known_row_stops_the_script | covered | pass | 6 |
| A wrong spelling fails the row | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_wrong_spelling_fails_the_row | covered | pass | 7 |
| A code span does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_code_span_does_not_count | covered | pass | 7 |
| A code block does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_code_block_does_not_count | covered | pass | 7 |
| Each separator form fails | .agents/skills/brand-compliance/test_rubric.py: Name.test_each_separator_form_fails | covered | pass | 7 |
| A link target does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_link_target_does_not_count | covered | pass | 7 |
| An import line of an MDX page does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_an_import_line_of_an_mdx_page_does_not_count | covered | pass | 7 |

### Not run

- CI runs the check: No test reads the docs:check task of mise.toml. Task 3.3 gives the scenario to review; mise.toml line 101 runs pnpm brand:check.
- The skill is listed: No test reads AGENTS.md. Task 6.2 gives the scenario to review; AGENTS.md line 20 lists brand-compliance under Project skills.

## Verification runs

- exit 0: `openspec validate brand-identity --strict`
- exit 0: `pnpm --dir docs install --frozen-lockfile`
- exit 0: `mise run docs:check`
- exit 0: `pnpm --dir docs brand:test`
- exit 0: `uv run --with markdown-it-py python -m unittest discover .agents/skills/brand-compliance`
- exit 0: `uv run --script .agents/skills/brand-compliance/rubric.py`
- exit 0: `cd docs && node --test --test-name-pattern='^the sources are in one folder$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the script takes its folders$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a bad grid stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a missing token stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair below AA stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair at exactly 4.5:1 passes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair just below 4.5:1 stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a link color is a text pair$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^text on inline code is a text pair$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the text of an aside is a text pair$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the committed palette passes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^each PNG has its size$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the ICO holds two sizes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no mu at 16 px$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the mu at 32 px$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^each pixel has a palette color$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the favicon has both color sets$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no transparent pixel in the master$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no text element in the wordmark$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a fresh run writes each export$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a second run changes nothing$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the check takes its folders$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a stale export fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a missing export fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^font rendering at the tolerance passes$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^one pixel past the tolerance fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^one channel past the tolerance fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a grid image one step off fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a stray color fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^another color form fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a var() fallback color fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a palette color in upper case passes$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a shape with no fill fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the colors half ignores a stale export$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the head of a page links the icons$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the manifest names the app icons$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a page names the social image$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the header shows the logo$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the home page shows the hero$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the decision page is built$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the stock icon is gone$' brand/test/site.test.mjs`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_all_mechanical_rows_pass`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_a_failed_row_sets_the_exit_status`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_a_stray_color_fails_only_its_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_a_rubric_table_with_no_known_row_stops_the_script`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_the_rubric_table_has_each_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_the_script_changes_no_file`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_wrong_spelling_fails_the_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_code_span_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_code_block_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_each_separator_form_fails`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_name_split_by_a_line_break_fails`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_link_target_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_an_import_line_of_an_mdx_page_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_prose_in_an_mdx_page_counts`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py RealTree.test_the_real_check_passes_and_changes_nothing`

## Dropped

None.

## Lens notes

- verify: R-46 is gone: strayColors now removes only the var( and the property name (check.mjs line 92), so a fallback color is read, and the test 'a var() fallback color fails the check' fails with the old code.
- verify: R-47 is gone: prose_lines joins a paragraph across softbreaks (rubric.py lines 77-89) and NAME allows a newline separator (line 38); autolink text becomes a NUL. The tests 'a name split by a line break fails' and the autolink case of 'a link target does not count' cover both.
- verify: R-48 is gone: the tolerance tests shift pixels of a fresh build made on the same machine (check.test.mjs freshExports, line 21), so no committed-vs-fresh difference adds to the count.
- verify: R-49 is gone for its own input (var fallback). The grade of 'Only palette colors in the brand files' stays PARTIAL for the new input of ver-1.
- verify: 'A stale export fails the check' and 'Brand-compliance skill' stay PARTIAL by the grade rule for their review-only scenarios, which the operator accepted as R-44 and R-50. ver-4 is new evidence against the premise of R-50 that the code holds.
- verify: D11 names the pattern mu[-_ ]?portal and the reading of text tokens; the code uses mu[-_ \\n]?portal on a joined paragraph. The newline stands for the space that a softbreak renders, so the behavior matches the decision; design.md could record it.
- verify: ver-2 rests on Astro's default markdown.gfm of true; docs/node_modules is not installed in this worktree, so the dependency file was not read.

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
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Scenario: The script takes its folders"],"it reads only the source folder and writes only into the output folder"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  | severity? should-fix 0.69 | The script reads the two font files from a fixed folder beside build.mjs, not from the --src folder. With --src and --out set to copies, it still reads docs/brand/fonts/ of the checkout, so it does not read only the source folder. The fonts are sources by the requirement Brand sources. |
| R-23 | 3 | 4 | blocker | in-change | false-test | ["path","docs/brand/test/build.test.mjs",204] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  | severity? should-fix 0.69 | The test 'a fresh run writes each export' compares the written files with EXPORTS of build.mjs, the list of the code under test. If one export, such as brand.css or site.webmanifest, leaves both EXPORTS and buildAll, the test still passes, though the scenario names each of the 14 files. |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Requirement: The palette holds every Starlight color token"],"IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The check of the palette knows only the gray and accent colors. Starlight also reads the hue colors orange, green, blue, purple and red, each with -low and -high, in both modes, for asides and badges. The committed palette has none of them, and the script exits 0 and writes every file. |
| R-25 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/brand/spec.md","Requirement: The palette passes WCAG 2 AA"],"The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode."] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  | severity? should-fix 0.80 | PAIRS misses text pairs that Starlight draws: body text on the inline code background (gray-2 on gray-5 in dark, gray-2 on gray-6 in light), and the text of asides on their -low backgrounds. A dark palette with gray-5 #8a8a8a puts gray-2 #ddd2c0 on it near 2.3:1, and the script exits 0. The committed palette passes the code pair today. |
| R-26 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Integration"],"- [ ] 7.1 Run the whole check, and run the rubric script on the branch."] | accepted | ticket: none; reason: The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  | operator override | severity? should-fix 0.62 | Task 7.1 is not done. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Integration"],"- [ ] 7.2 Show the owner the built site in light and dark mode."] | accepted | ticket: none; reason: The apply rules run task group 7 after this review; tasks 7.1 and 7.2 close before the pull request. |  | operator override |  | Task 7.2 is not done. |
| R-28 | 3 | 4 | blocker | in-change | false-test | ["path",".agents/skills/brand-compliance/test_rubric.py",124] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The code-span test passes even if code spans are read as prose. MU_PORTAL_HOME never matches the name pattern: the trailing \\b fails between PORTAL and the underscore, so the pattern, not the code-span filter of prose_lines, gives the pass. |
| R-29 | 3 | 4 | should-fix | in-change | false-test | ["path","docs/brand/test/build.test.mjs",36] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The test 'the script takes its folders' asserts what the output folder holds and that the source copy is unchanged, but not that nothing is written elsewhere. A script that also writes into the committed folders passes it. |
| R-30 | 3 | 4 | should-fix | in-change | false-test | ["path",".agents/skills/brand-compliance/test_rubric.py",115] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | The scenario A wrong spelling fails the row says the script exits with status 1, but name_row discards the exit code, so no test fails if a failed name row stops setting the exit status. |
| R-31 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The rubric table has each row"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'The rubric table has each row' has no verification run |
| R-32 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"All mechanical rows pass"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'All mechanical rows pass' has no verification run |
| R-33 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed row sets the exit status"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A failed row sets the exit status' has no verification run |
| R-34 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A stray color fails only its row"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A stray color fails only its row' has no verification run |
| R-35 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rubric table with no known row stops the script"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A rubric table with no known row stops the script' has no verification run |
| R-36 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A code block does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A code block does not count' has no verification run |
| R-37 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Each separator form fails"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'Each separator form fails' has no verification run |
| R-38 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A link target does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A link target does not count' has no verification run |
| R-39 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"An import line of an MDX page does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'An import line of an MDX page does not count' has no verification run |
| R-40 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Brand sources"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'Brand sources' is PARTIAL: All five sources are in docs/brand/, and every build test reads the grids, the palette and the fonts. No test fails when OFL.txt, the license the scenario names, is missing. |
| R-41 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One script exports every file"] | resolved | resolved in round 5 from fixed f17f6f4318254ca5110caa327e1608c79c439ad1 | 4 |  |  | the requirement 'One script exports every file' is PARTIAL: The scenario says 'it reads only the source folder', but with --src set to a copy the script reads docs/brand/fonts/ of the checkout (ver-1). The fresh-run test takes its expected list from EXPORTS of the code (ver-2), and the folders test does not check that the committed folders get no write (ver-3). A second run changes nothing holds and is tested. |
| R-42 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The palette passes WCAG 2 AA"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'The palette passes WCAG 2 AA' is PARTIAL: 'The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode.' PAIRS leaves out body text on the inline code background and the aside pairs. A dark palette with gray-5 #8a8a8a gives gray-2 on it near 2.3:1, and the script exits 0 (ver-5). The six pairs it checks, the limit and the five scenarios hold and are tested. |
| R-43 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The palette holds every Starlight color token"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'The palette holds every Starlight color token' is PARTIAL: 'IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file'. The committed palette lacks orange, blue, green, purple and red with their -low and -high forms, which Starlight reads in both modes, and the script exits 0 (ver-4). The gray-7 scenario holds and is tested. |
| R-44 | 3 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stale export fails the check"] | accepted | ticket: none; reason: The project configuration gives the scenario CI runs the check to review alone, and task 3.3 says so; mise.toml line 101 runs brand:check. |  | operator override |  | the requirement 'A stale export fails the check' is PARTIAL: The code meets the whole sentence: the check names stale and missing files, and docs:check runs brand:check (mise.toml line 101). The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review. The operator decides whether review is enough or a test reads mise.toml. |
| R-45 | 3 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Spelling of the name"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'Spelling of the name' is PARTIAL: The code holds, but two scenarios lack a test that fails without their behavior: the only code-span test is masked by the word boundary of the name pattern (ver-1), and the wrong-spelling test does not assert exit status 1 (ver-2). |
| R-46 | 6 | 7 | blocker | in-change | unmet-requirement | ["path","docs/brand/check.mjs",91] | resolved | resolved in round 7 from fixed 269c486270dc0fcde707e680f26d5f243505e3e9 | 6 |  | severity? should-fix 0.63 | strayColors removes each var(...) whole, with its fallback, before it scans for colors. So `--x: var(--y, #ff0000);` in brand.css, or fill="var(--frame, red)" in an exported SVG, passes the colors check, though the file holds a color outside the palette. |
| R-47 | 6 | 7 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/rubric.py",77] | resolved | resolved in round 7 from fixed 269c486270dc0fcde707e680f26d5f243505e3e9 | 6 |  | severity? should-fix 0.70 | ver-2.2: The name pattern runs on each text child of an inline token alone. markdown-it splits a paragraph at a line break into text, softbreak, text. So prose that wraps the 'mu portal' form at its space, 'Mu' at the end of a line and 'Portal is a client.' on the next line, gives two texts that the pattern does not match, and the name row passes.; ver-2.3: markdown-it writes an autolink such as <https://example.com/Mu-Portal/> as link_open, a text token whose content is the URL, and link_close. prose_lines keeps that text token, so the URL matches the pattern and the name row fails, though the page only links to a URL that holds Mu-Portal. |
| R-48 | 6 | 7 | should-fix | in-change | false-test | ["path","docs/brand/test/check.test.mjs",78] | resolved | resolved in round 7 from fixed 269c486270dc0fcde707e680f26d5f243505e3e9 | 6 |  |  | The tolerance tests shift exactly 8192 pixels of the committed social.png and compare it with a fresh render. If the committed file already differs from the fresh render in any pixel, as D8 expects between macOS and the Linux of CI, the test 'font rendering at the tolerance passes' counts 8192 plus those pixels and fails with correct code. The test 'one pixel past the tolerance fails' matches the exact count 8193 and fails too. docs:check runs these tests on ubuntu-latest, and the committed file came from a run on macOS. |
| R-49 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Only palette colors in the brand files"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. | 6 | operator override |  | the requirement 'Only palette colors in the brand files' is PARTIAL: 'IF a file holds another color in any CSS form, THEN the check SHALL name the file and the color and SHALL fail.' The input brand.css with `--x: var(--y, #ff0000);` passes, because the check drops the whole var() with its fallback (ver-1). The six-digit hex rule, the other color forms, the case rule and the fill rule hold, and the four scenarios are tested. |
| R-50 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Brand-compliance skill"] | accepted | ticket: none; reason: The scenario The skill is listed is checked by review: AGENTS.md lists the skill and the link resolves, and the project keeps such a listing to review. |  | operator override |  | the requirement 'Brand-compliance skill' is PARTIAL: The code holds: the skill is in .agents/skills/brand-compliance/, .claude/skills/brand-compliance resolves to it, AGENTS.md lists it, and a test shows that the script changes no file. The scenario 'The skill is listed' has no test that fails if AGENTS.md drops the line. Task 6.2 assigns it to review alone, as task 3.3 does for 'CI runs the check' (R-44, accepted). The operator decides whether review is enough. |
| R-51 | 7 | 7 | blocker | in-change | unmet-requirement | ["path","docs/brand/check.mjs",80] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. |  | operator override | severity? should-fix 0.76 | The color check reads only attributes in double quotes. An exported SVG with <rect fill="#<palette>" stroke='red'/> or <rect style='fill:red'/> holds red and the check passes: no value is read, and the shape counts as filled. |
| R-52 | 7 | 7 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/rubric.py",71] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. |  | operator override | scope? beyond-scope 0.85; severity? should-fix 0.87 | The name row parses with the commonmark preset, which does not linkify. A bare URL such as https://example.com/Mu-Portal/ stays a text token and fails the row, though the site's Astro Markdown (GFM on by default) renders it as a link to that URL. |
| R-53 | 7 | 7 | blocker | in-change | wrong-behaviour | ["path",".agents/skills/brand-compliance/rubric.py",86] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. |  | operator override | scope? beyond-scope 0.60; severity? should-fix 0.79 | Line numbers count only softbreak and hardbreak tokens. A code span or inline HTML that spans a line break adds no newline, so with 'Run `mu' then 'start` and Mu-Portal.' the script names line 1, but the name is on line 2. |
| R-54 | 7 | 7 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/SKILL.md",28] | fixed | 6365af68ba140c1316124292d8c86c522d605d58 | 7 |  |  | Step 3 of SKILL.md tells the agent to change a source and run brand:build on a failed exports or colors row. An agent that follows the skill then writes files, though the skill must change no file, and line 8 of the same file says so. |

## Reviewed files

| path | content |
|---|---|
| .agents/skills/brand-compliance/SKILL.md | bb632c831fac14438d6ed1b0dcf8a6d081c2f50e |
| .agents/skills/brand-compliance/rubric.py | f218e6ea39e3aef337ef6ae6858b95bcb3c8610e |
| .agents/skills/brand-compliance/test_rubric.py | e37a3344ee32e4eeb48887b3e86f36d21283379a |
| .claude/skills/brand-compliance | db97cfe0f18b147559702ffab6c4665af642de58 |
| AGENTS.md | 4d533e8e2f8c5c6e448d0b40453b7170dcbb8a3b |
| docs/astro.config.mjs | 22e30890338394d5be1c7a9d0919c32b49564fca |
| docs/brand/build.mjs | b0604e0accc6256bc5a32247950917385e3362ed |
| docs/brand/check.mjs | fb9f9dee8c159358e8d0013b4a7741bf54cac191 |
| docs/brand/masters/app-icon-1024.png | 21fe0e189044ef2e80ba8e2b3f57023f114b5062 |
| docs/brand/masters/mark.svg | 5e0e74169c940dc89e0fe2586829de6e69458afb |
| docs/brand/masters/social.png | 2e44d4dc8a0c6776f5cea2f9ea32ba01426463fd |
| docs/brand/masters/social.svg | 8bc19534626d1a03b48dd214c3f3afe3f8470057 |
| docs/brand/masters/wordmark.svg | 42ba4c2a5356a573e1104fad9ea1c327700ccb15 |
| docs/brand/src/door.txt | 41de4de06d176084c726fb5f90dd6da21bc57881 |
| docs/brand/src/fonts/JetBrainsMono-ExtraBold.ttf | 435d7a726594da71e23b360e4c040d918b5943b6 |
| docs/brand/src/fonts/JetBrainsMono-Regular.ttf | dff66cc50702c75abd025dcf49f62a4dcc2d72de |
| docs/brand/src/fonts/OFL.txt | 8bee4148c1d54dbf5dae6d6c117fc80414266abb |
| docs/brand/src/hero.png | 344eff2882e56630871437e33974316cdcacf199 |
| docs/brand/src/mu.txt | b7ba5f6b478203c1cb23164a7ae7d6122aa98666 |
| docs/brand/src/palette.json | c42bb57e6d01de5c59716a49075395a1310cc7f8 |
| docs/brand/test/build.test.mjs | a4ff07fc1601221db217ab3826def48a783cfa55 |
| docs/brand/test/check.test.mjs | aa288fc8a800f1aa68c8c88aa375e302593e9844 |
| docs/brand/test/helpers.mjs | cd29315d3761ed12471cd828475075665026d3f0 |
| docs/brand/test/site.test.mjs | 9737ce548eb66a7d1bef97ebd9df5128a0284daa |
| docs/package.json | 6207e30c0a1795d8c8e8829938f2a27fb19d463c |
| docs/pnpm-lock.yaml | 2d5f6f931f8912f2a34c58210b004857ec7455b8 |
| docs/public/apple-touch-icon.png | 78b825111cee06358e220fbff794e40c7b9b855c |
| docs/public/favicon.ico | 54e1b7e42ad1bf5619f719bd4bbf18db215e5879 |
| docs/public/favicon.svg | 25470a6a0395e3dd4780e868e415a328dedb2370 |
| docs/public/icon-192.png | a71e7550584357e07d717e8470d57836889587f2 |
| docs/public/icon-512.png | b4ea49072aaed8f807335af3e2d3703f10f3d30a |
| docs/public/site.webmanifest | 880a81109cd9b85c5fafcbcb88f38934de3e84f3 |
| docs/public/social.png | 2e44d4dc8a0c6776f5cea2f9ea32ba01426463fd |
| docs/src/assets/brand/hero.png | 344eff2882e56630871437e33974316cdcacf199 |
| docs/src/assets/brand/logo-dark.svg | d0f6799599f3c57c20bb8cda9a9f559eec7ac83e |
| docs/src/assets/brand/logo-light.svg | 0e590114a263dab8f88543c9349388aeac640daf |
| docs/src/content/docs/contributing/brand.md | 56b05e2cb6b24808089082c6d52f6f3b293e4391 |
| docs/src/content/docs/decisions/brand.md | dcedda0af8d8a94ff4717f3ee917ca1fdd033dcc |
| docs/src/content/docs/index.md | 56b3722e8d6010373a02c316bb8465ae4c29009f |
| docs/src/styles/brand.css | c38dc22dc0fca796dd4f8bdd2214c080781daa07 |
| mise.toml | 05f6ba178128c1dc51a37c5b26c03bdf41102e91 |
| openspec/changes/brand-identity/.openspec.yaml | a401571e1cb5f1b777a7ff0880fef2fea87af89b |
| openspec/changes/brand-identity/clarify.md | f1f4a90a999c276f726a1d86291664037242ba29 |
| openspec/changes/brand-identity/design.md | a4367622f700437d41df4db2ee62c48275747630 |
| openspec/changes/brand-identity/proposal.md | 152acde3402057dd7da2e35e7ce8c32f353c5da9 |
| openspec/changes/brand-identity/specs/brand/spec.md | 1ac0b4beeb09a354adceff6be1df04295f344266 |
| openspec/changes/brand-identity/tasks.md | sha256:6a403aa6d728010dd28fec67a829932f32d1dede3336593529f282419f130094 |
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
