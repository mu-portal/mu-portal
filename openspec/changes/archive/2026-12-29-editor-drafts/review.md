---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T00:23:07+00:00
head: fbdbe0d640b45af30ee74a8c2c698f9f19745363
round: 6
next_id: 20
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

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-16 | verify | blocker | the requirement 'The client works with no file of the drafts' is PARTIAL: All scenarios hold and have tests. One sentence does not hold for one input: "After a write that works, a failed one SHALL give a warning again." On a nearly full disk, the save of a large draft in `notes` fails and warns. The save of `one` in `editor` then works, but the draft of `notes` fails again in the same step, so the step answers only with the failure and the flag stays. The next failed save of `editor` gives no warning. This is the accepted row R-19, unchanged at this head, and `## Not covered` of design.md does not list it. | review > requirement — "The client works with no file of the drafts" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-16 | blocker | accepted | The owner keeps the code: one warning until a write changes the file and no failed write is left. No draft is lost, and the client tries each failed write again. The change for issue 1019 corrects the sentence of the requirement and adds a scenario with a test. | https://github.com/mu-portal/mu-portal/issues/1034 |
| R-19 | blocker | accepted | The owner keeps the code: one warning until a write changes the file and no failed write is left. No draft is lost, and the client tries each failed write again. The change for issue 1019 corrects the sentence of the requirement and adds a scenario with a test. | https://github.com/mu-portal/mu-portal/issues/1034 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f764df68f5f3e1b5f07ac3d5f2c3ef674b70e941 | 977c83ff5e8252bca68695440b9c29de71c43b661b34f1f827e13c7f9c04809a | 09d536c72613 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 26a8fcd7d3bf687dce8866985f25547e22d88fb16cca4e56fc73559fd47518c7 | f2f70b61adff | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 810b3b52a01e353d38cecb6cd2f59a03774326f3 | 72b646f3852da232fbcdd23dd3e792f04c86cbf46c69cbb60ee5e6d28109f274 | f2f70b61adff | changes-requested | 3 | 0 | 0 | 13 |  |
| 4 | implementation | retry | 96faae4c5af482127eb6a30ccc42e6a8fe36c61b | 4fd439a6a3e7727143161819089820eb17a27d3810f9e46397ba0bbf41222e7e | f2f70b61adff | changes-requested | 2 | 0 | 1 | 2 |  |
| 5 | implementation | retry | ba547f4a06dd31d41693fece7cf733a0238ac517 | 8b8d0c565613b11a08f864446af1490208d331cf3067b6c639514751cd61ada7 | f2f70b61adff | changes-requested | 1 | 0 | 1 | 2 | escalated: the operator picks spec, code or test |
| 6 | implementation | pass | fbdbe0d640b45af30ee74a8c2c698f9f19745363 | 8b8d0c565613b11a08f864446af1490208d331cf3067b6c639514751cd61ada7 | f2f70b61adff | approve | 0 | 1 | 0 | 0 | The owner accepted the last finding and asked for this round after the fixes of the CodeRabbit review |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The core finds the draft of an editor for a client | MET | crates/mu-model/src/state/drafts.rs:72 — "self.draft_step(DraftStep::Take { ask, world, editor });"; crates/mu-model/src/state/drafts.rs:134 — "self.drafts.found.push(FoundDraft { ask, draft });"; crates/mu-model/src/drafts.rs:47 — "Ok(steps) => match steps.send(step) {"; crates/mu-model/tests/drafts.rs:179 — "assert_eq!(found, [FoundDraft { ask, draft }]);"; crates/mu-model/tests/drafts.rs:180 — "assert_eq!(client.core.take_drafts(), []);"; crates/mu-model/tests/drafts.rs:189 — "assert_eq!(client.ask("editor").await, [None]);"; crates/mu-model/tests/drafts.rs:196 — "assert_eq!(rig.core.take_drafts(), [FoundDraft { ask, draft: None }]);" |  | 6 |
| The core saves the drafts of a client | MET | crates/mu-model/src/state/drafts.rs:107 — "let id = id.unwrap_or_else(DraftId::generate);"; crates/mu-model/src/state/drafts.rs:103 — "self.draft_write(DraftStep::End { id });"; crates/mu-model/src/drafts.rs:99 — "let mut writes = std::mem::take(&mut self.failed);"; crates/mu-model/tests/drafts.rs:219 — "assert_eq!(rows(dir.path()), [row(draft, "text 19")]);"; crates/mu-model/tests/drafts.rs:323 — "assert_eq!(rows(dir.path()), [row(draft, "two")]);"; crates/mu-model/tests/drafts.rs:395 — "assert_eq!(rows(dir.path()), [row(draft, "two")]);"; crates/mu-model/tests/drafts.rs:227 — "assert_eq!(client.save(draft, "").await, None);" |  | 6 |
| A snapshot counts the saves that wait | MET | crates/mu-model/src/state/drafts.rs:137 — "self.drafts.waiting = self.drafts.waiting.saturating_sub(1);"; crates/mu-model/src/state.rs:430 — "drafts_waiting: count(self.drafts.waiting()),"; crates/mu-model/tests/drafts.rs:247 — "assert_eq!(rig.core.snapshot().drafts_waiting, waiting);"; crates/mu-model/tests/drafts.rs:249 — "assert_eq!(change, Some(parts(&[StatePart::Drafts])));"; crates/mu-model/tests/drafts.rs:261 — "assert_eq!(rig.core.snapshot().drafts_waiting, 0);"; crates/mu-model/tests/drafts.rs:267 — "assert_eq!(first.notice, warning);" |  | 6 |
| Each other change names its parts | MET | crates/mu-model/src/state.rs:900 — "(a.drafts_found, a.drafts_waiting) != (b.drafts_found, b.drafts_waiting)"; crates/mu-model/src/state.rs:294 — "StatePart::Drafts,"; crates/mu-model/tests/drafts.rs:300 — "assert_eq!(change, Some(parts(&[StatePart::Drafts])));"; crates/mu-model/tests/changes.rs:167 — "[parts(&[StatePart::Worlds, StatePart::Focus])]"; crates/mu-model/tests/changes.rs:219 — "(10_000, vec![parts(&[StatePart::Notices])], None)"; crates/mu-model/tests/pictures.rs:306 — "assert_eq!(rig.changed(), [parts(&[StatePart::Pictures])]);"; crates/mu-model/tests/fill.rs:386 — "assert_eq!(rig.changed(), [Changed::Parts(vec![StatePart::History])]);"; crates/mu-model/tests/fill.rs:526 — "assert_eq!((names, history(&rig, ARIA)), (true, Vec::<String>::new()));" |  | 6 |
| An editor gets its draft back | MET | crates/mu-tui/src/drafts.rs:131 — "self.set_text(&draft.text);"; crates/mu-drafts/src/lib.rs:243 — "ORDER BY changed_ms DESC, id DESC"; crates/mu-cli/tests/drafts.rs:110 — "editor_shows(&client, &["one", "twox"]).await;"; crates/mu-tui/tests/drafts.rs:268 — "assert_eq!(texts, ["one", "two"]);" |  | 6 |
| Each running client holds its own drafts | MET | crates/mu-drafts/src/lib.rs:253 — "Some(holder) => !locks.runs(&holder)?,"; crates/mu-drafts/src/lib.rs:198 — "WHERE holder = excluded.holder"; crates/mu-drafts/tests/store.rs:270 — "assert_eq!(take(&mut store, "editor").as_deref(), Some("one"));"; crates/mu-cli/tests/drafts.rs:196 — "data.wait_texts(&["one", "two"]).await;" |  | 6 |
| The client saves while the person types | MET | crates/mu-tui/src/drafts.rs:189 — "if !waits \|\| self.saving == TickWait::Waiting {"; crates/mu-tui/src/update.rs:323 — "model.save_drafts();"; crates/mu-tui/tests/drafts.rs:483 — "assert_eq!((rows.only(), rows.puts), (Some("one"), 1));"; crates/mu-tui/tests/drafts.rs:504 — "assert_eq!(rows.puts, 3);" |  | 6 |
| A quit saves each draft | MET | crates/mu-tui/src/run.rs:271 — "let _ = tokio::time::timeout(LAST_SAVE_WAIT, ended).await;"; crates/mu-tui/src/drafts.rs:208 — "self.core().flush_drafts();"; crates/mu-cli/tests/drafts.rs:121 — "assert_eq!(data.texts(), ["one"]);"; crates/mu-model/tests/drafts.rs:395 — "assert_eq!(rows(dir.path()), [row(draft, "two")]);"; crates/mu-tui/tests/drafts.rs:671 — "assert_eq!(start.elapsed(), Duration::from_secs(2));" |  | 6 |
| An empty editor has no draft | MET | crates/mu-tui/src/drafts.rs:187 — "self.save_where(\|state\| state.draft.is_known() && state.draft_text().is_empty());"; crates/mu-model/src/state/drafts.rs:103 — "self.draft_write(DraftStep::End { id });"; crates/mu-tui/tests/drafts.rs:516 — "assert_eq!((rows.only(), app.take_draft_waits()), (None, Vec::new()));"; crates/mu-tui/tests/drafts.rs:522 — "assert_ne!(rows.all[0].id, draft);" |  | 6 |
| A step through the history changes no draft | MET | crates/mu-tui/src/drafts.rs:115 — "Some(walk) if self.shows_entry() => walk.kept.clone(),"; crates/mu-tui/src/update.rs:1565 — "editor.set_entry(&text);"; crates/mu-tui/tests/drafts.rs:353 — "assert_eq!((rows.only(), rows.puts), (Some("one"), puts));"; crates/mu-tui/tests/drafts.rs:392 — "assert_eq!(rows.only(), Some("older"));" |  | 6 |
| Typed text goes below a draft that comes later | MET | crates/mu-tui/src/drafts.rs:132 — "self.put_below(&typed);"; crates/mu-tui/tests/drafts.rs:303 — "assert_eq!((rows.only(), rows.all[0].id), (Some("one\\nx"), draft));"; crates/mu-tui/tests/drafts.rs:332 — "[(aria, "editor", "one"), (aria, "editor", "x")]" |  | 6 |
| A draft follows its editor | MET | crates/mu-tui/src/drafts.rs:79 — "Some(saved) => saved.text != text \|\| saved.key != *key,"; crates/mu-tui/src/model/editors.rs:116 — "state.draft.touch();"; crates/mu-tui/tests/drafts.rs:557 — "assert_eq!(rows.texts(), [(aria, "log", "old"), (aria, "log", "one")]);"; crates/mu-tui/tests/drafts.rs:598 — "assert_eq!(rows.texts(), [(other_id(ARIA), "editor", "one")]);" |  | 6 |
| A draft with no editor stays | MET | crates/mu-drafts/src/lib.rs:223 — "DELETE FROM drafts WHERE id = ?1 AND holder = ?2"; crates/mu-drafts/tests/store.rs:197 — "assert_eq!(take(&mut second, "notes").as_deref(), Some("two"));" |  | 6 |
| A draft has at most 1 MiB | MET | crates/mu-model/src/state/drafts.rs:93 — "if text.len() > DRAFT_MAX {"; crates/mu-model/tests/drafts.rs:317 — "assert_eq!(rows(dir.path()), [row(draft, "one")]);"; crates/mu-model/tests/drafts.rs:342 — "assert_ne!(second, first);"; crates/mu-model/tests/drafts.rs:356 — "assert_eq!(rows(dir.path()), []);" |  | 6 |
| The client works with no file of the drafts | PARTIAL | crates/mu-model/src/drafts.rs:115 — "DraftAnswer::Written(reason.map_or(Ok(changed), Err))"; crates/mu-model/src/state/drafts.rs:160 — "let is_new = !std::mem::replace(&mut self.drafts.failed, true);"; crates/mu-model/tests/drafts.rs:389 — "assert_eq!(again.id, warning.id);"; crates/mu-cli/tests/drafts.rs:222 — "assert_eq!(fs::read_to_string(data.file()).unwrap(), "not a database");" | All scenarios hold and have tests. One sentence does not hold for one input: "After a write that works, a failed one SHALL give a warning again." On a nearly full disk, the save of a large draft in `notes` fails and warns. The save of `one` in `editor` then works, but the draft of `notes` fails again in the same step, so the step answers only with the failure and the flag stays. The next failed save of `editor` gives no warning. This is the accepted row R-19, unchanged at this head, and `## Not covered` of design.md does not list it. | 6 |
| The file of the drafts is private | MET | crates/mu-drafts/src/lib.rs:126 — "let mut conn = private_file::open_or_create(&path, &KIND)?;"; crates/mu-identity/src/private_file.rs:264 — "only_for(path, &metadata, current_uid())?;"; crates/mu-drafts/tests/store.rs:70 — "assert_eq!(mode & 0o777, 0o600);"; crates/mu-drafts/tests/store.rs:123 — "refused(dir.path());"; crates/mu-identity/src/private_file.rs:589 — "assert!(matches!(error, PrivateFileError::NotAFile(_)), "{error}");" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A free draft | crates/mu-model/tests/drafts.rs: a_free_draft_comes_one_time | covered | pass | 6 |
| No draft | crates/mu-model/tests/drafts.rs: an_editor_with_no_draft | covered | pass | 6 |
| A core with no file | crates/mu-model/tests/drafts.rs: a_core_with_no_file | covered | pass | 6 |
| A new draft and its next text | crates/mu-model/tests/drafts.rs: the_last_text_wins | covered | pass | 6 |
| A text after a text that is too large | crates/mu-model/tests/drafts.rs: the_largest_text_and_one_byte_more | covered | pass | 6 |
| A failed write runs again | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 6 |
| The end of a draft | crates/mu-model/tests/drafts.rs: an_empty_text_ends_the_draft | covered | pass | 6 |
| The last save ends | crates/mu-model/tests/drafts.rs: the_snapshot_counts_the_saves_until_they_end | covered | pass | 6 |
| A save that fails | crates/mu-model/tests/drafts.rs: only_a_write_that_works_lets_a_failed_one_warn_again | covered | pass | 6 |
| The focus moves | crates/mu-model/tests/changes.rs: a_move_of_the_focus_names_its_parts | covered | pass | 6 |
| A prompt changes | crates/mu-model/tests/changes.rs: a_prompt_names_its_pane | covered | pass | 6 |
| The theme changes | crates/mu-model/tests/changes.rs: a_theme_names_the_configuration | covered | pass | 6 |
| A notice goes after its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 6 |
| A notice shows until its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 6 |
| A picture comes | crates/mu-model/tests/pictures.rs: a_picture_names_its_part | covered | pass | 6 |
| The lines of a search come | crates/mu-model/tests/changes.rs: the_lines_of_a_search_come | covered | pass | 6 |
| The fill of a history ends | crates/mu-model/tests/fill.rs: the_fill_of_a_history_ends | covered | pass | 6 |
| A typed text of another client comes | crates/mu-model/tests/fill.rs: a_typed_text_of_another_client_comes | covered | pass | 6 |
| A Reset empties a history | crates/mu-model/tests/fill.rs: a_reset_empties_a_history | covered | pass | 6 |
| A draft comes | crates/mu-model/tests/drafts.rs: an_answer_names_only_the_drafts | covered | pass | 6 |
| A quit and a restart | crates/mu-cli/tests/drafts.rs: a_draft_of_two_lines_survives_a_quit | covered | pass | 6 |
| A kill | crates/mu-cli/tests/drafts.rs: a_draft_survives_a_kill | covered | pass | 6 |
| Two editors | crates/mu-tui/tests/drafts.rs: each_editor_gets_its_draft_one_time | covered | pass | 6 |
| Two worlds | crates/mu-tui/tests/drafts.rs: each_world_has_its_draft | covered | pass | 6 |
| A rename of the world | crates/mu-cli/tests/drafts.rs: a_draft_follows_a_renamed_world | covered | pass | 6 |
| A layout that comes later | crates/mu-tui/tests/drafts.rs: a_layout_that_brings_an_editor | covered | pass | 6 |
| A second client | crates/mu-cli/tests/drafts.rs: a_second_client_has_its_own_drafts | covered | pass | 6 |
| The older draft waits | crates/mu-drafts/tests/store.rs: the_newest_free_draft_comes_first_and_the_older_one_waits | covered | pass | 6 |
| A layout with fewer editors | crates/mu-drafts/tests/store.rs: a_draft_of_another_editor_stays_free | covered | pass | 6 |
| A change | crates/mu-tui/tests/drafts.rs: a_change_is_saved_after_one_second | covered | pass | 6 |
| Typing with no pause | crates/mu-tui/tests/drafts.rs: three_seconds_of_typing_make_three_saves | covered | pass | 6 |
| A quit at once | crates/mu-cli/tests/drafts.rs: a_quit_at_once_after_a_key | covered | pass | 6 |
| A write that failed before | crates/mu-tui/tests/drafts.rs: a_quit_runs_a_failed_save_again | covered | pass | 6 |
| A save that does not end | crates/mu-cli/tests/drafts.rs: a_quit_while_the_file_takes_no_write | covered | pass | 6 |
| A send | crates/mu-tui/tests/drafts.rs: a_send_ends_the_draft_at_once | covered | pass | 6 |
| A send of an entry of the history | crates/mu-tui/tests/drafts.rs: a_send_of_an_entry_ends_the_draft | covered | pass | 6 |
| A refused text | crates/mu-tui/tests/drafts.rs: a_send_ends_the_draft_at_once | covered | pass | 6 |
| A clear | crates/mu-tui/tests/drafts.rs: a_clear_ends_the_draft_at_once | covered | pass | 6 |
| A quit during a walk | crates/mu-tui/tests/drafts.rs: a_quit_during_a_walk | covered | pass | 6 |
| A second walk | crates/mu-tui/tests/drafts.rs: a_second_walk_keeps_its_own_text | covered | pass | 6 |
| An edited entry | crates/mu-tui/tests/drafts.rs: an_edited_entry_is_the_draft | covered | pass | 6 |
| A key before the draft | crates/mu-tui/tests/drafts.rs: typed_text_goes_below_the_draft | covered | pass | 6 |
| A quit before the draft comes | crates/mu-tui/tests/drafts.rs: a_quit_before_the_draft_comes | covered | pass | 6 |
| A rename of the editor | crates/mu-tui/tests/drafts.rs: a_rename_just_before_a_quit | covered | pass | 6 |
| A rename with no edit after it | crates/mu-tui/tests/drafts.rs: a_rename_saves_the_draft_with_the_new_name | covered | pass | 6 |
| A free draft of the new name | crates/mu-tui/tests/drafts.rs: a_rename_saves_the_draft_with_the_new_name | covered | pass | 6 |
| A world with another id | crates/mu-tui/tests/drafts.rs: a_draft_follows_its_world_to_another_id | covered | pass | 6 |
| The editor comes back | crates/mu-drafts/tests/store.rs: a_draft_of_another_editor_stays_free | covered | pass | 6 |
| The largest text | crates/mu-model/tests/drafts.rs: the_largest_text_and_one_byte_more | covered | pass | 6 |
| One byte more | crates/mu-model/tests/drafts.rs: the_largest_text_and_one_byte_more | covered | pass | 6 |
| A clear after a text that is too large | crates/mu-model/tests/drafts.rs: a_clear_after_a_text_over_the_limit | covered | pass | 6 |
| A file that is no file of the drafts | crates/mu-cli/tests/drafts.rs: a_file_that_is_no_database | covered | pass | 6 |
| A file of a later format | crates/mu-drafts/tests/store.rs: a_file_of_a_later_format | covered | pass | 6 |
| A write that fails | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 6 |
| A new file | crates/mu-drafts/tests/store.rs: a_new_file_is_private_and_names_a_world_by_its_id | covered | pass | 6 |
| A file that others can read | crates/mu-drafts/tests/store.rs: a_file_that_others_can_read | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test drafts --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_interface_of_mu_model_holds_owned_values)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=real_workspace_has_no_violation)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(lock)'` (round 6)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_follows_a_renamed_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_of_two_lines_survives_a_quit)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_survives_a_kill)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_at_once_after_a_key)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_second_client_has_its_own_drafts)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_sent_draft_does_not_come_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_draft_of_another_editor_stays_free)'` (round 6)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_file_of_a_later_format)'` (round 6)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_file_that_others_can_read)'` (round 6)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_new_file_is_private_and_names_a_world_by_its_id)'` (round 6)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=the_newest_free_draft_comes_first_and_the_older_one_waits)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_move_of_the_focus_names_its_parts)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_prompt_names_its_pane)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_theme_names_the_configuration)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=an_expired_notice_names_the_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=the_lines_of_a_search_come)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_clear_after_a_text_over_the_limit)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_core_with_no_file)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_save_and_a_failed_end_run_again)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_file_that_does_not_open)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_free_draft_comes_one_time)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_answer_names_only_the_drafts)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_editor_with_no_draft)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_empty_text_ends_the_draft)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=the_largest_text_and_one_byte_more)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=the_last_text_wins)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=the_snapshot_counts_the_saves_until_they_end)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=a_reset_empties_a_history)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=a_typed_text_of_another_client_comes)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=the_fill_of_a_history_ends)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test pictures --locked -E 'test(=a_picture_names_its_part)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_change_is_saved_after_one_second)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_clear_ends_the_draft_at_once)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_draft_follows_its_world_to_another_id)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_layout_that_brings_an_editor)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_before_the_draft_comes)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_during_a_walk)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_with_a_save_that_never_ends)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_rename_just_before_a_quit)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_rename_saves_the_draft_with_the_new_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_second_walk_keeps_its_own_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_ends_the_draft_at_once)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_of_an_entry_ends_the_draft)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=an_edited_entry_is_the_draft)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=each_editor_gets_its_draft_one_time)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=each_world_has_its_draft)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=three_seconds_of_typing_make_three_saves)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=typed_text_goes_below_the_draft)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=the_end_of_a_draft_that_the_file_never_held)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=only_a_write_that_works_lets_a_failed_one_warn_again)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_runs_a_failed_save_again)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_whose_second_try_works_gives_no_warning)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_warning_goes_when_the_save_works)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_while_the_file_takes_no_write)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_file_that_is_no_database)'` (round 6)

