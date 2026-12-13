---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T17:55:25+00:00
head: db864ca21b1f0a232a0e654135b3da8ea3dc022b
round: 2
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A notice says that a catch-up dropped text | MET | crates/mu-tui/src/update.rs:779 — "if entry.is_none() && printable(&key).is_some() {"; crates/mu-tui/src/update.rs:631 — "if !text.is_empty() {"; crates/mu-tui/src/update.rs:815 — "run.dropped = model.catch_up.is_some_and(\|run\| run.dropped);"; crates/mu-tui/src/update.rs:836 — ""typed text was dropped during the load, check the line before you send it","; crates/mu-tui/tests/update.rs:4449 — "assert!(says_dropped(&mut model));"; crates/mu-tui/tests/update.rs:4467 — "assert!(says_dropped(&mut model), "a Reset to {last}");"; crates/mu-tui/tests/update.rs:4485 — "assert!(!says_dropped(&mut model));" |  | 2 |
| The first send after dropped text is held | MET | crates/mu-tui/src/update.rs:1952 — "if std::mem::take(&mut model.next_send) == NextSend::Held {"; crates/mu-tui/src/update.rs:1956 — "&format!("not sent: typed text was dropped, {again} again to send"),"; crates/mu-tui/src/update.rs:1945 — "if let Some(parse) = command::parse(&text, text.len()) {"; crates/mu-tui/tests/update.rs:4493 — "assert_eq!(enter(&mut model), []);"; crates/mu-tui/tests/update.rs:4501 — "assert_eq!(enter(&mut model), send_of("secret"));"; crates/mu-tui/tests/update.rs:4516 — "assert_eq!(model.input(), "one\\ntwo");"; crates/mu-tui/tests/update.rs:4524 — "assert_ne!(run_command(&mut model, "/connect"), []);"; crates/mu-tui/tests/update.rs:4487 — "assert_eq!(enter(&mut model), send_of("look"));" |  | 2 |
| The client reads its input during a catch-up | MET | crates/mu-tui/src/update.rs:829 — "model.waiting.clear();"; crates/mu-tui/src/config.rs:197 — "self.waiting.clear();"; crates/mu-tui/src/update.rs:820 — "model.quit_arm = None;"; crates/mu-tui/tests/update.rs:4373 — "assert_eq!(model.input(), "hi");"; crates/mu-tui/tests/update.rs:4396 — "assert!(!effects.contains(&Effect::Quit), "{effects:?}");"; crates/mu-cli/tests/client.rs:319 — "assert_eq!(text, "marker");" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A line typed across the live point | crates/mu-tui/tests/update.rs: a_line_typed_across_the_live_point | covered | pass | 2 |
| A dropped paste | crates/mu-tui/tests/update.rs: a_dropped_paste_says_so | covered | pass | 2 |
| A second Reset | crates/mu-tui/tests/update.rs: a_second_reset_keeps_the_dropped_text (Reset to 1..2) | covered | pass | 2 |
| A Reset to an empty journal | crates/mu-tui/tests/update.rs: a_second_reset_keeps_the_dropped_text (Reset to 0) | covered | pass | 2 |
| Keys that type no text | crates/mu-tui/tests/update.rs: keys_that_type_no_text_drop_none | covered | pass | 2 |
| The first Enter | crates/mu-tui/tests/update.rs: the_first_send_after_dropped_text_is_held | covered | pass | 2 |
| Send as lines | crates/mu-tui/tests/update.rs: a_held_send_of_lines_keeps_the_lines | covered | pass | 2 |
| A command before the send | crates/mu-tui/tests/update.rs: a_command_leaves_the_held_send | covered | pass | 2 |
| A catch-up that dropped nothing | crates/mu-tui/tests/update.rs: keys_that_type_no_text_drop_none | covered | pass | 2 |
| A key sequence does not cross the live point | crates/mu-tui/tests/update.rs: no_key_crosses_the_live_point | covered | pass | 2 |
| A quit does not cross the live point | crates/mu-tui/tests/update.rs: no_key_crosses_the_live_point | covered | pass | 2 |
| A quit armed before the Reset | crates/mu-tui/tests/update.rs: a_quit_armed_before_the_reset | covered | pass | 2 |
| More mouse reports than the terminal holds | crates/mu-cli/tests/client.rs: a_thousand_mouse_reports_during_a_catch_up | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_line_typed_across_the_live_point)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_dropped_paste_says_so)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_second_reset_keeps_the_dropped_text)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_that_type_no_text_drop_none)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_first_send_after_dropped_text_is_held)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_held_send_of_lines_keeps_the_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_command_leaves_the_held_send)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_key_crosses_the_live_point)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quit_armed_before_the_reset)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_thousand_mouse_reports_during_a_catch_up)'`

## Dropped

None.

## Lens notes

- verify: All three tasks of tasks.md are done; no open-task finding.
- verify: Decisions D1, D2 and D3 match the code: the flag `dropped` sits beside `ended` in CatchUp and start_catch_up copies it; end_catch_up writes the warning after say_ended; submit takes next_send after the command parse and after world_to_send_to.
- verify: I1 is enforced at crates/mu-tui/src/update.rs submit (line 1952) and its test the_first_send_after_dropped_text_is_held exists at crates/mu-tui/tests/update.rs:4491.
- verify: keys_that_type_no_text_drop_none fails if the whole filter of dropped keys is removed, but each of its two parts (`entry.is_none()` and `printable`) masks the other for the keys of its scenario, none of which is printable. The scenario is still covered; no test pins the part of the sentence about a printable key that runs an entry.
- verify: unlisted-edge: a printable key that the panes keymap binds to an entry, pressed during a catch-up. The code at crates/mu-tui/src/update.rs:779 counts it as no dropped text, as the requirement says, but no scenario or test covers it.
- verify: The new wait in crates/mu-cli/tests/client.rs:286 waits for the hint `not sent: typed text was dropped`, which the client draws only after submit took the hold in its own model, so the next Enter meets NextSend::Goes. No unproven wait.
- verify: The change to the proptest no_input_acts_during_a_catch_up types `x` into both models so that both hold a send; it keeps the property comparable but no longer shows that an input without text leaves no hold. keys_that_type_no_text_drop_none covers that.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 75d6bb65afe31f46dffa3dc7013dfc6d387ff562 |
| crates/mu-tui/src/catch_up.rs | a48e49e216ad635c1217fcdf196630ba44b1a517 |
| crates/mu-tui/src/model.rs | f9ef9e828e5944a8c9290640846cb09b020b4edd |
| crates/mu-tui/src/update.rs | 1bbb9c6cdba5ed77d5bec5503b199bc64c46e4e8 |
| crates/mu-tui/tests/update.rs | 23b0b9b4c9098de8dba0e7ae1a7424f8a64883b7 |
| docs/src/content/docs/guides/client.md | c17e6426662a27fd2f69f8a93b723abbd9b054dd |
| openspec/changes/catchup-lost-input/.openspec.yaml | 16f89ac468c8d2caa6b1e1936d11877cbf778c1e |
| openspec/changes/catchup-lost-input/clarify.md | 39542e9e98f2a7b964aae197577a917b353e7cae |
| openspec/changes/catchup-lost-input/design.md | 98ac9c7ca547a5c184abfee681ddcad04d023d8f |
| openspec/changes/catchup-lost-input/proposal.md | e68ba2af32f44bf9c665354bac23bd4fc3d92bc6 |
| openspec/changes/catchup-lost-input/specs/terminal-client/spec.md | 16657ba3fdaa9e8ad1466de12971bc7b917ce3a8 |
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
