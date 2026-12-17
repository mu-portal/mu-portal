---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-17T01:05:09+00:00
head: 2d80291a4b1b475942ec9cedd86a83472f1f8193
round: 2
next_id: 20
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
| A crate between mu-client and mu-tui holds the screen rules, and it names no terminal crate. | goal | The crate of the screen rules links no terminal; A snapshot gives the present state |
| A crate is the unit of a layer, and ALLOWED_EDGES holds each edge, so a test enforces the layers. | goal | The crate of the screen rules links no terminal; The terminal client reaches the server through the screen rules |
| mu-tui reaches the server only through this layer and loses its edges to mu-client and mu-proto. | goal | The terminal client reaches the server through the screen rules |
| This layer is one concrete type; the terminal client and the native app are two callers of one API. | goal | The terminal client reaches the server through the screen rules; A snapshot gives the present state |
| The one trait at the top of this layer is the listener. | goal | A call does not wait for the listener; Each change has the next revision number |
| Only the binding crate names UniFFI. | goal | The crate of the screen rules links no terminal |
| Each type at the edge of this layer is one that a binding can carry: no stream, no borrowed data and no generic type. | goal | none |
| This layer gives text with style attributes; the width of a character, the wrap and the colors of the theme stay in the view. | goal | A line has a kind and no part of the theme; An older line takes the theme in use; The alert bar and the statusline notice do not come back |
| This layer does no drawing and reads no key; a view gives it a command or a text to send. | goal | A text runs a command or goes to the world in focus; A client adds its own commands; The crate of the screen rules links no terminal |
| snapshot() gives the present state with a revision number, the worlds, the focus, the layout, and for each pane its id and newest line number, with no line text. | goal | A snapshot gives the present state; Each change has the next revision number |
| lines(pane, before, n) gives one page of lines. | goal | A page gives lines by their number; The newest page holds the unfinished line |
| A listener gets each change with its revision number; the kinds are LinesAppended and Invalidated. | goal | Each change has the next revision number; New lines come with their text; Each other change names its parts; The load of a journal gives one change for its lines; The core counts the changes for the listener |
| After Invalidated, the caller takes the named parts again from a snapshot. | goal | Each other change names its parts |
| If the caller sees a gap in the revision numbers, it takes a new snapshot. | goal | Each change has the next revision number |
| A new crate, mu-model, sits between mu-client and the views. It holds the worlds, the focus, the sends, the layouts, the notices and the lines of each pane, the input history, the matches of the completion and the commands that every client needs. | what-changes | A snapshot gives the present state; A page gives lines by their number; A text runs a command or goes to the world in focus; A client adds its own commands; The core walks the history of a world; An edit of the layout has one owner; The sub-models of the terminal client keep their fields private |
| The crate has two parts: a state machine with no I/O, and a driver that performs the effects with mu-client. | what-changes | A call does not wait for the listener; Each change has the next revision number |
| A client uses the crate through one type, Core: snapshots, pages of lines, commands and texts, and a listener that gets each change with its revision number. | what-changes | A snapshot gives the present state; A page gives lines by their number; A text runs a command or goes to the world in focus; Each change has the next revision number |
| The terminal client uses that interface and no other way; its listener wakes its event loop. | what-changes | The terminal client reaches the server through the screen rules; An older line takes the theme in use |
| mu-tui loses its edges to mu-client and to mu-proto; its tests keep both as dev-dependencies. | what-changes | The terminal client reaches the server through the screen rules |
| mu-cli starts the core and gives it to the terminal client. | what-changes | The terminal client reaches the server through the screen rules; The verbs take the client rules from the client library |
| The entries of the groups Worlds, Panes and Layouts move, except the start of arrange mode, with the focus entries and alert-dismiss; a client adds its own entries to the same table. | what-changes | A text runs a command or goes to the world in focus; A client adds its own commands |
| BREAKING for a contributor: the rule for the three files of the screen rules goes, and a rule of the crate graph replaces it. | what-changes | The crate of the screen rules links no terminal |
| If the theme changes, each notice line and each system line takes the new leader and the new style at once. | what-changes | An older line takes the theme in use; The alert bar and the statusline notice do not come back |
| Nothing else changes: no key, command, text, default, limit or refusal. | what-changes | The alert bar and the statusline notice do not come back; The verbs take the client rules from the client library |
| The scroll position, the selection and the typed text stay in each client; a refused send hands the text back to the editor. | what-changes | A refused text waits for the client |
| The width of a character, the wrap, the colors of the theme and each drawing stay in each client. | what-changes | A line has a kind and no part of the theme |
| The keys, the modals, the mouse, arrange mode and the armed quit stay in each client. | what-changes | An edit of the layout has one owner; A client adds its own commands |
| The change keeps the two kinds of change; a text that comes back from a refused send is a part of the state. | what-changes | A refused text waits for the client; Each other change names its parts |
| While the journal loads, a listener gets no change for each line, and one change at the end that names each pane. | what-changes | The load of a journal gives one change for its lines |
| The snapshot holds no text of a line; the unfinished line comes with the page of the newest lines. | what-changes | The newest page holds the unfinished line |
| The terminal client copies the lines that it draws, as a native app must do. | what-changes | The terminal client reaches the server through the screen rules; An older line takes the theme in use |
| The change measures the cost of the copy and records it. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-3 | plan-approach | blocker | in-change | The goal's rule that each type at the edge of the layer is one a binding can carry has no requirement, so nothing checks it at verify. | .openspec.yaml > goal — "Each type at the edge of this layer is one that a binding     can carry: no stream, no borrowed data and no generic type" | Add a requirement to client-model or developer-workflow that each public argument and result of Core is owned, with no type parameter and no stream, with a scenario and a task that enforces it, or state that review alone enforces it. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | The proposal says the change records the measured cost of the copy, but no requirement and no read check carries the record; task 7.1 verifies with a cargo run only. | proposal.md > What Changes — "The change measures the cost of the copy and records it." | Add to task 7.1: Verify by a read of `docs/src/content/docs/decisions/client-layers.md`: the page gives the time of a page of 200 lines, of a snapshot and of a change, and the machine. |  | severity? should-fix 0.61 | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | D15 says that mu_model in CRATES makes its events reach the exporter, but CRATES feeds only the span layer; the metrics layer takes only the target mu::metrics. | design.md > D15: The counts of the listener — "`mu_model` joins the list `CRATES` of the telemetry, so its events reach the exporter." | In D15, say that the two metrics are events with the target METRICS_TARGET, as in crates/mu-client/src/telemetry.rs, and drop the reason given for CRATES or give the right one. |  |  | wrong-behaviour |
| R-6 | plan-approach | should-fix | in-change | D1 lists the third-party crates of mu-model without unicode-segmentation, but rank_words, which D1 moves to mu-model, splits graphemes with it; the boundary check then fails. | design.md > D1: The crate `mu-model` and its edges — "`ALLOWED_CRATES` gets a list for `mu-model`: `futures`, `nucleo-matcher`, `proptest`, `tokio` and `tracing`." | Add unicode-segmentation to the list of mu-model in D1 and task 1.1. |  | severity? blocker 0.77 | next-change |
| R-7 | plan-edges | should-fix | in-change | The property test of I1 and I2 is written in task 3.4, before the load (3.6), the commands (4.1, 4.2), the returned texts (4.4) and the edits (4.5) exist, and no later task widens its inputs. So it proves the scenario over server events only, and never runs a second Reset or a Resumed during a load, where D6 holds changes back. | specs/client-model/spec.md > Scenario: A state from a snapshot and the later changes — "any order of events of the server and commands of the client" | In task 3.6, add to the input strategy of `a_snapshot_and_the_later_changes_give_the_state` and `the_numbers_have_no_gap` (crates/mu-model/tests/changes.rs) a Reset with a journal, the replayed events, a second Reset during the load and a Resumed. In tasks 4.2, 4.4 and 4.5, add `send`, `run`, `take_returned` and `begin_edit`/`show_edit`/`end_edit` to the same strategy, and run `cargo nextest run -p mu-model --test changes --locked` in each. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | The test of the expiry feeds a tick at a time later than the end of the warning, which is inside the expired range. The time of the next expiry that the state gives to `drive` and the check that hides the notice must agree at the exact end; a test at a later time passes when they differ by one millisecond, and `drive` then wakes at a time when the notice still shows. | tasks.md > 3. The state — "The last one feeds a tick with a later time." | In task 3.5, make `an_expired_notice_names_the_notices` feed a tick at the next expiry that the state gives, minus 1 ms and then exactly at it, and assert no change at the first and a change that names the notices at the second, with no warning in the new snapshot. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | `lines` takes any `before` and any `count` from a client, but no planned test passes a `before` at or below the oldest kept number, `before` 0, or a count of 0. A window that scrolls to its top asks for exactly such a page after the core dropped old lines; a range from `before - count` to `before` that starts past its end panics under the lock of the core. | design.md > D2: One type for the client, and one for the driver — "pub fn lines(&self, pane: PaneId, before: Option<u64>, count: u32) -> Page;" | In task 2.1, add to crates/mu-model/tests/lines.rs the cases `a_page_before_the_oldest_line_is_empty` (100,010 lines, before 10 and before 5), `a_page_before_line_0_is_empty` and `a_count_of_0_gives_an_empty_page`, run by `cargo nextest run -p mu-model --test lines --locked`. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The snapshot gives the newest line number of each pane, but an empty pane has none: a new pane with no line, and a pane that a Reset cleared after line 9. No task fixes or tests the two numbers there, and D9 counts the scroll bar with them, so a newest number of `end - 1` underflows at 0. | specs/client-model/spec.md > Requirement: A snapshot gives the present state — "For each pane it SHALL hold the id, the number of the oldest line and the number of the newest line." | Name in D7 the two numbers of an empty pane (for example, no newest number, and the oldest number is the next one). In task 3.3, assert them in `no_world` and add `a_pane_that_a_reset_cleared` to crates/mu-model/tests/snapshot.rs: 10 lines, a Reset, then a snapshot. |  | severity? blocker 0.62 | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | D7 says a pane id is never used again, and the window of D9 keys its copied lines by pane and number, with each pane counting from 0. No task names where a pane id is made, and no invariant or test covers it; a reused id after a change of the layout makes a window keep the lines of the old pane. | design.md > D7: The numbers of the lines go on — "A pane gets an id that the core does not use again." | Add I7 to `## Invariants` with its enforcement point (the place in crates/mu-model/src/state/layout_set.rs that makes a pane id) and add the test `a_new_pane_gets_a_new_id` to crates/mu-model/tests/snapshot.rs in task 3.3: hide a pane, show a new one with the same name, and assert a new id. |  |  | wrong-behaviour |
| R-12 | plan-edges | should-fix | in-change | `a_late_step_changes_nothing` sends the late step while no edit runs. The requirement holds only if an ended id never names a later edit; the edge is a late step of an ended edit after the client began a new edit, which no test plans. | specs/client-model/spec.md > Requirement: An edit of the layout has one owner — "A step of an edit that ended SHALL change nothing." | In task 4.5, add `a_late_step_leaves_a_new_edit` to crates/mu-model/tests/layout_edit.rs: begin an edit, move the focus, begin a second edit, call `show_edit` and `end_edit(save)` with the first id, and assert the second edit and the layout did not change. |  |  | unmet-requirement |
| R-13 | plan-edges | should-fix | in-change | The rule of the private fields on the real source guards only that the joined list of files is not empty. Extended to two folders, a wrong root or prefix for `mu-model` reads no file of `src/state` and the rule passes; the probe tests that task 3.1 names scan given text and do not read the folder. | crates/mu-cli/tests/source_rules.rs:1103 — "assert!(!files.is_empty(), "no file of a sub-model");" | In task 3.1, make the real-source test assert for each folder on its own that it read the files of its sub-models (session, layout_set, notices and lines for `crates/mu-model/src/state`), run by `cargo nextest run -p mu-cli --test source_rules --locked`. |  |  | false-test |
| R-14 | plan-edges | should-fix | in-change | The requirement moves both the clock and the writer of a layout file out of `mu-tui`, and one list, `TUI_PARTS`, enforces both. Task 6.2 adds a probe for `layout_file` only, so `TUI_PARTS` left as `run` and `system_ms` passes every planned test. | specs/client-connection/spec.md > Requirement: The verbs take the client rules from the client library — "It SHALL take the clock and the writer of a layout file from `mu-model`." | In task 6.2, add `the_clock_from_mu_tui_is_reported` to crates/mu-cli/tests/source_rules.rs with the text `mu_tui::system_ms`, beside the test of `layout_file`. |  | severity? blocker 0.63 | false-test |
| R-15 | plan-edges | should-fix | in-change | When the full queue of D10 drops a change with lines, the next change with lines adds to the end of a window that misses the dropped lines. The snapshot holds no text, so the window must also fetch the lines past its newest copy. `a_gap_takes_a_new_snapshot` names only the snapshot, and no test drops a change with lines and checks the window. | design.md > D10: The listener of the terminal client is a bounded queue — "The event loop then sees a gap in the numbers and takes a new snapshot, as the contract says." | In task 5.2, add `a_dropped_line_change_fills_the_window` to crates/mu-tui/tests/update.rs: drop a change with lines, deliver the next one, and assert that the pane shows every line in order with no hole. |  |  | wrong-behaviour |
| R-16 | plan-fit | should-fix | in-change | layout_file and plan_message of mu-tui move to mu-model, but mu-server already holds the same two conversions. The design does not collapse them. | design.md > D2: One type for the client, and one for the driver — "`Setup`, `Port`, `Input`, `Effect`, `layout_file` and `plan_message` are the only public names that hold a type of `mu-p" | Put the pair in one crate that both mu-model and mu-server may depend on (such as mu-config or mu-proto), and have mu-server and mu-model call it. Or name the two copies in design.md with a task id that collapses them. |  |  | drift |
| R-17 | plan-approach | suggestion | in-change | D6 sends a change from an answer of the server at once during a load, so a refusal notice line goes out while the requirement says no change for a line during a load; no scenario covers it. | design.md > D6: The load of a journal holds its changes — "A change that comes from a command or from an answer of the server goes out at once." | Word the requirement as no change for a line of the journal, and add a scenario for a refused send during a load. |  | severity? should-fix 0.63 |  |
| R-18 | plan-approach | suggestion | in-change | D5 joins lines only to the last change of the outbox, so lines that go to two panes alternate and give one change per line, while the requirement asks one change per pane. | design.md > D5: Each change has one number, and a snapshot closes the open change — "If these three conditions hold, new lines join the last change of the outbox:" | Word the requirement as lines with no other change between them, or add a scenario with two lines in two panes that states the count of changes. |  |  |  |
| R-19 | plan-edges | suggestion | in-change | `Core::matches` takes a byte cursor from any client, and the moved code slices the text at it. A cursor inside a character or past the end panics under the lock of the core. No scenario covers it, and `## Not covered` does not list it. | design.md > D2: One type for the client, and one for the driver — "pub fn matches(&self, text: String, cursor: u32) -> Option<Matches>;" | Say in D2 that the cursor counts bytes and that one off a char boundary or past the end gives no matches. In task 4.3, add `a_cursor_inside_a_character_gives_no_matches` to crates/mu-model/tests/commands.rs. |  |  |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-16 | should-fix | deferred | The two copies exist today, and one shared copy needs a new dependency between crates, so it is its own change. | https://github.com/seanb4t/mu-portal/issues/614 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 1f04c1dcde8d48c22b794ae0bcd45b8d9700b781 | 0d160488b1aab6ad05c76d365d00338a403c02c2b7efd2147fd8b3fb2a006441 | accc4dc8f34e | changes-requested | 2 | 0 | 0 | 0 |  |
| 2 | plan | pass | 2d80291a4b1b475942ec9cedd86a83472f1f8193 | 54c33233cd40502e72428ace8437c204f3bd255c81cf92c805f87d2f766926e9 | accc4dc8f34e | changes-requested | 17 | 0 | 0 | 2 | The operator asked for the three plan agents, and round 1 stopped at the spec check before an agent ran. |