## Dropped

None.

## Lens notes

- verify: R-19 (accepted) still describes the code: Writer::run in crates/mu-model/src/drafts.rs answers with the failure alone when one write of a step works and another fails. The row is closed and there is no new evidence, so it is not raised.
- verify: hold_a_draft in crates/mu-drafts/tests/store.rs has the attribute ignore, but a_draft_is_free_after_a_kill runs it as a child process with --ignored and asserts on it. It is a helper process and no disabled test, so it is no finding.
- verify: ask_drafts in crates/mu-tui/src/drafts.rs also asks for an editor of a world that is not the current one, if a returned text made its state. D6 names only the editors of the layout on the screen. Without the ask, that returned text would not be saved before the quit, and no scenario gives a wrong result on it.
- verify: unlisted-edge: the thread of the drafts panics while steps wait in its queue. Those steps get no answer, so drafts_waiting does not reach 0, and the quit waits its full 2 seconds.
- verify: Each read check of tasks.md holds: telemetry.md, client.md, glossary.md, stored-data.md, workspace.md and client-layers.md make the statement that the task names.
- verify: The PARTIAL grade of The client works with no file of the drafts rests only on the accepted row R-19. No finding raises it again, because there is no new evidence. A line about this input in Not covered of design.md, or a narrower sentence in the spec, would let the requirement be MET.
- verify: hold_a_draft in crates/mu-drafts/tests/store.rs has the attribute ignore, but it is no disabled test: a_draft_is_free_after_a_kill runs it as the process that it kills.
- verify: a_draft_follows_a_renamed_world sends keys after a wait for the top row alone, and a client drops keys during a load of the journal. No load starts for a journal with no event, and no world of the test connects, so no order of events that fails is known. That the journal of that server is empty is inferred from the disconnected worlds and not read in the server code.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/editor-drafts/spec.md","Requirement: A draft follows its editor"],"the client SHALL save the draft with the new name or the new id"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | pap-1: No decision saves a draft after a rename of its editor or another id of its world. D6 moves only the state in memory, and D8 saves only an editor whose text changed. A draft that was saved before the rename keeps the old name or id in the file, so the renamed editor is empty after a restart.; ped-2: No decision starts a save after a rename of an editor or another id of the world. D8 saves only a marked editor whose text differs, and a rename or a move changes no text. The row keeps the old name or id, and the draft does not come back after a restart. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/editor-drafts/spec.md","Scenario: Two worlds"],"- **WHEN** the user quits the client, starts it again and goes to `beta/bryn`"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | No step of the covering tasks 3.1 and 4.1 changes the current world, so nothing proves the scenario Two worlds: the ask that a change of the focus starts, and the draft of the second world in the same editor name. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: What the draft text of an editor is"],"The first entry keeps the text before it, and a next entry keeps that same text."] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | D7 ends a walk only when the text before the walk comes back. A send empties the editor with `set_text` and not with `set_entry`, so the old entry and its old text stay. After `one`, Up, Enter, `two`, Up, the draft is `one` and not `two`, and a quit then loses `two`. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/editor-drafts/spec.md","Scenario: A save that does not end"],"the client ends after at most 2 seconds of waiting, with the status 0"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | Task 3.5 proves the scenario A save that does not end only with the paused clock in mu-tui. That shows the end of the wait, but not that the process ends with the status 0 while the thread of the store is blocked, which is the reason of D4. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/editor-drafts/spec.md","Requirement: A quit saves each draft"],"it SHALL save each changed text of an editor of a world before it ends"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | A save that failed is never tried again. The client compares with the text that it gave to the last save, and the core reports a failure only as a warning. So after one failed write, such as a full disk or a lock of over 5 seconds, a quit with no further edit saves nothing, also if the file works again. A failed end leaves the sent draft in the file in the same way. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The interface of the core"],"Saves the text, and gives the id of the draft. An empty text ends the draft and gives none"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  | scope? deviates-design 0.60 | D5 does not say which id save_draft gives for a text over the limit, and no task tests the text after it. If the call gives none, the client loses the id of the draft that stays: a send of the large text then leaves the old draft, and a next text that fits makes a second one. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/editor-drafts/spec.md","Requirement: An empty editor has no draft"],"WHEN an editor of a world becomes empty, the client SHALL remove its draft with no wait."] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | No task tests a send of a history entry that the person did not edit. The editor then becomes empty through set_text and not through set_entry. If the text before the walk stays the draft text, the draft survives the send and comes back after a restart. |
| R-8 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D6: The state of an editor holds its draft"],"If the editor holds text, the draft goes first and that text below it, as `Editors::give_to` joins two texts."] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The join of a coming draft with typed text repeats the rule inline in Editors::give_to. That rule is no function, and neither D6 nor task 3.1 extracts it, so the new drafts.rs gets a second copy. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The interface of the core"],"`Snapshot` gets `drafts_waiting`, the count of the saves that did not end. `StatePart` gets `Drafts`, for an answer that waits"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The closest pattern for ask, answer and take-once is the pictures, not the returned texts. D5 lacks its snapshot count of waiting answers, without which the core names no Drafts part when an answer comes. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","Choices that the owner notices"],"a rename of an editor moves only the drafts of the client that ran it"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The proposal tells the owner that a rename moves only the drafts of the client that ran it. At head, each other running client that shows the layout gets the saved rename with its configuration and swaps its editors too, so its drafts also move. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: A lock file tells whether a holder runs"],"read the drafts of the world and the editor, the newest first"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | Two free drafts of one editor can have the same changed_ms, and D3 orders them only as the newest first. The take is then not defined, and a store test that puts two drafts in a row can fail by chance. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/editor-drafts/spec.md","Scenario: A rename of the editor"],"saves the layout, quits the client and starts it again"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  | severity? should-fix 0.74 | A rename in arrange mode that the user does not save, followed by a quit or a kill, leaves the draft under a name that the saved layout does not hold. The next start shows the old name with no draft. The scenario covers only a saved layout, and Not covered does not list this. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The format 1"],"text TEXT NOT NULL"] | resolved | resolved in round 3 from fixed 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The text of a draft has an unbounded domain, and each planned test uses short words. A put and a take must give the same bytes for each text, also with a NUL, a CR, a line break at the end and signs outside ASCII. |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/drafts.rs",131] | resolved | resolved in round 4 from fixed 1ff8b7a59b9f97f40fcc4fb96842258aacb90c9c | 3 |  | severity? should-fix 0.79 | A take that finds no draft clears the flag of a failed write, so the next failed write warns again with no write that worked. With a full disk, a failed save, a first change to another world and one more failed save give two warnings. The requirement asks for one until a write works, and D5 lets only a save that works clear the flag. |
| R-15 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/drafts.rs",249] | resolved | resolved in round 4 from fixed 1ff8b7a59b9f97f40fcc4fb96842258aacb90c9c | 3 |  |  | The test of the scenario The last save ends checks only the count. It never reads the change that comes when the saves end, so no test asserts that this change names the drafts. Only the change of a found draft has that assertion. |
| R-16 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client works with no file of the drafts"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1034; reason: The owner keeps the code: one warning until a write changes the file and no failed write is left. No draft is lost, and the client tries each failed write again. The change for issue 1019 corrects the sentence of the requirement and adds a scenario with a test. | 4 | operator override |  | the requirement 'The client works with no file of the drafts' is PARTIAL: The requirement says "SHALL show one warning that says that the drafts are not saved and why" and "After a write that works, a failed one SHALL give a warning again". Input with the wrong result: on a full disk, a save of alpha/aria fails, the person goes to beta/bryn for the first time and its take finds no draft, and the next save fails. No write worked, but the client warns a second time, because the take cleared the flag. All other parts hold and have tests. |
| R-17 | 4 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/drafts.rs",136] | resolved | resolved in round 5 from fixed 2256252698c52b74e43b69adc285d0d7cf1e3582 | 4 |  | severity? should-fix 0.64 | The end of a draft that never reached the file clears the flag of a failed write, so on a full disk each sent text brings the warning again. The save of `one` fails and warns. Enter ends that draft: the thread drops the failed save and runs a DELETE that matches no row, which SQLite ends with success and no write. The core takes that as a write that worked, and the failed save of `two` warns a second time, although nothing reached the file. |
| R-18 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A file that is no file of the drafts"] | resolved | resolved in round 5 from fixed 2256252698c52b74e43b69adc285d0d7cf1e3582 | 4 |  |  | covered row 'A file that is no file of the drafts' has no verification run |
| R-19 | 5 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/drafts.rs",115] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1034; reason: The owner keeps the code: one warning until a write changes the file and no failed write is left. No draft is lost, and the client tries each failed write again. The change for issue 1019 corrects the sentence of the requirement and adds a scenario with a test. |  | operator override | severity? should-fix 0.75 | A step whose new write works and whose older failed write fails again answers only with the failure, so the write that worked does not clear the flag. Example on a nearly full disk: the save of a 900 KB draft in `notes` fails and warns. The save of `one` in `editor` then works, but the draft of `notes` fails again in the same step. When the disk is full and the next save of `editor` fails, no warning comes, although a write worked in between. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-155302.524.yaml | 894d80653ead167f3936fb0d596ff03650b0aca4 | sha256:c62a3a4a9d8395e40c536b684b14e875cf5c6e2cf6b0187bb05971619943d8d2 |
| Cargo.lock | cde666f79cd4baeb0fff8ae12fc2d16de4c58ce0 | sha256:7473fbda223ca5f7de63466042af1a2fd0ac22f6d47211e0119782aea3950d2b |
| architecture/model.c4 | 9d60095df85923abec5cb6d8f80a7bab51b134cc | sha256:461286621a333bc2dde9af3e017d54858f494a489a7905fbab1093bb3a3b3e67 |
| crates/mu-cli/src/client.rs | fb52ad438a7135c18b800b023a21acb6023ae089 | sha256:3627bc6a5e754d9dd6500fe31fd107adf4ae19042bcabbbb1a7545fea3252c4e |
| crates/mu-cli/src/migrate_verb.rs | 8f0f04cbb93b3a0c7e75df890949d2decbd1c577 | sha256:2ddb2bf77ed7deaf6753a001afd5c9ad361848d3f75bb4707e73b6c4001e2b4f |
| crates/mu-cli/tests/doctor.rs | 2764b692b0efcc0d9489db6a7e70be16c08a9dcd | sha256:afb4c5f317d3451d6d2657b0691fdec4165bf1168e5f7269edd79edd392ebf0d |
| crates/mu-cli/tests/drafts.rs | 4e8411060d2bba238d7de082e03b34bebd4fe287 | sha256:37be3c6f9960296fd55bd69a103512e3271ef8715a656a2995cdd697080f390f |
| crates/mu-cli/tests/migrate.rs | 007905934632dfe00dd619c34061f9846d2e25c3 | sha256:5c2aa63f9b58cd1f3d4d8637bc368e268c07ffcd05ded1acc00037dde838ffec |
| crates/mu-cli/tests/support/process.rs | 4a832aa0f09c32f08e37eb23162c295900d1779d | sha256:46775545dbf0808e4d3111f8860af92ec11540a9c4c3dde4d5a69456c4b36229 |
| crates/mu-cli/tests/workspace_boundary.rs | 1efc95597112085d516dc82607f2295e9f2fddd4 | sha256:01bb3fac8c103afd421d451c892bcd42bc01a4e4cecdb056f94bdaf5216eaf19 |
| crates/mu-config/Cargo.toml | 46affdbaf6d395366be6d342ceee50ab29d74bc6 | sha256:e6ed41d26597eeb87713a9e7ba39c7492a81de087fae9d6ac2fcd0069ccaff9e |
| crates/mu-config/src/lib.rs | 520c23d9c5eacc44cec05f353f8acbacb0df116b | sha256:d199ad95bc3f70cfc7de26801763d222ef130b0b1f81540beefb6851db1e361c |
| crates/mu-config/src/lock.rs | 805cd3eba4e53e3a98f0001c4c082254e647e922 | sha256:9813cae45a124368a6d9d3f3d62b0d553fe98ba01bc8eceac85d209d0196496a |
| crates/mu-core/src/journal/file.rs | 656c6053f234069a43e40cd1e8eb97d3c8522a81 | sha256:0a4caab58cf927f0ce0f40cca48b95ba0a9937147062e064d29c050eb3f600db |
| crates/mu-core/src/journal/migrate.rs | a8d0009e7dab4d40ed247e12b1a9706026ab4529 | sha256:c65d6a8ea1c2fa6851ec073869a3565a3c25ee7606d624531e5dba9fbf5d0622 |
| crates/mu-core/src/lib.rs | 98d1af695fc22e897201f1ae32985cece461c0b6 | sha256:c590b996f79d2c570c721e1fb48b25dc7310248db81a05bbe5819b4bbe415914 |
| crates/mu-core/src/lock.rs | absent | sha256:ef502bd50d31ab1132a1f7f7baf9514c5f291b718da697e0e2c508853822ffc5 |
| crates/mu-drafts/Cargo.toml | f17e5236e2020d5f5bc1f56a8e181515d5798c61 | sha256:32cae09ac71175b1f07f0904b53be16c96d32ed7b2b1fc602a48479a77b99ed4 |
| crates/mu-drafts/src/lib.rs | 6a3e9ea94b941f3b646c9bf87fc2b03ad1ccbbb4 | sha256:4845d284144598d3695a40483eef40d37a5eb641a9f0dd76b855f4435d53c42c |
| crates/mu-drafts/tests/data/drafts-format-1.db | 739985c4d74bd197945dec6b635cea67eee03066 |  |
| crates/mu-drafts/tests/store.rs | 54b6aca8241c5b13a784efb8d72d14ae282be5fa | sha256:9cb8a5cc6281cb3765ea2b524679c3ad7dd12e13fdc53a6905bb434042c31e06 |
| crates/mu-model/Cargo.toml | 5b72bb214d1a61223b8dd1c020650142b2a2419e | sha256:c74fc9ead3c64abe83b02abe76deedecccf8006c3794e5d2cf648b065552b900 |
| crates/mu-model/src/calls.rs | 9768665f4f1b5a3afded03ebe0635ebe0f20e67f | sha256:262e952e1f66695ee387cfc993e83801f050a706cb43b3f208a57aa768cfd52f |
| crates/mu-model/src/core.rs | 050ce88396724f2fbf698313e9619c45bb78b1c3 | sha256:34c35a50c4ee083ef22f831b040c70a21fde0a81faa8fd686f1811af2963f299 |
| crates/mu-model/src/drafts.rs | 63cdb33585b910635c36f16b0ddca71e31988e27 | sha256:80bb85fd8a9487343fe7004720ff28d1f03d3e11b295c93e506f4a0de780a5d3 |
| crates/mu-model/src/drive.rs | d6c0dd6555aaa0a034c06fb62becd37526cae5e0 | sha256:77d5d86f2c91b828f04875a7e0cd0a6e8f07a605c8d27a86911cb888a36ef8f5 |
| crates/mu-model/src/edge.rs | 453232f9d107d868e24fb085313ffe485a8d36a8 | sha256:1ec14f9dacb6380b7184b3843c04a323e8dfffd85c063416ac0c46c43358ff39 |
| crates/mu-model/src/input.rs | 7518dc9f3c315f5d73aa5bf27b232e6128fe2d20 | sha256:4056d021b4211ef622a47c662566da382d41cad5b888762ed09d095471101340 |
| crates/mu-model/src/lib.rs | 861a94ddf41e067051ea8342994e7953d59523b6 | sha256:5f52f072e8d8c11e767af2267f2fb268c01523deaa92302b41e395ff11e6dce4 |
| crates/mu-model/src/server.rs | e108ab8e1ee05c4134fcae1ad47883931c02076f | sha256:f47c0ba47a9174861c531ac8d7beef359814ac6e942555fcb1934304200aaa99 |
| crates/mu-model/src/state.rs | 20d89c992ecf21a2221083dfe5f90bd731557d09 | sha256:62e8fc33f2c33aee10bf88feaa905665e36b2d6ff898816c5976bbcc2f7c3fce |
| crates/mu-model/src/state/drafts.rs | 1dfda99d436548a30058d1647be73399e380af59 | sha256:b4723a28727e663f0c5b23775ff42ecf432dc727d8ca3d6fd7a6a95b9fdfa2c4 |
| crates/mu-model/src/state/notices.rs | 07fb821634b6565201a82c61b3178216ab3a03f8 | sha256:11351f355553220c28014865fd67b6af45f18daebe09dfebc93c8ef3b4e4e346 |
| crates/mu-model/src/telemetry.rs | 42a693d503897dac74459799b7188d4060ae1112 | sha256:423900759064b0e5739642a34fc56562ea1474f5f877e22cc8f109e9c1c65a75 |
| crates/mu-model/tests/changes.rs | 79ab3426d781b392c60475975ad09f5d47a7bbc7 | sha256:d843b5ccb1f617d592b4b7d76ac6b24b66066df6b95d3b9280c8263d19a4d94b |
| crates/mu-model/tests/drafts.rs | b244e943ca394b1b9cefe66b9e24797250c54222 | sha256:03cb6a4db9182e71062d174b33c9e8dced3a518ce13f5a9415c468f0065ff5c9 |
| crates/mu-server/src/listener.rs | 890add3aa00897132f9010ddd13677945712bade | sha256:26dba1be70b2c90521caf0b8e33474dbe47a2a5a7dfe1f0238bd3e717b970d17 |
| crates/mu-tui/src/drafts.rs | 7265655125e71304751b82e3dd6ae3c2606814ee | sha256:54583731d64ac0956db641ca389a0bdafe7349dd4df4518068aad18ef5cffda2 |
| crates/mu-tui/src/editor.rs | d18f8910edc8713b74e1407092021b21b332efbe | sha256:df7fa0ec101073af57b84ba024baf5f70a7806a0589c9d53f4b4c91df32da817 |
| crates/mu-tui/src/lib.rs | 45017942c8a13527896e7eb7c6aeda28a748fa1a | sha256:701b99a714f844af962e746a2afbf091acefd78b384505bc5b6c500a49601f75 |
| crates/mu-tui/src/model.rs | e5c5675e074f949bc3b0d38a2844c7f56a2ca50e | sha256:f09d258e3b3e9a664171e443de52e78b6b3ff336c888c19b6838533f4e064e5e |
| crates/mu-tui/src/model/editors.rs | a29838d64e073f260a357d45e21975a2b28e7bf0 | sha256:01a9020aa5eecff584f0cb45dc3aeaac8b4381df988a2adabd3c29886478cfc9 |
| crates/mu-tui/src/run.rs | 5d9783eda0cb772eff8399cf8395ab8acc257b4c | sha256:adaf40cd0952db7556766ceec3b96cb7a115c21bd9eb4f5d963b9eefba3ca80e |
| crates/mu-tui/src/update.rs | f8ef444a74b9635701a511b0bee34c7e21071ad3 | sha256:f74bb427d17db29086dae946ffcf4101450b8920f2140a269be12e562be221df |
| crates/mu-tui/tests/drafts.rs | a1a34a5798d4e6990211a2c24d1965ba5d2c2ca4 | sha256:b614207d555552f3b57042ed1da1127850fe3867baa9f98ecdf3269fb00b3061 |
| crates/mu-tui/tests/support/client.rs | 87c7e44ee3e74af947d570d9fd73920868f03e40 | sha256:a6e47d85373b4d615bcb423d9c9c5c8675fcf155644f35bafdd3d4f06779c78c |
| docs/src/content/docs/architecture/crate-layout.mdx | 6a2d85f431e5c056f78b2808925aca23844ded8c | sha256:a2576c9197f82b8262f84cda5f93e62215d4d56b4b8b0c2c4c80917077607844 |
| docs/src/content/docs/architecture/target.mdx | c90a1f014ece79397fb723ecbf825a2512f33b2f | sha256:cfe6b8b42d28d7b1e84efce538c64833a290cc2a71d63a0e6ad240abc0bc8de9 |
| docs/src/content/docs/contributing/stored-data.md | 59882b494ea85e5e3b9f39dbe5f829c3b428ea72 | sha256:02b7afad46124c75db75ee587d6dafab17a6508e3a5bf3519b267f3d0d6e80fb |
| docs/src/content/docs/contributing/workspace.md | 0cd963f4c2751835c3d47e5e12675ca8161c7eb6 | sha256:360ee7ec482ddb1b3fada2fc8c6d95a41126775408016420d823a9ecf2e67090 |
| docs/src/content/docs/decisions/client-layers.md | 7bca71960e7d26c39e5d7bdfed552ed80f61ef87 | sha256:80f52c7aeec2c43a604768adc25679f9304d8960ee067bc4e72ca8271a7b9ac3 |
| docs/src/content/docs/decisions/telemetry.md | cca10318a134f7677ab2ace97cfe49078f22f556 | sha256:b0d909081a44c9e4e1cf6c480e9712fb08e79305df586355c6193330bc6845ce |
| docs/src/content/docs/glossary.md | 1b8c92cb1b2104c45d0be9e4cd745b88177ee896 | sha256:096933d9b0cba10ad413827740272035b0f08f1758f5a968c92bb6e2f70c239b |
| docs/src/content/docs/guides/client.md | 9ac5ee5818ed5a4ca3c31af3d344ceb57fbaa92e | sha256:e61bed92a02ff01635f65a00dc0ce590a570403efeef1feb4ec8cc611bead2cd |
| openspec/changes/editor-drafts/.openspec.yaml | b2c211cbaf187a8fa9d46364b2df0c98c641a935 |  |
| openspec/changes/editor-drafts/clarify.md | 60c2f49cc5744c7544db26fa59f25c907f0921c6 |  |
| openspec/changes/editor-drafts/design.md | 24a51b062cb86953e8810903ed6c89cffc8fd738 |  |
| openspec/changes/editor-drafts/explore.md | 585dac73474b9e13b045d728f9d6568be8850550 |  |
| openspec/changes/editor-drafts/proposal.md | e319ccb9f035223b666491b33ccc5f4035a7da9c |  |
| openspec/changes/editor-drafts/specs/client-model/spec.md | 78c78e00b376862c0ff98d10c1c12c7d71562d7e |  |
| openspec/changes/editor-drafts/specs/editor-drafts/spec.md | 207bcf6866d19fd17e1b7839f5344f9bf7d42376 |  |
| openspec/changes/editor-drafts/tasks.md | sha256:fc6d8f3932638666bbbc08ca3347a8feb4216eabb208dc763aa24d57c939753a |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-29)

Verdict approve at head 1b881ae8a82cab4061a39835f0ce7d60fabde9be.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
