---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T18:10:28+00:00
head: ea120e11d484612c2ef3dc1e71b42d8f50c34226
round: 3
next_id: 1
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | cb3cd75f920b20121a83a08df2d47afbc1384d64 | e8e002880101be2d20ce70920889dc611c8c79a37f3bb5c72802b6995fe8d699 | 5b2be6450ff0 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | db864ca21b1f0a232a0e654135b3da8ea3dc022b | db14995b891b1e270c4cf0191a9afe2da4cf1467a2aa6f0b1d9eee9949cd5580 | 5b2be6450ff0 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | ea120e11d484612c2ef3dc1e71b42d8f50c34226 | 1b263d966a25b0c6678bc8798093da61b45680794a9ccd4ff3f4a1fbd36342ad | 79ba94723d62 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A notice says that a catch-up dropped text | MET | crates/mu-tui/src/update.rs:781 — "if entry.is_none() && printable(&key).is_some() {"; crates/mu-tui/src/update.rs:631 — "if !text.is_empty() {"; crates/mu-tui/src/update.rs:817 — "run.dropped = model.catch_up.is_some_and(\|run\| run.dropped);"; crates/mu-tui/src/update.rs:842 — ""typed text was dropped during the load, check the line before you send it","; crates/mu-tui/tests/update.rs:4465 — "stream(&mut model, reset_to(u64::from(last > 0), last));"; crates/mu-tui/tests/update.rs:4485 — "assert!(!says_dropped(&mut model));" |  | 3 |
| The first send after dropped text is held | MET | crates/mu-tui/src/update.rs:1961 — "let held = model.send_holds.remove(&Some(editor)) \| model.send_holds.remove(&None);"; crates/mu-tui/src/update.rs:1966 — "&format!("not sent: typed text was dropped, {again} again to send"),"; crates/mu-tui/src/update.rs:839 — "model.send_holds.insert(editor);"; crates/mu-tui/tests/update.rs:4498 — ".any(\|row\| row.contains("not sent") && row.contains("press enter again")),"; crates/mu-tui/tests/update.rs:4546 — "assert_eq!(enter(&mut model), []);"; crates/mu-tui/tests/update.rs:4560 — "assert_eq!(enter(&mut model), []);" |  | 3 |
| The client reads its input during a catch-up | MET | crates/mu-tui/src/update.rs:832 — "model.waiting.clear();"; crates/mu-tui/src/update.rs:822 — "model.quit_arm = None;"; crates/mu-tui/tests/update.rs:4373 — "assert_eq!(model.input(), "hi");"; crates/mu-cli/tests/client.rs:319 — "assert_eq!(text, "marker");" |  | 3 |
| Only quit acts during a catch-up | MET | crates/mu-tui/src/update.rs:789 — "Some(entry) if [EntryId::of("quit"), EntryId::of("leader")].contains(&entry) => {"; crates/mu-tui/src/update.rs:634 — "if model.too_small() \|\| model.catch_up.is_some() {"; crates/mu-tui/tests/update.rs:4364 — "assert_eq!(last, [Effect::Quit]);"; crates/mu-cli/tests/client.rs:311 — "assert_eq!(text, "marker");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A line typed across the live point | crates/mu-tui/tests/update.rs: a_line_typed_across_the_live_point | covered | pass | 3 |
| A dropped paste | crates/mu-tui/tests/update.rs: a_dropped_paste_says_so | covered | pass | 3 |
| A second Reset | crates/mu-tui/tests/update.rs: a_second_reset_keeps_the_dropped_text (case 2, 2) | covered | pass | 3 |
| A Reset to an empty journal | crates/mu-tui/tests/update.rs: a_second_reset_keeps_the_dropped_text (case 0, 0) | covered | pass | 3 |
| Keys that type no text | crates/mu-tui/tests/update.rs: keys_that_type_no_text_drop_none | covered | pass | 3 |
| The first Enter | crates/mu-tui/tests/update.rs: the_first_send_after_dropped_text_is_held | covered | pass | 3 |
| Send as lines | crates/mu-tui/tests/update.rs: a_held_send_of_lines_keeps_the_lines | covered | pass | 3 |
| A command before the send | crates/mu-tui/tests/update.rs: a_command_leaves_the_held_send | covered | pass | 3 |
| A send in another world | crates/mu-tui/tests/update.rs: a_send_in_another_world_leaves_the_held_send | covered | pass | 3 |
| A catch-up with no world in focus | crates/mu-tui/tests/update.rs: a_load_with_no_world_in_focus_holds_the_first_send | covered | pass | 3 |
| A catch-up that dropped nothing | crates/mu-tui/tests/update.rs: keys_that_type_no_text_drop_none | covered | pass | 3 |
| A key sequence does not cross the live point | crates/mu-tui/tests/update.rs: no_key_crosses_the_live_point | covered | pass | 3 |
| A quit does not cross the live point | crates/mu-tui/tests/update.rs: no_key_crosses_the_live_point | covered | pass | 3 |
| A quit armed before the Reset | crates/mu-tui/tests/update.rs: a_quit_armed_before_the_reset | covered | pass | 3 |
| More mouse reports than the terminal holds | crates/mu-cli/tests/client.rs: a_thousand_mouse_reports_during_a_catch_up | covered | pass | 3 |
| Quit during a catch-up | crates/mu-cli/tests/client.rs: quit_during_a_catch_up | covered | pass | 3 |
| Keys, a paste and the mouse do nothing | crates/mu-cli/tests/client.rs: input_during_a_catch_up_is_lost | covered | pass | 3 |
| A key sequence of quit | crates/mu-tui/tests/update.rs: a_key_sequence_quits_during_a_catch_up | covered | pass | 3 |
| Another key cancels the quit | crates/mu-tui/tests/update.rs: another_key_cancels_the_quit_of_a_catch_up | covered | pass | 3 |
| The hint with a text that waits | crates/mu-tui/tests/app.rs: the_box_counts_the_texts_that_wait | covered | pass | 3 |
| Keys act after the live point | crates/mu-tui/tests/update.rs: keys_act_after_the_live_point | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_thousand_mouse_reports_during_a_catch_up)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=input_during_a_catch_up_is_lost)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_during_a_catch_up)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_box_counts_the_texts_that_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_command_leaves_the_held_send)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_dropped_paste_says_so)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_held_send_of_lines_keeps_the_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_key_sequence_quits_during_a_catch_up)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_line_typed_across_the_live_point)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_load_with_no_world_in_focus_holds_the_first_send)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quit_armed_before_the_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_second_reset_keeps_the_dropped_text)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_send_in_another_world_leaves_the_held_send)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=another_key_cancels_the_quit_of_a_catch_up)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_act_after_the_live_point)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_that_type_no_text_drop_none)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_key_crosses_the_live_point)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_first_send_after_dropped_text_is_held)'`

