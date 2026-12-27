---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-27T18:47:14+00:00
head: 1d5554a3e6cfe1930d4919359517aa6f362805f7
round: 1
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
| R-1 | plan-approach | blocker | in-change | The mark in front of a placeholder hides it from `add_style`, which knows a picture cell only by the first character of its symbol. A backdrop or an arrange part with a color then overwrites the image id, so the link changes the style of the cell and the picture breaks. No decision or task changes `add_style`. | specs/output-pane/spec.md > Requirement: A picture is a link to its URL — "The link SHALL NOT change the style of a placeholder cell." | Say in D3 that `add_style` of `crates/mu-tui/src/modal.rs` takes the mark off before it tests for the placeholder, and add that to task 2.3. Keep the mark in the buffer of the test `a_backdrop_keeps_the_image_id`: if the test helper takes it off first, that test passes with the picture broken. |  |  | unmet-requirement |
| R-2 | plan-approach,plan-fit | should-fix | in-change | pap-2: The design cites `Recorder` in `tests/screen.rs` for the bytes of a frame. It is defined in `tests/support/mod.rs`, and it logs each draw of cells as the one word `cells`. A test on it cannot tell which characters are inside a link, which the scenarios ask.; pfi-4: `Recorder` keeps no symbol of a drawn cell, so its log is not the bytes of a frame: a mark or sequence left in a symbol never shows there. It also lives in `tests/support/mod.rs`. | design.md > Reuse — "The bytes of a frame in a test: `Recorder` in `crates/mu-tui/tests/screen.rs`." | pap-2: Cite `crates/mu-tui/tests/support/mod.rs`, and say in the design and in task 2.1 what records the text and the position of the cells between two link sequences, such as an extended `Recorder` or a `TerminaBackend` on a terminal of the test.; pfi-4: Correct the path in Reuse and say that `Recorder` logs each drawn symbol in order with the writes, or name a byte sink under the real `TerminaBackend` for I2, I3 and the screen scenarios. |  |  | false-test |
| R-10 | plan-approach,plan-fit | should-fix | in-change | pfi-2: The design has the backend and a test helper each take the mark off a symbol, so the mark format gets two readers that can change apart.; pap-3: The mitigation for tests that read a buffer names a test helper that no task changes. Several readers exist, such as `untrimmed` of the support module, and it also takes the width of the symbol, which the mark changes. | design.md > Risks / Trade-offs — "The helper of the tests takes the mark off, as the backend does." | pfi-2: Say in D3 that `crates/mu-tui/src/links.rs` has one public function that splits a symbol into mark and grapheme, and that `Links<B>` and each test helper call it.; pap-3: Name the helper and its file in task 2.2, and say that it takes the mark off before it reads the text and the width. |  |  | drift |
| R-3 | plan-edges | should-fix | in-change | The red check of task 2.2 cannot go red. Two finished lines have different numbers, so their ids differ with no hash. Only an unfinished line keeps its number and start byte while its URL changes, and no scenario or test uses that input. | tasks.md > 2. The link on the screen — "Then leave the hash out of the `id` for a moment, and make sure that "Another URL in the same cells" fails." | Add a scenario to output-pane: the unfinished line `https://example.com/one` is replaced by `https://example.com/two`, and each cell of the row is in a link to the second URL. Plan its test in crates/mu-tui/tests/pane.rs, or beside the tests of Links<B>, over two frames of one terminal. Name that test in the red check of task 2.2. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | ped-2: The unfinished line has no number, and D4 builds the id from the number of the line. If the code takes a fixed number, or the end of the pane at the time of the copy, the unfinished line can share the id of a finished line with the same URL, for example after an echo that does not end it.; ped-3: The uniqueness of the id is a SHALL NOT over all lines on the screen, but it is no invariant of the design, and the one planned scenario changes only the line number. An id without the pane or without the start byte passes every planned test. PaneState has no pane id today, so the pane part is easy to lose. | specs/output-pane/spec.md > Requirement: A URL in a line is a link — "Two URLs in the lines on the screen SHALL NOT have the same `id`." | ped-2: Say in D4 what stands in the place of the number for the unfinished line, such as a letter that no number has. Add a test to task 2.2: a finished line and the unfinished line with the same URL at the same byte have different ids, also after an echo line comes between two frames.; ped-3: Add the uniqueness as an invariant I4, enforced in crates/mu-tui/src/links.rs. Add two tests to task 2.2: one line that holds the same URL two times, and two outputs that both show `main`, where the line with the same number is in both panes. The ids differ in each test. |  |  | unmet-requirement |
| R-5 | plan-edges,plan-fit | should-fix | in-change | ped-4: add_style finds a placeholder by the first character of the symbol. With a mark in front, it finds none, so a modal backdrop or arrange mode sets the foreground color of the picture cell and the terminal loses the image id. No decision or task names this reader. If the test helper takes the marks off before the test calls lay_backdrop, a_backdrop_keeps_the_image_id still passes.; pfi-3: A marked placeholder no longer starts with PLACEHOLDER, so `add_style` lays a modal backdrop over its foreground color, which is the image id. | crates/mu-tui/src/modal.rs:489 — "if cell.symbol().starts_with(PLACEHOLDER) {" | ped-4: Name add_style in D3 and task 2.3: it takes the mark off before it looks for the placeholder. Keep the marks in the buffer that a_backdrop_keeps_the_image_id gives to lay_backdrop, and assert there that the cell has a mark and keeps its foreground color.; pfi-3: Name `add_style` in D3, make it test the grapheme behind the mark with the same unmark function as `Links<B>`, and add to task 2.3 a test of a linked picture under a modal. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | No planned test puts an input on byte 8,192 itself. A game line can have 64 KiB, so a multi-byte character can lie across the limit, and a slice there panics. A cut directly after a `.` inside a URL is a second input: linkify ends the link before the `.`, so a check of the link end against the cut end lets a shortened URL through. | specs/output-pane/spec.md > Requirement: Only a safe URL is a link — "The pane SHALL look for URLs in the first 8 KiB of a line only, and a URL that this limit cuts SHALL have no link." | Add tests to task 1.1 in crates/mu-model/src/links.rs: a two-byte character across byte 8,192 gives no panic, a URL cut directly after a `.` gives no link, and a URL that ends before the limit with a space after it, still inside the limit, gives a link. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | The limit of 1,900 bytes is on the encoded form, but the boundary scenario names only a URL of 1,900 and of 1,901 bytes. For an ASCII URL the two forms have the same length, so a finder that measures the text as sent passes. A URL of 700 letters `é` then gives a target of over 4,000 bytes, and Ghostty drops it. | specs/output-pane/spec.md > Requirement: Only a safe URL is a link — "a URL whose encoded form is longer than 1,900 bytes" | Add a test to task 1.1: a URL whose text has fewer than 1,900 bytes and whose encoded form has 1,901 gives no link, and one with an encoded form of 1,900 gives a link. Say in the scenario that the 1,900 bytes are of the encoded form. Make the strategy of each_target_is_printable_and_short build long URLs with letters outside ASCII. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | I3 has no test for a draw that fails after the opening sequence. The inner backend can return an error in the middle of a draw, and a panic of another task can run `leave` then. `leave` writes no closing sequence, so a terminal can keep the link open for the text after the exit. The same edge has a test for the synchronized update. | design.md > Invariants — "I3: No link is open after a draw." | Say in D3 that Links<B> writes the closing sequence also when the inner draw fails, and that `leave` in crates/mu-tui/src/screen.rs writes it. Add to task 2.1 a test with `refuses_cells` of the Recorder that finds the closing sequence, and one that finds it in the bytes of `leave`. |  |  | wrong-behaviour |
| R-9 | plan-fit | should-fix | deviates-design | The new finder repeats the bounded URL search of the server (8 KiB cut, `LinkKind::Url`, the rule for the last word of a cut text), and the later merge has no issue or task. | crates/mu-server/src/images.rs:176 — "for link in LinkFinder::new().kinds(&[LinkKind::Url]).links(start) {"; scope basis: design.md > D1: The finder is in `mu-model`, and the sequence is in `mu-tui` — "The server file belongs to another change now, and `mu-config` holds the configuration. A later change can move the find" | Put the bounded search in one function of `mu-config` that both sides can call, or, if `images.rs` must wait for `world-id`, open a follow-up issue for the merge and cite its number in D1. |  | scope? in-change 0.62 | drift |
| R-11 | plan-edges | suggestion | in-change | The server takes the URL of a picture up to 2,048 bytes, and a link stops at 1,900 bytes of the encoded form. A picture whose URL is between the two is drawn with no link, and no scenario shows it. | specs/output-pane/spec.md > Requirement: A picture is a link to its URL — "The rules for the scheme, the encoded form and the length of a link SHALL apply to that URL." | Add a scenario: a picture whose URL has an encoded form of 1,901 bytes shows its placeholders in no link. Add its test to task 2.3. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | The second goal of the design holds for any two frames, but no invariant line names it, and the planned tests use only a few fixed frames. Wide characters make it harder: the ForcedWidth branch of the diff does not write the second cell of an old wide character again. | design.md > Goals / Non-Goals — "A frame that draws only a part of a link leaves no cell with a wrong link." | Add the goal as an invariant with a proptest in crates/mu-tui/tests/pane.rs, which already uses proptest: for any two texts with URLs, narrow and wide, the link of each cell after both frames is the link after a full draw of the second frame. |  | severity? should-fix 0.60 |  |
| R-13 | plan-edges | suggestion | in-change | A URL with a hidden character, such as U+202E, is in no scenario and not under Not covered. The pane removes the character, so a text link goes to a URL that the game did not send, which is the reason D2 gives to refuse U+FFFD. The URL of an image line still holds the character, so a picture and its text row can get different targets. | design.md > D2: What makes a link — "`clean` puts U+FFFD in the place of a control character, and with it the target is not the URL that the game sent." | Add a scenario that says what the link of such a URL is, or list it under Not covered. Say in D4 or task 2.3 that the link of a picture comes from the cleaned text of its image line. |  | severity? should-fix 0.71 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 1d5554a3e6cfe1930d4919359517aa6f362805f7 | 00f2590b6892fa9d2b4602731757bd91c8e636abee97264a12db3d474009c87e | 931d9b97c41d | changes-requested | 13 | 0 | 0 | 0 |  |

