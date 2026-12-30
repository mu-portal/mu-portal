---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T02:27:28+00:00
head: 68340fb1652137e6537db69735523a873dd56456
round: 4
next_id: 37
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
| 1 | plan | pass | 7830f92559a6c35c013ef542bd269639096d0ce4 | a772fd9b50a3cfa08308a69faf80f550047d3e2ae7255fb235588c31de6fc4d7 | a9f37eb8c95f | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 9efbe972d8e28222734c65ec2f9faf35ee1657fa | 20dd91b195b7d3464bef1802937912ebf07a74fd184fddc33c5edc07d28ef54d | 3ce7f5b63d25 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | dea9ef78fab5644a73b16be19d8d3229e005016b | a8c3d812fc38d9f62b66d20a7878445328917bb344736c3e33f1652bf1839b18 | 3ce7f5b63d25 | changes-requested | 17 | 0 | 0 | 19 |  |
| 4 | implementation | retry | 68340fb1652137e6537db69735523a873dd56456 | e4149991126f2255eaa650296c6d82298d0a8f3ec9f0ee3914b2a2e4dac5f236 | 3ce7f5b63d25 | approve | 0 | 0 | 0 | 17 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The core lists the drafts for a client | MET | crates/mu-drafts/src/lib.rs:233 — "ORDER BY changed_ms DESC, id DESC"; crates/mu-model/src/state/drafts.rs:210 — "world: self.session.moved(draft.world),"; crates/mu-model/src/state/drafts.rs:205 — "&format!("the drafts did not load: {reason}"),"; crates/mu-model/tests/drafts.rs:580 — "("three", DraftHolder::ThisClient),"; crates/mu-model/tests/drafts.rs:608 — "assert_eq!(result.unwrap()[0].world, other_id(ARIA));"; crates/mu-model/tests/drafts.rs:622 — "assert_eq!(client.alert(), Some(notice(Level::Warning, &warning)));" |  | 3 |
| The core pulls a draft for a client | MET | crates/mu-drafts/src/lib.rs:278 — "UPDATE drafts SET holder = NULL WHERE id = ?1 AND holder = ?2"; crates/mu-drafts/src/lib.rs:289 — "SET world_id = ?2, editor = ?3, holder = ?4,"; crates/mu-drafts/src/lib.rs:348 — "changed_ms = MAX(drafts.changed_ms, excluded.changed_ms)"; crates/mu-model/src/drafts.rs:119 — "let result = match unsaved.or_else(\|\| failed.reason_of(leave?)) {"; crates/mu-model/tests/drafts.rs:664 — "assert_eq!(client.pull(moved, own).await, Ok(Draft { id: moved, text }));"; crates/mu-model/tests/drafts.rs:680 — "assert_eq!(next.ask("editor").await, [Some("one".to_owned())]);"; crates/mu-model/tests/drafts.rs:708 — "assert_eq!(client.pull(held, own).await, Err(DraftRefusal::InUse));"; crates/mu-model/tests/drafts.rs:712 — "assert_eq!(client.pull(gone, own).await, Err(DraftRefusal::Gone));"; crates/mu-model/tests/drafts.rs:764 — "assert_eq!(refused, Err(DraftRefusal::Failed(reason)));"; crates/mu-drafts/tests/store.rs:481 — "assert_eq!(taken_after_a_pull(dir.path(), store, ids, [50, 40]), ids[0]);"; crates/mu-drafts/tests/store.rs:531 — "assert_eq!(store.list().unwrap(), before);" |  | 4 |
| The core deletes a draft for a client | MET | crates/mu-drafts/src/lib.rs:319 — ".execute("DELETE FROM drafts WHERE id = ?1", [id.to_string()])"; crates/mu-model/src/drafts.rs:136 — "failed.forget(id);"; crates/mu-model/tests/drafts.rs:739 — "assert_eq!(rows(dir.path()), [row(Some(kept), "two")]);"; crates/mu-model/tests/drafts.rs:688 — "assert_eq!(client.delete(held).await, Err(DraftRefusal::InUse));"; crates/mu-model/tests/drafts.rs:753 — "assert_eq!(rows(dir.path()), [row(other, "three")]);" |  | 3 |
| The core names a write that is left | MET | crates/mu-model/src/state/drafts.rs:248 — "self.drafts.unsaved = None;"; crates/mu-model/src/state/drafts.rs:262 — "self.drafts.unsaved = Some(reason);"; crates/mu-model/src/drafts.rs:187 — "DraftStep::End { id } => self.forget(*id),"; crates/mu-model/tests/drafts.rs:888 — "assert!(reason.contains("drafts.db"), "{reason}");"; crates/mu-model/tests/drafts.rs:729 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));"; crates/mu-model/tests/drafts.rs:767 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));"; crates/mu-tui/tests/drafts.rs:504 — "assert_eq!(rows.quit(&mut app).await.as_deref(), Some(FULL));" |  | 3 |
| The entry draft-list opens the list | MET | crates/mu-tui/src/update.rs:778 — "None => model.seen.focus.map_or(Scope::All, Scope::World),"; crates/mu-tui/src/drafts.rs:356 — "self.save_drafts();"; crates/mu-tui/src/draft_list.rs:207 — "drafts.retain(\|draft\| Some(draft.id) != own);"; crates/mu-tui/tests/draft_list.rs:263 — "assert_eq!(title(&app), Some("Drafts: alpha/aria"));"; crates/mu-tui/tests/draft_list.rs:277 — "assert_eq!(list(&mut app), ["no draft"]);"; crates/mu-tui/tests/draft_list.rs:389 — "assert!(alert.contains("no room"), "{alert}");" |  | 3 |
| Each row tells a draft from the others | MET | crates/mu-tui/src/draft_list.rs:418 — "let columns = widest(&world).min(quarter.max(width.saturating_sub(others)));"; crates/mu-tui/src/draft_list.rs:450 — "if draft.holder == DraftHolder::Another {"; crates/mu-tui/tests/draft_list.rs:498 — "assert_eq!(list(&mut app), [format!("notes  {world}  now  one")]);"; crates/mu-tui/tests/draft_list.rs:407 — ""notes   3 d ago  old","; crates/mu-tui/tests/draft_list.rs:488 — "assert_eq!(list(&mut app), ["notes  in use  one"]);" |  | 4 |
| The list steps through the worlds | MET | crates/mu-tui/src/draft_list.rs:304 — "self.scope = scopes[now.map_or(0, \|at\| (at + 1) % scopes.len())];"; crates/mu-tui/src/draft_list.rs:387 — "(others > 0).then(\|\| format!("{others} more in other worlds"))"; crates/mu-config/src/default-keys.toml:98 — ""ctrl+w" = "draft-next-world""; crates/mu-tui/tests/draft_list.rs:575 — "titles,"; crates/mu-tui/tests/draft_list.rs:604 — "assert!(row.ends_with("3 more in other worlds"), "{row}");"; crates/mu-tui/tests/draft_list.rs:647 — "assert_eq!(draw(&mut app), before, "{c}");" |  | 3 |
| Typed text narrows the drafts | MET | crates/mu-tui/src/draft_list.rs:465 — "self.rows = rank_words(&self.filter, &texts)"; crates/mu-tui/tests/draft_list.rs:680 — "assert_eq!(shown, ["", "notes  1000 d ago  two\\u{23ce}rain"]);"; crates/mu-tui/tests/draft_list.rs:699 — "["say    1000 d ago  one", "notes  1000 d ago  one"]"; crates/mu-tui/tests/draft_list.rs:710 — "assert_eq!(list(&mut app), ["no match"]);" |  | 3 |
| Enter pulls the draft into the editor | MET | crates/mu-tui/src/drafts.rs:492 — "state.take_pulled(draft.id, &text, &before);"; crates/mu-drafts/src/lib.rs:274 — "check_holder(&transaction, &self.path, &self.locks, id)?;"; crates/mu-tui/src/update.rs:833 — "return ["modal-close", "client-quit"].contains(&name);"; crates/mu-tui/tests/draft_list.rs:949 — "[(aria, "editor", "one"), (aria, "editor", "two")]"; crates/mu-tui/tests/draft_list.rs:989 — "assert_eq!(text(&app, "editor"), "two\\nthree");"; crates/mu-tui/tests/draft_list.rs:1034 — "assert_eq!(rows.sorted(), ["one", "two"]);"; crates/mu-cli/tests/drafts.rs:335 — "assert_eq!(data.texts(), ["one", "two"]);" |  | 3 |
| A draft of another editor of the client moves | MET | crates/mu-tui/src/drafts.rs:484 — "state.lose_draft();"; crates/mu-tui/src/drafts.rs:486 — "text = live;"; crates/mu-tui/tests/draft_list.rs:1155 — "assert_eq!(rows.texts(), [(id(ARIA), "editor", "two")]);"; crates/mu-tui/tests/draft_list.rs:1171 — "("two".to_owned(), String::new())"; crates/mu-tui/tests/draft_list.rs:1197 — "assert_eq!(text(&app, "editor"), large);"; crates/mu-tui/tests/draft_list.rs:1216 — "("two".to_owned(), String::new())" |  | 3 |
| The client refuses a pull that cannot work | MET | crates/mu-tui/src/drafts.rs:398 — "self.say(Level::Warning, &draft_too_large(&target.block), false);"; crates/mu-tui/src/drafts.rs:466 — "let Ok(draft) = result else {"; crates/mu-tui/tests/draft_list.rs:1298 — "assert_eq!(app.alert(), None);"; crates/mu-tui/tests/draft_list.rs:1303 — "assert_eq!(app.alert(), Some(warning));"; crates/mu-tui/tests/draft_list.rs:1265 — "assert_eq!(app.alert().as_deref(), Some("this draft is gone"));" |  | 4 |
| A delete asks first | MET | crates/mu-tui/src/draft_list.rs:270 — "State::Asks(id) => Some(Choice::Delete(id)),"; crates/mu-tui/src/update.rs:835 — "if !["modal-run", "modal-close", "draft-delete"].contains(&name) {"; crates/mu-tui/tests/draft_list.rs:1451 — "assert_eq!(text(&app, "editor"), "two");"; crates/mu-tui/tests/draft_list.rs:1436 — "assert_eq!(rows.sorted(), ["tone", "two"], "{name} and Enter");" |  | 4 |
| A delete empties the other editor | MET | crates/mu-tui/src/drafts.rs:514 — "if state.draft_text() == shown {"; crates/mu-tui/src/update.rs:832 — "if list.waits() {"; crates/mu-tui/tests/draft_list.rs:1575 — "assert_eq!(app.alert(), None);"; crates/mu-tui/tests/draft_list.rs:1548 — "assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), live, "{is_saved}");"; crates/mu-tui/tests/draft_list.rs:1592 — "Some("the draft is not deleted: the disk is full")" |  | 4 |
| The list follows the client | MET | crates/mu-tui/src/model.rs:382 — "\|\| modal.draft_list().is_some()"; crates/mu-tui/src/drafts.rs:376 — "self.modal = None;"; crates/mu-tui/src/draft_list.rs:372 — ""reading the drafts""; crates/mu-tui/src/modal.rs:379 — "Content::Drafts(list) => search_area(list.draft_count(), list.anchor(), screen),"; crates/mu-tui/tests/draft_list.rs:725 — "assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));"; crates/mu-tui/tests/draft_list.rs:748 — "Some("the drafts did not load: the disk is full")"; crates/mu-tui/tests/draft_list.rs:782 — "assert_eq!(list(&mut app), ["reading the drafts"]);"; crates/mu-tui/tests/draft_list.rs:810 — "assert_eq!(text(&app, "editor"), "one");" |  | 3 |
| A draft that does not load has its own warning | MET | crates/mu-model/src/drafts.rs:90 — ".map_err(\|error\| ReadError::Failed(error.to_string())),"; crates/mu-model/src/state/drafts.rs:284 — "if !std::mem::replace(&mut self.drafts.read_failed, true) {"; crates/mu-model/tests/drafts.rs:781 — "assert!(text.starts_with("a stored draft did not load: "), "{text}");"; crates/mu-model/tests/drafts.rs:784 — "assert_eq!(last.id, first.id);"; crates/mu-model/tests/drafts.rs:890 — "assert_eq!(alert().notice, full);" |  | 4 |
| A quit saves each draft | MET | crates/mu-tui/src/run.rs:274 — "core.unsaved_draft()"; crates/mu-tui/src/run.rs:278 — ".or_else(\|\| model.too_large_draft())"; crates/mu-model/src/state/drafts.rs:151 — "self.drafts.without_file.insert(id);"; crates/mu-cli/tests/drafts.rs:277 — "assert_eq!(output.contains(&line), is_named, "{text:?}: {output:?}");"; crates/mu-cli/tests/drafts.rs:254 — "assert_eq!(output.contains(NOT_SAVED), is_named, "{text:?}: {output:?}");"; crates/mu-tui/tests/drafts.rs:504 — "assert_eq!(rows.quit(&mut app).await.as_deref(), Some(FULL));" |  | 4 |
| An empty editor has no draft | MET | crates/mu-tui/src/drafts.rs:253 — "self.save_where(\|state\| state.draft.is_known() && state.draft_text().is_empty());"; crates/mu-tui/src/drafts.rs:279 — "&& !(pending.is_target && text.is_empty())"; crates/mu-tui/tests/draft_list.rs:1095 — "assert_eq!(rows.sorted(), left);"; crates/mu-tui/tests/drafts.rs:381 — "assert_ne!(rows.all[0].id, draft);"; crates/mu-tui/tests/drafts.rs:390 — "assert_eq!(rows.only(), None);" |  | 4 |
| The client works with no file of the drafts | MET | crates/mu-model/src/state/drafts.rs:297 — "let is_new = !std::mem::replace(&mut self.drafts.failed, true);"; crates/mu-model/src/state/drafts.rs:261 — "self.drafts.failed = false;"; crates/mu-model/tests/drafts.rs:435 — "assert_eq!(last.id, warning.id);"; crates/mu-model/tests/drafts.rs:931 — "assert_eq!(still, warning);"; crates/mu-model/tests/drafts.rs:941 — "assert!(client.alert().is_some());" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Drafts of two clients | crates/mu-model/tests/drafts.rs: a_list_holds_the_save_just_before_it | covered | pass | 3 |
| A world that got another id | crates/mu-model/tests/drafts.rs: a_list_names_a_moved_world_by_its_new_id | covered | pass | 3 |
| A list that fails | crates/mu-model/tests/drafts.rs: a_list_of_a_file_that_does_not_open | covered | pass | 3 |
| A free draft | crates/mu-model/tests/drafts.rs: a_delete_takes_one_draft | covered | pass | 3 |
| A draft in use | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 3 |
| A failed save of the deleted draft | crates/mu-model/tests/drafts.rs: a_delete_drops_the_failed_save_of_its_draft | covered | pass | 3 |
| A failed save and a later one | crates/mu-tui/tests/drafts.rs: a_quit_repeats_a_warning, a_quit_whose_second_try_works_gives_no_warning; crates/mu-model/tests/drafts.rs: a_pull_waits_for_the_save_of_the_text_that_it_leaves | covered | pass | 3 |
| A file that does not open | crates/mu-model/tests/drafts.rs: a_client_whose_file_does_not_open_names_only_a_text_that_is_left | covered | pass | 3 |
| A pull that repairs a save | crates/mu-model/tests/drafts.rs: a_pull_of_another_draft_repairs_a_save | covered | pass | 3 |
| A delete that drops a save | crates/mu-model/tests/drafts.rs: a_delete_of_a_draft_whose_save_cannot_work, a_delete_drops_the_failed_save_of_its_draft | covered | pass | 3 |
| The current world | crates/mu-tui/tests/draft_list.rs: the_current_world | covered | pass | 3 |
| The typed command is no draft | crates/mu-tui/tests/draft_list.rs: a_typed_command_is_no_draft | covered | pass | 3 |
| A named world | crates/mu-tui/tests/draft_list.rs: a_named_world | covered | pass | 3 |
| All worlds | crates/mu-tui/tests/draft_list.rs: all_worlds | covered | pass | 3 |
| An unknown name | crates/mu-tui/tests/draft_list.rs: an_unknown_name | covered | pass | 3 |
| The list of commands opens the list | crates/mu-tui/tests/draft_list.rs: the_list_of_commands_opens_the_list | covered | pass | 3 |
| A key with an argument | crates/mu-tui/tests/draft_list.rs: a_key_with_an_argument | covered | pass | 3 |
| No room | crates/mu-tui/tests/draft_list.rs: no_room | covered | pass | 3 |
| One round | crates/mu-tui/tests/draft_list.rs: one_round_of_the_worlds | covered | pass | 3 |
| The count of the other worlds | crates/mu-tui/tests/draft_list.rs: the_count_of_the_other_worlds | covered | pass | 3 |
| The search text stays | crates/mu-tui/tests/draft_list.rs: the_search_text_stays | covered | pass | 3 |
| Ctrl+W in the history search | crates/mu-tui/tests/draft_list.rs: the_entries_of_the_list_do_nothing_in_the_history_search | covered | pass | 3 |
| A word in a later line | crates/mu-tui/tests/draft_list.rs: a_word_in_a_later_line | covered | pass | 3 |
| Two equal texts | crates/mu-tui/tests/draft_list.rs: two_equal_texts | covered | pass | 3 |
| No match | crates/mu-tui/tests/draft_list.rs: no_match | covered | pass | 3 |
| An empty editor | crates/mu-tui/tests/draft_list.rs: an_empty_editor | covered | pass | 3 |
| An editor with a text | crates/mu-tui/tests/draft_list.rs: a_pull_keeps_the_old_text | covered | pass | 3 |
| The old text comes back | crates/mu-tui/tests/draft_list.rs: a_pull_keeps_the_old_text | covered | pass | 3 |
| An editor that shows an entry of the history | crates/mu-tui/tests/draft_list.rs: an_editor_that_shows_an_entry_of_the_history | covered | pass | 3 |
| A text that comes during the pull | crates/mu-tui/tests/draft_list.rs: a_text_that_comes_during_the_pull | covered | pass | 3 |
| A held Enter | crates/mu-tui/tests/draft_list.rs: a_held_enter | covered | pass | 3 |
| A quit during the pull | crates/mu-tui/tests/draft_list.rs: a_quit_during_the_pull | covered | pass | 3 |
| Two clients | crates/mu-cli/tests/drafts.rs: two_clients_pull_one_draft | covered | pass | 3 |
| An editor of another world | crates/mu-tui/tests/draft_list.rs: an_editor_of_another_world | covered | pass | 3 |
| An editor that the layout does not show | crates/mu-tui/tests/draft_list.rs: an_editor_that_the_layout_does_not_show | covered | pass | 3 |
| A text over the limit | crates/mu-tui/tests/draft_list.rs: a_text_over_the_limit_moves | covered | pass | 3 |
| The other editor shows an entry of the history | crates/mu-tui/tests/draft_list.rs: the_other_editor_shows_an_entry_of_the_history | covered | pass | 3 |
| No current world | crates/mu-tui/tests/draft_list.rs: no_current_world | covered | pass | 3 |
| The current world leaves | crates/mu-tui/tests/draft_list.rs: the_current_world_leaves | covered | pass | 3 |
| A list that does not load | crates/mu-tui/tests/draft_list.rs: a_list_that_does_not_load | covered | pass | 3 |
| Esc closes the list | crates/mu-tui/tests/draft_list.rs: esc_closes_the_list | covered | pass | 3 |
| Before the drafts load | crates/mu-tui/tests/draft_list.rs: before_the_drafts_load | covered | pass | 3 |
| A pull from another world | crates/mu-model/tests/drafts.rs: a_pull_from_another_world | covered | pass | 4 |
| The next start after a pull | crates/mu-model/tests/drafts.rs: a_pull_from_another_world | covered | pass | 4 |
| A draft that another client holds | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 4 |
| A draft that is gone | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 4 |
| A text that is not saved | crates/mu-model/tests/drafts.rs: a_pull_does_not_leave_an_older_text | covered | pass | 4 |
| A save after the pull | crates/mu-drafts/tests/store.rs: a_pulled_draft_is_the_newest_after_a_clock_that_went_back | covered | pass | 4 |
| The order and the age | crates/mu-tui/tests/draft_list.rs: the_order_and_the_age | covered | pass | 4 |
| The steps of the age | crates/mu-tui/tests/draft_list.rs: the_steps_of_the_age | covered | pass | 4 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_draft_in_use | covered | pass | 4 |
| A world that the server does not list | crates/mu-tui/tests/draft_list.rs: a_world_that_the_server_does_not_list | covered | pass | 4 |
| No draft | crates/mu-tui/tests/draft_list.rs: no_draft | covered | pass | 4 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_pull_of_a_draft_in_use | covered | pass | 4 |
| A draft that is gone | crates/mu-tui/tests/draft_list.rs: a_pull_of_a_draft_that_is_gone | covered | pass | 4 |
| A text that is not saved | crates/mu-tui/tests/draft_list.rs: a_pull_with_a_text_that_is_not_saved | covered | pass | 4 |
| A text over the limit in the target | crates/mu-tui/tests/draft_list.rs: a_pull_into_a_text_over_the_limit | covered | pass | 4 |
| No current world | crates/mu-tui/tests/draft_list.rs: no_current_world | covered | pass | 4 |
| A delete | crates/mu-tui/tests/draft_list.rs: a_delete | covered | pass | 4 |
| A held key | crates/mu-tui/tests/draft_list.rs: a_held_key | covered | pass | 4 |
| Esc keeps the draft | crates/mu-tui/tests/draft_list.rs: esc_keeps_the_draft | covered | pass | 4 |
| Another key keeps the draft | crates/mu-tui/tests/draft_list.rs: another_key_keeps_the_draft | covered | pass | 4 |
| A character and a paste keep the draft | crates/mu-tui/tests/draft_list.rs: a_character_and_a_paste_keep_the_draft | covered | pass | 4 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_delete_of_a_draft_in_use | covered | pass | 4 |
| A draft of another editor | crates/mu-tui/tests/draft_list.rs: a_delete_of_a_draft_of_another_editor | covered | pass | 4 |
| A text that came back | crates/mu-tui/tests/draft_list.rs: a_text_that_came_back | covered | pass | 4 |
| A text that came back and was saved | crates/mu-tui/tests/draft_list.rs: a_text_that_came_back | covered | pass | 4 |
| A second Enter before the answer | crates/mu-tui/tests/draft_list.rs: a_second_enter_before_the_answer | covered | pass | 4 |
| A delete that fails | crates/mu-tui/tests/draft_list.rs: a_delete_that_fails | covered | pass | 4 |
| A save after a failed read | crates/mu-model/tests/drafts.rs: a_failed_read_has_its_own_warning_until_a_read_works | covered | pass | 4 |
| A failed save after a failed read | crates/mu-model/tests/drafts.rs: a_failed_read_has_its_own_warning_until_a_read_works | covered | pass | 4 |
| Two editors | crates/mu-model/tests/drafts.rs: an_open_file_whose_reads_fail | covered | pass | 4 |
| A file that does not open | crates/mu-model/tests/drafts.rs: a_file_that_does_not_open | covered | pass | 4 |
| A quit at once | crates/mu-cli/tests/drafts.rs: a_quit_at_once_after_a_key | covered | pass | 4 |
| A write that failed before | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 4 |
| A save that does not end | crates/mu-cli/tests/drafts.rs: a_quit_while_the_file_takes_no_write | covered | pass | 4 |
| A failure that the person knows of | crates/mu-tui/tests/drafts.rs: a_quit_repeats_a_warning | covered | pass | 4 |
| Nothing to save | crates/mu-cli/tests/drafts.rs: a_quit_with_a_file_that_is_no_database | covered | pass | 4 |
| A failed read and a save that works | crates/mu-tui/tests/drafts.rs: a_quit_after_a_failed_read | covered | pass | 4 |
| A text over the limit at the quit | crates/mu-tui/tests/drafts.rs: a_quit_with_a_text_over_the_limit | covered | pass | 4 |
| A text over the limit that is gone | crates/mu-tui/tests/drafts.rs: a_quit_after_a_text_over_the_limit_that_is_gone | covered | pass | 4 |
| A send | crates/mu-cli/tests/drafts.rs: a_sent_draft_does_not_come_back | covered | pass | 4 |
| A send of an entry of the history | crates/mu-tui/tests/drafts.rs: a_send_of_an_entry_ends_the_draft | covered | pass | 4 |
| A refused text | crates/mu-tui/tests/drafts.rs: a_send_ends_the_draft_at_once | covered | pass | 4 |
| A clear | crates/mu-tui/tests/drafts.rs: a_clear_ends_the_draft_at_once | covered | pass | 4 |
| A file that is no file of the drafts | crates/mu-model/tests/drafts.rs: a_file_that_does_not_open | covered | pass | 4 |
| A file of a later format | crates/mu-drafts/tests/store.rs: a_file_of_a_later_format | covered | pass | 4 |
| A write that fails | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 4 |
| One draft fails while another one is saved | crates/mu-model/tests/drafts.rs: one_draft_fails_while_another_one_is_saved | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model --test commands --test texts --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_interface_of_mu_model_holds_owned_values)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test history_search --test search_view --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test keymap --test draft_list --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_at_once_after_a_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_while_the_file_takes_no_write)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_a_file_that_is_no_database)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_sent_draft_does_not_come_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=two_clients_pull_one_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_file_of_a_later_format)'` (round 4)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_pulled_draft_is_the_newest_after_a_clock_that_went_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_client_whose_file_does_not_open_names_only_a_text_that_is_left)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_drops_the_failed_save_of_its_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_of_a_draft_whose_save_cannot_work)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_takes_one_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_read_has_its_own_warning_until_a_read_works)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_save_and_a_failed_end_run_again)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_file_that_does_not_open)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_holds_the_save_just_before_it)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_names_a_moved_world_by_its_new_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_of_a_file_that_does_not_open)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_from_another_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_a_draft_that_is_in_use_or_gone)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_another_draft_repairs_a_save)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_waits_for_the_save_of_the_text_that_it_leaves)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=one_draft_fails_while_another_one_is_saved)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=only_a_write_that_works_lets_a_failed_one_warn_again)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_in_use)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_of_another_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_that_fails)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_draft_in_use)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_enter)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_key_with_an_argument)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_list_that_does_not_load)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_named_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_into_a_text_over_the_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_keeps_the_old_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_in_use)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_that_is_gone)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_with_a_text_that_is_not_saved)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_quit_during_the_pull)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_second_enter_before_the_answer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_over_the_limit_moves)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_came_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_comes_during_the_pull)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_typed_command_is_no_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_word_in_a_later_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_world_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=all_worlds)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_of_another_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_that_shows_an_entry_of_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_that_the_layout_does_not_show)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_empty_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_unknown_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=another_key_keeps_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=before_the_drafts_load)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_closes_the_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_keeps_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_match)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_other_key_deletes)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_room)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=one_round_of_the_worlds)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_count_of_the_other_worlds)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_current_world_leaves)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_entries_of_the_list_do_nothing_in_the_history_search)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_list_of_commands_opens_the_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_order_and_the_age)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_other_editor_shows_an_entry_of_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_search_text_stays)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_steps_of_the_age)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=two_equal_texts)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_clear_ends_the_draft_at_once)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_failed_read)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_text_over_the_limit_that_is_gone)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_repeats_a_warning)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_whose_second_try_works_gives_no_warning)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_with_a_text_over_the_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_ends_the_draft_at_once)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_of_an_entry_ends_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_does_not_leave_an_older_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_open_file_whose_reads_fail)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_core_with_no_file)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_quit_during_the_pull_after_a_clear)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_character_and_a_paste_keep_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_no_data_directory)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_at_once_after_a_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_while_the_file_takes_no_write)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_a_file_that_is_no_database)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_sent_draft_does_not_come_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_file_of_a_later_format)'` (round 4)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_pulled_draft_is_the_newest_after_a_clock_that_went_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_read_has_its_own_warning_until_a_read_works)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_save_and_a_failed_end_run_again)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_file_that_does_not_open)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_does_not_leave_an_older_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_from_another_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_a_draft_that_is_in_use_or_gone)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_open_file_whose_reads_fail)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=one_draft_fails_while_another_one_is_saved)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_character_and_a_paste_keep_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_in_use)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_of_another_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_that_fails)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_draft_in_use)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_into_a_text_over_the_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_in_use)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_that_is_gone)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_with_a_text_that_is_not_saved)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_second_enter_before_the_answer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_came_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_world_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=another_key_keeps_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_keeps_the_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_order_and_the_age)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_steps_of_the_age)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_clear_ends_the_draft_at_once)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_failed_read)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_text_over_the_limit_that_is_gone)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_repeats_a_warning)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_with_a_text_over_the_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_ends_the_draft_at_once)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_of_an_entry_ends_the_draft)'` (round 4)

