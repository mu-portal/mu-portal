---
verdict: approve
phase: plan
reviewed_at: 2026-12-27T18:48:26+00:00
head: 5361cacc3d31b197582f8758f5a7a6d2ad7f2935
round: 2
next_id: 14
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| the terminal client marks each URL of a line as a link with OSC 8, in each row that holds a part of it | goal | A URL in a line is a link |
| The text of a game is not trusted. Say which schemes the client takes, how it removes each control character, and what the limit of length is | goal | Only a safe URL is a link; Lines show their source |
| Find the URL in the client at the draw. Do not add a field to the API or to `crates/mu-model/src/edge.rs` | goal | A URL in a line is a link |
| Say in the design which part of the link work is in the terminal code and which part the Mac app can share | goal | A URL in a line is a link |
| The client marks each `http` and `https` URL in the lines of an output pane as a link of the terminal, with the escape sequence OSC 8. Each row that holds a part of the URL has the link of the whole URL. | what-changes | A URL in a line is a link; A link does not change its line; Only a safe URL is a link; Lines show their source |
| A link has a style of its own, from the new theme part `link`. | what-changes | A link has a style; Each part of the chrome has a style |
| A picture that the client draws carries the link of its URL. | what-changes | A picture is a link to its URL |
| The guide of the client says how to open a link, and its theme table gets the part `link`. | what-changes | task 4.1 |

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
| 1 | plan | pass | 1d5554a3e6cfe1930d4919359517aa6f362805f7 | 00f2590b6892fa9d2b4602731757bd91c8e636abee97264a12db3d474009c87e | 931d9b97c41d | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 5361cacc3d31b197582f8758f5a7a6d2ad7f2935 | ad2770d1dad2e529af2aa311e15449e54b61072a23e99845576b770a330ee380 | 35c96b785623 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A picture is a link to its URL"],"The link SHALL NOT change the style of a placeholder cell."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The mark in front of a placeholder hides it from `add_style`, which knows a picture cell only by the first character of its symbol. A backdrop or an arrange part with a color then overwrites the image id, so the link changes the style of the cell and the picture breaks. No decision or task changes `add_style`. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Reuse"],"The bytes of a frame in a test: `Recorder` in `crates/mu-tui/tests/screen.rs`."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | pap-2: The design cites `Recorder` in `tests/screen.rs` for the bytes of a frame. It is defined in `tests/support/mod.rs`, and it logs each draw of cells as the one word `cells`. A test on it cannot tell which characters are inside a link, which the scenarios ask.; pfi-4: `Recorder` keeps no symbol of a drawn cell, so its log is not the bytes of a frame: a mark or sequence left in a symbol never shows there. It also lives in `tests/support/mod.rs`. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The link on the screen"],"Then leave the hash out of the `id` for a moment, and make sure that \\"Another URL in the same cells\\" fails."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The red check of task 2.2 cannot go red. Two finished lines have different numbers, so their ids differ with no hash. Only an unfinished line keeps its number and start byte while its URL changes, and no scenario or test uses that input. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A URL in a line is a link"],"Two URLs in the lines on the screen SHALL NOT have the same `id`."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | ped-2: The unfinished line has no number, and D4 builds the id from the number of the line. If the code takes a fixed number, or the end of the pane at the time of the copy, the unfinished line can share the id of a finished line with the same URL, for example after an echo that does not end it.; ped-3: The uniqueness of the id is a SHALL NOT over all lines on the screen, but it is no invariant of the design, and the one planned scenario changes only the line number. An id without the pane or without the start byte passes every planned test. PaneState has no pane id today, so the pane part is easy to lose. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/modal.rs",489] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | ped-4: add_style finds a placeholder by the first character of the symbol. With a mark in front, it finds none, so a modal backdrop or arrange mode sets the foreground color of the picture cell and the terminal loses the image id. No decision or task names this reader. If the test helper takes the marks off before the test calls lay_backdrop, a_backdrop_keeps_the_image_id still passes.; pfi-3: A marked placeholder no longer starts with PLACEHOLDER, so `add_style` lays a modal backdrop over its foreground color, which is the image id. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/output-pane/spec.md","Requirement: Only a safe URL is a link"],"The pane SHALL look for URLs in the first 8 KiB of a line only, and a URL that this limit cuts SHALL have no link."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | No planned test puts an input on byte 8,192 itself. A game line can have 64 KiB, so a multi-byte character can lie across the limit, and a slice there panics. A cut directly after a `.` inside a URL is a second input: linkify ends the link before the `.`, so a check of the link end against the cut end lets a shortened URL through. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: Only a safe URL is a link"],"a URL whose encoded form is longer than 1,900 bytes"] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The limit of 1,900 bytes is on the encoded form, but the boundary scenario names only a URL of 1,900 and of 1,901 bytes. For an ASCII URL the two forms have the same length, so a finder that measures the text as sent passes. A URL of 700 letters `é` then gives a target of over 4,000 bytes, and Ghostty drops it. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: No link is open after a draw."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | I3 has no test for a draw that fails after the opening sequence. The inner backend can return an error in the middle of a draw, and a panic of another task can run `leave` then. `leave` writes no closing sequence, so a terminal can keep the link open for the text after the exit. The same edge has a test for the synchronized update. |
| R-9 | 1 | 1 | should-fix | deviates-design | drift | ["path","crates/mu-server/src/images.rs",176] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  | scope? in-change 0.62 | The new finder repeats the bounded URL search of the server (8 KiB cut, `LinkKind::Url`, the rule for the last word of a cut text), and the later merge has no issue or task. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Risks / Trade-offs"],"The helper of the tests takes the mark off, as the backend does."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | pfi-2: The design has the backend and a test helper each take the mark off a symbol, so the mark format gets two readers that can change apart.; pap-3: The mitigation for tests that read a buffer names a test helper that no task changes. Several readers exist, such as `untrimmed` of the support module, and it also takes the width of the symbol, which the mark changes. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/output-pane/spec.md","Requirement: A picture is a link to its URL"],"The rules for the scheme, the encoded form and the length of a link SHALL apply to that URL."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The server takes the URL of a picture up to 2,048 bytes, and a link stops at 1,900 bytes of the encoded form. A picture whose URL is between the two is drawn with no link, and no scenario shows it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"A frame that draws only a part of a link leaves no cell with a wrong link."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  | severity? should-fix 0.60 | The second goal of the design holds for any two frames, but no invariant line names it, and the planned tests use only a few fixed frames. Wide characters make it harder: the ForcedWidth branch of the diff does not write the second cell of an old wide character again. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: What makes a link"],"`clean` puts U+FFFD in the place of a control character, and with it the target is not the URL that the game sent."] | fixed | 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  | severity? should-fix 0.71 | A URL with a hidden character, such as U+202E, is in no scenario and not under Not covered. The pane removes the character, so a text link goes to a URL that the game did not send, which is the reason D2 gives to refuse U+FFFD. The URL of an image line still holds the character, so a picture and its text row can get different targets. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/link-urls/.openspec.yaml | 65d2a605fd039f3f6f9e955bfd5a049d7a1671b6 |  |
| openspec/changes/link-urls/clarify.md | 3d4d9447258fe2db4ae287ab06763bb590196ef4 |  |
| openspec/changes/link-urls/design.md | 2da90dae4745e5e9ebe63980421cb0ab7b291cef |  |
| openspec/changes/link-urls/explore.md | d8e33fb58ba6feeec0a5870f872038d1318e729c |  |
| openspec/changes/link-urls/proposal.md | 83f60c46baee72ef4014bcbed2591ea9a8c7e4f0 |  |
| openspec/changes/link-urls/specs/client-theme/spec.md | 218847cbcc6a4eb82ea0ea7867538cdbdc64a59a |  |
| openspec/changes/link-urls/specs/output-pane/spec.md | be5178d77eb3e95927d08b94a44c009976188c7f |  |
| openspec/changes/link-urls/specs/terminal-client/spec.md | 4024545c332194c16538bf6c9925925330b35e19 |  |
| openspec/changes/link-urls/tasks.md | sha256:56ed5bab12d562e0c2be7ac6dd83125f9a4fade9dabb02a08b03efd48fe5572e |  |
