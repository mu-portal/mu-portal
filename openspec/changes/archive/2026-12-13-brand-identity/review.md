---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-13T21:35:37+00:00
head: 9973e1ba5a79c3cb77305227515852ecc3915f44
round: 10
next_id: 99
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
| R-97 | verify | blocker | in-change | The R-58 fix keeps only the first line of a front matter value. A wrapped YAML value, such as 'description: A client named' with '  Mu-Portal for games.' on the next line, or a folded 'description: >' block, has its continuation lines blanked, because they do not match FRONT_PROSE. The name row then passes, though the description is prose that spells the name wrongly. Before the fix, the whole front matter was read, so this is a regression of the fix. | .agents/skills/brand-compliance/rubric.py:76 — "values = [(m.group(1).strip().strip("'\\"") if (m := FRONT_PROSE.match(ln)) else "") for ln in lines[1:end]]" | In front_matter_prose, keep each indented continuation line that follows a prose key (a plain multi-line scalar or a '>' or '\|' block) on its own line, and blank it only under a non-prose key. Add a test with a wrapped description that holds Mu-Portal on its second line. |  |  | wrong-behaviour |
| R-98 | verify | blocker | in-change | FRONT_PROSE reads only the keys title, description, tagline, text, alt and label, and blanks every other front matter line. Starlight renders the value of banner.content as text on the page, so 'banner:' with '  content: Mu-Portal is new.' is prose that the name row never reads, and the row passes. | .agents/skills/brand-compliance/rubric.py:42 — "FRONT_PROSE = re.compile(r"^\\s*(?:-\\s+)?(?:title\|description\|tagline\|text\|alt\|label)\\s*:\\s*(.*)$")" | Invert the rule: read every front matter value as prose except the keys that hold a link, a path or a setting (such as link, href, file, src, template, slug), or add each Starlight key that renders text, such as content, to FRONT_PROSE. Add a test for banner.content. |  | scope? beyond-scope 0.64; severity? should-fix 0.76 | wrong-behaviour |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-44 | verify | blocker | the requirement 'A stale export fails the check' is PARTIAL: The code meets the whole sentence, and the stale and missing scenarios are tested. The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review alone, and the operator accepted that as R-44. Only that accepted gap keeps the grade below MET. | review > requirement — "A stale export fails the check" |
| R-49 | verify | blocker | the requirement 'Only palette colors in the brand files' is PARTIAL: R-57 and the var() fallback of R-49 are fixed and tested, and the four scenarios are covered. The sentence 'IF a file holds another color in any CSS form, THEN the check SHALL name the file and the color and SHALL fail' still breaks on one input: an exported SVG with <rect fill="#<palette>" stroke='red'/> passes, because check.mjs line 80 reads only double-quoted attributes. That is R-51, which the operator deferred; no other gap remains. | review > requirement — "Only palette colors in the brand files" |
| R-50 | verify | blocker | the requirement 'Brand-compliance skill' is PARTIAL: The code holds: the skill is in .agents/skills/brand-compliance/, .claude/skills/brand-compliance resolves to it, AGENTS.md lists it, and two tests show that the script changes no file. The scenario 'The skill is listed' has no test that fails if AGENTS.md drops the line; task 6.2 assigns it to review alone, and the operator accepted that as R-50. Only that accepted gap keeps the grade below MET. | review > requirement — "Brand-compliance skill" |
| R-45 | verify | blocker | the requirement 'Spelling of the name' is PARTIAL: 'It SHALL report each place where prose spells the name in another way than `mu-portal`.' The R-58 fix blanks each front matter line that does not start with a listed key, so a description wrapped onto a second line that holds Mu-Portal passes (ver-1), and so does banner.content: Mu-Portal is new. (ver-2). The six scenarios hold and are tested. The deferred rows R-52 and R-53 and the accepted row R-55 still hold at head. | review > requirement — "Spelling of the name" |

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
| R-55 | blocker | accepted | Edge case of the name check in .mdx pages that no committed page triggers. The owner chose to log it in issue 493 and to open the pull request. |  |
| R-97 | blocker | deferred | The hand-written prose extractor cannot meet the open claim of the name requirement. The owner chose to replace the name check with Vale and the color regexes with an SVG and CSS parser in a follow-up change, and to archive now. | https://github.com/seanb4t/mu-portal/issues/526 |
| R-98 | blocker | deferred | The hand-written prose extractor cannot meet the open claim of the name requirement. The owner chose to replace the name check with Vale and the color regexes with an SVG and CSS parser in a follow-up change, and to archive now. | https://github.com/seanb4t/mu-portal/issues/526 |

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
| 8 | implementation | retry | 92146984c7711fa4430488c6629ee52dc23ac693 | 0832ec657fb346ea916da4eb146f2c4540b8828bba01ffe5917e84ac38d93f95 | 3e44c5c8fd1f | changes-requested | 1 | 4 | 0 | 1 | escalated: the operator picks spec, code or test |
| 9 | implementation | pass | 6706c5433f15a9a2c5115cef9e9f515bf1924c83 | 4509951112b4ce55bca2781b1a499914e58b953715dde04de577f0111f6f0bba | dcbb501770cb | changes-requested | 5 | 5 | 0 | 0 | the fix commit 4a608a71 of PR 498 landed after round 8 and changed the delta spec and the code |
| 10 | implementation | retry | 9973e1ba5a79c3cb77305227515852ecc3915f44 | 35a8ff3da70c248571e1abfb8cde657bbc7479d9705ac0df2cb17e3783f9bbb3 | dcbb501770cb | changes-requested | 2 | 4 | 0 | 5 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Brand sources | MET | docs/brand/src/fonts/OFL.txt:9 — "SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007"; docs/brand/build.mjs:140 — "const door = readGrid(await readFile(path.join(src, 'door.txt'), 'utf8'), 'door.txt', 16, 16, 'ols.');"; docs/brand/test/build.test.mjs:51 — "for (const f of ['door.txt', 'hero.png', 'mu.txt', 'palette.json', 'fonts/JetBrainsMono-ExtraBold.ttf', 'fonts/JetBrains" |  | 9 |
| One script exports every file | MET | docs/brand/build.mjs:349 — "out.set('src/assets/brand/hero.png', await readFile(path.join(src, 'hero.png')));"; docs/brand/build.mjs:274 — "const b = await readFile(path.join(src, 'fonts', f));"; docs/brand/test/build.test.mjs:76 — "assert.notDeepEqual(await hero(out), await hero(DOCS));"; docs/brand/test/build.test.mjs:254 — "assert.deepEqual(await listFiles(out), SPEC_EXPORTS);"; docs/brand/test/build.test.mjs:262 — "assert.deepEqual(await snapshot(out), first);" |  | 10 |
| Sizes of the exported images | MET | docs/brand/build.mjs:302 — "out.set('public/apple-touch-icon.png', await drawMark(withMu, dark.mark, 10, 10, bg));"; docs/brand/build.mjs:299 — "out.set('public/favicon.ico', ico.encode([ico16, ico32]));"; docs/brand/test/build.test.mjs:168 — "assert.deepEqual([m.width, m.height], [w, h], rel);"; docs/brand/test/build.test.mjs:174 — "assert.deepEqual(entries.map((e) => [e.width, e.height, e.type]), [" |  | 9 |
| The mu shows only from 32 px | MET | docs/brand/build.mjs:298 — "const [ico16, ico32] = await Promise.all([drawMark(noMu, light.mark, 1, 0, null), drawMark(withMu, light.mark, 2, 0, nul"; docs/brand/test/build.test.mjs:184 — "if (ch === 'l') assert.equal(hexAt(img, c, r).hex, palette.light.mark.light, `cell ${r},${c}`);"; docs/brand/test/build.test.mjs:198 — "assert.equal(hexAt(img, c * 2 + dx, r * 2 + dy).hex, want, `cell ${r},${c}`);" |  | 9 |
| One grid cell is one pixel at 16 px | MET | docs/brand/build.mjs:181 — "for (let x = 0; x < cell; x++) px.set(color, ((margin + r * cell + y) * size + margin + c * cell + x) * 4);"; docs/brand/test/build.test.mjs:215 — "else assert.deepEqual(px, { hex: want[ch], alpha: 255 }, `pixel ${x},${y}`);" |  | 9 |
| The SVG favicon follows the color scheme | MET | docs/brand/build.mjs:293 — "`<style>:root{${vars(light.mark)}}@media (prefers-color-scheme: dark){:root{${vars(dark.mark)}}}</style>${markRects(noMu"; docs/brand/test/build.test.mjs:230 — "assert.ok(light >= 0 && light < media);"; docs/brand/test/build.test.mjs:231 — "assert.ok(svg.indexOf(vars(palette.dark.mark), media) > media);" |  | 10 |
| The wordmark needs no installed font | MET | docs/brand/build.mjs:253 — "svg: `<path fill="${colors.mu}" d="${pathOf('mu', x)}"/>${block}<path fill="${colors.word}" d="${pathOf('portal', x + 3 "; docs/brand/test/build.test.mjs:236 — "assert.doesNotMatch(svg, /<text/, rel);"; docs/brand/test/build.test.mjs:237 — "assert.doesNotMatch(svg, /font-family/, rel);" |  | 9 |
| The app-icon master is full bleed | MET | docs/brand/build.mjs:174 — "for (let i = 0; i < size * size; i++) px.set(bg, i * 4);"; docs/brand/build.mjs:305 — "out.set('brand/masters/app-icon-1024.png', await drawMark(withMu, dark.mark, 48, 128, bg));"; docs/brand/test/build.test.mjs:230 — "for (let i = 3; i < data.length; i += 4) assert.equal(data[i], 255);" |  | 9 |
| The palette passes WCAG 2 AA | MET | docs/brand/build.mjs:78 — "export const passesAA = (ratio) => ratio >= AA;"; docs/brand/build.mjs:133 — "if (!passesAA(r)) low.push(`${name} (${fg} on ${bg}) in ${mode}: ${r.toFixed(3)}:1, below ${AA}:1`);"; docs/brand/test/build.test.mjs:102 — "await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['gray-3'] = '#6c6151')), 'muted on bg', 'dark', '2.998"; docs/brand/test/build.test.mjs:117 — "await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['accent-high'] = '#6c6151')), 'link on bg', 'dark');"; docs/brand/test/build.test.mjs:106 — "assert.equal(passesAA(4.5), true);" |  | 9 |
| The palette holds every Starlight color token | MET | docs/brand/build.mjs:118 — "if (!m.tokens?.[t]) throw new BrandError(`palette.json: token ${t} is missing in ${mode}`);"; docs/brand/build.mjs:41 — "export const TOKENS = { dark: BASE_TOKENS, light: [...BASE_TOKENS, 'gray-7'] };"; docs/brand/test/build.test.mjs:97 — "await assertStops((src) => editPalette(src, (p) => delete p.light.tokens['gray-7']), 'gray-7', 'light');" |  | 9 |
| Exports stay equal to the sources | MET | docs/brand/check.mjs:36 — "if (differ > Math.floor(total * share)) return `${differ} of ${total} pixels differ, more than ${share * 100}%`;"; docs/brand/check.mjs:55 — "return fresh.equals(committed) ? null : 'bytes differ';"; docs/brand/test/check.test.mjs:105 — "assert.match(result.stderr, /public\\/social\\.png: 8193 of 819200 pixels differ/);"; docs/brand/test/check.test.mjs:61 — "assert.deepEqual([await snapshot(src), await snapshot(dir)], before);"; docs/brand/test/check.test.mjs:127 — "assert.match(result.stderr, /public\\/favicon\\.ico: image 1/);" |  | 9 |
| A stale export fails the check | PARTIAL | docs/brand/check.mjs:63 — "problems.push(`${rel}: missing`);"; docs/brand/check.mjs:67 — "if (why) problems.push(`${rel}: ${why}, run pnpm brand:build`);"; mise.toml:101 — "run = ["pnpm install --frozen-lockfile", "pnpm model:check", "pnpm brand:check", "pnpm build", "pnpm brand:test"]"; docs/brand/test/check.test.mjs:72 — "for (const rel of ['brand/masters/mark.svg', 'public/icon-192.png', 'public/favicon.svg']) assert.match(result.stderr, n"; docs/brand/test/check.test.mjs:90 — "assert.match(result.stderr, /public\\/icon-192\\.png: missing/);" | The code meets the whole sentence, and the stale and missing scenarios are tested. The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review alone, and the operator accepted that as R-44. Only that accepted gap keeps the grade below MET. | 10 |
| Only palette colors in the brand files | PARTIAL | docs/brand/check.mjs:84 — "for (const m of sheet.replace(/\\/\\*[\\s\\S]*?\\*\\//g, '').matchAll(/[\\w-]+\\s*:\\s*([^;{}]+)/gi)) values.push(m[1]);"; docs/brand/check.mjs:92 — "const value = raw.replace(/var\\(\\s*--[\\w-]+\\s*,?/g, ' ');"; docs/brand/check.mjs:80 — "for (const m of text.matchAll(/\\b(?:fill\|stroke\|stop-color\|flood-color\|lighting-color\|color)="([^"]*)"/g)) values.push(m"; docs/brand/test/check.test.mjs:147 — "css.replace(/--sl-color-gray-2: #[0-9a-f]{6};/, '--sl-color-gray-2: #ff0000;')"; docs/brand/test/check.test.mjs:156 — "assert.ok(result.stderr.includes(`brand/masters/mark.svg: ${value} is not a palette color`), result.stderr);" | R-57 and the var() fallback of R-49 are fixed and tested, and the four scenarios are covered. The sentence 'IF a file holds another color in any CSS form, THEN the check SHALL name the file and the color and SHALL fail' still breaks on one input: an exported SVG with <rect fill="#<palette>" stroke='red'/> passes, because check.mjs line 80 reads only double-quoted attributes. That is R-51, which the operator deferred; no other gap remains. | 10 |
| The site uses the brand | MET | docs/astro.config.mjs:21 — "{ tag: 'meta', attrs: { property: 'og:image', content: '/social.png' } },"; docs/astro.config.mjs:23 — "customCss: ['./src/styles/brand.css'],"; docs/src/content/docs/index.md:4 — "template: splash"; docs/brand/test/site.test.mjs:40 — "assert.match(h, /<link rel="(shortcut )?icon" href="\\/favicon\\.svg" type="image\\/svg\\+xml"\\/?>/, rel);"; docs/brand/test/site.test.mjs:93 — "assert.ok((await read('favicon.svg')).equals(brand));" |  | 9 |
| A decision page records the brand | MET | docs/src/content/docs/decisions/brand.md:29 — "## Consequences"; docs/brand/test/site.test.mjs:88 — "assert.deepEqual(headings.filter((h) => ['decision', 'reason', 'consequences'].includes(h)), ['decision', 'reason', 'con" |  | 9 |
| A Contributing page holds the rubric | MET | docs/src/content/docs/contributing/brand.md:66 — "\| `voice-client` \| judgment \| each changed notice and error text of `mu` follows the voice of the client \|"; .agents/skills/brand-compliance/test_rubric.py:111 — "self.assertEqual(rows, rubric.KNOWN)" |  | 9 |
| Brand-compliance skill | PARTIAL | AGENTS.md:20 — "- `brand-compliance`: check a branch against the brand rubric, for the brand files, the colors, the name and the voice."; .agents/skills/brand-compliance/SKILL.md:28 — "The skill runs neither, and it edits no file."; .agents/skills/brand-compliance/test_rubric.py:118 — "self.assertEqual(tree.snapshot(), before)"; .agents/skills/brand-compliance/test_rubric.py:217 — "self.assertEqual(status(), before)" | The code holds: the skill is in .agents/skills/brand-compliance/, .claude/skills/brand-compliance resolves to it, AGENTS.md lists it, and two tests show that the script changes no file. The scenario 'The skill is listed' has no test that fails if AGENTS.md drops the line; task 6.2 assigns it to review alone, and the operator accepted that as R-50. Only that accepted gap keeps the grade below MET. | 10 |
| The rubric script reports each mechanical row | MET | .agents/skills/brand-compliance/rubric.py:150 — "ok, details = run_check(root, "drift" if row == "exports" else "colors")"; .agents/skills/brand-compliance/rubric.py:158 — "return 1 if failed else 0"; .agents/skills/brand-compliance/test_rubric.py:93 — "self.assertEqual((row(out, "exports"), row(out, "colors")), ("fail", "pass"))"; .agents/skills/brand-compliance/test_rubric.py:106 — "self.assertEqual(code, 2)" |  | 9 |
| Spelling of the name | PARTIAL | .agents/skills/brand-compliance/rubric.py:76 — "values = [(m.group(1).strip().strip("'\\"") if (m := FRONT_PROSE.match(ln)) else "") for ln in lines[1:end]]"; .agents/skills/brand-compliance/rubric.py:98 — "elif child.type == "text" and not autolink:"; .agents/skills/brand-compliance/test_rubric.py:193 — "self.assertEqual(self.name_row("index.md", text)[0], "pass")"; .agents/skills/brand-compliance/test_rubric.py:198 — "self.assertIn("docs/src/content/docs/guides/a.md:3: 'Mu-Portal'", out)"; .agents/skills/brand-compliance/test_rubric.py:161 — "self.assertEqual(self.name_row("guides/a.md", "Run `Mu-Portal start` first.\\n")[0], "pass")" | 'It SHALL report each place where prose spells the name in another way than `mu-portal`.' The R-58 fix blanks each front matter line that does not start with a listed key, so a description wrapped onto a second line that holds Mu-Portal passes (ver-1), and so does banner.content: Mu-Portal is new. (ver-2). The six scenarios hold and are tested. The deferred rows R-52 and R-53 and the accepted row R-55 still hold at head. | 10 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The sources are in one folder | docs/brand/test/build.test.mjs: the sources are in one folder | covered | pass | 9 |
| A fresh run writes each export | docs/brand/test/build.test.mjs: a fresh run writes each export | covered | pass | 10 |
| The script takes its folders | docs/brand/test/build.test.mjs: the script takes its folders | covered | pass | 10 |
| A second run changes nothing | docs/brand/test/build.test.mjs: a second run changes nothing | covered | pass | 10 |
| Each PNG has its size | docs/brand/test/build.test.mjs: each PNG has its size | covered | pass | 9 |
| The ICO holds two sizes | docs/brand/test/build.test.mjs: the ICO holds two sizes | covered | pass | 9 |
| No mu at 16 px | docs/brand/test/build.test.mjs: no mu at 16 px | covered | pass | 9 |
| The mu at 32 px | docs/brand/test/build.test.mjs: the mu at 32 px | covered | pass | 9 |
| Each pixel has a palette color | docs/brand/test/build.test.mjs: each pixel has a palette color | covered | pass | 9 |
| The favicon has both color sets | docs/brand/test/build.test.mjs: the favicon has both color sets | covered | pass | 10 |
| No text element in the wordmark | docs/brand/test/build.test.mjs: no text element in the wordmark | covered | pass | 9 |
| No transparent pixel in the master | docs/brand/test/build.test.mjs: no transparent pixel in the master | covered | pass | 9 |
| A pair below AA stops the script | docs/brand/test/build.test.mjs: a pair below AA stops the script | covered | pass | 9 |
| A pair at exactly 4.5:1 passes | docs/brand/test/build.test.mjs: a pair at exactly 4.5:1 passes | covered | pass | 9 |
| A pair just below 4.5:1 stops the script | docs/brand/test/build.test.mjs: a pair just below 4.5:1 stops the script | covered | pass | 9 |
| A link color is a text pair | docs/brand/test/build.test.mjs: a link color is a text pair | covered | pass | 9 |
| The committed palette passes | docs/brand/test/build.test.mjs: the committed palette passes; a fresh run writes each export | covered | pass | 9 |
| A missing token stops the script | docs/brand/test/build.test.mjs: a missing token stops the script | covered | pass | 9 |
| The check takes its folders | docs/brand/test/check.test.mjs: the check takes its folders | covered | pass | 9 |
| Font rendering at the tolerance passes | docs/brand/test/check.test.mjs: font rendering at the tolerance passes | covered | pass | 9 |
| One pixel past the tolerance fails | docs/brand/test/check.test.mjs: one pixel past the tolerance fails | covered | pass | 9 |
| One channel past the tolerance fails | docs/brand/test/check.test.mjs: one channel past the tolerance fails | covered | pass | 9 |
| A grid image one step off fails | docs/brand/test/check.test.mjs: a grid image one step off fails | covered | pass | 9 |
| A stale export fails the check | docs/brand/test/check.test.mjs: a stale export fails the check | covered | pass | 10 |
| A missing export fails the check | docs/brand/test/check.test.mjs: a missing export fails the check | covered | pass | 10 |
| CI runs the check |  | missing | not-run | 10 |
| A stray color fails the check | docs/brand/test/check.test.mjs: a stray color fails the check; a stray color in a gray token fails the check | covered | pass | 10 |
| Another color form fails the check | docs/brand/test/check.test.mjs: another color form fails the check | covered | pass | 10 |
| A palette color in upper case passes | docs/brand/test/check.test.mjs: a palette color in upper case passes | covered | pass | 10 |
| A shape with no fill fails the check | docs/brand/test/check.test.mjs: a shape with no fill fails the check | covered | pass | 10 |
| The head of a page links the icons | docs/brand/test/site.test.mjs: the head of a page links the icons | covered | pass | 9 |
| The manifest names the app icons | docs/brand/test/site.test.mjs: the manifest names the app icons | covered | pass | 9 |
| A page names the social image | docs/brand/test/site.test.mjs: a page names the social image | covered | pass | 9 |
| The header shows the logo | docs/brand/test/site.test.mjs: the header shows the logo | covered | pass | 9 |
| The home page shows the hero | docs/brand/test/site.test.mjs: the home page shows the hero | covered | pass | 9 |
| The stock icon is gone | docs/brand/test/site.test.mjs: the stock icon is gone | covered | pass | 9 |
| The decision page is built | docs/brand/test/site.test.mjs: the decision page is built | covered | pass | 9 |
| The rubric table has each row | .agents/skills/brand-compliance/test_rubric.py: Rows.test_the_rubric_table_has_each_row | covered | pass | 9 |
| The skill is listed |  | missing | not-run | 10 |
| All mechanical rows pass | .agents/skills/brand-compliance/test_rubric.py: Rows.test_all_mechanical_rows_pass, RealTree.test_the_real_check_passes_and_changes_nothing | covered | pass | 9 |
| A failed row sets the exit status | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_failed_row_sets_the_exit_status | covered | pass | 9 |
| A stray color fails only its row | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_stray_color_fails_only_its_row | covered | pass | 9 |
| A rubric table with no known row stops the script | .agents/skills/brand-compliance/test_rubric.py: Rows.test_a_rubric_table_with_no_known_row_stops_the_script | covered | pass | 9 |
| A wrong spelling fails the row | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_wrong_spelling_fails_the_row | covered | pass | 10 |
| A code span does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_code_span_does_not_count | covered | pass | 10 |
| A code block does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_code_block_does_not_count | covered | pass | 10 |
| Each separator form fails | .agents/skills/brand-compliance/test_rubric.py: Name.test_each_separator_form_fails | covered | pass | 10 |
| A link target does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_a_link_target_does_not_count; Name.test_a_link_target_in_the_front_matter_does_not_count | covered | pass | 10 |
| An import line of an MDX page does not count | .agents/skills/brand-compliance/test_rubric.py: Name.test_an_import_line_of_an_mdx_page_does_not_count | covered | pass | 10 |

### Not run

- CI runs the check: No test reads the docs:check task of mise.toml. Task 3.3 assigns the scenario to review alone (R-44, accepted).
- The skill is listed: No test reads AGENTS.md. Task 6.2 assigns the scenario to review alone (R-50, accepted). AGENTS.md line 20 lists the skill.

## Verification runs

- exit 0: `pnpm --dir docs install --frozen-lockfile`
- exit 0: `openspec validate brand-identity --strict`
- exit 0: `mise run docs:check`
- exit 0: `pnpm --dir docs brand:test`
- exit 0: `uv run --with markdown-it-py python -m unittest discover .agents/skills/brand-compliance`
- exit 0: `uv run --script .agents/skills/brand-compliance/rubric.py`
- exit 0: `cd docs && node --test --test-name-pattern='^the sources are in one folder$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a fresh run writes each export$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the script takes its folders$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a second run changes nothing$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^each PNG has its size$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the ICO holds two sizes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no mu at 16 px$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the mu at 32 px$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^each pixel has a palette color$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the favicon has both color sets$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no text element in the wordmark$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^no transparent pixel in the master$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair below AA stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair at exactly 4.5:1 passes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a pair just below 4.5:1 stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a link color is a text pair$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the committed palette passes$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a missing token stops the script$' brand/test/build.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the check takes its folders$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^font rendering at the tolerance passes$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^one pixel past the tolerance fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^one channel past the tolerance fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a grid image one step off fails$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a stale export fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a missing export fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a stray color fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^another color form fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a palette color in upper case passes$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a shape with no fill fails the check$' brand/test/check.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the head of a page links the icons$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the manifest names the app icons$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^a page names the social image$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the header shows the logo$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the home page shows the hero$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the stock icon is gone$' brand/test/site.test.mjs`
- exit 0: `cd docs && node --test --test-name-pattern='^the decision page is built$' brand/test/site.test.mjs`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_the_rubric_table_has_each_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_all_mechanical_rows_pass`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py RealTree.test_the_real_check_passes_and_changes_nothing`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_a_failed_row_sets_the_exit_status`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_a_stray_color_fails_only_its_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Rows.test_a_rubric_table_with_no_known_row_stops_the_script`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_wrong_spelling_fails_the_row`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_code_span_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_code_block_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_each_separator_form_fails`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_link_target_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_an_import_line_of_an_mdx_page_does_not_count`
- exit 0: `cd docs && node --test --test-name-pattern='^a stray color in a gray token fails the check$' brand/test/check.test.mjs`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_link_target_in_the_front_matter_does_not_count`
- exit 0: `cd .agents/skills/brand-compliance && uv run -q --with markdown-it-py python test_rubric.py Name.test_a_title_in_the_front_matter_counts`

## Dropped

None.

## Lens notes

- verify: R-56 is gone: the folders test puts icon-192.png in place of hero.png in the source copy, and asserts that the exported hero equals the copy and differs from the committed one (build.test.mjs lines 64 to 76). build.mjs line 349 reads hero.png from --src.
- verify: R-57 is gone: the declaration pattern of check.mjs line 84 takes digits in the property name, and the test 'a stray color in a gray token fails the check' (check.test.mjs line 146) fails without it.
- verify: R-58 is gone for link targets: front_matter_prose blanks the link key, and the test 'a link target in the front matter does not count' fails without it. ver-1 and ver-2 are new defects of the same fix.
- verify: R-59 and R-96 are gone: the favicon test asserts light >= 0 and light < media (build.test.mjs line 230), so a favicon with no light values fails it.
- verify: The test 'a stale export fails the check' names three of the exports that differ, not each one. The code iterates every entry of EXPORTS, so the scenario holds.
- verify: SKILL.md line 16 tells the agent to run pnpm install when docs/node_modules/ is missing. That writes into an ignored folder; it does not change a file of the repository.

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
| R-31 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The rubric table has each row"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'The rubric table has each row' has no verification run |
| R-32 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"All mechanical rows pass"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'All mechanical rows pass' has no verification run |
| R-33 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed row sets the exit status"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A failed row sets the exit status' has no verification run |
| R-34 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A stray color fails only its row"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A stray color fails only its row' has no verification run |
| R-35 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rubric table with no known row stops the script"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A rubric table with no known row stops the script' has no verification run |
| R-36 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A code block does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A code block does not count' has no verification run |
| R-37 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Each separator form fails"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'Each separator form fails' has no verification run |
| R-38 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A link target does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'A link target does not count' has no verification run |
| R-39 | 3 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"An import line of an MDX page does not count"] | refuted | Each test ran alone and passed; the run lines named test_rubric.Class.test, a form the run matcher does not read. The retry records them as Class.test. |  |  |  | covered row 'An import line of an MDX page does not count' has no verification run |
| R-40 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Brand sources"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'Brand sources' is PARTIAL: All five sources are in docs/brand/, and every build test reads the grids, the palette and the fonts. No test fails when OFL.txt, the license the scenario names, is missing. |
| R-41 | 3 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One script exports every file"] | resolved | resolved in round 5 from fixed f17f6f4318254ca5110caa327e1608c79c439ad1 | 4 |  |  | the requirement 'One script exports every file' is PARTIAL: The scenario says 'it reads only the source folder', but with --src set to a copy the script reads docs/brand/fonts/ of the checkout (ver-1). The fresh-run test takes its expected list from EXPORTS of the code (ver-2), and the folders test does not check that the committed folders get no write (ver-3). A second run changes nothing holds and is tested. |
| R-42 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The palette passes WCAG 2 AA"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'The palette passes WCAG 2 AA' is PARTIAL: 'The text pairs SHALL be each pair of Starlight tokens that draws text on a background in that mode.' PAIRS leaves out body text on the inline code background and the aside pairs. A dark palette with gray-5 #8a8a8a gives gray-2 on it near 2.3:1, and the script exits 0 (ver-5). The six pairs it checks, the limit and the five scenarios hold and are tested. |
| R-43 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The palette holds every Starlight color token"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'The palette holds every Starlight color token' is PARTIAL: 'IF the palette of a mode lacks a color token that Starlight reads in that mode, THEN the script SHALL write no file'. The committed palette lacks orange, blue, green, purple and red with their -low and -high forms, which Starlight reads in both modes, and the script exits 0 (ver-4). The gray-7 scenario holds and is tested. |
| R-44 | 3 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stale export fails the check"] | accepted | ticket: none; reason: The project configuration gives the scenario CI runs the check to review alone, and task 3.3 says so; mise.toml line 101 runs brand:check. |  | operator override |  | the requirement 'A stale export fails the check' is PARTIAL: The code meets the whole sentence: the check names stale and missing files, and docs:check runs brand:check (mise.toml line 101). The scenario 'CI runs the check' has no test that fails if docs:check stops running brand:check; task 3.3 assigns it to review. The operator decides whether review is enough or a test reads mise.toml. |
| R-45 | 3 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Spelling of the name"] | resolved | resolved in round 4 from fixed b7f430d7d8244e38fdf98f570fb6ff011e03629e | 3 |  |  | the requirement 'Spelling of the name' is PARTIAL: The code holds, but two scenarios lack a test that fails without their behavior: the only code-span test is masked by the word boundary of the name pattern (ver-1), and the wrong-spelling test does not assert exit status 1 (ver-2). |
| R-46 | 6 | 7 | blocker | in-change | unmet-requirement | ["path","docs/brand/check.mjs",91] | resolved | resolved in round 7 from fixed 269c486270dc0fcde707e680f26d5f243505e3e9 | 6 |  | severity? should-fix 0.63 | strayColors removes each var(...) whole, with its fallback, before it scans for colors. So `--x: var(--y, #ff0000);` in brand.css, or fill="var(--frame, red)" in an exported SVG, passes the colors check, though the file holds a color outside the palette. |
| R-47 | 6 | 7 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/rubric.py",77] | resolved | resolved in round 7 from fixed 269c486270dc0fcde707e680f26d5f243505e3e9 | 6 |  | severity? should-fix 0.70 | ver-2.2: The name pattern runs on each text child of an inline token alone. markdown-it splits a paragraph at a line break into text, softbreak, text. So prose that wraps the 'mu portal' form at its space, 'Mu' at the end of a line and 'Portal is a client.' on the next line, gives two texts that the pattern does not match, and the name row passes.; ver-2.3: markdown-it writes an autolink such as <https://example.com/Mu-Portal/> as link_open, a text token whose content is the URL, and link_close. prose_lines keeps that text token, so the URL matches the pattern and the name row fails, though the page only links to a URL that holds Mu-Portal. |
| R-48 | 6 | 7 | should-fix | in-change | false-test | ["path","docs/brand/test/check.test.mjs",78] | resolved | resolved in round 7 from fixed 269c486270dc0fcde707e680f26d5f243505e3e9 | 6 |  |  | The tolerance tests shift exactly 8192 pixels of the committed social.png and compare it with a fresh render. If the committed file already differs from the fresh render in any pixel, as D8 expects between macOS and the Linux of CI, the test 'font rendering at the tolerance passes' counts 8192 plus those pixels and fails with correct code. The test 'one pixel past the tolerance fails' matches the exact count 8193 and fails too. docs:check runs these tests on ubuntu-latest, and the committed file came from a run on macOS. |
| R-49 | 6 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Only palette colors in the brand files"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. | 6 | operator override |  | the requirement 'Only palette colors in the brand files' is PARTIAL: 'IF a file holds another color in any CSS form, THEN the check SHALL name the file and the color and SHALL fail.' The input brand.css with `--x: var(--y, #ff0000);` passes, because the check drops the whole var() with its fallback (ver-1). The six-digit hex rule, the other color forms, the case rule and the fill rule hold, and the four scenarios are tested. |
| R-50 | 6 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Brand-compliance skill"] | accepted | ticket: none; reason: The scenario The skill is listed is checked by review: AGENTS.md lists the skill and the link resolves, and the project keeps such a listing to review. |  | operator override |  | the requirement 'Brand-compliance skill' is PARTIAL: The code holds: the skill is in .agents/skills/brand-compliance/, .claude/skills/brand-compliance resolves to it, AGENTS.md lists it, and a test shows that the script changes no file. The scenario 'The skill is listed' has no test that fails if AGENTS.md drops the line. Task 6.2 assigns it to review alone, as task 3.3 does for 'CI runs the check' (R-44, accepted). The operator decides whether review is enough. |
| R-51 | 7 | 7 | blocker | in-change | unmet-requirement | ["path","docs/brand/check.mjs",80] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. |  | operator override | severity? should-fix 0.76 | The color check reads only attributes in double quotes. An exported SVG with <rect fill="#<palette>" stroke='red'/> or <rect style='fill:red'/> holds red and the check passes: no value is read, and the shape counts as filled. |
| R-52 | 7 | 7 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/rubric.py",71] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. |  | operator override | scope? beyond-scope 0.85; severity? should-fix 0.87 | The name row parses with the commonmark preset, which does not linkify. A bare URL such as https://example.com/Mu-Portal/ stays a text token and fails the row, though the site's Astro Markdown (GFM on by default) renders it as a link to that URL. |
| R-53 | 7 | 7 | blocker | in-change | wrong-behaviour | ["path",".agents/skills/brand-compliance/rubric.py",86] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/493; reason: Edge cases of the color and name checks that no committed file triggers. The owner chose to log them and to open the pull request. |  | operator override | scope? beyond-scope 0.60; severity? should-fix 0.79 | Line numbers count only softbreak and hardbreak tokens. A code span or inline HTML that spans a line break adds no newline, so with 'Run `mu' then 'start` and Mu-Portal.' the script names line 1, but the name is on line 2. |
| R-54 | 7 | 8 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/SKILL.md",28] | resolved | resolved in round 8 from fixed 6365af68ba140c1316124292d8c86c522d605d58 | 7 |  |  | Step 3 of SKILL.md tells the agent to change a source and run brand:build on a failed exports or colors row. An agent that follows the skill then writes files, though the skill must change no file, and line 8 of the same file says so. |
| R-55 | 8 | 8 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/rubric.py",39] | accepted | ticket: none; reason: Edge case of the name check in .mdx pages that no committed page triggers. The owner chose to log it in issue 493 and to open the pull request. |  | operator override |  | In an .mdx page, MDX_SKIP drops every line that starts with the word import or export, not only ES import and export statements. A wrapped prose line such as 'export Mu-Portal settings.' inside a paragraph is replaced by an empty line, so the misspelling on it is never read and the name row passes. |
| R-56 | 9 | 10 | blocker | in-change | false-test | ["path","docs/brand/test/build.test.mjs",62] | resolved | resolved in round 10 from fixed 9973e1ba5a79c3cb77305227515852ecc3915f44 | 9 |  | severity? should-fix 0.61 | The test 'the script takes its folders' changes the palette and the fonts in the source copy, but leaves hero.png equal to the committed source. A script that read hero.png from DEFAULT_SRC, not from --src, writes the same bytes, so the test still passes. No other test changes hero.png in a copy. The scenario says the script reads only the source folder, and the hero is a source. |
| R-57 | 9 | 10 | blocker | in-change | unmet-requirement | ["path","docs/brand/check.mjs",84] | resolved | resolved in round 10 from fixed 9973e1ba5a79c3cb77305227515852ecc3915f44 | 9 |  | severity? should-fix 0.63 | The CSS declaration pattern of colorValues needs the property name to end in a letter or a hyphen just before the colon. So the values of --sl-color-gray-1 to --sl-color-gray-7 in brand.css are never read. A brand.css with `--sl-color-gray-2: #ff0000;` or `--sl-color-gray-2: red;` passes `check.mjs --only colors` with exit 0. The full check fails only on drift, as 'bytes differ', and does not name the color. The rubric then prints `colors pass`. The test 'a stray color fails the check' uses `--x`, which has no digit, so it passes. |
| R-58 | 9 | 10 | blocker | in-change | unmet-requirement | ["path",".agents/skills/brand-compliance/rubric.py",74] | resolved | resolved in round 10 from fixed 9973e1ba5a79c3cb77305227515852ecc3915f44 | 9 |  | severity? should-fix 0.68 | prose_lines gives markdown-it the whole file, front matter included. Under the commonmark preset the opening `---` is a thematic break, and the YAML lines up to the closing `---` become one setext heading. Its text tokens are read as prose. So a link target in the front matter counts: if the hero action of index.md links to `/guides/Mu-Portal/`, the name row fails, though the page only links to a URL that holds Mu-Portal. |
| R-59 | 9 | 10 | should-fix | in-change | false-test | ["path","docs/brand/test/build.test.mjs",224] | resolved | resolved in round 10 from fixed 9973e1ba5a79c3cb77305227515852ecc3915f44 | 9 |  |  | The test 'the favicon has both color sets' checks the light colors with indexOf(...) < media. When the light block is missing, indexOf returns -1, which is below the index of the media rule, so the test passes. A favicon.svg with no light values on :root, whose rects then have no color outside dark mode, passes the test. |
| R-96 | 9 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The SVG favicon follows the color scheme"] | resolved | resolved in round 10 from fixed 9973e1ba5a79c3cb77305227515852ecc3915f44 | 9 |  |  | the requirement 'The SVG favicon follows the color scheme' is PARTIAL: The code holds: favicon.svg sets the light values on :root and the dark values in the media rule. The only test of the scenario passes when the light values are absent, because indexOf gives -1, which is below the index of the media rule (ver-2). So the clause 'it holds the light colors of the mark' has no test that fails without it. |
| R-97 | 10 | 10 | blocker | in-change | wrong-behaviour | ["path",".agents/skills/brand-compliance/rubric.py",76] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/526; reason: The hand-written prose extractor cannot meet the open claim of the name requirement. The owner chose to replace the name check with Vale and the color regexes with an SVG and CSS parser in a follow-up change, and to archive now. |  | operator override |  | The R-58 fix keeps only the first line of a front matter value. A wrapped YAML value, such as 'description: A client named' with '  Mu-Portal for games.' on the next line, or a folded 'description: >' block, has its continuation lines blanked, because they do not match FRONT_PROSE. The name row then passes, though the description is prose that spells the name wrongly. Before the fix, the whole front matter was read, so this is a regression of the fix. |
| R-98 | 10 | 10 | blocker | in-change | wrong-behaviour | ["path",".agents/skills/brand-compliance/rubric.py",42] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/526; reason: The hand-written prose extractor cannot meet the open claim of the name requirement. The owner chose to replace the name check with Vale and the color regexes with an SVG and CSS parser in a follow-up change, and to archive now. |  | operator override | scope? beyond-scope 0.64; severity? should-fix 0.76 | FRONT_PROSE reads only the keys title, description, tagline, text, alt and label, and blanks every other front matter line. Starlight renders the value of banner.content as text on the page, so 'banner:' with '  content: Mu-Portal is new.' is prose that the name row never reads, and the row passes. |

## Reviewed files

| path | content |
|---|---|
| .agents/skills/brand-compliance/SKILL.md | 76a34198962e52ed7c4e03a1be3ee8f7805c7fc1 |
| .agents/skills/brand-compliance/rubric.py | a3206d2f78dd393a7f61271558dee9e9f1b3f445 |
| .agents/skills/brand-compliance/test_rubric.py | dacd7ab839f094246b2cfba18595efd7565b1c22 |
| .claude/skills/brand-compliance | db97cfe0f18b147559702ffab6c4665af642de58 |
| AGENTS.md | 4d533e8e2f8c5c6e448d0b40453b7170dcbb8a3b |
| Cargo.lock | 6c836917ac2684b30636f42e9e94497363a1be88 |
| Cargo.toml | 48d2122c621fb1ea12bb0685ca920a5fcf027d28 |
| crates/mu-cli/src/config_verb.rs | c6165beb74293b22eea229ea1747530866f31e88 |
| crates/mu-cli/src/layout_verb.rs | ae11d2846c131a0283fdc094cd6b6bf841521bd3 |
| crates/mu-cli/src/server.rs | e60aa61231c8627eaa7a4dd3e46742ac0566d42a |
| crates/mu-cli/src/world.rs | f415024572077664aba4788b23b7b882cf10c72e |
| crates/mu-cli/tests/client.rs | cd3ac0eb775dae4aef7ac117a90edb544a0f46ce |
| crates/mu-cli/tests/config_store.rs | 9fb7186df26b206a225bccc99a6816b045f3a912 |
| crates/mu-cli/tests/layout.rs | 73d6308a0ad12d671c498c3fc56a323cd12079e6 |
| crates/mu-cli/tests/live_settings.rs | cada59e94139ccc077f4af5a8371e1117170c3c5 |
| crates/mu-cli/tests/script_watch.rs | 39bf022098d18bf84b862d01143f9b2ef3343956 |
| crates/mu-cli/tests/support/mod.rs | 02d2e6a2e70d7551551d0891adfc62bf7bd36b13 |
| crates/mu-cli/tests/telemetry_engine.rs | 25a0d4dc777fa903b807a8b4ad0e9f495ab7fe8a |
| crates/mu-cli/tests/world_config.rs | 80299ca0dbe7f56c54816fa77a9387fb909f2c00 |
| crates/mu-cli/tests/world_edit.rs | a4175881fe27c2918cfa59de7e7a6b31110fd570 |
| crates/mu-cli/tests/world_input.rs | 5368a646df0c9baf45d53a6191d111cc092d2981 |
| crates/mu-cli/tests/world_reload.rs | 59522027de0b5625a6eabfcb36c2baf2cf04b02c |
| crates/mu-client/src/lib.rs | 67dd029127cec58d290388639ea0a04e194ea3da |
| crates/mu-config/src/entries.rs | 9ee95c95c90afb709f1c8ef461b8a6ad022a55dc |
| crates/mu-config/src/layout/builtin.rs | cd1b4241142e424dd5cd823b7cfe9fa69467e3c1 |
| crates/mu-config/src/layout/change.rs | e566e44bc4ca5e66cc8861fd82b86b5d523a6ead |
| crates/mu-config/src/layout/mod.rs | bdf6a77a2b692778cae3263f3bd52e38efc1bf36 |
| crates/mu-config/src/layout/parse.rs | d3e7a91fe92d0a6240e470d6087e1f4840e0fc77 |
| crates/mu-config/src/layout/solve.rs | 6d3ca1a494be2327dc1962548e2b13b5b539d399 |
| crates/mu-config/src/layout/step.rs | ba489ba1d455b9ef186c77cf73d667b7c22be17a |
| crates/mu-config/src/layout/table.rs | def61715f4b64dc48b6ebd84c5922a64026ee1ce |
| crates/mu-config/src/layout/tree.rs | 99e4328c43b1985b42daced9f45f2dad6f1fb734 |
| crates/mu-config/src/layout/write.rs | db02174d0541c4c79d6ea4b8d0c05686f4b9ace5 |
| crates/mu-config/src/stream.rs | 36869a5b63eebd9f60ccf782f70ed8fa3b648df1 |
| crates/mu-config/tests/layout.rs | 19b779216ac64ce6dd300bc55f87c526e99b2c1c |
| crates/mu-config/tests/stream.rs | 67ed978a6a8b230e12cb5b23fef92d62f9cdb20e |
| crates/mu-config/tests/support/mod.rs | 7f100fecc9094f568d8af5d8813e9d0ad3b4326f |
| crates/mu-core/src/command.rs | 6eff9b55488eaf185e2874f15f0f11da2925cd07 |
| crates/mu-core/src/error.rs | 85ae1d2d05ebdbd25430fd8702ee16acdca4393d |
| crates/mu-core/src/framer.rs | d058c0879a296105695768db1154d9079fb581c1 |
| crates/mu-core/src/journal/file.rs | 27f8eb153af42a1837f1e402d08e87f1cdbc1a26 |
| crates/mu-core/src/lib.rs | aaf3ed414941ab6fa538aa39acdaf6afe61e31a0 |
| crates/mu-core/src/player_names.rs | aeb59e350d584e8244077d6f982a1beb0093cdcb |
| crates/mu-core/src/portal.rs | 2ff528581b563f836df8173d26bd8361f57f8999 |
| crates/mu-core/src/registry.rs | 231e9a51fea1dfc0ede17a5c93c3af7a4e4f10b2 |
| crates/mu-core/src/rules.rs | 7b48dd59973f446059a93310666adc569615876e |
| crates/mu-core/src/session.rs | 0196e17d9698198ade8cf59392b8d69b4bdbd52e |
| crates/mu-core/src/who.rs | 024035aaf7d75a188c9a90457b4f38cc37ef4dd9 |
| crates/mu-core/src/world/builtin.rs | 88894b478fc3ec6190cc3c6ded08c70781a9e408 |
| crates/mu-core/src/world/check.rs | ef04f3273ec098eaaa62cf30c6fda63af39c967b |
| crates/mu-core/src/world/layer.rs | 75e90d439a3acbbee3ffb34ec601073fbebe5777 |
| crates/mu-core/src/world/mod.rs | cd46bac857a922d518fae6a5dc1a4f66076c5eb1 |
| crates/mu-core/src/world/names.rs | cd2b10514e407bffc95e779c2f62e7ed0c434f83 |
| crates/mu-core/src/world/resolve.rs | 2e439c1be02b90be8e3c7a279910abedbc875779 |
| crates/mu-core/src/world/types/aresmush.toml | 3fccf3d861d5402251f775bc41bf68e6d85b8573 |
| crates/mu-core/src/world/types/evennia.toml | 0418f94518052a27b57eee65af5c518531050e4b |
| crates/mu-core/src/world/types/evennia/mux-page.lua | 36ffc5b8be671d5a34b9e0a387805bd02c2ccefd |
| crates/mu-core/src/world/types/pennmush.toml | d17ff114ac3740fa9852d60a8d2ef1efbb4a3f0f |
| crates/mu-core/src/world/types/rhostmush.toml | c0f11a3213c8f5f5b8bd63c783b6d434d3ecc843 |
| crates/mu-core/src/world/types/tinymux.toml | def6534d8b14ccdfc03a39eff8399c4bf1778cd6 |
| crates/mu-core/tests/connection.rs | 7b95374d7cdfa0b491fe952648bcc0c8aeceb8a8 |
| crates/mu-core/tests/player_list.rs | 13e5ffacd6d37e7661e66e019006496450c97067 |
| crates/mu-core/tests/portal.rs | 77285b9851b9127f60908dc0e1314f24ba9270f2 |
| crates/mu-core/tests/scripts.rs | 0618f93c46c3d7da9b35b1fdb1769bf1070f3cde |
| crates/mu-core/tests/telnet_framer.rs | 250b8ea99534b21f352d9b52b0ead88221026bd8 |
| crates/mu-core/tests/world_config.rs | 17d947bd905aeca120e1cb157087af0d62b61780 |
| crates/mu-proto/proto/mu/v1/portal.proto | dcd1ae9b72bddc8ad16380a6f49eacb059250d8e |
| crates/mu-server/src/convert.rs | 27a3021e6bf5b09abe5c40db107cb5300b347ea2 |
| crates/mu-server/src/host.rs | 3952314d32bc1bfe7dc0bb2212e31e799000954f |
| crates/mu-server/src/service.rs | e27b52b80d880a79c05010b3987ec48b3698f3a9 |
| crates/mu-server/src/store.rs | bdcff59b100933f1cfb895d6b71f7d45937855cf |
| crates/mu-server/src/store/worlds.rs | efe4a37b4503ed8e9f6a3a07bcf1ebcc0c523d3c |
| crates/mu-server/src/write.rs | e2aee8ca1af3c5f5e48048bd3ffa34754f4c47d8 |
| crates/mu-server/tests/live_games.rs | cb9ee39b4ac876b5dc86bf60cd341180b9352d47 |
| crates/mu-server/tests/store.rs | 845f65f4d1e2a59ffd111f6de0c37488ba0cc3f3 |
| crates/mu-tui/src/arrange.rs | 25d36b306dea97379e8aa22d7697e1379fbc6a3d |
| crates/mu-tui/src/config.rs | d77fbcf333687a81bf36c2d6ba733b818d7e4f91 |
| crates/mu-tui/src/layouts.rs | b77d17e9f2f3758dc32cac8ef26caef862892698 |
| crates/mu-tui/src/lib.rs | f2387161ae7da5cd39c18584b6b84928e22f7bea |
| crates/mu-tui/src/model.rs | fbf16c2fe899cf869c339888a6e3fa38391f2a19 |
| crates/mu-tui/src/names.rs | 87920632726e3bc74312eef2f6da1ee140cace6d |
| crates/mu-tui/src/registry.rs | e15fa545a5f382f22e7cfa9d9634c40adb1c85db |
| crates/mu-tui/src/run.rs | 717340d3afef4b9a752b67b7fc701ff065b0b24f |
| crates/mu-tui/src/update.rs | 1ca061731fd30993a413512885c96e900d2c2568 |
| crates/mu-tui/tests/app.rs | 5ce7c3b49984a005f618f1117e13e44e34edc014 |
| crates/mu-tui/tests/arrange.rs | 382a40869cb38af452087620ed574d8e1cc44888 |
| crates/mu-tui/tests/history_search.rs | 19cef588d536d13c6706c63676810e3c8d35147f |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 95bcd6f596959b16048e0590306b58de8748a880 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 01bce0cd104a18965f3d29e5a8789c3d18ebac1d |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | d7c8a96e167bf6aed8456014d8036c3e258dd2a6 |
| crates/mu-tui/tests/support/mod.rs | 7646d3cc92375ecae1ccf55c01c0f0aa5240724f |
| crates/mu-tui/tests/update.rs | a799cc0888cdf36d5e14902cd02c17c3bd5748c5 |
| docs/astro.config.mjs | 22e30890338394d5be1c7a9d0919c32b49564fca |
| docs/brand/build.mjs | e7f7fb370d2c75573cc59da9987c70d2ac16a8e0 |
| docs/brand/check.mjs | f656408501a34e3929422dbf5e8b5798ca2a34f8 |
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
| docs/brand/test/build.test.mjs | 9725f56861a619e0340f5c079b12b9d4b8bb796c |
| docs/brand/test/check.test.mjs | 841d4c0faac12f7562e33dff070965d7a481b250 |
| docs/brand/test/helpers.mjs | cd29315d3761ed12471cd828475075665026d3f0 |
| docs/brand/test/site.test.mjs | c5c093467ab4c9c4f32299d30242e12756762ac1 |
| docs/package.json | 48fcbe3bc578dd7b0b181a6bb91c0808ae4d295b |
| docs/pnpm-lock.yaml | 432eddbd8270a6d1bf36ab257e4fc4c83bc7e808 |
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
| docs/src/content/docs/architecture/server-and-clients.mdx | 44164f9f13b42baa81a7516ca5c36edcce0959fc |
| docs/src/content/docs/contributing/brand.md | 56b05e2cb6b24808089082c6d52f6f3b293e4391 |
| docs/src/content/docs/contributing/build.md | b104a9cd598f0b8c3a94e62a4ad1e036e6a0f909 |
| docs/src/content/docs/decisions/brand.md | dcedda0af8d8a94ff4717f3ee917ca1fdd033dcc |
| docs/src/content/docs/decisions/configuration-ownership.md | be3d0cecd03edb6973936d6caa3e25bcbb6581e4 |
| docs/src/content/docs/decisions/internal-streams.md | 1f18af2d4a2afe9f209922ed0815ea456d2bde2a |
| docs/src/content/docs/decisions/layout-model.md | 37a30c2725b3b3da1d1e8749d271c5b7f62d953c |
| docs/src/content/docs/decisions/telemetry.md | ee6a8ebe9c5761797590dbbfa2158415c7167c4b |
| docs/src/content/docs/guides/client.md | 8f34337c0ce59d768a2045cfc797420d6e1531ce |
| docs/src/content/docs/guides/configuration.md | f4b84f91e89ef788342547156791ec2202bfe8ad |
| docs/src/content/docs/guides/layouts.md | 2b6459cf7a1e1e70acebeeb5dc40649c6eabd9e8 |
| docs/src/content/docs/index.md | 56b3722e8d6010373a02c316bb8465ae4c29009f |
| docs/src/styles/brand.css | c38dc22dc0fca796dd4f8bdd2214c080781daa07 |
| mise.toml | 05f6ba178128c1dc51a37c5b26c03bdf41102e91 |
| openspec/changes/archive/2026-12-13-evennia-page-forms/.openspec.yaml | f74c6eb79926aecd5d52b7c5a7660b41cd0ec55c |
| openspec/changes/archive/2026-12-13-evennia-page-forms/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/archive/2026-12-13-evennia-page-forms/design.md | 7798db79427c519e5749447f68d155622878348b |
| openspec/changes/archive/2026-12-13-evennia-page-forms/proposal.md | 007fa47c4ec5eb543623d35888c349a5dde67193 |
| openspec/changes/archive/2026-12-13-evennia-page-forms/review.md | 76dcee9db61003b98d2f01c8b7caa5278ed1053b |
| openspec/changes/archive/2026-12-13-evennia-page-forms/specs/live-games/spec.md | 119942ef1c8d85b0c463f6aa19b62ed9ac41e300 |
| openspec/changes/archive/2026-12-13-evennia-page-forms/specs/mux-commands/spec.md | 047fe01b0675d72e6a8f3efcfcb250f6eb4d398e |
| openspec/changes/archive/2026-12-13-evennia-page-forms/specs/world-config/spec.md | a1e895c27a860590209ac19d46c03ee5b02334df |
| openspec/changes/archive/2026-12-13-evennia-page-forms/tasks.md | 66abcca56824660d7987dc0ec34054500202a10b |
| openspec/changes/archive/2026-12-13-live-settings-reload/.openspec.yaml | 5259ffda36b7e8113caabe2b7aabd747127ec172 |
| openspec/changes/archive/2026-12-13-live-settings-reload/clarify.md | 4df1a4bb0ed9be39c853afc0be8036f87c5626c2 |
| openspec/changes/archive/2026-12-13-live-settings-reload/design.md | d34bb4fb258c8af9972abed9c621fb02c59df9a9 |
| openspec/changes/archive/2026-12-13-live-settings-reload/proposal.md | 4b0f341a265d6ebea737a188fde010343d054fef |
| openspec/changes/archive/2026-12-13-live-settings-reload/review.md | 052f74608159c4d36e8021a780348d0a9aff1bfe |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/config-store/spec.md | 87095c75a8c927584c9262f81e36042decf554b0 |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/line-rules/spec.md | c0f5ba8abef585a9022294a7caf454b4b4f3a362 |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/telnet-protocol/spec.md | 65a3388a73a92d0d29d7c13f19b0e7bbf094cf1a |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/world-editing/spec.md | 3534dc583c11d28295a0f51317bee5d49f365736 |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/world-sessions/spec.md | bd93af246606f4ab24e8f55a6aaa042613f42b11 |
| openspec/changes/archive/2026-12-13-live-settings-reload/tasks.md | 8c1da66ca75d7eadc2981ab73ef0a0c9adc5b2bb |
| openspec/changes/archive/2026-12-13-output-tables/.openspec.yaml | 263c438ddb04aada78a68db870afd832f2d8761f |
| openspec/changes/archive/2026-12-13-output-tables/clarify.md | 0316ba2db44847ccd19585c844fe2062b69b49ef |
| openspec/changes/archive/2026-12-13-output-tables/design.md | e6ad2f20bdc867534bb5a62ea5f0e7dc1fb799fa |
| openspec/changes/archive/2026-12-13-output-tables/proposal.md | da45138ecdd92470126dca2f7f4d6d4fb199b5ce |
| openspec/changes/archive/2026-12-13-output-tables/review.md | 95497f081a96fa1d72b6c62d30bedbe2b7cf6fb5 |
| openspec/changes/archive/2026-12-13-output-tables/specs/client-layout/spec.md | e021b98eacbb63254da1e8c9984b3b48dde4f486 |
| openspec/changes/archive/2026-12-13-output-tables/specs/client-notices/spec.md | 59de9047ced9dbc79044ed84913147d7a8bb259c |
| openspec/changes/archive/2026-12-13-output-tables/specs/config-store/spec.md | 0f952e4258ecd6cd01dad56717a3825c3cdadc8e |
| openspec/changes/archive/2026-12-13-output-tables/specs/layout-editing/spec.md | 24e015592b6e4cebed934d013680d122de16e14c |
| openspec/changes/archive/2026-12-13-output-tables/specs/line-rules/spec.md | 5d89d54e1db30dc2b4813a7f67f1686e0c1b7ae1 |
| openspec/changes/archive/2026-12-13-output-tables/specs/terminal-client/spec.md | 5a73360c9a6fe56936be9828d12ce8ee3fe583c9 |
| openspec/changes/archive/2026-12-13-output-tables/tasks.md | 7c2123e932af54bd9a744fa9edfeaeb312cb5447 |
| openspec/changes/archive/2026-12-13-who-player-names/.openspec.yaml | 38b5d3363e10c61ef6c27e5b1ce6eb1b2edfc6af |
| openspec/changes/archive/2026-12-13-who-player-names/clarify.md | 3c5999e20a2b2a6601e76f7995ffaf5e3604915c |
| openspec/changes/archive/2026-12-13-who-player-names/design.md | 94deacda9cf4667f3a9c2211b80ac62ae975771c |
| openspec/changes/archive/2026-12-13-who-player-names/proposal.md | 69ab58cc607174ff260ddb9e10381a5188f66016 |
| openspec/changes/archive/2026-12-13-who-player-names/review.md | e573ec964781e9f57e0481c67edf0da3bc2ccf39 |
| openspec/changes/archive/2026-12-13-who-player-names/specs/line-rules/spec.md | d476275f89bdfd9a46c8bb87803a42af8edbd900 |
| openspec/changes/archive/2026-12-13-who-player-names/specs/player-names/spec.md | 860e9117fdf58ebf7317a57df190b8e261a087d7 |
| openspec/changes/archive/2026-12-13-who-player-names/specs/telemetry/spec.md | 23db668241b73a7d659c2645321e0a5d31231b93 |
| openspec/changes/archive/2026-12-13-who-player-names/specs/world-config/spec.md | 9b78e9a9e32d602367b76267583a59a86c1456df |
| openspec/changes/archive/2026-12-13-who-player-names/tasks.md | 9ca4707373f5823d25412854d5230d83e59f0fcb |
| openspec/changes/brand-identity/.openspec.yaml | a401571e1cb5f1b777a7ff0880fef2fea87af89b |
| openspec/changes/brand-identity/clarify.md | f1f4a90a999c276f726a1d86291664037242ba29 |
| openspec/changes/brand-identity/design.md | 684c35e2c98b45c67e5da92f4485639e9eda5127 |
| openspec/changes/brand-identity/proposal.md | 55963272c4364fcbadbdfe3febe6a953b92f4145 |
| openspec/changes/brand-identity/specs/brand/spec.md | f5c2d28277e2715f507e46a1687ff80b8dbbed1e |
| openspec/changes/brand-identity/tasks.md | sha256:e9f438238393c4acd1927e95b87a36a4afc4680db8d01ef8029cbc01f7aed066 |
| openspec/changes/output-tables/.openspec.yaml | absent |
| openspec/changes/output-tables/clarify.md | absent |
| openspec/changes/output-tables/design.md | absent |
| openspec/changes/output-tables/proposal.md | absent |
| openspec/changes/output-tables/review.md | absent |
| openspec/changes/output-tables/specs/client-layout/spec.md | absent |
| openspec/changes/output-tables/specs/client-notices/spec.md | absent |
| openspec/changes/output-tables/specs/config-store/spec.md | absent |
| openspec/changes/output-tables/specs/layout-editing/spec.md | absent |
| openspec/changes/output-tables/specs/line-rules/spec.md | absent |
| openspec/changes/output-tables/specs/terminal-client/spec.md | absent |
| openspec/changes/output-tables/tasks.md | absent |
| openspec/review.json | absent |
| openspec/specs/client-layout/spec.md | 60633c2ea1e9c842e17a87f05c2571c6e14558ae |
| openspec/specs/client-notices/spec.md | 3179be1c8a20b9fc0337374791fe57c4c076d959 |
| openspec/specs/config-store/spec.md | 4ac0693d4e02437355b3756f29c0ce726dbcc13c |
| openspec/specs/layout-editing/spec.md | 931ac14bdd4c75e46eed7deb6ea47611e40b527f |
| openspec/specs/line-rules/spec.md | d2f3a0a6923a046f92cbd48b2026943fd077705f |
| openspec/specs/live-games/spec.md | d049414e7f872a3584ef3b578c8ed1d8ae80e1d3 |
| openspec/specs/mux-commands/spec.md | 64e97f296619514f69e6ce331e1b62804fb1e43b |
| openspec/specs/player-names/spec.md | e9a97cd4b57f3eb5c13a2268004a91a31cd42a7f |
| openspec/specs/telemetry/spec.md | 2ba3d781f8601ff624bdae27dfc3c88b3dc02f3f |
| openspec/specs/telnet-protocol/spec.md | 1fe2708c676b906596e18ad50afe17f0d836051f |
| openspec/specs/terminal-client/spec.md | d863f7529ce01649c82ed92cea78a200f273f966 |
| openspec/specs/world-config/spec.md | 92916bcb1bde9203923ceec21c20f2aec72b164b |
| openspec/specs/world-editing/spec.md | 2e635b0471b4df7cd6e7166aac621e67df6a2316 |
| openspec/specs/world-sessions/spec.md | 4d5bfd2ac74e09204a085e5659db07a65553e912 |
| spikes/Cargo.lock | d0937b3e696330695b92047329fabac5ea070479 |
| spikes/connectrpc-api/Cargo.toml | e517aae7aa32ac6677f04e6be0e75f421e0f8acf |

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
