---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T03:15:16+00:00
head: 7cd9addd50af663966e56feca51ada3eff57d6a3
round: 5
next_id: 39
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
| R-36 | verify | blocker | in-change | the requirement 'The client works with no file of the drafts' is PARTIAL: Each of the four scenarios holds and has a test. The sentence `IF the client cannot open or write the file of the drafts, THEN it ... SHALL show one warning that says that the drafts are not saved and why` does not hold for one input: a client with no XDG_DATA_HOME and no HOME, whose user types `one`. No draft is saved, and no warning shows. Either the client gives the warning at the first text, or design.md names this input under Not covered. See ver-1. | review > requirement — "The client works with no file of the drafts" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-37 | verify | blocker | in-change | A client with no data directory (no XDG_DATA_HOME and no HOME) shows no warning while it runs, although it saves no draft. ask_draft answers with no draft, save_draft only notes the id, and neither gives a notice. The person learns of it only from the line on stderr after the quit, when the text is lost. The requirement asks for one warning if the client cannot open the file, and the Not covered list of this design does not name this input. The archived design of the change editor-drafts excluded it, but this design does not repeat that. | crates/mu-model/src/state/drafts.rs:157 — "self.drafts.without_file.insert(id);" | In the branch of save_draft for a client with no file, call warn_not_saved(NO_FILE) for a text that is not empty, and let a_core_with_no_file expect that one warning. If the silence is wanted, name this input under Not covered of design.md instead. |  | severity? should-fix 0.80 | unmet-requirement |
| R-38 | verify | should-fix | in-change | D4 says that unsaved_draft gives none after an answer that left no failed write, and that save_last gives the text for a save that did not end. In the code, unsaved_draft itself also gives `the last save did not end` while any save or end still runs, with no failed write. D4 records the reason for a client with no file, but not this one, so a later client that asks during a normal save gets a reason that the design does not name. | design.md > D4: The core says which text is not saved — "gives the reason of the last answer that left a failed write, and none after an answer that left none." | State in D4 that unsaved_draft also gives a reason while a save or an end still runs, after the reason of a failed write, and that save_last takes this text from it. No code has to change. |  |  | drift |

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
| 5 | implementation | pass | 7cd9addd50af663966e56feca51ada3eff57d6a3 | 61d77be52cf8f4fd1712f1276903cb46dddb68659b5c46f9f5e42ddbb271dd3a | 7945bc075c7a | changes-requested | 2 | 0 | 0 | 0 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The core lists the drafts for a client | MET | crates/mu-drafts/src/lib.rs:255 — "ORDER BY changed_ms DESC, id DESC"; crates/mu-drafts/src/lib.rs:280 — "holder: self.locks.holder(holder.as_deref())?,"; crates/mu-model/src/state/drafts.rs:225 — "world: self.session.moved(draft.world),"; crates/mu-model/src/state/drafts.rs:220 — "&format!("the drafts did not load: {reason}"),"; crates/mu-model/tests/drafts.rs:592 — "("three", DraftHolder::ThisClient),"; crates/mu-model/tests/drafts.rs:620 — "assert_eq!(result.unwrap()[0].world, other_id(ARIA));"; crates/mu-model/tests/drafts.rs:634 — "assert_eq!(client.alert(), Some(notice(Level::Warning, &warning)));" |  | 5 |
| The core pulls a draft for a client | MET | crates/mu-drafts/src/lib.rs:303 — "check_holder(&transaction, &self.path, &self.locks, id)?;"; crates/mu-drafts/src/lib.rs:379 — "changed_ms = MAX(drafts.changed_ms, excluded.changed_ms)"; crates/mu-model/src/drafts.rs:119 — "let result = match unsaved.or_else(\|\| failed.reason_of(leave?)) {"; crates/mu-model/tests/drafts.rs:673 — "(moved, id(ARIA), "editor", DraftHolder::ThisClient),"; crates/mu-model/tests/drafts.rs:680 — "assert_eq!(next.ask("editor").await, [Some("one".to_owned())]);"; crates/mu-model/tests/drafts.rs:708 — "assert_eq!(client.pull(held, own).await, Err(DraftRefusal::InUse));"; crates/mu-model/tests/drafts.rs:712 — "assert_eq!(client.pull(gone, own).await, Err(DraftRefusal::Gone));"; crates/mu-model/tests/drafts.rs:764 — "assert_eq!(refused, Err(DraftRefusal::Failed(reason)));"; crates/mu-drafts/tests/store.rs:520 — "assert_eq!(taken_after_a_pull(dir.path(), store, ids, [50, 40]), ids[0]);"; crates/mu-drafts/tests/store.rs:570 — "assert_eq!(store.list().unwrap(), before);" |  | 5 |
| The core deletes a draft for a client | MET | crates/mu-drafts/src/lib.rs:347 — "check_holder(&transaction, &self.path, &self.locks, id)?;"; crates/mu-model/src/drafts.rs:136 — "failed.forget(id);"; crates/mu-model/tests/drafts.rs:808 — "assert_eq!(rows(dir.path()), [row(Some(kept), "two")]);"; crates/mu-model/tests/drafts.rs:715 — "assert_eq!(client.delete(held).await, Err(DraftRefusal::InUse));"; crates/mu-model/tests/drafts.rs:822 — "assert_eq!(rows(dir.path()), [row(other, "three")]);"; crates/mu-model/tests/drafts.rs:836 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));" |  | 5 |
| The core names a write that is left | MET | crates/mu-model/src/state/drafts.rs:263 — "self.drafts.unsaved = None;"; crates/mu-model/src/state/drafts.rs:277 — "self.drafts.unsaved = Some(reason);"; crates/mu-model/src/drafts.rs:187 — "DraftStep::End { id } => self.forget(*id),"; crates/mu-model/tests/drafts.rs:728 — "let reason = client.core.unsaved_draft().expect("a reason");"; crates/mu-model/tests/drafts.rs:740 — "assert_eq!(client.core.unsaved_draft(), None);"; crates/mu-model/tests/drafts.rs:959 — "assert_eq!(client.core.unsaved_draft(), None);"; crates/mu-model/tests/drafts.rs:798 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));"; crates/mu-model/tests/drafts.rs:820 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));"; crates/mu-model/tests/drafts.rs:886 — "assert_eq!(rig.core.unsaved_draft(), None);" |  | 5 |
| A modal draws over the panes and moves none | MET | crates/mu-tui/src/view.rs:167 — "draw_modal(model, frame);"; crates/mu-tui/src/view.rs:365 — "if let Some(list) = open.draft_list() {"; crates/mu-tui/src/view.rs:369 — "crate::modal::lay_backdrop(frame.buffer_mut(), backdrop);"; crates/mu-tui/src/view.rs:448 — "clear(frame.buffer_mut(), area);"; crates/mu-tui/tests/draft_list.rs:855 — ".any(\|at\| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));"; crates/mu-tui/tests/app.rs:5893 — "before_rects == after_rects && moved.is_empty() && !area.is_empty(),"; crates/mu-cli/tests/client.rs:4873 — "rows.iter().any(\|row\| row.contains("You say, \\"later\\""))" |  | 5 |
| The content of a modal gives its size | MET | crates/mu-tui/src/modal.rs:360 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/src/modal.rs:378 — "Content::Drafts(list) => search_area(list.draft_count(), list.anchor(), screen),"; crates/mu-tui/src/completion.rs:335 — ".chain([self.title.width()])"; crates/mu-tui/tests/app.rs:5906 — "left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1,"; crates/mu-tui/tests/app.rs:5917 — "(buffer[(2, 1)].symbol(), buffer[(37, 10)].symbol()),"; crates/mu-tui/tests/app.rs:5933 — "corner.is_some_and(\|(x, y)\| x < 50 - 2 && y < 14 - 1),"; crates/mu-tui/tests/app.rs:7506 — "(8, Some("name".to_owned()), Some(vec!["Al".to_owned()]))" |  | 5 |
| A modal scrolls its lines | MET | crates/mu-tui/src/modal.rs:437 — "self.offset = selected + 1 - rows;"; crates/mu-tui/src/modal.rs:450 — "Content::Drafts(list) => list.move_selection(step, rows),"; crates/mu-tui/src/draft_list.rs:484 — "self.selected = self.rows.len().checked_sub(1);"; crates/mu-tui/src/view.rs:441 — "if count > rows {"; crates/mu-tui/tests/update.rs:3049 — "offset(&model) > 0"; crates/mu-tui/tests/update.rs:3083 — "&& row.starts_with("editor-send-lines ")"; crates/mu-tui/tests/history_search.rs:1509 — "assert!(bottom.ends_with("─11-20/20╯"), "{bottom}");" |  | 5 |
| The entry draft-list opens the list | MET | crates/mu-tui/src/update.rs:778 — "None => model.seen.focus.map_or(Scope::All, Scope::World),"; crates/mu-tui/src/update.rs:795 — "model.say(Level::Warning, NO_ROOM, false);"; crates/mu-tui/src/drafts.rs:378 — "let own = target.and_then(\|state\| state.draft.known_id());"; crates/mu-model/src/commands.rs:450 — "Some(ArgKind::WorldOrAll) => given.as_deref().is_some_and(\|text\| text != ALL_WORLDS),"; crates/mu-tui/tests/draft_list.rs:272 — "assert_eq!(title(&app), Some("Drafts: alpha/aria"));"; crates/mu-tui/tests/draft_list.rs:286 — "assert_eq!(list(&mut app), ["no draft"]);"; crates/mu-tui/tests/draft_list.rs:324 — "assert_eq!(text(&app, "editor"), "/draft-list gamma/gil");"; crates/mu-tui/tests/draft_list.rs:398 — "assert!(alert.contains("no room"), "{alert}");" |  | 5 |
| Each row tells a draft from the others | MET | crates/mu-tui/src/draft_list.rs:416 — "let columns = widest(&world).min(quarter.max(width.saturating_sub(others)));"; crates/mu-tui/src/draft_list.rs:449 — "return "in use".to_owned();"; crates/mu-tui/src/draft_list.rs:484 — "self.selected = self.rows.len().checked_sub(1);"; crates/mu-tui/tests/draft_list.rs:416 — ""notes   3 d ago  old","; crates/mu-tui/tests/draft_list.rs:455 — ""notes  400 d ago  t6","; crates/mu-tui/tests/draft_list.rs:497 — "assert_eq!(list(&mut app), ["notes  in use  one"]);"; crates/mu-tui/tests/draft_list.rs:507 — "assert_eq!(list(&mut app), [format!("notes  {world}  now  one")]);"; crates/mu-tui/tests/draft_list.rs:515 — "assert_eq!(list(&mut app), ["no draft"]);" |  | 5 |
| The list steps through the worlds | MET | crates/mu-tui/src/draft_list.rs:302 — "self.scope = scopes[now.map_or(0, \|at\| (at + 1) % scopes.len())];"; crates/mu-tui/src/draft_list.rs:385 — "(others > 0).then(\|\| format!("{others} more in other worlds"))"; crates/mu-config/src/default-keys.toml:98 — ""ctrl+w" = "draft-next-world""; crates/mu-tui/tests/draft_list.rs:587 — ""Drafts: gamma/gil","; crates/mu-tui/tests/draft_list.rs:612 — "assert!(row.ends_with("3 more in other worlds"), "{row}");"; crates/mu-tui/tests/draft_list.rs:642 — "assert_eq!(texts, [false, true, true], "{shown:?}");"; crates/mu-tui/tests/draft_list.rs:655 — "assert_eq!(draw(&mut app), before, "{c}");" |  | 5 |
| Typed text narrows the drafts | MET | crates/mu-tui/src/draft_list.rs:476 — "self.rows = rank_words(&self.filter, &texts)"; crates/mu-tui/src/draft_list.rs:374 — "NO_MATCH"; crates/mu-tui/tests/draft_list.rs:688 — "assert_eq!(shown, ["", "notes  1000 d ago  two\\u{23ce}rain"]);"; crates/mu-tui/tests/draft_list.rs:707 — "["say    1000 d ago  one", "notes  1000 d ago  one"]"; crates/mu-tui/tests/draft_list.rs:718 — "assert_eq!(list(&mut app), ["no match"]);" |  | 5 |
| Enter pulls the draft into the editor | MET | crates/mu-tui/src/drafts.rs:423 — ".pull_draft(id, world, target.block.clone(), leave);"; crates/mu-tui/src/drafts.rs:522 — "state.take_pulled(draft.id, &text, &before);"; crates/mu-tui/src/update.rs:833 — "return ["modal-close", "client-quit"].contains(&name);"; crates/mu-drafts/src/lib.rs:307 — ""UPDATE drafts SET holder = NULL WHERE id = ?1 AND holder = ?2","; crates/mu-tui/tests/draft_list.rs:956 — "assert_eq!(text(&app, "editor"), "two!");"; crates/mu-tui/tests/draft_list.rs:977 — "assert_eq!(list(&mut app), ["editor  now  one"]);"; crates/mu-tui/tests/draft_list.rs:994 — "assert_eq!(text(&app, "editor"), "two");"; crates/mu-tui/tests/draft_list.rs:1142 — "assert_eq!(text(&app, "editor"), "two\\nthree");"; crates/mu-tui/tests/draft_list.rs:1187 — "assert_eq!(rows.sorted(), ["one", "two"]);"; crates/mu-tui/tests/draft_list.rs:1212 — "assert_eq!(rows.quit(&mut app).await, None);"; crates/mu-cli/tests/drafts.rs:336 — "wait_text(&second, "another client uses this draft").await;" |  | 5 |
| A draft of another editor of the client moves | MET | crates/mu-tui/src/drafts.rs:511 — "let live = state.draft_text();"; crates/mu-tui/src/drafts.rs:512 — "state.lose_draft();"; crates/mu-tui/tests/draft_list.rs:1327 — "assert_eq!(text(&app, "editor"), "");"; crates/mu-tui/tests/draft_list.rs:1345 — "("two".to_owned(), String::new())"; crates/mu-tui/tests/draft_list.rs:1371 — "assert_eq!(text(&app, "editor"), large);"; crates/mu-tui/tests/draft_list.rs:1390 — "("two".to_owned(), String::new())" |  | 5 |
| The client refuses a pull that cannot work | MET | crates/mu-tui/src/drafts.rs:406 — "self.say(Level::Warning, "a pull needs a current world", false);"; crates/mu-tui/src/drafts.rs:416 — "self.say(Level::Warning, &draft_too_large(&target.block), false);"; crates/mu-tui/src/drafts.rs:490 — "self.load_draft_list();"; crates/mu-model/src/drafts.rs:119 — "let result = match unsaved.or_else(\|\| failed.reason_of(leave?)) {"; crates/mu-tui/tests/draft_list.rs:380 — "assert_eq!(app.alert().as_deref(), Some("a pull needs a current world"));"; crates/mu-tui/tests/draft_list.rs:1409 — "assert_eq!(list(&mut app), ["notes  in use  one"]);"; crates/mu-tui/tests/draft_list.rs:1419 — "assert_eq!(app.alert().as_deref(), Some("this draft is gone"));"; crates/mu-tui/tests/draft_list.rs:1431 — "assert_eq!(text(&app, "editor"), "one");"; crates/mu-tui/tests/draft_list.rs:1457 — "assert_eq!(app.alert(), Some(warning));"; crates/mu-model/tests/drafts.rs:732 — "assert_eq!(client.alert(), Some(warning));" |  | 5 |
| A delete asks first | MET | crates/mu-tui/src/draft_list.rs:258 — "self.state = State::Asks(draft.id);"; crates/mu-tui/src/draft_list.rs:267 — "State::Asks(id) => Some(Choice::Delete(id)),"; crates/mu-tui/src/update.rs:835 — "if !["modal-run", "modal-close", "draft-delete"].contains(&name) {"; crates/mu-tui/src/update.rs:605 — ""draft-next-world" \| "draft-delete" => Some(ModalKind::Drafts),"; crates/mu-config/src/default-keys.toml:99 — ""ctrl+x" = "draft-delete""; crates/mu-tui/tests/draft_list.rs:1488 — "assert_eq!(list(&mut app), ["notes  1000 d ago  two"]);"; crates/mu-tui/tests/draft_list.rs:1504 — "assert!(list(&mut app)[0].contains("Enter deletes this: one"));"; crates/mu-tui/tests/draft_list.rs:1517 — "assert_eq!(text(&app, "editor"), "one");"; crates/mu-tui/tests/draft_list.rs:1528 — "assert!(!shown.concat().contains("Enter"), "{shown:?}");"; crates/mu-tui/tests/draft_list.rs:1590 — "assert_eq!(rows.sorted(), ["tone", "two"], "{name} and Enter");"; crates/mu-tui/tests/draft_list.rs:1605 — "assert_eq!(text(&app, "editor"), "two");"; crates/mu-tui/tests/draft_list.rs:1617 — "assert_eq!(list(&mut app), ["notes  in use  one"]);"; crates/mu-tui/tests/draft_list.rs:655 — "assert_eq!(draw(&mut app), before, "{c}");" |  | 5 |
| A delete empties the other editor | MET | crates/mu-tui/src/drafts.rs:543 — "if state.draft_text() == shown {"; crates/mu-tui/src/drafts.rs:547 — "state.renew_draft();"; crates/mu-tui/src/drafts.rs:555 — "self.load_draft_list();"; crates/mu-tui/src/update.rs:833 — "return ["modal-close", "client-quit"].contains(&name);"; crates/mu-model/src/state/drafts.rs:250 — "self.draft_refused("the draft is not deleted", refusal);"; crates/mu-tui/tests/draft_list.rs:1674 — "assert_eq!((text(&app, "editor"), rows.only()), (String::new(), None));"; crates/mu-tui/tests/draft_list.rs:1702 — "assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), live, "{is_saved}");"; crates/mu-tui/tests/draft_list.rs:1704 — "assert_eq!(rows.only(), Some(live.as_str()), "{is_saved}");"; crates/mu-tui/tests/draft_list.rs:1729 — "assert_eq!(app.alert(), None);"; crates/mu-tui/tests/draft_list.rs:1743 — "assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), "two");"; crates/mu-tui/tests/draft_list.rs:1746 — "Some("the draft is not deleted: the disk is full")" |  | 5 |
| The list follows the client | MET | crates/mu-tui/src/model.rs:382 — "\|\| modal.draft_list().is_some()"; crates/mu-tui/src/drafts.rs:381 — "self.modal = None;"; crates/mu-tui/src/draft_list.rs:370 — ""reading the drafts""; crates/mu-tui/src/modal.rs:378 — "Content::Drafts(list) => search_area(list.draft_count(), list.anchor(), screen),"; crates/mu-model/src/state/drafts.rs:220 — "&format!("the drafts did not load: {reason}"),"; crates/mu-tui/tests/draft_list.rs:733 — "assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));"; crates/mu-tui/tests/draft_list.rs:756 — "Some("the drafts did not load: the disk is full")"; crates/mu-tui/tests/draft_list.rs:779 — "(None, "three".to_owned())"; crates/mu-tui/tests/draft_list.rs:790 — "assert_eq!(list(&mut app), ["reading the drafts"]);"; crates/mu-tui/tests/draft_list.rs:818 — "assert_eq!(text(&app, "editor"), "one");"; crates/mu-model/tests/drafts.rs:634 — "assert_eq!(client.alert(), Some(notice(Level::Warning, &warning)));" |  | 5 |
| A draft that does not load has its own warning | MET | crates/mu-model/src/state/drafts.rs:290 — "if !std::mem::replace(&mut self.drafts.read_failed, true) {"; crates/mu-model/src/drafts.rs:90 — ".map_err(\|error\| ReadError::Failed(error.to_string())),"; crates/mu-model/tests/drafts.rs:784 — "assert_eq!(last.id, first.id);"; crates/mu-model/tests/drafts.rs:885 — "assert_eq!(alert().id, first.id);"; crates/mu-model/tests/drafts.rs:890 — "assert_eq!(alert().notice, full);" |  | 5 |
| A quit saves each draft | MET | crates/mu-tui/src/run.rs:271 — "core.unsaved_draft()"; crates/mu-tui/src/drafts.rs:286 — "self.save_where(\|_\| true);"; crates/mu-tui/tests/drafts.rs:504 — "assert_eq!(rows.quit(&mut app).await.as_deref(), Some(FULL));"; crates/mu-tui/tests/drafts.rs:565 — "assert_eq!(rows.quit(&mut app).await, None, "{with_another_id}");"; crates/mu-cli/tests/drafts.rs:254 — "assert_eq!(output.contains(NOT_SAVED), is_named, "{text:?}: {output:?}");"; crates/mu-cli/tests/drafts.rs:277 — "assert_eq!(output.contains(&line), is_named, "{text:?}: {output:?}");" |  | 5 |
| An empty editor has no draft | MET | crates/mu-tui/src/drafts.rs:255 — "self.save_where(\|state\| state.draft.is_known() && state.draft_text().is_empty());"; crates/mu-tui/src/drafts.rs:281 — "&& !(pending.is_target && text.is_empty())"; crates/mu-tui/tests/drafts.rs:381 — "assert_ne!(rows.all[0].id, draft);"; crates/mu-tui/tests/drafts.rs:390 — "assert_eq!(rows.only(), None);"; crates/mu-tui/tests/draft_list.rs:1249 — "assert_eq!(rows.sorted(), left);" |  | 5 |
| The client works with no file of the drafts | PARTIAL | crates/mu-model/src/state/drafts.rs:303 — "let is_new = !std::mem::replace(&mut self.drafts.failed, true);"; crates/mu-model/src/state/drafts.rs:157 — "self.drafts.without_file.insert(id);"; crates/mu-model/tests/drafts.rs:435 — "assert_eq!(last.id, warning.id);"; crates/mu-model/tests/drafts.rs:931 — "assert_eq!(still, warning);"; crates/mu-model/tests/drafts.rs:259 — "assert_eq!((now.drafts_waiting, now.alert), (0, None));" | Each of the four scenarios holds and has a test. The sentence `IF the client cannot open or write the file of the drafts, THEN it ... SHALL show one warning that says that the drafts are not saved and why` does not hold for one input: a client with no XDG_DATA_HOME and no HOME, whose user types `one`. No draft is saved, and no warning shows. Either the client gives the warning at the first text, or design.md names this input under Not covered. See ver-1. | 5 |
| The keys move the selection | MET | crates/mu-tui/src/update.rs:605 — ""draft-next-world" \| "draft-delete" => Some(ModalKind::Drafts),"; crates/mu-tui/src/update.rs:630 — "if open.search().is_some() && idle && opens("history-search") {"; crates/mu-tui/src/history_search.rs:154 — "self.selected = step.target(self.selected, self.rows.len(), rows);"; crates/mu-tui/tests/history_search.rs:886 — "assert_eq!(selected(&app), Some("one"));"; crates/mu-tui/tests/history_search.rs:1383 — "(KeyCode::PageUp, "t11", "11-20/20")," |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Drafts of two clients | crates/mu-model/tests/drafts.rs: a_list_holds_the_save_just_before_it | covered | pass | 5 |
| A world that got another id | crates/mu-model/tests/drafts.rs: a_list_names_a_moved_world_by_its_new_id | covered | pass | 5 |
| A list that fails | crates/mu-model/tests/drafts.rs: a_list_of_a_file_that_does_not_open | covered | pass | 5 |
| A pull from another world | crates/mu-model/tests/drafts.rs: a_pull_from_another_world | covered | pass | 5 |
| The next start after a pull | crates/mu-model/tests/drafts.rs: a_pull_from_another_world | covered | pass | 5 |
| A draft that another client holds | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 5 |
| A draft that is gone | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 5 |
| A text that is not saved | crates/mu-model/tests/drafts.rs: a_pull_does_not_leave_an_older_text | covered | pass | 5 |
| A save after the pull | crates/mu-drafts/tests/store.rs: a_pulled_draft_is_the_newest_after_a_clock_that_went_back | covered | pass | 5 |
| A free draft | crates/mu-model/tests/drafts.rs: a_delete_takes_one_draft | covered | pass | 5 |
| A draft in use | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 5 |
| A failed save of the deleted draft | crates/mu-model/tests/drafts.rs: a_delete_drops_the_failed_save_of_its_draft | covered | pass | 5 |
| A failed save and a later one | crates/mu-model/tests/drafts.rs: a_pull_waits_for_the_save_of_the_text_that_it_leaves | covered | pass | 5 |
| A file that does not open | crates/mu-model/tests/drafts.rs: a_client_whose_file_does_not_open_names_only_a_text_that_is_left | covered | pass | 5 |
| A pull that repairs a save | crates/mu-model/tests/drafts.rs: a_pull_of_another_draft_repairs_a_save | covered | pass | 5 |
| A delete that drops a save | crates/mu-model/tests/drafts.rs: a_delete_drops_the_failed_save_of_its_draft | covered | pass | 5 |
| The panes keep their place | crates/mu-tui/tests/app.rs: the_panes_keep_their_place | covered | pass | 5 |
| Events still show under the modal | crates/mu-cli/tests/client.rs: events_still_show_under_the_modal | covered | pass | 5 |
| The completion menu has no backdrop | crates/mu-tui/tests/app.rs: the_completion_menu_has_no_backdrop | covered | pass | 5 |
| The history search has no backdrop | crates/mu-tui/tests/history_search.rs: the_search_has_no_backdrop | covered | pass | 5 |
| The search view has no backdrop | crates/mu-tui/tests/search_view.rs: the_view_has_no_backdrop | covered | pass | 5 |
| The draft list has no backdrop | crates/mu-tui/tests/draft_list.rs: the_list_has_no_backdrop | covered | pass | 5 |
| A modal in the center | crates/mu-tui/tests/app.rs: a_modal_in_the_center | covered | pass | 5 |
| A screen too small for the help | crates/mu-tui/tests/app.rs: a_screen_too_small_for_the_help | covered | pass | 5 |
| The size follows a resize | crates/mu-tui/tests/app.rs: the_size_follows_a_resize | covered | pass | 5 |
| A menu narrower than its title | crates/mu-tui/tests/app.rs: the_menu_shows_its_whole_title | covered | pass | 5 |
| Page down in the help | crates/mu-tui/tests/update.rs: page_down_in_the_help | covered | pass | 5 |
| Down moves one line | crates/mu-tui/tests/update.rs: down_moves_one_line | covered | pass | 5 |
| The history search opens at its last line | crates/mu-tui/tests/history_search.rs: the_search_opens_at_its_last_line | covered | pass | 5 |
| The current world | crates/mu-tui/tests/draft_list.rs: the_current_world | covered | pass | 5 |
| The typed command is no draft | crates/mu-tui/tests/draft_list.rs: a_typed_command_is_no_draft | covered | pass | 5 |
| A named world | crates/mu-tui/tests/draft_list.rs: a_named_world | covered | pass | 5 |
| All worlds | crates/mu-tui/tests/draft_list.rs: all_worlds | covered | pass | 5 |
| An unknown name | crates/mu-tui/tests/draft_list.rs: an_unknown_name | covered | pass | 5 |
| The list of commands opens the list | crates/mu-tui/tests/draft_list.rs: the_list_of_commands_opens_the_list | covered | pass | 5 |
| A key with an argument | crates/mu-tui/tests/draft_list.rs: a_key_with_an_argument | covered | pass | 5 |
| No current world | crates/mu-tui/tests/draft_list.rs: no_current_world | covered | pass | 5 |
| No room | crates/mu-tui/tests/draft_list.rs: no_room | covered | pass | 5 |
| The order and the age | crates/mu-tui/tests/draft_list.rs: the_order_and_the_age | covered | pass | 5 |
| The steps of the age | crates/mu-tui/tests/draft_list.rs: the_steps_of_the_age | covered | pass | 5 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_draft_in_use | covered | pass | 5 |
| A world that the server does not list | crates/mu-tui/tests/draft_list.rs: a_world_that_the_server_does_not_list | covered | pass | 5 |
| No draft | crates/mu-tui/tests/draft_list.rs: no_draft | covered | pass | 5 |
| One round | crates/mu-tui/tests/draft_list.rs: one_round_of_the_worlds | covered | pass | 5 |
| The count of the other worlds | crates/mu-tui/tests/draft_list.rs: the_count_of_the_other_worlds | covered | pass | 5 |
| The search text stays | crates/mu-tui/tests/draft_list.rs: the_search_text_stays | covered | pass | 5 |
| Ctrl+W in the history search | crates/mu-tui/tests/draft_list.rs: the_entries_of_the_list_do_nothing_in_the_history_search | covered | pass | 5 |
| A word in a later line | crates/mu-tui/tests/draft_list.rs: a_word_in_a_later_line | covered | pass | 5 |
| Two equal texts | crates/mu-tui/tests/draft_list.rs: two_equal_texts | covered | pass | 5 |
| No match | crates/mu-tui/tests/draft_list.rs: no_match | covered | pass | 5 |
| An empty editor | crates/mu-tui/tests/draft_list.rs: an_empty_editor | covered | pass | 5 |
| An editor with a text | crates/mu-tui/tests/draft_list.rs: a_pull_keeps_the_old_text | covered | pass | 5 |
| The old text comes back | crates/mu-tui/tests/draft_list.rs: a_pull_keeps_the_old_text | covered | pass | 5 |
| An editor that shows an entry of the history | crates/mu-tui/tests/draft_list.rs: an_editor_that_shows_an_entry_of_the_history | covered | pass | 5 |
| A text that comes during the pull | crates/mu-tui/tests/draft_list.rs: a_text_that_comes_during_the_pull | covered | pass | 5 |
| A held Enter | crates/mu-tui/tests/draft_list.rs: a_held_enter | covered | pass | 5 |
| A quit during the pull | crates/mu-tui/tests/draft_list.rs: a_quit_during_the_pull | covered | pass | 5 |
| Two clients | crates/mu-cli/tests/drafts.rs: two_clients_pull_one_draft | covered | pass | 5 |
| An editor of another world | crates/mu-tui/tests/draft_list.rs: an_editor_of_another_world | covered | pass | 5 |
| An editor that the layout does not show | crates/mu-tui/tests/draft_list.rs: an_editor_that_the_layout_does_not_show | covered | pass | 5 |
| A text over the limit | crates/mu-tui/tests/draft_list.rs: a_text_over_the_limit_moves | covered | pass | 5 |
| The other editor shows an entry of the history | crates/mu-tui/tests/draft_list.rs: the_other_editor_shows_an_entry_of_the_history | covered | pass | 5 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_pull_of_a_draft_in_use | covered | pass | 5 |
| A draft that is gone | crates/mu-tui/tests/draft_list.rs: a_pull_of_a_draft_that_is_gone | covered | pass | 5 |
| A text that is not saved | crates/mu-tui/tests/draft_list.rs: a_pull_with_a_text_that_is_not_saved | covered | pass | 5 |
| A text over the limit in the target | crates/mu-tui/tests/draft_list.rs: a_pull_into_a_text_over_the_limit | covered | pass | 5 |
| No current world | crates/mu-tui/tests/draft_list.rs: no_current_world | covered | pass | 5 |
| A delete | crates/mu-tui/tests/draft_list.rs: a_delete | covered | pass | 5 |
| A held key | crates/mu-tui/tests/draft_list.rs: a_held_key | covered | pass | 5 |
| Esc keeps the draft | crates/mu-tui/tests/draft_list.rs: esc_keeps_the_draft | covered | pass | 5 |
| Another key keeps the draft | crates/mu-tui/tests/draft_list.rs: another_key_keeps_the_draft | covered | pass | 5 |
| A character and a paste keep the draft | crates/mu-tui/tests/draft_list.rs: a_character_and_a_paste_keep_the_draft | covered | pass | 5 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_delete_of_a_draft_in_use | covered | pass | 5 |
| A draft of another editor | crates/mu-tui/tests/draft_list.rs: a_delete_of_a_draft_of_another_editor | covered | pass | 5 |
| A text that came back | crates/mu-tui/tests/draft_list.rs: a_text_that_came_back | covered | pass | 5 |
| A text that came back and was saved | crates/mu-tui/tests/draft_list.rs: a_text_that_came_back | covered | pass | 5 |
| A second Enter before the answer | crates/mu-tui/tests/draft_list.rs: a_second_enter_before_the_answer | covered | pass | 5 |
| A delete that fails | crates/mu-tui/tests/draft_list.rs: a_delete_that_fails | covered | pass | 5 |
| The current world leaves | crates/mu-tui/tests/draft_list.rs: the_current_world_leaves | covered | pass | 5 |
| A list that does not load | crates/mu-tui/tests/draft_list.rs: a_list_that_does_not_load | covered | pass | 5 |
| Esc closes the list | crates/mu-tui/tests/draft_list.rs: esc_closes_the_list | covered | pass | 5 |
| Before the drafts load | crates/mu-tui/tests/draft_list.rs: before_the_drafts_load | covered | pass | 5 |
| A save after a failed read | crates/mu-model/tests/drafts.rs: a_failed_read_has_its_own_warning_until_a_read_works | covered | pass | 5 |
| A failed save after a failed read | crates/mu-model/tests/drafts.rs: a_failed_read_has_its_own_warning_until_a_read_works | covered | pass | 5 |
| Two editors | crates/mu-model/tests/drafts.rs: an_open_file_whose_reads_fail | covered | pass | 5 |
| A file that does not open | crates/mu-model/tests/drafts.rs: a_file_that_does_not_open | covered | pass | 5 |
| A quit at once | crates/mu-cli/tests/drafts.rs: a_quit_at_once_after_a_key | covered | pass | 5 |
| A write that failed before | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 5 |
| A save that does not end | crates/mu-cli/tests/drafts.rs: a_quit_while_the_file_takes_no_write | covered | pass | 5 |
| A failure that the person knows of | crates/mu-tui/tests/drafts.rs: a_quit_repeats_a_warning | covered | pass | 5 |
| Nothing to save | crates/mu-cli/tests/drafts.rs: a_quit_with_a_file_that_is_no_database | covered | pass | 5 |
| A failed read and a save that works | crates/mu-tui/tests/drafts.rs: a_quit_after_a_failed_read | covered | pass | 5 |
| A text over the limit at the quit | crates/mu-tui/tests/drafts.rs: a_quit_with_a_text_over_the_limit | covered | pass | 5 |
| A text over the limit that is gone | crates/mu-tui/tests/drafts.rs: a_quit_after_a_text_over_the_limit_that_is_gone | covered | pass | 5 |
| A send | crates/mu-cli/tests/drafts.rs: a_sent_draft_does_not_come_back | covered | pass | 5 |
| A send of an entry of the history | crates/mu-tui/tests/drafts.rs: a_send_of_an_entry_ends_the_draft | covered | pass | 5 |
| A refused text | crates/mu-tui/tests/drafts.rs: a_send_ends_the_draft_at_once | covered | pass | 5 |
| A clear | crates/mu-tui/tests/drafts.rs: a_clear_ends_the_draft_at_once | covered | pass | 5 |
| A file that is no file of the drafts | crates/mu-model/tests/drafts.rs: a_file_that_does_not_open | covered | pass | 5 |
| A file of a later format | crates/mu-drafts/tests/store.rs: a_file_of_a_later_format | covered | pass | 5 |
| A write that fails | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 5 |
| One draft fails while another one is saved | crates/mu-model/tests/drafts.rs: one_draft_fails_while_another_one_is_saved | covered | pass | 5 |
| Ctrl+R again | crates/mu-tui/tests/history_search.rs: ctrl_r_again_moves_up | covered | pass | 5 |
| Another key moves the selection | crates/mu-tui/tests/history_search.rs: another_key_moves_the_selection | covered | pass | 5 |
| A move with no match | crates/mu-tui/tests/history_search.rs: a_move_with_no_match | covered | pass | 5 |
| A page and the ends of the list | crates/mu-tui/tests/history_search.rs: a_page_and_the_ends_of_the_list | covered | pass | 5 |
| The key of the search and a plain letter | crates/mu-tui/tests/history_search.rs: the_key_of_the_search_wins_over_a_plain_letter | covered | pass | 5 |
| A printable key types its character | crates/mu-tui/tests/history_search.rs: a_printable_key_types_its_character | covered | pass | 5 |
| The table of the modal keys wins | crates/mu-tui/tests/history_search.rs: the_modal_table_wins_over_the_key_of_the_search | covered | pass | 5 |
| Up and Down | crates/mu-tui/tests/history_search.rs: up_and_down | covered | pass | 5 |
| A move stops at each end | crates/mu-tui/tests/history_search.rs: a_move_stops_at_each_end | covered | pass | 5 |
| A key of the search view under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_search_view_under_the_key_of_the_search | covered | pass | 5 |
| A key of the draft list under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_draft_list_under_the_key_of_the_search | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --test history_search --test app --locked` (round 5)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --test commands --test texts --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_interface_of_mu_model_holds_owned_values)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --test search_view --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test keymap --test draft_list --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_at_once_after_a_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_while_the_file_takes_no_write)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_a_file_that_is_no_database)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_sent_draft_does_not_come_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=two_clients_pull_one_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_file_of_a_later_format)'` (round 5)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_pulled_draft_is_the_newest_after_a_clock_that_went_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_client_whose_file_does_not_open_names_only_a_text_that_is_left)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_drops_the_failed_save_of_its_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_of_a_draft_whose_save_cannot_work)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_takes_one_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_read_has_its_own_warning_until_a_read_works)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_save_and_a_failed_end_run_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_file_that_does_not_open)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_holds_the_save_just_before_it)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_names_a_moved_world_by_its_new_id)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_of_a_file_that_does_not_open)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_from_another_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_a_draft_that_is_in_use_or_gone)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_another_draft_repairs_a_save)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_waits_for_the_save_of_the_text_that_it_leaves)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=one_draft_fails_while_another_one_is_saved)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=only_a_write_that_works_lets_a_failed_one_warn_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_in_use)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_of_another_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_that_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_draft_in_use)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_enter)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_key_with_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_list_that_does_not_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_named_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_into_a_text_over_the_limit)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_keeps_the_old_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_in_use)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_that_is_gone)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_with_a_text_that_is_not_saved)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_quit_during_the_pull)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_second_enter_before_the_answer)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_over_the_limit_moves)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_came_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_comes_during_the_pull)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_typed_command_is_no_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_word_in_a_later_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_world_that_the_server_does_not_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=all_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_of_another_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_that_shows_an_entry_of_the_history)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_that_the_layout_does_not_show)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_empty_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_unknown_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=another_key_keeps_the_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=before_the_drafts_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_closes_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_keeps_the_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_current_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_other_key_deletes)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_room)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=one_round_of_the_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_count_of_the_other_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_current_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_current_world_leaves)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_entries_of_the_list_do_nothing_in_the_history_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_list_of_commands_opens_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_order_and_the_age)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_other_editor_shows_an_entry_of_the_history)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_search_text_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_steps_of_the_age)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=two_equal_texts)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_clear_ends_the_draft_at_once)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_failed_read)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_text_over_the_limit_that_is_gone)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_repeats_a_warning)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_whose_second_try_works_gives_no_warning)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_with_a_text_over_the_limit)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_ends_the_draft_at_once)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_of_an_entry_ends_the_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_does_not_leave_an_older_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_open_file_whose_reads_fail)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_core_with_no_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_quit_during_the_pull_after_a_clear)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_character_and_a_paste_keep_the_draft)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_no_data_directory)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=events_still_show_under_the_modal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_modal_in_the_center)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_too_small_for_the_help)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_completion_menu_has_no_backdrop)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_its_whole_title)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_panes_keep_their_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_size_follows_a_resize)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_list_has_no_backdrop)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_draft_list_under_the_key_of_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_search_view_under_the_key_of_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_stops_at_each_end)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_with_no_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_page_and_the_ends_of_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_printable_key_types_its_character)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=another_key_moves_the_selection)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=ctrl_r_again_moves_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_key_of_the_search_wins_over_a_plain_letter)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_modal_table_wins_over_the_key_of_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_search_has_no_backdrop)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_search_opens_at_its_last_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=up_and_down)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_view_has_no_backdrop)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_moves_one_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=page_down_in_the_help)'` (round 5)