## Judge

judge: 34 questions, 0.002 USD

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

- plan-approach: The count of 19,463 test lines in the Context of design.md was not checked.
- plan-approach: The items under Not in this change of proposal.md are exclusions, so the intent map has no entry for them.
- plan-edges: I1: A snapshot and each later change give the state of a new snapshot \| enforced at crates/mu-model/src/outbox.rs \| boundary test a_snapshot_and_the_later_changes_give_the_state (inputs too narrow, ped-1)
- plan-edges: I2: Two changes in a row differ by one \| enforced at crates/mu-model/src/outbox.rs \| boundary test the_numbers_have_no_gap, a_command_with_no_effect_gives_no_change
- plan-edges: I3: A line number of a pane never names two lines \| enforced at crates/mu-model/src/state/lines.rs \| boundary test a_number_names_one_line, the_numbers_go_on_after_a_reset
- plan-edges: I4: The core holds no lock while the listener runs \| enforced at crates/mu-model/src/drive.rs \| boundary test a_listener_takes_a_snapshot, a_call_returns_while_the_listener_waits (a deadlock fails after 60 s by .config/nextest.toml)
- plan-edges: I5: A returned text goes to one caller one time \| enforced at crates/mu-model/src/state/session.rs \| boundary test a_second_take_gives_nothing
- plan-edges: I6: mu-model links no terminal crate \| enforced at crates/mu-cli/tests/workspace_boundary.rs (ALLOWED_CRATES and links over the resolved graph) \| boundary test model_to_ratatui_fails, mu_model_links_no_terminal
- plan-edges: I7: A page holds at most 1000 lines \| enforced at crates/mu-model/src/state/lines.rs \| boundary test a_page_holds_at_most_1000_lines
- plan-edges: I8: The core keeps the last 100,000 lines of a pane \| enforced at crates/mu-model/src/state/lines.rs \| boundary test the_oldest_lines_are_gone and the moved store_keeps_its_capacity_and_the_newest_line
- plan-edges: I9: A page before the oldest kept line, before 0 or of count 0 is empty \| enforced at crates/mu-model/src/state/lines.rs \| boundary test none (ped-3)
- plan-edges: I10: A pane id is never used again \| enforced at none \| boundary test none (ped-5)
- plan-edges: I11: A step of an ended edit changes nothing \| enforced at crates/mu-model/src/state/layout_set.rs \| boundary test a_late_step_changes_nothing, with no new edit (ped-6)
- plan-edges: I12: No line joins a change whose number a snapshot holds \| enforced at crates/mu-model/src/outbox.rs \| boundary test a_snapshot_closes_a_change
- plan-edges: I13: The released code of mu-tui names only mu-config and mu-model \| enforced at ALLOWED_EDGES and ALLOWED_DEV_EDGES \| boundary test tui_to_client_fails, a_test_of_the_tui_names_the_client
- plan-edges: I14: No field of a sub-model in the two folders is pub \| enforced at crates/mu-cli/tests/source_rules.rs \| boundary test the probes and the real-source test, which can pass on an empty folder (ped-7)
- plan-edges: I15: mu-cli names only mu_tui::run \| enforced at TUI_PARTS \| boundary test the_writer_of_a_layout_file_from_mu_tui_is_reported, none for system_ms (ped-8)
- plan-edges: I16: A window holds the lines of a pane in a row \| enforced at crates/mu-tui/src/window.rs \| boundary test none for a dropped change (ped-9)
- plan-edges: I17: A warning hides at exactly its end \| enforced at crates/mu-model/src/state/notices.rs and drive \| boundary test a_warning_goes_after_10_seconds of app.rs (9999 and 10000) stays; the new state test feeds a later time (ped-2)
- plan-edges: I18: The queue of the terminal client holds at most 1024 changes \| enforced at the listener of task 5.4 \| boundary test a_full_queue_drops_a_change
- plan-edges: I19: A window at the bottom keeps at most 2000 lines \| enforced at crates/mu-tui/src/window.rs \| boundary test a_window_at_the_bottom_keeps_2000_lines
- plan-edges: I20: No metric field holds a text \| enforced at crates/mu-model/src/telemetry.rs \| boundary test no_metric_holds_a_text
- plan-edges: No enforcement script was probed: every enforcement point of this change is a Rust test or code that does not exist yet, and running tests belongs to the controller.
- plan-edges: Past 10 findings, two suggestions were left out. property-candidate: the runs of a line (D8) lie on char boundaries, in order, with end at most the text length, for any game text; a proptest in the form of crates/mu-tui/tests/store.rs fits task 1.3. unlisted-edge: take_returned with no Held entry for a world that has a returned text, where the core must not treat the editor as empty.
- plan-fit: Reuse rows for the sub-models, sends, config retry, ansi walk, theme, rank_words and the test forms were read against the repository paths and fit.
- plan-fit: tasks.md was not read: the review of fit rests on design.md and the repository.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"verify tasks.md 7.5 a read check holds `Verify by a read of`, a path in backticks, a colon and a statement"] | resolved | resolved in round 2 from fixed 92eabf372c18a38cbec38767e820ecce0d12b6d6 | 1 |  |  | spec_check.py: verify tasks.md 7.5 a read check holds `Verify by a read of`, a path in backticks, a colon and a statement |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The screen rules of the terminal client name no terminal and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed 92eabf372c18a38cbec38767e820ecce0d12b6d6 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The screen rules of the terminal client name no terminal and proposal.md marks nothing BREAKING |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Each type at the edge of this layer is one that a binding can carry: no stream, no borrowed data and no generic type."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The goal's rule that each type at the edge of the layer is one a binding can carry has no requirement, so nothing checks it at verify. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The change measures the cost of the copy and records it."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? should-fix 0.61 | The proposal says the change records the measured cost of the copy, but no requirement and no read check carries the record; task 7.1 verifies with a cargo run only. |
| R-5 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D15: The counts of the listener"],"`mu_model` joins the list `CRATES` of the telemetry, so its events reach the exporter."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | D15 says that mu_model in CRATES makes its events reach the exporter, but CRATES feeds only the span layer; the metrics layer takes only the target mu::metrics. |
| R-6 | 2 | 2 | should-fix | in-change | next-change | ["artifact",["design.md","D1: The crate `mu-model` and its edges"],"`ALLOWED_CRATES` gets a list for `mu-model`: `futures`, `nucleo-matcher`, `proptest`, `tokio` and `tracing`."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? blocker 0.77 | D1 lists the third-party crates of mu-model without unicode-segmentation, but rank_words, which D1 moves to mu-model, splits graphemes with it; the boundary check then fails. |
| R-7 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Scenario: A state from a snapshot and the later changes"],"any order of events of the server and commands of the client"] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The property test of I1 and I2 is written in task 3.4, before the load (3.6), the commands (4.1, 4.2), the returned texts (4.4) and the edits (4.5) exist, and no later task widens its inputs. So it proves the scenario over server events only, and never runs a second Reset or a Resumed during a load, where D6 holds changes back. |
| R-8 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The state"],"The last one feeds a tick with a later time."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The test of the expiry feeds a tick at a time later than the end of the warning, which is inside the expired range. The time of the next expiry that the state gives to `drive` and the check that hides the notice must agree at the exact end; a test at a later time passes when they differ by one millisecond, and `drive` then wakes at a time when the notice still shows. |
| R-9 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: One type for the client, and one for the driver"],"pub fn lines(&self, pane: PaneId, before: Option<u64>, count: u32) -> Page;"] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | `lines` takes any `before` and any `count` from a client, but no planned test passes a `before` at or below the oldest kept number, `before` 0, or a count of 0. A window that scrolls to its top asks for exactly such a page after the core dropped old lines; a range from `before - count` to `before` that starts past its end panics under the lock of the core. |
| R-10 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A snapshot gives the present state"],"For each pane it SHALL hold the id, the number of the oldest line and the number of the newest line."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? blocker 0.62 | The snapshot gives the newest line number of each pane, but an empty pane has none: a new pane with no line, and a pane that a Reset cleared after line 9. No task fixes or tests the two numbers there, and D9 counts the scroll bar with them, so a newest number of `end - 1` underflows at 0. |
| R-11 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The numbers of the lines go on"],"A pane gets an id that the core does not use again."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | D7 says a pane id is never used again, and the window of D9 keys its copied lines by pane and number, with each pane counting from 0. No task names where a pane id is made, and no invariant or test covers it; a reused id after a change of the layout makes a window keep the lines of the old pane. |
| R-12 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: An edit of the layout has one owner"],"A step of an edit that ended SHALL change nothing."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | `a_late_step_changes_nothing` sends the late step while no edit runs. The requirement holds only if an ended id never names a later edit; the edge is a late step of an ended edit after the client began a new edit, which no test plans. |
| R-13 | 2 | 2 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/source_rules.rs",1103] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The rule of the private fields on the real source guards only that the joined list of files is not empty. Extended to two folders, a wrong root or prefix for `mu-model` reads no file of `src/state` and the rule passes; the probe tests that task 3.1 names scan given text and do not read the folder. |
| R-14 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"It SHALL take the clock and the writer of a layout file from `mu-model`."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? blocker 0.63 | The requirement moves both the clock and the writer of a layout file out of `mu-tui`, and one list, `TUI_PARTS`, enforces both. Task 6.2 adds a probe for `layout_file` only, so `TUI_PARTS` left as `run` and `system_ms` passes every planned test. |
| R-15 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The listener of the terminal client is a bounded queue"],"The event loop then sees a gap in the numbers and takes a new snapshot, as the contract says."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | When the full queue of D10 drops a change with lines, the next change with lines adds to the end of a window that misses the dropped lines. The snapshot holds no text, so the window must also fetch the lines past its newest copy. `a_gap_takes_a_new_snapshot` names only the snapshot, and no test drops a change with lines and checks the window. |
| R-16 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: One type for the client, and one for the driver"],"`Setup`, `Port`, `Input`, `Effect`, `layout_file` and `plan_message` are the only public names that hold a type of `mu-proto`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/614; reason: The two copies exist today, and one shared copy needs a new dependency between crates, so it is its own change. |  |  |  | layout_file and plan_message of mu-tui move to mu-model, but mu-server already holds the same two conversions. The design does not collapse them. |
| R-17 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D6: The load of a journal holds its changes"],"A change that comes from a command or from an answer of the server goes out at once."] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? should-fix 0.63 | D6 sends a change from an answer of the server at once during a load, so a refusal notice line goes out while the requirement says no change for a line during a load; no scenario covers it. |
| R-18 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D5: Each change has one number, and a snapshot closes the open change"],"If these three conditions hold, new lines join the last change of the outbox:"] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | D5 joins lines only to the last change of the outbox, so lines that go to two panes alternate and give one change per line, while the requirement asks one change per pane. |
| R-19 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: One type for the client, and one for the driver"],"pub fn matches(&self, text: String, cursor: u32) -> Option<Matches>;"] | fixed | c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | `Core::matches` takes a byte cursor from any client, and the moved code slices the text at it. A cursor inside a character or past the end panics under the lock of the core. No scenario covers it, and `## Not covered` does not list it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/client-model/.openspec.yaml | 5ff7b065149c5a61837eceb16fb35df6a9223137 |  |
| openspec/changes/client-model/clarify.md | 765721280e0516c1fc8a90d805f6f77f78f429df |  |
| openspec/changes/client-model/design.md | c04dd8d93ffa36f211b07213c9fa3e6ee898dc28 |  |
| openspec/changes/client-model/proposal.md | a1916c43fae3fd0b7d078a754e8daaaddd81dabb |  |
| openspec/changes/client-model/specs/client-connection/spec.md | f799a82c260bd93fda8b80c5879b5ff67fd55336 |  |
| openspec/changes/client-model/specs/client-model/spec.md | 7d81a5762ce484d81a96ff459ab86499b393c87b |  |
| openspec/changes/client-model/specs/client-notices/spec.md | 0d938f44adad723e7e50c3e98048a50a42398f3b |  |
| openspec/changes/client-model/specs/developer-workflow/spec.md | 04e0baf98738463c5bc67d10574ccf3585488f5d |  |
| openspec/changes/client-model/tasks.md | sha256:2cacbee68455d0b6cce2c30abc3a5e9885c1155147f7929cd41a6e09261129ca |  |
