---
verdict: approve
phase: implementation
reviewed_at: 2026-12-29T21:52:10+00:00
head: 08a0159cb5539b9f6f061867a49aedb96e588cef
round: 3
next_id: 8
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
| 1 | plan | pass | 39b4f67bd50c1bae0eedf968fc2c318d01d3ae70 | 0fb8187c72559f003bddec429ecb0233932c9b5ca8c1daacedbb8bc0f1acbf0e | 003c65412ebb | approve-with-notes | 7 | 0 | 0 | 0 |  |
| 2 | implementation | pass | b7860867c94127d26ec4db01be09c0736444a1a2 | 5cffc6ba24104f1fb9c1532858a94b4d3a5f5f8f10acc40ef9952ceb4fde8492 | 7a3e0cd5d241 | approve | 0 | 0 | 0 | 7 |  |
| 3 | implementation | pass | 08a0159cb5539b9f6f061867a49aedb96e588cef | 5cffc6ba24104f1fb9c1532858a94b4d3a5f5f8f10acc40ef9952ceb4fde8492 | 7a3e0cd5d241 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The entries of a pane tab are in the group Blocks | MET | crates/mu-tui/src/dictionary.rs:15 — "(Group::Blocks, &["block", "pane", "pane-tab", "output"]),"; crates/mu-tui/src/registry.rs:501 — "shared(Group::Blocks, "pane-tab-prev"),"; crates/mu-model/src/commands.rs:165 — ""pane-tab-prev","; crates/mu-config/src/entries.rs:227 — "takes("pane-tab-prev"),"; crates/mu-tui/src/update.rs:1378 — "Run::Entry(entry, arg) => {"; crates/mu-tui/tests/app.rs:10392 — "for name in ["pane-tab-next ", "pane-tab-prev ", "pane-tab-send "] {"; crates/mu-tui/tests/keymap.rs:835 — "(groups_of("pane-tab"), groups_of("tab")),"; crates/mu-tui/tests/keymap.rs:354 — "assert_eq!(kinds, [Some((ArgKind::Block, false)); 2]);"; crates/mu-config/tests/keys.rs:920 — "assert_eq!(sends, [""; 0]);"; crates/mu-cli/tests/client.rs:6409 — "("alpha/aria", "page Bob=see you")" |  | 3 |
| A step of a tab needs the shown tab | MET | crates/mu-model/src/commands.rs:335 — "Command::TabNext(_) \| Command::TabPrev(_) \| Command::TabFront(_) => Self::Tab,"; crates/mu-model/src/commands.rs:520 — "let holds = self.layouts.has_id(self.focused_name(), seen.layout)"; crates/mu-model/src/tab_commands.rs:118 — "self.front_tab(block) == shown.map(\|shown\| shown.tab)"; crates/mu-model/tests/seen.rs:1037 — "assert_eq!(rig.changed(), [], "{command:?}");"; crates/mu-model/tests/seen.rs:1051 — "["all", "[chan-public]", "chan-weather"]"; crates/mu-tui/tests/update.rs:6130 — "(Some("alpha/aria"), "[pages] \| all [bryn:Bob]", ""),"; crates/mu-model/tests/seen.rs:1310 — "assert_eq!(tab_names(&rig, "comms"), ["all", "[bryn:Bob]"]);"; crates/mu-model/tests/seen.rs:1333 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-weather"]);"; crates/mu-model/tests/seen.rs:1155 — "assert_eq!(tab_names(&rig, "dm"), ["all", "[Bob]", "Carol"]);" |  | 3 |
| A command says which pane has the scroll keys | MET | crates/mu-tui/src/model.rs:442 — "scroll: geometry::scroll_front(self),"; crates/mu-tui/src/model.rs:449 — "self.core.run(self.seen_now(), command);"; crates/mu-tui/src/update.rs:1676 — "let sent = model.core().send(model.seen_now(), text, mode);"; crates/mu-model/src/tab_commands.rs:59 — "let scrolled = seen.scroll.as_ref().filter(\|block\| has_tabs(block));"; crates/mu-model/tests/seen.rs:1119 — "assert_eq!(tab_names(&rig, "dm"), ["all", "[Bob]"]);"; crates/mu-model/tests/seen.rs:1129 — "assert_eq!(tab_names(&rig, "chat"), ["all", "[chan-public]"]);"; crates/mu-model/tests/seen.rs:1141 — "assert_eq!(tab_names(&rig, "chat"), ["all", "[chan-public]"]);"; crates/mu-tui/tests/update.rs:6058 — "assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_CAROL]);"; crates/mu-tui/tests/update.rs:6088 — "assert_eq!(title_row(&mut model, "dm"), format!("chat {DM_BOB}"));" |  | 3 |
| The default sequences of the panes | MET | crates/mu-config/src/default-keys.toml:65 — ""leader t p" = "pane-tab-prev""; crates/mu-config/src/default-keys.toml:64 — ""leader t n" = "pane-tab-next""; crates/mu-model/src/commands.rs:601 — "self.tab_step(seen, name.as_deref(), "pane-tab-prev", false);"; crates/mu-tui/tests/update.rs:6187 — ""[comms] \| all chan-public [chan-weather]""; crates/mu-tui/tests/update.rs:6175 — ""[comms] \| all [chan-public] chan-weather""; crates/mu-tui/tests/app.rs:8635 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/app.rs:8652 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:8659 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:8470 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:8478 — "assert!(top.starts_with("[alpha/aria] "), "{top}");"; crates/mu-tui/tests/app.rs:8667 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";"; crates/mu-tui/tests/app.rs:10178 — "assert_eq!(reversed_titles(&mut app), ["[chat]"]);"; crates/mu-tui/tests/app.rs:2108 — "assert_eq!(top(&mut app), "alpha/aria beta/bryn [gamma/gil]");"; crates/mu-tui/tests/arrange.rs:1062 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:2027 — "assert_eq!(last_row_at(&mut app, 74), NO_PICK);" |  | 3 |
| The entry pane-tab-next shows the next tab | MET | crates/mu-model/src/tab_commands.rs:59 — "let scrolled = seen.scroll.as_ref().filter(\|block\| has_tabs(block));"; crates/mu-model/src/state/tabs.rs:72 — "self.front = (self.front + by) % count;"; crates/mu-tui/src/model.rs:442 — "scroll: geometry::scroll_front(self),"; crates/mu-tui/tests/update.rs:5912 — "assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_BOB]);"; crates/mu-tui/tests/update.rs:5921 — "assert_eq!(both_titles(&mut model), [CHAT_PUBLIC, DM_ALL]);"; crates/mu-tui/tests/update.rs:6139 — "assert!(pane_shows(&mut model, "main", "no tabs"));" |  | 3 |
| The entry pane-tab-prev shows the tab before | MET | crates/mu-model/src/commands.rs:601 — "self.tab_step(seen, name.as_deref(), "pane-tab-prev", false);"; crates/mu-model/src/state/tabs.rs:71 — "let by = if forward { 1 } else { count - 1 };"; crates/mu-tui/tests/update.rs:5934 — ""[comms] \| all chan-public [chan-weather]","; crates/mu-tui/tests/update.rs:5946 — "assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_CAROL]);"; crates/mu-tui/tests/update.rs:5954 — "assert_eq!(title_row(&mut model, "comms"), "[comms] \| [all]");"; crates/mu-tui/tests/update.rs:5963 — ""the screen shows no tabs, so /pane-tab-prev changed nothing"," |  | 3 |
| A tab step takes the name of a pane | MET | crates/mu-model/src/tab_commands.rs:65 — "let named = BlockName::new(text)"; crates/mu-config/src/entries.rs:227 — "takes("pane-tab-prev"),"; crates/mu-tui/tests/update.rs:5971 — "assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_BOB]);"; crates/mu-tui/tests/update.rs:5987 — "assert_eq!(reversed(&drawn(&mut model, 80, 24)), "[dm]");"; crates/mu-tui/tests/update.rs:5994 — "assert_eq!(title_row(&mut model, "dm"), DM_BOB);"; crates/mu-cli/tests/client.rs:6454 — "title_is(&client, "dm", title).await;" |  | 3 |
| A tab step with a name that has no tabs in front gives a warning | MET | crates/mu-model/src/tab_commands.rs:72 — "Err(step_behind(text, entry))"; crates/mu-model/src/texts.rs:53 — "format!("no block on the screen is named {name}, so /{entry} changed nothing")"; crates/mu-tui/tests/update.rs:5903 — "assert_eq!(alert.trim_end(), support::warning(text));"; crates/mu-tui/tests/update.rs:6019 — ""dm is behind another block, so /pane-tab-next changed nothing","; crates/mu-model/tests/seen.rs:1187 — "format!("{reason}, so /{entry} changed nothing")" |  | 3 |
| The single keys of the tab step | MET | crates/mu-config/src/default-keys.toml:43 — ""alt+period" = "pane-tab-next""; crates/mu-config/src/default-keys.toml:44 — ""alt+," = "pane-tab-prev""; crates/mu-tui/tests/update.rs:6198 — "assert_eq!(titles, [CHAT_PUBLIC, CHAT_WEATHER, CHAT_PUBLIC]);"; crates/mu-tui/tests/update.rs:6199 — "assert_eq!(model.input(), "");"; crates/mu-cli/tests/client.rs:6465 — "title_is(&client, "chat", "[chat] \| all chan-public [chan-weather]").await;" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The help lists the entries of a tab | crates/mu-tui/tests/app.rs: the_help_lists_the_entries_of_a_tab | covered | pass | 3 |
| The dictionary holds the noun | crates/mu-tui/tests/keymap.rs: the_entries_of_a_tab_are_in_blocks | covered | pass | 3 |
| No default key sends a text | crates/mu-config/tests/keys.rs: no_default_key_sends_a_text | covered | pass | 3 |
| The layout changed before a step | crates/mu-model/tests/seen.rs: the_layout_changed_before_a_tab_step | covered | pass | 3 |
| Two steps from one snapshot | crates/mu-model/tests/seen.rs: two_tab_steps_from_one_snapshot | covered | pass | 3 |
| The first list between a command and its Enter | crates/mu-tui/tests/update.rs: the_first_list_between_a_command_and_its_enter | covered | pass | 3 |
| A click on a tab after a change of the current world | crates/mu-model/tests/seen.rs: a_click_on_a_tab_after_a_change_of_the_current_world | covered | pass | 3 |
| The pane of another world | crates/mu-model/tests/seen.rs: the_pane_of_another_world | covered | pass | 3 |
| Two steps of a named pane from one snapshot | crates/mu-model/tests/seen.rs: two_steps_of_a_named_pane_from_one_snapshot | covered | pass | 3 |
| The shown pane has tabs | crates/mu-model/tests/seen.rs: the_shown_pane_has_tabs | covered | pass | 3 |
| The shown pane has no tabs | crates/mu-model/tests/seen.rs: the_shown_pane_has_no_tabs | covered | pass | 3 |
| The client gives no block | crates/mu-model/tests/seen.rs: the_client_gives_no_block | covered | pass | 3 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 3 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | partial | pass | 3 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 3 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 3 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 3 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 3 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 3 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 3 |
| The leader gives the scroll keys to the next pane | crates/mu-tui/tests/app.rs: the_leader_gives_the_scroll_keys_to_the_next_pane | covered | pass | 3 |
| The leader switches to a place | crates/mu-tui/tests/app.rs: the_leader_switches_to_a_place | covered | pass | 3 |
| The leader steps a tab back | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab_back | covered | pass | 3 |
| Step through the tabs | crates/mu-tui/tests/update.rs: step_through_the_tabs | covered | pass | 3 |
| Two panes with a group | crates/mu-tui/tests/update.rs: two_panes_with_a_group | covered | pass | 3 |
| No pane with a group | crates/mu-tui/tests/update.rs: no_pane_with_a_group | covered | pass | 3 |
| The pane with the scroll keys | crates/mu-tui/tests/update.rs: the_pane_with_the_scroll_keys | covered | pass | 3 |
| The pane with the scroll keys has no tabs | crates/mu-tui/tests/update.rs: the_pane_with_the_scroll_keys_has_no_tabs | covered | pass | 3 |
| Step back through the tabs | crates/mu-tui/tests/update.rs: step_back_through_the_tabs | covered | pass | 3 |
| A step back in the pane with the scroll keys | crates/mu-tui/tests/update.rs: a_step_back_in_the_pane_with_the_scroll_keys | covered | pass | 3 |
| A step back with only the tab all | crates/mu-tui/tests/update.rs: a_step_back_with_only_the_tab_all | covered | pass | 3 |
| A step back with no pane with a group | crates/mu-tui/tests/update.rs: a_step_back_with_no_pane_with_a_group | covered | pass | 3 |
| A step of the second pane | crates/mu-tui/tests/update.rs: a_step_of_the_second_pane | covered | pass | 3 |
| A step back of the second pane | crates/mu-tui/tests/update.rs: a_step_back_of_the_second_pane | covered | pass | 3 |
| Another pane has the scroll keys | crates/mu-tui/tests/update.rs: another_pane_has_the_scroll_keys | covered | pass | 3 |
| A pair of keys for each pane | crates/mu-cli/tests/client.rs: a_pair_of_keys_for_each_pane | covered | pass | 3 |
| The name in capital letters | crates/mu-tui/tests/update.rs: the_name_in_capital_letters | covered | pass | 3 |
| No block has the name | crates/mu-tui/tests/update.rs: no_block_has_the_name | covered | pass | 3 |
| The block is behind another one | crates/mu-tui/tests/update.rs: the_block_is_behind_another_one | covered | pass | 3 |
| The block has no group | crates/mu-tui/tests/update.rs: the_block_has_no_group | covered | pass | 3 |
| A text that is no name of a block | crates/mu-tui/tests/update.rs: a_text_that_is_no_name_of_a_block | covered | pass | 3 |
| Forward and back with the default keys | crates/mu-tui/tests/update.rs: forward_and_back_with_the_default_keys | covered | pass | 3 |
| A layer turns a default key off | crates/mu-cli/tests/client.rs: a_layer_turns_a_default_key_off | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `git merge-base --is-ancestor origin/main HEAD` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli -p mu-tui -p mu-config --locked -E 'binary(keys) | test(/^(forward_and_back_with_the_default_keys|the_leader_steps_a_tab|the_leader_steps_a_tab_back|a_pair_of_keys_for_each_pane|a_layer_turns_a_default_key_off)$/)'` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `.agents/skills/brand-compliance/rubric.py --base origin/main` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_entries_of_a_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_entries_of_a_tab_are_in_blocks)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=no_default_key_sends_a_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_layout_changed_before_a_tab_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_tab_steps_from_one_snapshot)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_first_list_between_a_command_and_its_enter)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_click_on_a_tab_after_a_change_of_the_current_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_pane_of_another_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_steps_of_a_named_pane_from_one_snapshot)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_shown_pane_has_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_shown_pane_has_no_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_client_gives_no_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_gives_the_scroll_keys_to_the_next_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_switches_to_a_place)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=step_through_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=two_panes_with_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_pane_with_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_pane_with_the_scroll_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_pane_with_the_scroll_keys_has_no_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=step_back_through_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_step_back_in_the_pane_with_the_scroll_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_step_back_with_only_the_tab_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_step_back_with_no_pane_with_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_step_of_the_second_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_step_back_of_the_second_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=another_pane_has_the_scroll_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_pair_of_keys_for_each_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_name_in_capital_letters)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_block_has_the_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_block_is_behind_another_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_block_has_no_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_text_that_is_no_name_of_a_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=forward_and_back_with_the_default_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_turns_a_default_key_off)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 5.1, 5.2 and 5.3 hold: each of the seven pages and the change note makes its statement.
- verify: No scenario runs pane-tab-send from the entry view. The code path was read: Run::Step opens the argument step, and Run::Entry runs the entry with its text.
- verify: The test the_layout_changed_before_a_tab_step is not masked by the check of the shown tabs: the new configuration stamps no layout id, so the old tabs stay, and only LayoutSet::has_id refuses the step.
- verify: The read checks of tasks.md and the tests that serve only the requirements of the other batches are left to those batches.
- verify: The test the_leader_starts_arrange_mode is older than this change and checks the mode, not the last row. The sequence and the text of the row each have a test that fails without them, so the requirement stays MET.
- verify: The rows `leader` of default-keys.toml were compared with the list of the requirement one by one. They hold each named sequence and no other one.
- verify: No single test compares the whole set of the `leader` sequences with the list of the requirement. The word `only` rests on the read of the file.
- verify: a_step_back_with_only_the_tab_all reads a title that also shows before the step. It fails for a step that leaves the range of the tabs, and a_step_and_a_step_back covers a pane with one tab in the core too.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge them.
- verify: Each new test of the built binary waits for a title that the client draws from the layout of clients/global.toml. Model::sync takes the layout and the bindings of one snapshot together, so the wait proves the keymap too.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["design.md","D2: `Seen` says which block has the scroll keys"],"The terminal client fills the field in one new method, `Model::shown` in `crates/mu-tui/src/model.rs`"] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  | severity? blocker 0.78 | D2 calls `Model::shown` a new method, but `Model` already has a method `shown` in the same file with another signature and three callers. Task 3.1 as written does not compile. |
| R-2 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One function chooses the pane"],"`has_its_tabs` and the step both call it."] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | No planned test tells whether the check of the shown tabs reads the pane that the step takes. Each planned step gives a shown value that already names each pane with tabs, so the check of the named panes hides a check that still reads the first pane. |
| R-3 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A command says which pane has the scroll keys"],"a client SHALL give the block in front of its pane that has the scroll keys, or none"] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | No planned test has the scroll keys at a stack whose block in front differs from the block that `scroll-next` stored or from the block of the world. A `Model::shown` that gives `scroll_block` or the world block passes each planned test and steps the wrong pane. |
| R-4 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: `Seen` says which block has the scroll keys"],"from `scroll_place` and `front` of `crates/mu-tui/src/geometry.rs`. `Model::run` and the send of the editor both call it"] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | Model::shown would compute the block in front of the scroll-key pane again. The scroll function of update.rs already does it, and the design does not name that block. |
| R-5 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D3: One function chooses the pane"],"A block that is not in front of its stack is `behind another block`."] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | step_block must tell whether a named block is behind its stack. That test is a local closure of grouped_blocks, and the design does not say to share it. |
| R-6 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"A step forward and then a step back in the same pane give the tab of before, for each number of tabs."] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | I2 is a round trip for each number of tabs, but its test names only the counts 1, 2 and 33, and no tab in front at the start. The two wraps, from the last tab and from the tab `all`, are the edges of the index. |
| R-7 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D3: One function chooses the pane"],"In each other case, it takes the first of `grouped_blocks`."] | resolved | resolved in round 2 from fixed 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  | severity? should-fix 0.60 | No scenario and no line of Not covered names a step with no name after the block in front of the scroll pane changed in the core. The layout id does not change with the front of a stack, so the step goes to the first pane with tabs, which is not the pane that the user saw. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-155909.214.yaml | f7d60cd2a4af835c13ff23dd3a97c49d8eccec12 | sha256:2bfd0f26ede8cacf08346c3d7e306227c51d04334f0d22a21a00382e0506ba16 |
| crates/mu-cli/tests/client.rs | 9c928614130a5fb1a01e49bd2ee4980ef3bbee28 | sha256:3dcd9d2b2c28a7127f833be8c01d9eacd95ef92d6e0037e1b18c10eb369081e8 |
| crates/mu-config/src/default-keys.toml | dd4a2c4b08d8200ed0e9456ffc26d0d7b31256db | sha256:173dad1cce7733d8004de474bb3f27a7cf70c6b0dfab0478526f6479070d1090 |
| crates/mu-config/src/entries.rs | 9d0294972f0890d65284a4d603a25b861aa4c9d7 | sha256:70d6340cffd95d2f828bf91b1a04b3b0216d9c0ec9e5fa4ffe608948f78c0a4f |
| crates/mu-model/src/commands.rs | 345adfac756c6dcb6de31cbfadda257a0f31e8e9 | sha256:bad5c0248ea00c6a1a4175aff3bea05e2e13947dbc1a7831db76af037b102da9 |
| crates/mu-model/src/core.rs | baa414ca7433297deef412ede01cb797dec5b7f5 | sha256:6d5a3eda7ff11e00e7432e3a0af4158519845dc2b3012be1de4e3f468a0cf4c5 |
| crates/mu-model/src/edge.rs | bd5c9e91ab9d3bc481cef0dcd8c3f318f381eabf | sha256:7d0a457cbc9f2c513c785f262396808b5f4a1da4aed9afc2bea161224311540d |
| crates/mu-model/src/key.rs | a123b16873383e01704104ceecea13072badf4f4 | sha256:d1401fec60f816d25ba6cbde69f8e3eff07f79f296f1123e6c72d8d159f30df7 |
| crates/mu-model/src/state/tabs.rs | 82ab04c72c1f16d0d8363d4c2a195ce88f637430 | sha256:e5b2eb1414437a0cf1a5b80f629cc60caf394407d54b94105d938a780e5e34a0 |
| crates/mu-model/src/tab_commands.rs | bedd1f6e87c97f88b62c38dbb42a763860b043be | sha256:59b8c6af9ac4487ed5ab0afbb75b1dd790c139ed376a2ace7c901bdb965627b7 |
| crates/mu-model/src/texts.rs | af2b461600c1d299c48a679de983d2d60bbab9cf | sha256:68a6222e6f4707ed1da1f96b6136d2bac2094930d55d5fdddfdf1dfe4c110385 |
| crates/mu-model/tests/rename.rs | 3864c5d56a8c7ce13d76c23213b66e736a1cdce0 | sha256:5afc94c27712703c3def7dd6ec2d70dbe50a95b54842b09ae57fd4ee5158c33b |
| crates/mu-model/tests/seen.rs | 75c8eb14c11b1f044fc4bcf0b76dc905a339d5d9 | sha256:9d3f1e7d9347c259ea85797f6529ba3f85916e968a283d8ed12a6f03baf34486 |
| crates/mu-tui/src/geometry.rs | c483218ad381cbb015a0dd768a6ad84f5d15af40 | sha256:de56d40c431e3226011c1761fc120eaa8cda530d0ab2cb12aa4d06c2b0527ebf |
| crates/mu-tui/src/model.rs | 3a6ec435d324f7af8c403977f7c3ccf39f524bac | sha256:4fac824c4a2e4e71a6ada0d2eb47e78f8104d6de3f7c13aa525baf39b0aa1c68 |
| crates/mu-tui/src/registry.rs | 4403ac66c726402a99909d66f912ccc1742b0177 | sha256:df4b4674bc3bf1146ffbe447585eacf32f3b1210f32ef025f18ad40dff824909 |
| crates/mu-tui/src/update.rs | e754d2c4b647c74d6c31c70fd7c3ce243a7af924 | sha256:bb27ed39bf5f17cef32005f17f9b6b9913e1320fd631942cdea70cb94d476603 |
| crates/mu-tui/tests/app.rs | 0a621bfc87989bc8b8902461d8b6fb5d28d65a5a | sha256:01fc034c264bbb2be36b7901ab560bc992fcba75f715aef43a936b485d9f3ea9 |
| crates/mu-tui/tests/keymap.rs | 83162974879e489dd9a75917424b24b6d5dbd1a8 | sha256:b6533647a3cdeba54563327b0d3d2ffe6bb52087a6df0ba558d164669eef112d |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 39c28243909916de7c76950ab68909eabd602668 | sha256:be9f932c9d4b5d772968e66f3b67e9d96f247600d4931f0c4bd76c4486badd35 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | a5f598c444068f745ccb10ab9bffc382dea0cb45 | sha256:30b5954886919d66fd20f70c2557e8853dc141cd3a13bc3146001551d6d1c3cb |
| crates/mu-tui/tests/update.rs | 850b0043a5c233284bb94e6e799cef8ad2d3f4b8 | sha256:a0c6e6160c4c63ab9bc4ee1c14fa3701958d0223372313e5628626fb3df524b5 |
| docs/src/content/docs/decisions/client-layers.md | 97e41f4a31e35b442d3080f094444c64b21e3f28 | sha256:94fd83249d67e861fe36ae15ee9c637b9acdc9fd2a4234b791e864bdf00bf673 |
| docs/src/content/docs/decisions/command-names.md | c756484761b5707443b952af1973b3418636bdfa | sha256:a358ed963a7980709da93e0f4d6d76c37759853099d3319d904a46b008afb782 |
| docs/src/content/docs/glossary.md | f5406cb30322903fbbb4dd91f9f43a95631b768e | sha256:2d27ecfec9f73757abdda5eb65a7927e8ddebd138314bcde7be7b8f95d55a1f0 |
| docs/src/content/docs/guides/client.md | 7f914cc58a4c5f843a0af0bcaaea397ea36c204f | sha256:1cd6008649369834817d6ddd6d77f2e321de82cb29fd698bf7d87dbd2404c624 |
| docs/src/content/docs/guides/commands.md | 3710f51e8f3614ef6a65a0fe01c0ea7a558f48a0 | sha256:65c812ef6e77173638d232b152032689149d9d8ccbdc5bf98ead636d5d9ad716 |
| docs/src/content/docs/guides/layouts.md | 560c1718cb0705040f53c15e92f25c9365fcc833 | sha256:1f03915778998d5be66a7c0ff434d0a3d5f1b2fd424aa8b29b3994940e88a4c2 |
| docs/src/content/docs/start/client.md | 3f9a578bd142e0bfd3b03a9aacce395a3c43f854 | sha256:e69a85521e4d72226e3ac16d18f63a873667461e6468b6e3f2bbfe12893f11d7 |
| openspec/changes/pane-tab-step/.openspec.yaml | 27823d55788c7d24b8f913e8e7f1a5087d28795d |  |
| openspec/changes/pane-tab-step/clarify.md | 631af623a89cd7566a0ead847991afa918be59dd |  |
| openspec/changes/pane-tab-step/design.md | ef8a561b5afcbecfd19b010e79610fb6162a904d |  |
| openspec/changes/pane-tab-step/explore.md | 34321277483130b3095f9aec01273d465836f9a9 |  |
| openspec/changes/pane-tab-step/proposal.md | a6ef52e2dce7c5547df4c638c34e0a7608db4abc |  |
| openspec/changes/pane-tab-step/specs/client-commands/spec.md | e2b47fe4362797b4cc5fee9ff63321ab4eb797d5 |  |
| openspec/changes/pane-tab-step/specs/client-model/spec.md | c86ec90897f01b25767ea499bbd0d34abf97734a |  |
| openspec/changes/pane-tab-step/specs/key-sequences/spec.md | b8cc9214035b7437ebb320a7c42bc96fe58b3114 |  |
| openspec/changes/pane-tab-step/specs/layout-editing/spec.md | 85997830424f3b153d6b87902e8f133019644800 |  |
| openspec/changes/pane-tab-step/tasks.md | sha256:93e35e55d2cbd93165bf097977cb05a65a8060ee4dc00ae3d40d214f7788bf9b |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-29)

Verdict approve-with-notes at head 39b4f67bd50c1bae0eedf968fc2c318d01d3ae70.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | D2 calls `Model::shown` a new method, but `Model` already has a method `shown` in the same file with another signature and three callers. Task 3.1 as written does not compile. | design.md > D2: `Seen` says which block has the scroll keys — "The terminal client fills the field in one new method, `Model::shown` in `crates/mu-tui/src/model.rs`" | Give the new method a free name, such as `Model::seen_now`, in D2, in the risk on the layout solve, in Reuse and in task 3.1. |  | severity? blocker 0.78 | next-change |
| R-2 | plan-edges | should-fix | in-change | No planned test tells whether the check of the shown tabs reads the pane that the step takes. Each planned step gives a shown value that already names each pane with tabs, so the check of the named panes hides a check that still reads the first pane. | design.md > D3: One function chooses the pane — "`has_its_tabs` and the step both call it." | Add to task 2.1 a test in `crates/mu-model/tests/seen.rs`, beside `a_reply_with_a_seen_from_before_the_first_tab`, with the panes `chat` and `dm`. First case: `chat` has a tab in the shown value, and the first line of `dm` comes after it. `TabNext` and `TabPrev` for `dm`, by the name and by the field `scroll`, change no tab and give no warning. Second case: the first line of `chat` comes after the shown value, and `dm` is as shown. A step of `dm` runs. Make sure that the test fails for a `has_its_tabs` that takes the first of `grouped_blocks`. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | No planned test has the scroll keys at a stack whose block in front differs from the block that `scroll-next` stored or from the block of the world. A `Model::shown` that gives `scroll_block` or the world block passes each planned test and steps the wrong pane. | specs/client-model/spec.md > Requirement: A command says which pane has the scroll keys — "a client SHALL give the block in front of its pane that has the scroll keys, or none" | Add to task 3.1 a test in `crates/mu-tui/tests/update.rs` with the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with main`, a `group` for `chat` and `dm`, and `dm` brought to the front with `/pane-next`. The pane of the world has the scroll keys by default. `/pane-tab-next` steps `dm`, and `chat` keeps the tab `all`. Add a second case where `scroll-next` chose a stack and `/pane-next` then changed its block in front. |  |  | wrong-behaviour |
| R-4 | plan-fit | should-fix | in-change | Model::shown would compute the block in front of the scroll-key pane again. The scroll function of update.rs already does it, and the design does not name that block. | design.md > D2: `Seen` says which block has the scroll keys — "from `scroll_place` and `front` of `crates/mu-tui/src/geometry.rs`. `Model::run` and the send of the editor both call it" | In D2, `## Reuse` and task 3.1, move lines 1585 to 1587 of update.rs into one function, such as geometry::scroll_front(model). Call it from scroll and from Model::shown. |  |  | drift |
| R-5 | plan-fit | should-fix | in-change | step_block must tell whether a named block is behind its stack. That test is a local closure of grouped_blocks, and the design does not say to share it. | design.md > D3: One function chooses the pane — "A block that is not in front of its stack is `behind another block`." | In D3, `## Reuse` and task 2.1, turn the closure `behind` into a method of State in tab_commands.rs. Call it from grouped_blocks and from step_block. |  |  | drift |
| R-6 | plan-edges | suggestion | in-change | I2 is a round trip for each number of tabs, but its test names only the counts 1, 2 and 33, and no tab in front at the start. The two wraps, from the last tab and from the tab `all`, are the edges of the index. | design.md > Invariants — "A step forward and then a step back in the same pane give the tab of before, for each number of tabs." | Write `a_step_and_a_step_back` with `proptest`, which `crates/mu-model` has, over a count of 1 to 33 tabs and each tab in front at the start, in both orders of the two steps. `crates/mu-model/tests/history.rs` is an example. Or let the test of the three counts start at each tab. |  |  |  |
| R-7 | plan-edges | suggestion | in-change | No scenario and no line of Not covered names a step with no name after the block in front of the scroll pane changed in the core. The layout id does not change with the front of a stack, so the step goes to the first pane with tabs, which is not the pane that the user saw. | design.md > D3: One function chooses the pane — "In each other case, it takes the first of `grouped_blocks`." | Add a line to `## Not covered` of `design.md`: with two commands from one snapshot, such as `pane-next` and then `pane-tab-next`, the second one takes the first pane with tabs. The terminal client takes a new snapshot after each command, so only a client that does not is affected. |  | severity? should-fix 0.60 |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