## Judge

judge: 26 questions, 0.001 USD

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

- plan-approach: The goal asks the design to say which part the Mac app can share. No requirement states that, because it is a statement of the design and not a behaviour. D1 answers it, and the requirement map gives D1 to `A URL in a line is a link`, so the intent map names that requirement.
- plan-approach: D3 does not say how the table of a frame gets from the render of a pane to `Links<B>`. `draw_frame` in `crates/mu-tui/src/run.rs` renders in a closure that cannot reach the backend, so the two need a shared handle.
- plan-approach: D4 puts the pane into the `id`, but `PaneState` holds no pane id today, and the unfinished line has no number. The author must choose both values.
- plan-approach: Line 608 of `docs/src/content/docs/guides/client.md` says that only `modal-backdrop`, `arrange-content` and `arrange-drop` add to the lines of a game. The part `link` makes that false, and task 4.1 does not name the sentence.
- plan-approach: The claim that `world-id` works on `crates/mu-server/src/images.rs` holds through its task 7.1, which changes each place that writes the field `mu.world`. No artifact of that change names the file.
- plan-approach: The limits of Ghostty and Rex, the state of the ratatui proposal and the behaviour of BeipMU are not in the repository, so they are not checked here.
- plan-edges: I1: Each target holds only the bytes 33 to 126 and at most 1,900 of them \| enforced at crates/mu-model/src/links.rs (new) \| boundary test each_target_is_printable_and_short, with a gap in ped-6
- plan-edges: I2: The client writes a sequence with a URL only for a link of the finder \| enforced at the target type of D2 and crates/mu-tui/src/links.rs (new) \| boundary test no_text_starts_a_link
- plan-edges: I3: No link is open after a draw \| enforced at crates/mu-tui/src/links.rs (new) \| boundary test each_draw_closes_its_link, with a gap in ped-7
- plan-edges: I4: Two URLs in the lines on the screen never have the same id \| enforced at D4 only, no invariant line \| boundary test Two lines with the same URL, with gaps in ped-2 and ped-3
- plan-edges: I5: No cell keeps a link of an older frame \| enforced at the mark in the symbol, D3 \| boundary test Another URL in the same cells, with gaps in ped-1 and ped-8
- plan-edges: I6: A URL that the 8 KiB limit cuts never has a link \| enforced at crates/mu-model/src/links.rs (new) \| boundary test A URL at the end of the searched text, with a gap in ped-5
- plan-edges: I7: A URL with a control character never has a link \| enforced at clean and the U+FFFD check of D2 \| boundary test A control character in a URL. The source of linkify 0.12.0 keeps U+FFFD inside a URL, so the check sees it.
- plan-edges: I8: The link never changes the style of a placeholder cell \| enforced at none for the readers of the cell \| boundary test A drawn picture, with a gap in ped-4
- plan-edges: I9: The part link never has a leader \| enforced at Part::has_leader in crates/mu-config/src/theme.rs \| boundary test A leader on a link
- plan-edges: The two MODIFIED requirements keep every scenario of the main specs. Only one sentence changes in each.
- plan-edges: No enforcement script exists for these invariants, so none was run. The behaviour of linkify and ratatui is read from the pinned sources.
- plan-fit: The other Reuse rows fit: `linkify` and `url` as in images.rs, `clean`, the forced width of `draw_text`, and `Part::SourceBar` for the theme part.
- plan-fit: The pinned termina `Osc` enum has no hyperlink variant, so a hand-written OSC 8 sequence repeats no library helper.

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
| openspec/changes/link-urls/design.md | b74ebab5487a157c5ce0c9254f18bb44b732a2b2 |  |
| openspec/changes/link-urls/explore.md | d8e33fb58ba6feeec0a5870f872038d1318e729c |  |
| openspec/changes/link-urls/proposal.md | 9ac95002001022b4dbcb89264f687e2e1c78c64c |  |
| openspec/changes/link-urls/specs/client-theme/spec.md | 218847cbcc6a4eb82ea0ea7867538cdbdc64a59a |  |
| openspec/changes/link-urls/specs/output-pane/spec.md | 025ed936579409c5daa6f8c28f80b558ecd2e664 |  |
| openspec/changes/link-urls/specs/terminal-client/spec.md | 4024545c332194c16538bf6c9925925330b35e19 |  |
| openspec/changes/link-urls/tasks.md | sha256:282f4ba39eddae97b649c65c8925e753d959b661f90cb862bacd5fb30e268fed |  |