## Dropped

None.

## Lens notes

- verify: keys_that_type_no_text_drop_none passes if either half of the condition at crates/mu-tui/src/update.rs:781 (entry.is_none() or printable) is removed, because every key of the scenario is both bound and not printable. The scenario holds either way. No scenario has an unbound key that types no character, such as F5.
- verify: Decisions D1, D2, D3 match the code: the flag dropped in CatchUp is copied by start_catch_up (update.rs:817), the warning comes after say_ended (update.rs:834-843), and submit reads send_holds after the command parse and world_to_send_to (update.rs:1952-1961).
- verify: I1 holds: the hold is enforced in submit of crates/mu-tui/src/update.rs, and the test the_first_send_after_dropped_text_is_held exists in crates/mu-tui/tests/update.rs:4491.
- verify: The waits of first_text_after (crates/mu-cli/tests/client.rs:274) read the client screen for the hint of the held send before the second Enter, so they prove the state in the client under test.
- verify: unlisted-edge: a hold of an editor whose world leaves the list of the worlds stays in send_holds with no send to end it. No requirement gives a wrong result on it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 6b301d3d6ea3b8e1fe3c9e57a4bdccd5afd80117 |
| crates/mu-tui/src/catch_up.rs | f8b720b73f5c7be020470a00aefa04c327ffccae |
| crates/mu-tui/src/model.rs | 5f4b44aea3497a9fcb6cb14da9a8735b6e75059d |
| crates/mu-tui/src/update.rs | 0e21fb3de1c1b25dca866dd819fc58753551d3fe |
| crates/mu-tui/tests/update.rs | 301c70f12362845d692e349cc44bf7eb45f38ce1 |
| docs/src/content/docs/architecture/terminal-client.mdx | 077a41a47c8dcc62501021b439ff5e5bc556aba1 |
| docs/src/content/docs/guides/client.md | 5dc840ebbc41beac2af546d9bac6441e847c0cee |
| openspec/changes/catchup-lost-input/.openspec.yaml | 16f89ac468c8d2caa6b1e1936d11877cbf778c1e |
| openspec/changes/catchup-lost-input/clarify.md | 39542e9e98f2a7b964aae197577a917b353e7cae |
| openspec/changes/catchup-lost-input/design.md | 4c2b0ceabbd701cce9c652b90f3174d37057081f |
| openspec/changes/catchup-lost-input/proposal.md | ca82de4db04c32fdb90bfbe4fdaf3c9198a0a216 |
| openspec/changes/catchup-lost-input/specs/terminal-client/spec.md | ba796f7357e1d2ca4782eeaa85c2e6068d19fdff |
| openspec/changes/catchup-lost-input/tasks.md | sha256:8fe1c2e8ad5c0c10cf0e37edadf216f3d6cf05ea849de13cdac5573b6b234006 |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head cb3cd75f920b20121a83a08df2d47afbc1384d64.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