## Dropped

None.

## Lens notes

- verify: ver-1 lowers no grade: the requirement says that a write is left until it works, so a write that still runs fits the sentence. Only D4 describes the call in another way.
- verify: The five read checks of tasks 4.2 and 4.3 hold at head: guides/client.md, guides/commands.md, glossary.md, decisions/command-names.md and contributing/stored-data.md.
- verify: unlisted-edge: a pull into a world and editor where another draft has the largest time of the column gives two equal times, so the higher id decides which one the next start gets. No client writes such a time.
- verify: unlisted-edge: a client with no place for the file counts a text over 1 MiB in unsaved_draft, with the reason that there is no file. The comment of the call says so.
- verify: a_delete_drops_the_failed_save_of_its_draft runs the failed save again with success before the delete, so it does not reach the call of forget. a_delete_of_a_draft_whose_save_cannot_work does.
- verify: This batch read the tests of mu-drafts and mu-model in full. Of the tests of mu-tui and mu-cli, it read only the named tests of I3 and I5 and some quit tests, because their requirements belong to the other batches.
- verify: The records of the runs disagree. verification-runs.txt gives exit code 0 for `mise run check`, but runs.log in the same directory gives exit code 100 for it: mu-cli::client the_next_layout_of_a_world_entry failed, and 6979 of 7466 tests did not run. The grades rest on verification-runs.txt. A green run after the one of runs.log would explain the difference, but no file states it.
- verify: The scenario `Events still show under the modal` has its only test in crates/mu-cli/tests/client.rs, which only `mise run check` runs. If the run of runs.log is the last one, no record shows that this test passed.
- verify: No scenario and no test covers a draft list with more than 10 drafts: its open at the last row, the range in the frame and the scroll of a move. The code is the shared `Modal::fit` and `list_frame`, which the tests of the history search cover.
- verify: This batch read the code and the tests of the modals and of the draft list. The other batches read the store, the core and the built-binary tests of the drafts.
- verify: While a row asks about a delete, the search row shows `any other key keeps the draft` in place of the count of the drafts in other worlds (crates/mu-tui/src/draft_list.rs:381). D6 states this text for that state, so the grade of `The list steps through the worlds` stays MET. Read to the letter, its sentence `the search row SHALL say how many` has no such exception. A clause `unless a row asks` in the spec would make the two agree.
- verify: While a row asks and its columns leave 20 cells or fewer for the question and the text, as on a screen of 40 columns, the row drops the name of the editor and the age (crates/mu-tui/src/draft_list.rs:432). No test draws this case, and D6 does not name it. The row then has the form of the question of `A delete asks first`, so no grade is lower for it.
- verify: a_pull_with_a_text_that_is_not_saved (crates/mu-tui/tests/draft_list.rs:1434) checks only the end `the disk is full` of the warning, and the failed save at the open of the list gives a warning with the same end. The exact warning of the pull has its proof in crates/mu-model/tests/drafts.rs:731, so this is no gap. An assertion on `the draft did not move: the disk is full` would make the test exact.
- verify: The waits of two_clients_pull_one_draft and a_pull_and_then_a_restart hold: open_list waits for the count of the other worlds and then for the row of `two`, which the client draws only after its own list has the drafts.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge them.
- verify: a_held_key presses Ctrl+X five times, as its scenario says. An odd count cannot tell a second press that changes nothing from one that ends the question and a third that asks again. The code changes nothing (ask_delete returns early outside Ready). An even count would show both.
- verify: The rows R-1, R-4, R-24, R-27, R-31 and R-32 of the earlier rounds concern this batch. Their defects are gone at head.
- verify: Batch 1 has the read checks of tasks.md, so this batch did not read the documents.
- verify: unlisted-edge: the client saved `one`, the open file then takes no write, and the user clears the text and quits. The failed end stays in the failed writes, so the quit writes `the drafts are not saved: <reason>`, although each editor is empty. The line is useful, because `one` comes back at the next start. But docs/src/content/docs/guides/client.md line 90 says that a quit writes no line if no editor holds a text.
- verify: The rows R-25, R-26, R-33 to R-36 of prior.json are fixed at head: the quit with no data directory gives a line, the clear during a pull that fails ends the draft, and the tests an_open_file_whose_reads_fail and a_file_that_does_not_open compare the ids of the alerts.
- verify: unlisted-edge: `[keys.modal]` binds a plain letter to an entry of another modal, such as `w` to `draft-next-world`. In the history search, that letter then runs nothing and types nothing. The sentence about a key that counts as not bound speaks of keys other than printable characters, and the entries of the search view act the same way.
- verify: unlisted-edge: `[keys.modal]` binds a plain `h` to `none`, and `[keys]` binds Alt+H to `history-search`. In the open history search, Alt+H then does nothing, because the modal keymap falls back to the `none` of the plain key. The change did not touch this rule.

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
| R-36 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client works with no file of the drafts"] | fixed | 1ad1b26e77750aaaaaaeadfabdb89b0d73f07b6e | 5 |  |  | the requirement 'The client works with no file of the drafts' is PARTIAL: The code holds for a file that does not open. No test proves `the client shows one warning` of the scenario `A file that is no file of the drafts`. There the failed read warns first, and the failed save of `one` must not warn again. a_file_that_does_not_open reads the alert only before that save, and the tests on the built binary only wait for a warning. If the failed read did not set the flag that the saves use, two warnings would show and no test would fail. Compare the id of the alert before and after the save in a_file_that_does_not_open. |
| R-37 | 5 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/drafts.rs",157] | fixed | 1ad1b26e77750aaaaaaeadfabdb89b0d73f07b6e | 5 |  | severity? should-fix 0.80 | A client with no data directory (no XDG_DATA_HOME and no HOME) shows no warning while it runs, although it saves no draft. ask_draft answers with no draft, save_draft only notes the id, and neither gives a notice. The person learns of it only from the line on stderr after the quit, when the text is lost. The requirement asks for one warning if the client cannot open the file, and the Not covered list of this design does not name this input. The archived design of the change editor-drafts excluded it, but this design does not repeat that. |
| R-38 | 5 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D4: The core says which text is not saved"],"gives the reason of the last answer that left a failed write, and none after an answer that left none."] | fixed | 1ad1b26e77750aaaaaaeadfabdb89b0d73f07b6e | 5 |  |  | D4 says that unsaved_draft gives none after an answer that left no failed write, and that save_last gives the text for a save that did not end. In the code, unsaved_draft itself also gives `the last save did not end` while any save or end still runs, with no failed write. D4 records the reason for a client with no file, but not this one, so a later client that asks during a normal save gets a reason that the design does not name. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-204744.764.yaml | c1d78d913f56e0efa1f6e6f39c2b13d4ac20c8cc | sha256:65bcdc3bf6924c8bbbfe248cf2f6b1e0ecfe832e5620dfa5760b8cf9ad6c4dee |
| .changes/unreleased/Fixed-20261229-204744.799.yaml | ed2d937ba28d60942d231f280dbdb46ac009f6a2 | sha256:5160325b0e49a0d3f3e611ab0976d90f5fdb8eb84e9cde1174fd7adb905d57f0 |
| crates/mu-cli/tests/drafts.rs | dcc072f3058c928cf41682d54a395e8dccf7871c | sha256:b8a3d50eb38a046db92fff104a9afbc731638f77d1a50fc53164d615663accbe |
| crates/mu-config/src/default-keys.toml | 5f376c25e1f18f5542b38a12efc8eecba289fe07 | sha256:92e22906929ea33fc2a37e8f8b839b8250bb6fb1d57b49e5240ad84487864ffb |
| crates/mu-config/src/entries.rs | 4adf9c0eac61ca9bd6ecb89052b79dd126f14f7d | sha256:7a8b13a3bbb135ca36c3326d8aaa461ec00d553ee784293ce6bdf4e0d1cf2bdc |
| crates/mu-config/src/theme.rs | 8000d286dbf7f6d39ff3f0c39cc69ebd16110c0c | sha256:7336bc222f96f6a12cf29b68bdcfc7f00cef97c6daf7b5ae5882081cbc707ad3 |
| crates/mu-drafts/src/lib.rs | 074289d821a4861ac07270c79d8c760827be6654 | sha256:3b83db740c810a3b1b65d7591581522dca299ffde1d48f0e0ebb868f421bf081 |
| crates/mu-drafts/tests/store.rs | 2e11b744389fc6ef4b4fe5cde0458b988bd1fd11 | sha256:1c95f5c9a7e738b65cdf08a2f317e2d3b2f486069c6615b480029f1bbfb6f2fc |
| crates/mu-model/src/commands.rs | ee29a223449fee3ef57d53cba6917518f49317a9 | sha256:1d9ad924f522a2ef491a2d48f4a36af788c51ed96bdfe864a884b039b4f28f91 |
| crates/mu-model/src/core.rs | e34836a8131665d28a4e64672aed5ef68ebaecba | sha256:09ae3942a6fe9b59a25edc04561c4f756c9a147cbe0a50880cb9158848299dc1 |
| crates/mu-model/src/drafts.rs | f1fbbc309e9f6e8eb3250602e7a3a64c60a2fd2a | sha256:c32ae991026a5123e8e7e46433a53e348fa168cc5c70d1fcce9dce1fa60d7a2a |
| crates/mu-model/src/edge.rs | e7e43344ab1bdcb98730b76feb09f36cac7a8791 | sha256:509d2997933e763100e8ab587d4fc7b96b30f8d86d105d066533071f28b2017d |
| crates/mu-model/src/input.rs | b2969dc4ab4564a7a1847b207b7df4b5fd536e30 | sha256:1c475106400a191ab0357e205b7d5c38b924567ada93e915d47a9b82e902c0e3 |
| crates/mu-model/src/key.rs | 3f4644e8640471fde4b5638875a5be1483e5291e | sha256:aaaccaf98fd07fb999ffb8b2cc6266fc8074b67c087f0880da5b3fd3cbe99b14 |
| crates/mu-model/src/lib.rs | 577b45a589e49c0cbe1ce53edad6afff1a3d249d | sha256:91090b8e8f949a19d95296c2ec0e99db0d90a984903e029c3d7eb30a13bca648 |
| crates/mu-model/src/state/drafts.rs | 3e10cae2960c776d5d72d3921e83419b4cb0bedb | sha256:a360d05634d7b3c8e49f2abc1d3b547d3380758806a0e2b7ae3c253b7598db0d |
| crates/mu-model/src/texts.rs | 470ac0bde06b24ea2f50196a28df528f7239779c | sha256:96241994469e8114ce55d43eaabb7608a6d38af764587e14fe3caecb43c30671 |
| crates/mu-model/tests/commands.rs | db4b859c17a3f88766e640856a226f8363d09161 | sha256:baa0814ba272840d354f4a214bb6763cd067460381ea62194a0db592c330ef3a |
| crates/mu-model/tests/drafts.rs | 48f06eaf57b29a6b21611bf23ba8182ca8dd5713 | sha256:9e1ae46ddfc8a75a72ecdf22694f5ea9796a30e8c12ba2a55b3de34e3b40eeb0 |
| crates/mu-model/tests/texts.rs | ea5d9d64fc797b0fb18016a40c80811bb3bd9006 | sha256:668e878924d3e5c49c2a4afd10234b0b0c66ab8f13cda11b6edb42429cdde3d8 |
| crates/mu-tui/src/completion.rs | c69396b7dbfb79393a2f059345a4935cb1874c61 | sha256:cc093ff15e3ecc84ae4f5074690e99115a1143cf864fc16fd6b37754544bb6d4 |
| crates/mu-tui/src/dictionary.rs | c3bc113e6d0c5771cfc0186f8180d89ab43b8606 | sha256:b2f3cd80f6b77230c94a0ecd7b0f617f859ae106f8002a4e726f3ceed3da5a39 |
| crates/mu-tui/src/draft_list.rs | 8881be0c361ced0185d791f46b77dde8f3b18e99 | sha256:44dd7812f39023503e96bd1df312a38ae56420e436cd920dd992dab996d78546 |
| crates/mu-tui/src/drafts.rs | 568965d3e6da11a4ecb33f693a54147351fdf446 | sha256:57cc9b76cac81ec5c216ffc61a7429e27e2dda5375eb1b676ded67079995c6db |
| crates/mu-tui/src/entry_view.rs | 256f60367631cbd8f660872609abf966a9a8077e | sha256:c9e6f9b072afc4ca1c12e6619c25877b980cb4395a7c4b02296268bb4325b4c5 |
| crates/mu-tui/src/history_search.rs | 903366b7d65d475e980f75e0db9333535c7c572c | sha256:23eb64a5cea1cabf3e14c94f02694d087cc67f34380748a5295615869f68c37c |
| crates/mu-tui/src/lib.rs | 69a9f3e4affeeeecb7c56f73cbe3fc28bbe3c2a5 | sha256:3ae2482fb127f839deb3814e0ac69a000416ae381e6518fd8eb6d715aaeeb52e |
| crates/mu-tui/src/modal.rs | af12b1b65a86f7e3e147b3d305a1ceb03c536495 | sha256:fd0968a2cddd7c52b8f1d1b4c177e2e16abcb92c8ecabe879fa787982197d641 |
| crates/mu-tui/src/model.rs | fc7c8a427809978fe0994c14f7b92963009f936b | sha256:8e97cbee6711e3b02712d9060694918f65df61419e4868491c9c98b36ec2daab |
| crates/mu-tui/src/registry.rs | b2546b05f10793aad4148de1bab538f054cd73d3 | sha256:cd0d344b07259da585c07dd2532a8ed9ec7a22422e319bb35b2ceaf5b4bc5d33 |
| crates/mu-tui/src/run.rs | e7327ac3eb969e9aba53468c71aba75f9d0ff38a | sha256:584c3c5c02b6b59506866006048915deac21a9ac3a1059ff9080da42aefa9d7d |
| crates/mu-tui/src/text_row.rs | 0e38cefc9080e7291ee960aed84c1021a0ff1bc3 | sha256:1e2734ffe8966af86e268e00859674273166ca5fbc681be3bccba2f9b7321f86 |
| crates/mu-tui/src/update.rs | f2634848515131415881cfd78bb9ced403c92168 | sha256:4785e2f28dabd0477f00445b3df11b7f4ce9ce6217d6f4d33bb4a226345e9ea0 |
| crates/mu-tui/src/view.rs | 44545ba049d022544e7ba93af213a8e4d4407049 | sha256:9eefe04c8fb93e04934c0d775df5d52f440a518e6419d2a7c08d1ecf6bb413fc |
| crates/mu-tui/tests/draft_list.rs | 6be882b19e701ac0980813e1ee726042dcedb824 | sha256:18c978f14b396389673c426d352e0b8b817861e6eeecf23a8697b561de2ebaa2 |
| crates/mu-tui/tests/drafts.rs | 6b0b165bdce31764e2445e83a5889dce4cf606fd | sha256:48fc4903d7bab90d3e9f0d947032b09f3dd57db25101f9d0526d7747c5f1ecda |
| crates/mu-tui/tests/history_search.rs | bb9ebd985b1711dc4f5fddd2d6841e13bb21b712 | sha256:edcb4c8c8275809b717a5fd70795e50191abdb54a0c40443f6836fb83d360e1a |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 85fd3a1d3621416dcdfe28d43d2aa5c09909d15f | sha256:6cf9f5c52e316075f817bc84db50ba14facd25fa0498b1f36b4b8fc40f8683d8 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 90eb04372c666477ccbd271f67934cae512d21cb | sha256:006f4c6ac48ddaed18f75b5bae532b2150f20271658335460e877fccd3d8b7f0 |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_a_question.snap | e90c40c30c90bca31b2d2cd5d513fb4323bed959 | sha256:fcf70da1609bc9360506fa017ca1417189de78838bf636efed43538c6628e51b |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_an_empty_draft_list.snap | 30122d7fb62f83df65624fa82dc203ae2082a43c | sha256:766bfccaeb707890db110096a354183a1e47710118ea3781d7091a318f56162b |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_the_draft_list.snap | 407404c654b2a6a2c6d7ee9d5c403d6dd0855c29 | sha256:4d61ef260f2ea89dc7d5b6f1a3d1e50367524b378fe4094c5e69250663f7cb21 |
| crates/mu-tui/tests/support/client.rs | 4cb24231367dd7e38495a1e14a87acfc30570487 | sha256:c3aaf2bca75f0bf2586542aaf20e8749c20949910272c5643e71c325b257cf9c |
| crates/mu-tui/tests/support/mod.rs | dcc0fc88fa3dd9972cc3f47226d507548c31038b | sha256:19fe510cf021e3c96bf7f9bd2a030954cd5bae68a67fc05e2ccef98e66755648 |
| crates/mu-tui/tests/support/rows.rs | 6f95fcc4322934dd8521fc684f2ee5946f73fde4 | sha256:6a8c988aeb2e2919d96f7c20384b3c022faef193af7b2da9029ac3e058f9ea0d |
| docs/src/content/docs/architecture/terminal-client.mdx | 55de3f94f596b26560aa4d2970032a76eb24070f | sha256:995290fd1db0f885e152325ff2d205e05f271bbdbcf8c9e99fe26fb8f1c4689b |
| docs/src/content/docs/contributing/stored-data.md | e93205a5f5676cb04f6d95d27c40691d5f5e537e | sha256:6d2c51972fc45ca0d0172e84dd1a22943cda3471c393a28136f3cbf2cf3e0ece |
| docs/src/content/docs/contributing/tui-style.md | 56480fb7c8d19263f4a0c923351cbe6ecdeb8541 | sha256:d268656f156a4a08fd5cefdcec2f81b94d862c14795dafe29583eca55ac23945 |
| docs/src/content/docs/decisions/command-names.md | 8c432d275fd01832c28a3be198f8e7175ac177c6 | sha256:436b299d35790b8e98ab5a0bfba31da123a32cf292b4d857f4ea24800cf0632f |
| docs/src/content/docs/glossary.md | 1c766a4ceca4c74ec6d66707aa18e4b0a4c12454 | sha256:0d3ea11078e129271a21db551ed1ac66d286a74bf8832c222ab89b533f2d62ed |
| docs/src/content/docs/guides/client.md | 78b7e9ff73b9444fe8fa1a1018697415c0a3ea01 | sha256:7206fd87e855f88d707133b71297b2d50eb4ce11efdaad8dd87686cc61d472b4 |
| docs/src/content/docs/guides/commands.md | e3d41a93e3c9d5fdb73b5994f3fa1a5ac3da5691 | sha256:5a8f9edb29b02d71df4c62bf652ed221b9624960ab49aafad50cf762547878d7 |
| openspec/changes/draft-list/.openspec.yaml | 3b514ee775e7a232564a9e7d3c6ce24b84911e6a |  |
| openspec/changes/draft-list/clarify.md | 60c2f49cc5744c7544db26fa59f25c907f0921c6 |  |
| openspec/changes/draft-list/design.md | 8f3fc2fbc8fed79d7caec4978a6865eb19581b2a |  |
| openspec/changes/draft-list/explore.md | 9ff09bd07a0f04a39aa9ee987d56eed2568ae9df |  |
| openspec/changes/draft-list/proposal.md | fde2ed6f29e12a722409ba623a8889096da6b430 |  |
| openspec/changes/draft-list/specs/client-model/spec.md | de39f213e7722370f24477f806a99d7e327864c6 |  |
| openspec/changes/draft-list/specs/client-overlay/spec.md | 308e068c2d8460b04280b044c61b9fc18c5c90f3 |  |
| openspec/changes/draft-list/specs/draft-list/spec.md | 27525343bb4b856cf05f76e35d89da7c6c0a0b28 |  |
| openspec/changes/draft-list/specs/editor-drafts/spec.md | 3957063d0051576f29e9142e5fb80af7edb3f099 |  |
| openspec/changes/draft-list/specs/history-search/spec.md | 93ba004a937836ecd68b3a0688e36ed6dd4ccd4c |  |
| openspec/changes/draft-list/tasks.md | sha256:6f95248e4e108c4bef9d888600de9aa846b8b00d45d20399ccdcf351a30e308d |  |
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