## Dropped

None.

## Lens notes

- verify: R-20 and R-28 are gone: in a_pull_does_not_leave_an_older_text the file refuses only a new text, so the pull itself would work without the check in Writer::run, and the test compares the exact reason.
- verify: R-21 is gone: wait_free waits until the lock file of the first client is free and its draft has no running holder, before the next client starts. The lock is the last field of the store that goes.
- verify: The read checks of the tasks 4.2 and 4.3 hold, and apply.json lists no open task.
- verify: The other rows of the retry rows line belong to requirements of the batches 2 and 3, so this batch did not judge them.
- verify: The pull also refuses when the failed write is the one of the pulled draft itself (D2). No test of the core covers that half of the check, and no scenario of this requirement asks for it.
- verify: unlisted-edge: on a screen under 80 columns, the name of an unknown world can lose its start and show the sign of a cut, for example on 40 columns. The row keeps the short id at the end. D6 of design.md promises the whole name on 80 columns only, and a_screen_of_40_columns fixes the narrow case. The scenario names no width.
- verify: a_held_key presses Ctrl+X five times, as its scenario says. An odd count would also pass if a second Ctrl+X ended the question and a third one asked again. The code at head does not do that: ask_delete changes nothing unless the list is Ready.
- verify: The defects of R-25, R-26, R-33, R-34, R-35 and R-36 are gone at head. The other rows of the retry belong to batches 1 and 2.
- verify: unlisted-edge: a client with no XDG_DATA_HOME and no HOME shows no warning while it runs, only the line at the quit. The scenario `A core with no file` of openspec/specs/client-model/spec.md states no warning for the ask of a draft, and Not covered of the archived design of editor-drafts states it for the client. So this lowers no grade. Not covered of this design does not repeat the line.
- verify: unlisted-edge: the user pulls the draft of another editor of this client, closes the list, empties that other editor and quits before the answer. If the pull then fails, the draft stays in the file and comes back at the next start, because save_last_drafts ends only the old draft of the target. No other client can hold that draft, so only a failure of the file refuses this pull, and an end of the draft would then most likely fail too. A disk that is almost full could refuse the save of the target and still take the end. No test covers it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Requirement: A delete empties the other editor"],"IF the text of that editor changed after the list was read, THEN the editor SHALL keep its text, and that text SHALL be a new draft."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  | scope? in-change 0.86 | D8 compares the other editor with its last save, not with the text of the list. The save timer also runs while the list is open, so 1 second after a refused text `three` comes back, `three` is the last save under the same id. The delete of `two` then removes the row and empties the editor, and `three` is lost. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Requirement: The entry draft-list opens the list"],"It SHALL list the drafts of this device, but not the draft of that editor."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No decision saves the editors before the ask for the list. A command typed for over 1 second is already a saved draft. `submit` empties the editor and runs the entry, and only then `follow_drafts` ends that draft. So the list is read first and shows a part of `/draft-list` as its newest, selected row. An unsaved text of another editor is missing or old for the same reason. |
| R-3 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Requirement: Enter pulls the draft into the editor"],"WHEN the user runs `modal-run` on a draft, the client SHALL put its text in the editor that had the input focus when the list opened"] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D7 pulls the live text of the other editor, not its draft text. If that editor shows an unedited history entry `old` over its draft `two`, the list row shows `two`, but the pull puts `old` into the target. The next save writes `old` over the row and the walk ends, so `two` is lost. |
| R-4 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Scenario: A text that came back"],"the editor of `beta/bryn` holds `three`, and the file holds `three` and not `two`"] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D8 empties the other editor if its text equals its last save. A refused text is saved 1 second after it comes, also while the list is open, so a delete after that second removes the row and empties the editor. The text `three` is lost. The same happens to a text over the limit and to a text whose save failed, because the client notes both as the last save. |
| R-5 | 1 | 3 | blocker | in-change | drift | ["artifact",["specs/draft-list/spec.md","Requirement: The list follows the client"],"SHALL sit next to the editor by the rules of the history search"] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | Opening the draft list would be a third copy of the open steps of a modal next to the editor (room check, forget completion, set modal, fit). |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The store gets three functions"],"So the next start gives the pulled draft, also after a clock that went back."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | pap-4: D1 says that the next start gives the pulled draft also after a clock that went back. But step 4 of D7 forces a save within 1 second, and `put` replaces the time of the row with the present clock. The old text of the editor is then newer again, and the next start gives it.; ped-4: The later time of a pulled draft does not hold. After the pull, the client saves the row again, and a put writes the time of the clock over it. After a clock that went back, the old text is then newer, and the next start gives it in place of the pulled one. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The core says which text is not saved"],"Otherwise it gives the warning of one editor whose text is over the limit, the first one by its world and name."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D4 takes the warning from the editors whose text is over the limit, but the set in the core keeps a place after its editor got another name or its world another id. If the text is then cleared under the new name, the old place stays, and a quit with nothing to save writes a line. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/editor-drafts/spec.md","Requirement: A quit saves each draft"],"Otherwise it SHALL write nothing about the drafts."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D4 reads the editors over the limit from the set of the core, and a rename or another id of the world leaves the old key in that set. After a rename and a clear or a send, a quit writes that a draft is not saved, although each text is saved or empty. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: How the client pulls"],"If the text of the target changed since Enter, that text goes below, with `put_below`."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | Nothing stops a save of the target editor under its old id while the pull runs. The pull sets the holder of that row to null, so the later put changes no row and fails as held by another client. No later write of that id replaces it, so it fails again at each write, and each quit writes a line to stderr. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D1: The store gets three functions"],"The new time is `now_ms`, or one more than the newest time of that world and editor if that is later."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No task tests a pull at the same millisecond as the save of the old text. The client saves the old text just before the pull, so this case is common. With a comparison that is wrong by one, the two times are equal, and the higher id wins. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Requirement: A delete asks first"],"any other input SHALL end the question and then do what it does with no question"] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No task tests that typed text or a paste ends the question of a delete. D8 ends it in the function of the modal actions, but a character and a paste go to the modal on another path. If the question stays, a typed character and then Enter delete the draft. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Requirement: Enter pulls the draft into the editor"],"WHILE the pull runs, the list SHALL take only `modal-close` and the quit."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No scenario and no task tests what the list refuses while a pull runs, only Esc. A held Enter comes as several presses, so a second pull or a delete can start before the first reply. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D2: Three steps and one queue of answers in the core"],"Before a pull, the thread runs each failed write again."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | A pull runs each failed write again, and a pull or a delete can drop the last one. The reply says nothing about these writes, and D3 and D4 read only the answer to a write. So after the repair, `unsaved_draft` still gives the old reason, the warning stays, and the next failed write gives no warning. |
| R-14 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D9: No new span and no new metric"],"`InUse` and `Gone` count as `ok`, because the file worked."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D9 says that the counter counts the three new steps, with `InUse` and `Gone` as `ok`, and no task tests it. I6 has no test, although an existing test already collects the events of the counter. That test names each step and runs only two of the kinds. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The store gets three functions"],"Checks the holder of `id`. Sets the holder of `leave` to null."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  | severity? suggestion 0.61 | D1 makes list, pull and remove each judge a row's holder, but names no shared function with newest_free, which already holds the free-or-held rule. |
| R-16 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D4: The core says which text is not saved"],"For a file that did not open, the thread keeps the ids of the drafts that a save named, and an end removes its id."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D4 adds a set of draft ids for a file that did not open, a second record of the writes left failed beside Writer::failed, which already keeps one per draft id. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The argument of draft-list"],"The client checks the name again when the entry runs, because a key can name a world that left."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D5 has the client check the world name again but names no core helper; the unknown-world warning is private to mu-model, so mu-tui would copy it. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: How the client pulls"],"Esc during the pull closes the list, and the pull still ends as above."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  | severity? should-fix 0.64 | D7 does not stop the saves of the target editor while the pull runs. If a changed text is saved under the old id after the pull step, the row has no holder, so `put` fails with `Held`. That write then fails again with each later write, and each quit writes a line. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"A pull that fails changes no row and no editor."] | resolved | resolved in round 3 from fixed 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | A pull never loses or changes a text, for each order of puts, pulls, deletes and ends. The planned examples cover single steps. |
| R-20 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/drafts.rs",702] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  | severity? should-fix 0.61 | The test of a pull whose old text is not saved still passes without the check of D2 in `Writer::run`. The failed save was the first one of `two`, so the file has no row for `leave`, and `DraftStore::pull` refuses with `NotHeld`. The test accepts each `Failed(_)` and only the start of the warning, so it does not see the wrong reason. No other test runs this check: the client tests use a fake file. Without the check, a new text whose save fails over an older saved row could be left behind by a pull that works. |
| R-21 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/drafts.rs",665] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | `a_pull_from_another_world` starts the next client directly after `drop(client)`, but nothing waits until the first client frees its lock file. The drop only aborts the driver, and the file thread of the first client drops its store later, with no join. Order that fails with correct code: the driver is dropped, the old thread is not scheduled yet, the new thread opens the file and runs the take. `one` is then still held by a running client, so the take skips it and gives the free draft `two`. |
| R-22 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/draft_list.rs",1280] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  | severity? should-fix 0.71 | a_pull_into_a_text_over_the_limit still passes when pull_draft gives no warning. Opening the list saves the editors, and the core then gives the same text through save_draft. That alert is still up at the assertion, because the clock of the test does not move. In real use the first warning ends after 10 seconds, and only the `say` in pull_draft tells the person why Enter did nothing. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/draft_list.rs",416] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  | severity? should-fix 0.69 | On a screen of 80 columns, the row of an unknown world shows `…own world F6G7H8J9` and not `unknown world F6G7H8J9`, as the scenario states with no condition on the width. The column of the world takes at most a quarter of the row (D6), which is 19 of 76 cells, and the text needs 22. The test of the scenario passes only because it draws 120 columns. |
| R-24 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/draft_list.rs",1527] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | The test of a second Enter during a delete passes with the wait of the list removed. Without `list.wait()` in `delete_draft`, the row still asks, so the second Enter sends a second delete of `two`. If the waiting list took Enter, it would send a pull of `two`. The file answers both with `Gone`, so the file still holds only `one` and the editor stays empty. The other code is the check for a missing draft in `Rows::found`, which copies `check_holder` of the store. |
| R-25 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/drafts.rs",142] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  | severity? should-fix 0.80 | A client with no data directory (no XDG_DATA_HOME and no HOME) saves no text, and a quit writes no line about it. save_draft returns before it notes a reason, so unsaved_draft gives none and save_last returns none. The Not covered list of this design does not name this input. |
| R-26 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/drafts.rs",277] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  | severity? should-fix 0.67 | A cleared or sent text comes back after a quit during a pull that fails. The editor holds the saved draft `one`, and the pull of a draft in use runs. The user closes the list, empties the editor and quits before the answer. renew_draft drops the id and the last save, so the empty text needs no save and no End goes to the file. The pull is refused, `one` stays in the file, and the next start puts it in the editor. |
| R-27 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/draft_list.rs",1413] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | The scenario `A character and a paste keep the draft` says that Enter then pulls `two` into the editor. Its only test checks that the file holds both drafts after Enter, and never reads the editor. If Enter did nothing after a typed or pasted `t`, the test would still pass. |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The core pulls a draft for a client"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'The core pulls a draft for a client' is PARTIAL: The code holds for the whole requirement. The scenario `A text that is not saved` has no test that fails without its check: its only core test accepts any failure, and `DraftStore::pull` gives one of its own (`NotHeld`) on the same input. The fix is an assertion on the exact reason, as ver-1 says. |
| R-29 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each row tells a draft from the others"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'Each row tells a draft from the others' is PARTIAL: The scenario says `the row of that draft shows `unknown world F6G7H8J9``. With a screen of 80 columns as the input, the row shows `…own world F6G7H8J9`, because D6 limits the column to a quarter of the row. Its test uses 120 columns. The other four scenarios hold and have tests. Either the spec has to state the cut, or the column has to take the room that the row has. |
| R-30 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client refuses a pull that cannot work"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'The client refuses a pull that cannot work' is PARTIAL: The code holds. The test is what fails: for `A text over the limit in the target`, no test fails when the pull gives no warning. The save at the open of the list gives the same text just before, and that alert is still up at the assertion (ver-1). The other four scenarios are proved. |
| R-31 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A delete asks first"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'A delete asks first' is PARTIAL: The code does what the requirement states. The scenario `A character and a paste keep the draft` has only a test that does not check its first outcome: no assertion says that the client pulls `two` into the editor after a typed or pasted `t` and Enter (ver-2). |
| R-32 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A delete empties the other editor"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'A delete empties the other editor' is PARTIAL: The code does what the requirement states. The part `WHILE the delete runs, the list SHALL take only modal-close and the quit` and its scenario `A second Enter before the answer` have only a test that passes with the wait removed, because the file answers a second step with `Gone` (ver-1). |
| R-33 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A draft that does not load has its own warning"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'A draft that does not load has its own warning' is PARTIAL: The code holds. The test does not prove the scenario `Two editors`, an open file whose reads fail. Each test that expects the warning makes the answer ReadError::Failed itself: crates/mu-model/tests/drafts.rs:806 and the fake file in crates/mu-tui/tests/support/rows.rs:163. If line 90 of crates/mu-model/src/drafts.rs gave NotOpen, the client would show `the drafts are not saved` for a bad row, and no test would fail. Add a test in crates/mu-model/tests/drafts.rs on a real file with a free draft of a wrong id for `editor` and for `notes`: ask for both, and expect one warning that starts with `a stored draft did not load`. |
| R-34 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A quit saves each draft"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'A quit saves each draft' is PARTIAL: Each scenario holds and has a test. The sentence `IF the text of an editor of a world is then not saved, THEN the client SHALL write one line with the reason to stderr` does not hold for one input: a client with no XDG_DATA_HOME and no HOME, whose user types `one` and quits. The text is not saved, and stderr holds no line. See ver-1. |
| R-35 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An empty editor has no draft"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'An empty editor has no draft' is PARTIAL: Each scenario holds and has a test. The sentence `WHEN an editor of a world becomes empty, the client SHALL remove its draft with no wait, unless a pull moved that draft to another editor` does not hold for one input: the user empties the target editor while a pull runs, quits before the answer, and the pull is refused. The draft stays in the file and comes back at the next start. See ver-2. |
| R-36 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client works with no file of the drafts"] | resolved | resolved in round 4 from fixed 510fb2f9c6d63c6082cda065a12902a2228cf84d | 3 |  |  | the requirement 'The client works with no file of the drafts' is PARTIAL: The code holds for a file that does not open. No test proves `the client shows one warning` of the scenario `A file that is no file of the drafts`. There the failed read warns first, and the failed save of `one` must not warn again. a_file_that_does_not_open reads the alert only before that save, and the tests on the built binary only wait for a warning. If the failed read did not set the flag that the saves use, two warnings would show and no test would fail. Compare the id of the alert before and after the save in a_file_that_does_not_open. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-204744.764.yaml | c1d78d913f56e0efa1f6e6f39c2b13d4ac20c8cc | sha256:65bcdc3bf6924c8bbbfe248cf2f6b1e0ecfe832e5620dfa5760b8cf9ad6c4dee |
| .changes/unreleased/Fixed-20261229-204744.799.yaml | ed2d937ba28d60942d231f280dbdb46ac009f6a2 | sha256:5160325b0e49a0d3f3e611ab0976d90f5fdb8eb84e9cde1174fd7adb905d57f0 |
| crates/mu-cli/tests/drafts.rs | 9f2bed842c3d5fc5f8e358b77ba20b44de3fe242 | sha256:0cc915a4a2a6c69f074fcd929a222c8fd749c8d387527203ef3cb3bd7f6819fa |
| crates/mu-config/src/default-keys.toml | 5f376c25e1f18f5542b38a12efc8eecba289fe07 | sha256:92e22906929ea33fc2a37e8f8b839b8250bb6fb1d57b49e5240ad84487864ffb |
| crates/mu-config/src/entries.rs | 4adf9c0eac61ca9bd6ecb89052b79dd126f14f7d | sha256:7a8b13a3bbb135ca36c3326d8aaa461ec00d553ee784293ce6bdf4e0d1cf2bdc |
| crates/mu-drafts/src/lib.rs | ce59c29f117334bded4a5ab7ab23ebf4919d604d | sha256:a681264163bdfbf43eafd0517d6674d66e97300f4545f1b07c8aacb12b005aee |
| crates/mu-drafts/tests/store.rs | 8c1733e0c7e43679e8cf60a436cc305b7f56227c | sha256:e072f59ea0f5e51617323e0738f4c32d19904a7bc657871c4bc884bc11e2b2fb |
| crates/mu-model/src/commands.rs | 6f2c673ca72f14e138521cef764c456ba3830266 | sha256:dfff11f3b73d0d5c9d7a44737db7b1fbad49947d50309a732ae854a7e8ce98d0 |
| crates/mu-model/src/core.rs | 77039f58b2b3c0d64a45b5aeae53534c49a0e605 | sha256:45d831a2f8d320eefc11b7dbf4d3aa4a6e874879e1d4337d494c929d54e4a39c |
| crates/mu-model/src/drafts.rs | 25884a41b6ff05ae48236cd33f1d5616736ca0b5 | sha256:95d12974904e85e952afacbbaa1d3f320d2e2c36bd64a202604b6645ede7cd54 |
| crates/mu-model/src/edge.rs | af5e5fca67c1312824bbcbedb13aa304aadaf5fc | sha256:a9b3517f91ade4c1a9222b538a55daebe5e83009c5b803f3cbe999f578a132a6 |
| crates/mu-model/src/input.rs | 51cf54dbaea246d1f79f4fb173aed464d4ef9a84 | sha256:f4687df59e04bab50e60f03fac7c8670b343ce97bfd43980bafe05648e782d1e |
| crates/mu-model/src/key.rs | 3f4644e8640471fde4b5638875a5be1483e5291e | sha256:aaaccaf98fd07fb999ffb8b2cc6266fc8074b67c087f0880da5b3fd3cbe99b14 |
| crates/mu-model/src/lib.rs | 577b45a589e49c0cbe1ce53edad6afff1a3d249d | sha256:91090b8e8f949a19d95296c2ec0e99db0d90a984903e029c3d7eb30a13bca648 |
| crates/mu-model/src/state/drafts.rs | d6563baa71baf29af4d39b2232ad6efa8c5afac2 | sha256:2930cfaf5d12719796577ed9e0f1d1c2dda7e179924c253e2a31c57054b26c31 |
| crates/mu-model/src/texts.rs | f1270e77dade25750b83d0c495981b3f0a5daf80 | sha256:1e7343a33b6c194053cc3a24d095f121dfee90b3866ab09a7e262550ed8a3e94 |
| crates/mu-model/tests/commands.rs | db4b859c17a3f88766e640856a226f8363d09161 | sha256:baa0814ba272840d354f4a214bb6763cd067460381ea62194a0db592c330ef3a |
| crates/mu-model/tests/drafts.rs | e7659ef81c96fe39ff5a6eae390e08f898c7fc93 | sha256:14c7068219d942e5ad81fca66e1fb7b9e9f414f47a23cf63764cef679a5534c1 |
| crates/mu-model/tests/texts.rs | 09b0cd33b1e10fd53e649dbe2efddd4bb506f917 | sha256:cdcada057e35d70cfac0281e93bdc655dad532bf8d20dbd732b532a4c49432f1 |
| crates/mu-tui/src/dictionary.rs | c3bc113e6d0c5771cfc0186f8180d89ab43b8606 | sha256:b2f3cd80f6b77230c94a0ecd7b0f617f859ae106f8002a4e726f3ceed3da5a39 |
| crates/mu-tui/src/draft_list.rs | 778283253a4214067524be2bfac8eec4b40211af | sha256:81e47a39178feefa77c150742d18be7d34989d0a2d97e1836141c42740d28476 |
| crates/mu-tui/src/drafts.rs | f4fa1b7968bf3f411f7df7735f3b4746dd9df8ee | sha256:c0687fe5724407d258b025cce59ef3eb2449674bf995611fe0614ac151efb98d |
| crates/mu-tui/src/history_search.rs | 8dcf4c5567f614b1402c7c497d895035bdf60292 | sha256:e0f96de8340c603a1238b8a85f78cbbf6390fd347ce9f5d4395899ab36925686 |
| crates/mu-tui/src/lib.rs | 69a9f3e4affeeeecb7c56f73cbe3fc28bbe3c2a5 | sha256:3ae2482fb127f839deb3814e0ac69a000416ae381e6518fd8eb6d715aaeeb52e |
| crates/mu-tui/src/modal.rs | fc153a6e842b625b910c9d033226f15c7a776c1a | sha256:73b794498e37d9eb3e3c8107f83b98de85027c0b2e1e605f71c3d3250ba02e09 |
| crates/mu-tui/src/model.rs | 5a3d18d94280073889eda0e5dbb24c5f2ae41bc1 | sha256:edad123ae89f28cda31748e4155c4c366ae3b1048627bb96e44a90eab6c03642 |
| crates/mu-tui/src/registry.rs | b2546b05f10793aad4148de1bab538f054cd73d3 | sha256:cd0d344b07259da585c07dd2532a8ed9ec7a22422e319bb35b2ceaf5b4bc5d33 |
| crates/mu-tui/src/run.rs | 527ea14b9d8377e6eaf5256476d0b1d6fec93798 | sha256:f9c7233f27b3022f98b17606c2bd2e1f83d2253607dc426ba2a8be9e1dab0f2c |
| crates/mu-tui/src/text_row.rs | 0e38cefc9080e7291ee960aed84c1021a0ff1bc3 | sha256:1e2734ffe8966af86e268e00859674273166ca5fbc681be3bccba2f9b7321f86 |
| crates/mu-tui/src/update.rs | 027704ee3d972af5a2ea119e99e1560830d2d5e4 | sha256:b5c5a3bba8bf6cb67e09ce183563d8eb11e049f298d6b0ff8ed69c674fa36fd4 |
| crates/mu-tui/src/view.rs | ca240a1d51651510b95049bb3ae0ec744af85c2c | sha256:59cb766978d59876fa661ce182d7857fc07d6dea36bd5ad49b00c0da5e7bb9e3 |
| crates/mu-tui/tests/draft_list.rs | e9e745c1ac2223f94ae3011f2f902366ba887996 | sha256:9bc49dd4d157ea6d43deed4486466e4a7ba52d1b99424bed32f83621a2be77ba |
| crates/mu-tui/tests/drafts.rs | 4729ea8b0f1253293a4d7233e07148512ca09e95 | sha256:818cb4484c27cc44ffbb847df4941fa51fbb64b8794d5add33ad9b0b69e9d9dd |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 85fd3a1d3621416dcdfe28d43d2aa5c09909d15f | sha256:6cf9f5c52e316075f817bc84db50ba14facd25fa0498b1f36b4b8fc40f8683d8 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 90eb04372c666477ccbd271f67934cae512d21cb | sha256:006f4c6ac48ddaed18f75b5bae532b2150f20271658335460e877fccd3d8b7f0 |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_a_question.snap | e90c40c30c90bca31b2d2cd5d513fb4323bed959 | sha256:fcf70da1609bc9360506fa017ca1417189de78838bf636efed43538c6628e51b |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_an_empty_draft_list.snap | 30122d7fb62f83df65624fa82dc203ae2082a43c | sha256:766bfccaeb707890db110096a354183a1e47710118ea3781d7091a318f56162b |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_the_draft_list.snap | 407404c654b2a6a2c6d7ee9d5c403d6dd0855c29 | sha256:4d61ef260f2ea89dc7d5b6f1a3d1e50367524b378fe4094c5e69250663f7cb21 |
| crates/mu-tui/tests/support/client.rs | 4cb24231367dd7e38495a1e14a87acfc30570487 | sha256:c3aaf2bca75f0bf2586542aaf20e8749c20949910272c5643e71c325b257cf9c |
| crates/mu-tui/tests/support/mod.rs | dcc0fc88fa3dd9972cc3f47226d507548c31038b | sha256:19fe510cf021e3c96bf7f9bd2a030954cd5bae68a67fc05e2ccef98e66755648 |
| crates/mu-tui/tests/support/rows.rs | 6f95fcc4322934dd8521fc684f2ee5946f73fde4 | sha256:6a8c988aeb2e2919d96f7c20384b3c022faef193af7b2da9029ac3e058f9ea0d |
| docs/src/content/docs/contributing/stored-data.md | e93205a5f5676cb04f6d95d27c40691d5f5e537e | sha256:6d2c51972fc45ca0d0172e84dd1a22943cda3471c393a28136f3cbf2cf3e0ece |
| docs/src/content/docs/contributing/tui-style.md | 9cfbd7ff75b02ec6dd7acd41278c913c9bb314ad | sha256:f0aa5badfe1f634e92a6665e6e456015a1754473081c8cd9e6e74a0f792e3727 |
| docs/src/content/docs/decisions/command-names.md | 8c432d275fd01832c28a3be198f8e7175ac177c6 | sha256:436b299d35790b8e98ab5a0bfba31da123a32cf292b4d857f4ea24800cf0632f |
| docs/src/content/docs/glossary.md | 1c766a4ceca4c74ec6d66707aa18e4b0a4c12454 | sha256:0d3ea11078e129271a21db551ed1ac66d286a74bf8832c222ab89b533f2d62ed |
| docs/src/content/docs/guides/client.md | 5eceb6da1c087d848d7c9b9a1cc72384a9b99e8b | sha256:e02bfb66b06078a7c1dea0758d9926f1d67f1f2c7684c64189b9ddba0bbd0e1b |
| docs/src/content/docs/guides/commands.md | e3d41a93e3c9d5fdb73b5994f3fa1a5ac3da5691 | sha256:5a8f9edb29b02d71df4c62bf652ed221b9624960ab49aafad50cf762547878d7 |
| openspec/changes/draft-list/.openspec.yaml | 3b514ee775e7a232564a9e7d3c6ce24b84911e6a |  |
| openspec/changes/draft-list/clarify.md | 60c2f49cc5744c7544db26fa59f25c907f0921c6 |  |
| openspec/changes/draft-list/design.md | ff4fd7b9d78a917d3df3d23bf14c148d0a58b54c |  |
| openspec/changes/draft-list/explore.md | 9ff09bd07a0f04a39aa9ee987d56eed2568ae9df |  |
| openspec/changes/draft-list/proposal.md | 1ed6ecd2b42bd988d2bf0029f1c46b4abd8b388b |  |
| openspec/changes/draft-list/specs/client-model/spec.md | de39f213e7722370f24477f806a99d7e327864c6 |  |
| openspec/changes/draft-list/specs/draft-list/spec.md | 27525343bb4b856cf05f76e35d89da7c6c0a0b28 |  |
| openspec/changes/draft-list/specs/editor-drafts/spec.md | 3957063d0051576f29e9142e5fb80af7edb3f099 |  |
| openspec/changes/draft-list/tasks.md | sha256:edaa91d689f55001420be16a368dbde201dc649636cc5a45636d08cf68d5299b |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head 9efbe972d8e28222734c65ec2f9faf35ee1657fa.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
