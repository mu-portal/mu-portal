---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T12:44:51+00:00
head: fd01a79bf89ef834abe66c7f601853a34a04eda7
round: 8
next_id: 44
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
| R-35 | verify | blocker | in-change | the requirement 'An empty editor has no draft' is PARTIAL: Each scenario holds and has a test. The sentence `The next text of that editor SHALL be a new draft with a new id.` does not hold for one input: the target editor holds the saved `one`, a pull into it runs, the user closes the list, clears or sends `one` and types `x`, and the pull is refused. The next save writes `x` under the id of `one`. With a quit before the refusal, `one` also stays in the file beside `x`. Either the client ends the old draft in this case, or Not covered of design.md lists the input. See ver-1. | review > requirement — "An empty editor has no draft" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-41 | verify | blocker | in-change | An editor that becomes empty and gets a new text while its pull runs keeps its old draft id if the pull is refused. The editor holds the saved draft `one`, the pull of a draft in use runs, the user closes the list, sends or clears `one`, and types `x`. follow_drafts skips an editor with a pending pull, and nothing records that it was empty. After the refusal the next save writes `x` under the id of `one`, not as a new draft with a new id. The same gap at a quit before the refusal is worse: save_last_drafts sees the text `x`, drops the id of `one` and sends no End, so the sent or cleared `one` stays in the file beside `x`. The fix for an empty text at the quit does not reach a text typed after the clear. | crates/mu-tui/src/drafts.rs:246 — "if state.draft.pending.is_none() && std::mem::take(&mut state.draft.touched) {" | Record in Pending that the editor became empty while the pull or the delete ran. When the answer is a refusal, end the old draft and clear the id before the next save. At the quit, send the End of the old draft of the target before the new text is saved: after a pull that worked, that End changes nothing. Add a test beside a_quit_during_the_pull_after_a_clear that types a text after the clear, with and without the quit. If the owner does not want this, state the input under Not covered of design.md. |  |  | unmet-requirement |
| R-42 | verify | blocker | in-change | In the history search, a key that the modal context binds to an entry of another modal counts as not bound only if `[keys]` binds it to `history-search`. Each other such key still runs the entry, which does nothing. Input: `[keys.modal]` with `"x" = "draft-delete"`, Ctrl+R, then `x`. The key resolves to `draft-delete`, so `x` never reaches the search text. A key that is not bound types its character there. | crates/mu-tui/src/update.rs:636 — "keys.get(key)" | In `modal_entry`, give no binding when the entry that the key resolves to belongs to another modal, so a printable key types its character. Add a test with `x` bound to `draft-delete` in the history search. If only the key of `history-search` is meant, limit the sentence of the spec and D5 to that key instead. |  | severity? should-fix 0.76 | unmet-requirement |
| R-43 | verify | blocker | in-change | the requirement 'The keys move the selection' is PARTIAL: Each of the 11 scenarios holds and has a test that fails without its behavior. The sentence `A key that it binds to an entry that acts only in another modal, such as `search-range` or `draft-delete`, SHALL count as not bound.` does not hold for one input: `[keys.modal]` with `"x" = "draft-delete"`, and the user presses Ctrl+R and then `x`. The key runs `draft-delete`, which does nothing, and `x` does not go to the search text, as it does for a key that is not bound. The code applies the sentence only to a key that `[keys]` binds to `history-search`. Either the code has to follow the sentence, or the sentence has to name only that key. See ver-1. | review > requirement — "The keys move the selection" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-35 | blocker | accepted | The owner accepts this as a known limit: it needs an edit of the target editor during a refused pull, and it loses no text. The section Not covered of design.md names it. |  |
| R-41 | blocker | accepted | The owner accepts this as a known limit: it needs an edit of the target editor during a refused pull, and it loses no text. The section Not covered of design.md names it. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 7830f92559a6c35c013ef542bd269639096d0ce4 | a772fd9b50a3cfa08308a69faf80f550047d3e2ae7255fb235588c31de6fc4d7 | a9f37eb8c95f | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 9efbe972d8e28222734c65ec2f9faf35ee1657fa | 20dd91b195b7d3464bef1802937912ebf07a74fd184fddc33c5edc07d28ef54d | 3ce7f5b63d25 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | dea9ef78fab5644a73b16be19d8d3229e005016b | a8c3d812fc38d9f62b66d20a7878445328917bb344736c3e33f1652bf1839b18 | 3ce7f5b63d25 | changes-requested | 17 | 0 | 0 | 19 |  |
| 4 | implementation | retry | 68340fb1652137e6537db69735523a873dd56456 | e4149991126f2255eaa650296c6d82298d0a8f3ec9f0ee3914b2a2e4dac5f236 | 3ce7f5b63d25 | approve | 0 | 0 | 0 | 17 |  |
| 5 | implementation | pass | 7cd9addd50af663966e56feca51ada3eff57d6a3 | 61d77be52cf8f4fd1712f1276903cb46dddb68659b5c46f9f5e42ddbb271dd3a | 7945bc075c7a | changes-requested | 2 | 0 | 0 | 0 |  |
| 6 | implementation | retry | f277a71352198c5cc1af514a6790ad616dcb0d87 | 102fa9d36f8debf14f627e3670c2b126973daab5feaf579f9f8028cb0702c439 | 7945bc075c7a | approve | 0 | 0 | 0 | 3 |  |
| 7 | implementation | pass | fe3838770e991a49150c69b1ecb287ef002d713f | 1679b45a3e163097a4f27e4ed617533fbe1d8287441aea20ae7b6e11c57b8a41 | 532129925866 | changes-requested | 2 | 0 | 0 | 0 |  |
| 8 | implementation | pass | fd01a79bf89ef834abe66c7f601853a34a04eda7 | 9b61ddea9a3ad69e3c46771aa47a1627cc5af8f0dfb61a599dc4a9f3cee24143 | 304186d9937b | changes-requested | 3 | 0 | 0 | 2 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The core lists the drafts for a client | MET | crates/mu-drafts/src/lib.rs:258 — "ORDER BY changed_ms DESC, id DESC"; crates/mu-drafts/src/lib.rs:283 — "holder: self.locks.holder(holder.as_deref())?,"; crates/mu-model/src/state/drafts.rs:226 — "world: self.session.moved(draft.world),"; crates/mu-model/src/state/drafts.rs:221 — "&format!("the drafts did not load: {reason}"),"; crates/mu-model/tests/drafts.rs:602 — "("three", DraftHolder::ThisClient),"; crates/mu-model/tests/drafts.rs:630 — "assert_eq!(result.unwrap()[0].world, other_id(ARIA));"; crates/mu-model/tests/drafts.rs:644 — "assert_eq!(client.alert(), Some(notice(Level::Warning, &warning)));" |  | 8 |
| The core pulls a draft for a client | MET | crates/mu-drafts/src/lib.rs:310 — ""UPDATE drafts SET holder = NULL WHERE id = ?1 AND holder = ?2","; crates/mu-drafts/src/lib.rs:321 — "SET world_id = ?2, editor = ?3, holder = ?4,"; crates/mu-drafts/src/lib.rs:395 — "changed_ms = MAX(drafts.changed_ms, excluded.changed_ms)"; crates/mu-model/src/drafts.rs:119 — "let result = match unsaved.or_else(\|\| failed.reason_of(leave?)) {"; crates/mu-model/tests/drafts.rs:683 — "(moved, id(ARIA), "editor", DraftHolder::ThisClient),"; crates/mu-model/tests/drafts.rs:690 — "assert_eq!(next.ask("editor").await, [Some("one".to_owned())]);"; crates/mu-model/tests/drafts.rs:726 — "assert_eq!(rows(dir.path()), before);"; crates/mu-model/tests/drafts.rs:795 — "assert_eq!(refused, Err(DraftRefusal::Failed(reason)));"; crates/mu-drafts/tests/store.rs:520 — "assert_eq!(taken_after_a_pull(dir.path(), store, ids, [50, 40]), ids[0]);" |  | 8 |
| The core deletes a draft for a client | MET | crates/mu-drafts/src/lib.rs:361 — "return Err(TakeError::Changed);"; crates/mu-drafts/src/lib.rs:365 — ""DELETE FROM drafts WHERE id = ?1""; crates/mu-model/src/drafts.rs:136 — "failed.forget(id);"; crates/mu-model/tests/drafts.rs:839 — "assert_eq!(rows(dir.path()), [row(Some(kept), "two")]);"; crates/mu-model/tests/drafts.rs:725 — "assert_eq!(client.delete(held, "one").await, Err(DraftRefusal::InUse));"; crates/mu-model/tests/drafts.rs:743 — "assert_eq!(refused, Err(DraftRefusal::Changed));"; crates/mu-model/tests/drafts.rs:853 — "assert_eq!(rows(dir.path()), [row(other, "three")]);"; crates/mu-model/tests/drafts.rs:867 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));" |  | 8 |
| The core names a write that is left | MET | crates/mu-model/src/drafts.rs:212 — ".map_or(Ok(changed), \|last\| Err(last.reason.clone()))"; crates/mu-model/src/drafts.rs:187 — "DraftStep::End { id } => self.forget(*id),"; crates/mu-model/src/state/drafts.rs:264 — "self.drafts.unsaved = None;"; crates/mu-model/src/state/drafts.rs:278 — "self.drafts.unsaved = Some(reason);"; crates/mu-model/tests/drafts.rs:771 — "assert_eq!(client.core.unsaved_draft(), None);"; crates/mu-model/tests/drafts.rs:829 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));"; crates/mu-model/tests/drafts.rs:851 — "assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));"; crates/mu-model/tests/drafts.rs:988 — "assert!(reason.contains("drafts.db"), "{reason}");" |  | 8 |
| A modal draws over the panes and moves none | MET | crates/mu-tui/src/view.rs:167 — "draw_modal(model, frame);"; crates/mu-tui/src/view.rs:365 — "if let Some(list) = open.draft_list() {"; crates/mu-tui/src/view.rs:369 — "crate::modal::lay_backdrop(frame.buffer_mut(), backdrop);"; crates/mu-tui/src/view.rs:448 — "clear(frame.buffer_mut(), area);"; crates/mu-tui/src/update.rs:774 — "if model.arranges() \|\| model.modal.is_some() {"; crates/mu-tui/tests/draft_list.rs:869 — ".any(\|at\| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));"; crates/mu-tui/tests/app.rs:5895 — "before_rects == after_rects && moved.is_empty() && !area.is_empty(),"; crates/mu-tui/tests/app.rs:7442 — ".any(\|at\| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));"; crates/mu-tui/tests/history_search.rs:1499 — ".any(\|at\| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));"; crates/mu-tui/tests/search_view.rs:1291 — ".any(\|at\| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));"; crates/mu-cli/tests/client.rs:4873 — "rows.iter().any(\|row\| row.contains("You say, \\"later\\""))" |  | 8 |
| The content of a modal gives its size | MET | crates/mu-tui/src/modal.rs:360 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/src/modal.rs:378 — "Content::Drafts(list) => search_area(list.draft_count(), list.anchor(), screen),"; crates/mu-tui/src/modal.rs:463 — "columns.saturating_add(CHROME_X),"; crates/mu-tui/tests/app.rs:5908 — "left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1,"; crates/mu-tui/tests/app.rs:5919 — "(buffer[(2, 1)].symbol(), buffer[(37, 10)].symbol()),"; crates/mu-tui/tests/app.rs:5935 — "corner.is_some_and(\|(x, y)\| x < 50 - 2 && y < 14 - 1),"; crates/mu-tui/tests/app.rs:7508 — "(8, Some("name".to_owned()), Some(vec!["Al".to_owned()]))" |  | 8 |
| A modal scrolls its lines | MET | crates/mu-tui/src/modal.rs:437 — "self.offset = selected + 1 - rows;"; crates/mu-tui/src/modal.rs:450 — "Content::Drafts(list) => list.move_selection(step, rows),"; crates/mu-tui/src/draft_list.rs:484 — "self.selected = self.rows.len().checked_sub(1);"; crates/mu-tui/src/view.rs:444 — "Line::styled(format!("{}-{last}/{count}", offset + 1), border).right_aligned(),"; crates/mu-tui/tests/history_search.rs:1509 — "assert!(bottom.ends_with("─11-20/20╯"), "{bottom}");"; crates/mu-tui/tests/update.rs:3050 — "&& (offset(&model)..offset(&model) + rows).contains(&at)"; crates/mu-tui/tests/update.rs:3083 — "&& row.starts_with("editor-send-lines ")" |  | 8 |
| The entry draft-list opens the list | MET | crates/mu-tui/src/update.rs:778 — "None => model.seen.focus.map_or(Scope::All, Scope::World),"; crates/mu-tui/src/update.rs:795 — "model.say(Level::Warning, NO_ROOM, false);"; crates/mu-tui/src/draft_list.rs:209 — "drafts.retain(\|draft\| Some(draft.id) != own);"; crates/mu-model/src/commands.rs:450 — "Some(ArgKind::WorldOrAll) => given.as_deref().is_some_and(\|text\| text != ALL_WORLDS),"; crates/mu-tui/tests/draft_list.rs:272 — "assert_eq!(title(&app), Some("Drafts: alpha/aria"));"; crates/mu-tui/tests/draft_list.rs:286 — "assert_eq!(list(&mut app), ["no draft"]);"; crates/mu-tui/tests/draft_list.rs:324 — "assert_eq!(text(&app, "editor"), "/draft-list gamma/gil");" |  | 8 |
| Each row tells a draft from the others | MET | crates/mu-tui/src/draft_list.rs:416 — "let columns = widest(&world).min(quarter.max(width.saturating_sub(others)));"; crates/mu-tui/src/draft_list.rs:449 — "return "in use".to_owned();"; crates/mu-tui/src/text_row.rs:46 — "spans.push(Span::raw(ELLIPSIS));"; crates/mu-tui/tests/draft_list.rs:424 — "assert!(cells_of(&buffer, last, "new").iter().all(is_reversed));"; crates/mu-tui/tests/draft_list.rs:507 — "assert_eq!(list(&mut app), [format!("notes  {world}  now  one")]);" |  | 8 |
| The list steps through the worlds | MET | crates/mu-tui/src/draft_list.rs:294 — "let mut scopes: Vec<Scope> = self.current.map(Scope::World).into_iter().collect();"; crates/mu-config/src/default-keys.toml:98 — ""ctrl+w" = "draft-next-world""; crates/mu-tui/src/update.rs:605 — ""draft-next-world" \| "draft-delete" => Some(ModalKind::Drafts),"; crates/mu-tui/tests/draft_list.rs:587 — ""Drafts: gamma/gil","; crates/mu-tui/tests/draft_list.rs:669 — "assert_eq!(draw(&mut app), before, "{c}");" |  | 8 |
| The search row tells about other drafts and about a delete | MET | crates/mu-tui/src/draft_list.rs:382 — "return Some("any other key keeps the draft".to_owned());"; crates/mu-tui/src/draft_list.rs:385 — "(others > 0).then(\|\| format!("{others} more in other worlds"))"; crates/mu-tui/tests/draft_list.rs:612 — "assert!(row.ends_with("3 more in other worlds"), "{row}");"; crates/mu-tui/tests/draft_list.rs:625 — "assert!(!row.contains("more in other worlds"), "{row}");"; crates/mu-tui/tests/draft_list.rs:628 — "assert!(row.ends_with("1 more in other worlds"), "{row}");" |  | 8 |
| Typed text narrows the drafts | MET | crates/mu-tui/src/draft_list.rs:476 — "self.rows = rank_words(&self.filter, &texts)"; crates/mu-tui/src/history_search.rs:181 — "self.rows = rank_words(&self.filter, &texts)"; crates/mu-tui/tests/draft_list.rs:702 — "assert_eq!(shown, ["", "notes  1000 d ago  two\\u{23ce}rain"]);"; crates/mu-tui/tests/draft_list.rs:721 — "["say    1000 d ago  one", "notes  1000 d ago  one"]"; crates/mu-tui/tests/draft_list.rs:732 — "assert_eq!(list(&mut app), ["no match"]);" |  | 8 |
| Enter pulls the draft into the editor | MET | crates/mu-tui/src/drafts.rs:423 — ".pull_draft(id, world, target.block.clone(), leave);"; crates/mu-tui/src/drafts.rs:522 — "state.take_pulled(draft.id, &text, &before);"; crates/mu-tui/src/update.rs:833 — "return ["modal-close", "client-quit"].contains(&name);"; crates/mu-drafts/src/lib.rs:310 — ""UPDATE drafts SET holder = NULL WHERE id = ?1 AND holder = ?2","; crates/mu-tui/tests/draft_list.rs:966 — "assert_eq!(text(&app, "editor"), "two!");"; crates/mu-tui/tests/draft_list.rs:1190 — "assert_eq!(text(&app, "editor"), "two\\nthree");"; crates/mu-tui/tests/draft_list.rs:1234 — "assert_eq!(text(&app, "editor"), "two");"; crates/mu-cli/tests/drafts.rs:336 — "wait_text(&second, "another client uses this draft").await;" |  | 8 |
| A draft of another editor of the client moves | MET | crates/mu-tui/src/drafts.rs:511 — "let live = state.draft_text();"; crates/mu-tui/src/drafts.rs:512 — "state.lose_draft();"; crates/mu-tui/tests/draft_list.rs:1377 — "assert_eq!(rows.texts(), [(id(ARIA), "editor", "two")]);"; crates/mu-tui/tests/draft_list.rs:1419 — "assert_eq!(text(&app, "editor"), large);"; crates/mu-tui/tests/draft_list.rs:1420 — "assert_eq!(text(&app, "notes"), "");" |  | 8 |
| The client refuses a pull that cannot work | MET | crates/mu-tui/src/drafts.rs:406 — "self.say(Level::Warning, "a pull needs a current world", false);"; crates/mu-tui/src/drafts.rs:416 — "self.say(Level::Warning, &draft_too_large(&target.block), false);"; crates/mu-tui/src/drafts.rs:490 — "self.load_draft_list();"; crates/mu-model/src/state/drafts.rs:240 — "self.draft_refused("the draft did not move", refusal);"; crates/mu-tui/tests/draft_list.rs:1457 — "assert_eq!(list(&mut app), ["notes  in use  one"]);"; crates/mu-tui/tests/draft_list.rs:1505 — "assert_eq!(app.alert(), Some(warning));"; crates/mu-model/tests/drafts.rs:762 — "let warning = notice(Level::Warning, &format!("the draft did not move: {reason}"));" |  | 8 |
| A delete asks first | MET | crates/mu-tui/src/draft_list.rs:258 — "self.state = State::Asks(draft.id);"; crates/mu-tui/src/draft_list.rs:267 — "State::Asks(id) => Some(Choice::Delete(id)),"; crates/mu-tui/src/update.rs:835 — "if !["modal-run", "modal-close", "draft-delete"].contains(&name) {"; crates/mu-tui/src/update.rs:1401 — "\|\| open.draft_list_mut().is_some_and(DraftList::leave)"; crates/mu-config/src/default-keys.toml:99 — ""ctrl+x" = "draft-delete""; crates/mu-tui/tests/draft_list.rs:1536 — "assert_eq!(list(&mut app), ["notes  1000 d ago  two"]);"; crates/mu-tui/tests/draft_list.rs:1552 — "assert!(list(&mut app)[0].contains("Enter deletes this: one"));"; crates/mu-tui/tests/draft_list.rs:1565 — "assert_eq!(text(&app, "editor"), "one");"; crates/mu-tui/tests/draft_list.rs:1576 — "assert!(!shown.concat().contains("Enter"), "{shown:?}");"; crates/mu-tui/tests/draft_list.rs:1638 — "assert_eq!(rows.sorted(), ["tone", "two"], "{name} and Enter");"; crates/mu-tui/tests/draft_list.rs:1653 — "assert_eq!(text(&app, "editor"), "two");"; crates/mu-tui/tests/draft_list.rs:1665 — "assert_eq!(list(&mut app), ["notes  in use  one"]);"; crates/mu-tui/tests/draft_list.rs:669 — "assert_eq!(draw(&mut app), before, "{c}");" |  | 8 |
| A delete empties the other editor | MET | crates/mu-tui/src/drafts.rs:543 — "if state.draft_text() == shown {"; crates/mu-tui/src/drafts.rs:547 — "state.renew_draft();"; crates/mu-tui/src/drafts.rs:540 — "if result.is_err() {"; crates/mu-tui/src/drafts.rs:554 — "if self.draft_list().is_some_and(\|list\| list.waits()) {"; crates/mu-tui/src/update.rs:833 — "return ["modal-close", "client-quit"].contains(&name);"; crates/mu-model/src/state/drafts.rs:251 — "self.draft_refused("the draft is not deleted", refusal);"; crates/mu-tui/tests/draft_list.rs:1738 — "assert_eq!((text(&app, "editor"), rows.only()), (String::new(), None));"; crates/mu-tui/tests/draft_list.rs:1766 — "assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), live, "{is_saved}");"; crates/mu-tui/tests/draft_list.rs:1768 — "assert_eq!(rows.only(), Some(live.as_str()), "{is_saved}");"; crates/mu-tui/tests/draft_list.rs:1793 — "assert_eq!(app.alert(), None);"; crates/mu-tui/tests/draft_list.rs:1807 — "assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), "two");"; crates/mu-tui/tests/draft_list.rs:1810 — "Some("the draft is not deleted: the disk is full")"; crates/mu-tui/tests/draft_list.rs:1684 — "assert_eq!(list(&mut app), ["notes  1000 d ago  two"]);" |  | 8 |
| The list follows the client | MET | crates/mu-tui/src/model.rs:382 — "\|\| modal.draft_list().is_some()"; crates/mu-tui/src/drafts.rs:381 — "self.modal = None;"; crates/mu-tui/src/draft_list.rs:370 — ""reading the drafts""; crates/mu-tui/src/modal.rs:378 — "Content::Drafts(list) => search_area(list.draft_count(), list.anchor(), screen),"; crates/mu-tui/src/update.rs:1081 — "if let Some(bound) = step.and_then(\|step\| keymap.wheel(step)) {"; crates/mu-tui/tests/draft_list.rs:747 — "assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));"; crates/mu-tui/tests/draft_list.rs:770 — "Some("the drafts did not load: the disk is full")"; crates/mu-model/tests/drafts.rs:644 — "assert_eq!(client.alert(), Some(notice(Level::Warning, &warning)));"; crates/mu-tui/tests/draft_list.rs:792 — "(title(&app), text(&app, "editor")),"; crates/mu-tui/tests/draft_list.rs:804 — "assert_eq!(list(&mut app), ["reading the drafts"]);"; crates/mu-tui/tests/draft_list.rs:832 — "assert_eq!(text(&app, "editor"), "one");" |  | 8 |
| A draft that does not load has its own warning | MET | crates/mu-model/src/state/drafts.rs:291 — "if !std::mem::replace(&mut self.drafts.read_failed, true) {"; crates/mu-model/src/drafts.rs:90 — ".map_err(\|error\| ReadError::Failed(error.to_string())),"; crates/mu-model/tests/drafts.rs:916 — "assert_eq!(alert().id, first.id);"; crates/mu-model/tests/drafts.rs:921 — "assert_eq!(alert().notice, full);"; crates/mu-model/tests/drafts.rs:815 — "assert_eq!(last.id, first.id);"; crates/mu-model/tests/drafts.rs:445 — "assert_eq!(last.id, warning.id);" |  | 8 |
| A quit saves each draft | MET | crates/mu-tui/src/run.rs:271 — "core.unsaved_draft()"; crates/mu-tui/src/drafts.rs:287 — "self.core().flush_drafts();"; crates/mu-cli/tests/drafts.rs:121 — "assert_eq!(data.texts(), ["one"]);"; crates/mu-cli/tests/drafts.rs:254 — "assert_eq!(output.contains(NOT_SAVED), is_named, "{text:?}: {output:?}");"; crates/mu-cli/tests/drafts.rs:380 — "assert!(output.trim_end().ends_with(&warning), "{output:?}");"; crates/mu-tui/tests/drafts.rs:471 — "assert_eq!((rows.puts, rows.flushes), (1, 1));"; crates/mu-tui/tests/drafts.rs:504 — "assert_eq!(rows.quit(&mut app).await.as_deref(), Some(FULL));"; crates/mu-tui/tests/drafts.rs:528 — "assert_eq!(rows.quit(&mut app).await, None);"; crates/mu-tui/tests/drafts.rs:548 — "assert!(warning.contains("notes"), "{warning}");"; crates/mu-tui/tests/drafts.rs:565 — "assert_eq!(rows.quit(&mut app).await, None, "{with_another_id}");" |  | 8 |
| An empty editor has no draft | PARTIAL | crates/mu-tui/src/drafts.rs:255 — "self.save_where(\|state\| state.draft.is_known() && state.draft_text().is_empty());"; crates/mu-tui/src/drafts.rs:246 — "if state.draft.pending.is_none() && std::mem::take(&mut state.draft.touched) {"; crates/mu-cli/tests/drafts.rs:150 — "assert_eq!(data.texts(), [""; 0]);"; crates/mu-tui/tests/drafts.rs:294 — "assert_eq!(rows.only(), None);"; crates/mu-tui/tests/drafts.rs:381 — "assert_ne!(rows.all[0].id, draft);"; crates/mu-tui/tests/drafts.rs:390 — "assert_eq!(rows.only(), None);" | Each scenario holds and has a test. The sentence `The next text of that editor SHALL be a new draft with a new id.` does not hold for one input: the target editor holds the saved `one`, a pull into it runs, the user closes the list, clears or sends `one` and types `x`, and the pull is refused. The next save writes `x` under the id of `one`. With a quit before the refusal, `one` also stays in the file beside `x`. Either the client ends the old draft in this case, or Not covered of design.md lists the input. See ver-1. | 8 |
| The client works with no file of the drafts | MET | crates/mu-model/src/state/drafts.rs:304 — "let is_new = !std::mem::replace(&mut self.drafts.failed, true);"; crates/mu-model/src/state/drafts.rs:268 — "self.drafts.failed = false;"; crates/mu-model/tests/drafts.rs:446 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a database");"; crates/mu-model/tests/drafts.rs:461 — "assert_eq!(again.id, warning.id);"; crates/mu-model/tests/drafts.rs:962 — "assert_eq!(still, warning);"; crates/mu-model/tests/drafts.rs:972 — "assert!(client.alert().is_some());"; crates/mu-model/tests/drafts.rs:271 — "assert_eq!(rig.core.snapshot().alert, Some(first));"; crates/mu-drafts/tests/store.rs:166 — "let error = refused(dir.path());"; crates/mu-drafts/tests/store.rs:78 — "assert_eq!(fs::read(&path).unwrap(), before);" |  | 8 |
| The keys move the selection | PARTIAL | crates/mu-tui/src/update.rs:605 — ""draft-next-world" \| "draft-delete" => Some(ModalKind::Drafts),"; crates/mu-tui/src/update.rs:631 — "return Some(EntryId::of("modal-up").into());"; crates/mu-tui/src/update.rs:636 — "keys.get(key)"; crates/mu-tui/src/history_search.rs:154 — "self.selected = step.target(self.selected, self.rows.len(), rows);"; crates/mu-tui/tests/history_search.rs:886 — "assert_eq!(selected(&app), Some("one"));" | Each of the 11 scenarios holds and has a test that fails without its behavior. The sentence `A key that it binds to an entry that acts only in another modal, such as `search-range` or `draft-delete`, SHALL count as not bound.` does not hold for one input: `[keys.modal]` with `"x" = "draft-delete"`, and the user presses Ctrl+R and then `x`. The key runs `draft-delete`, which does nothing, and `x` does not go to the search text, as it does for a key that is not bound. The code applies the sentence only to a key that `[keys]` binds to `history-search`. Either the code has to follow the sentence, or the sentence has to name only that key. See ver-1. | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Drafts of two clients | crates/mu-model/tests/drafts.rs: a_list_holds_the_save_just_before_it | covered | pass | 8 |
| A world that got another id | crates/mu-model/tests/drafts.rs: a_list_names_a_moved_world_by_its_new_id | covered | pass | 8 |
| A list that fails | crates/mu-model/tests/drafts.rs: a_list_of_a_file_that_does_not_open | covered | pass | 8 |
| A pull from another world | crates/mu-model/tests/drafts.rs: a_pull_from_another_world | covered | pass | 8 |
| The next start after a pull | crates/mu-model/tests/drafts.rs: a_pull_from_another_world | covered | pass | 8 |
| A draft that another client holds | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 8 |
| A draft that is gone | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 8 |
| A text that is not saved | crates/mu-model/tests/drafts.rs: a_pull_does_not_leave_an_older_text | covered | pass | 8 |
| A save after the pull | crates/mu-drafts/tests/store.rs: a_pulled_draft_is_the_newest_after_a_clock_that_went_back | covered | pass | 8 |
| A free draft | crates/mu-model/tests/drafts.rs: a_delete_takes_one_draft | covered | pass | 8 |
| A draft in use | crates/mu-model/tests/drafts.rs: a_pull_of_a_draft_that_is_in_use_or_gone | covered | pass | 8 |
| A free draft that changed | crates/mu-model/tests/drafts.rs: a_delete_of_a_draft_that_another_client_changed | covered | pass | 8 |
| A failed save of the deleted draft | crates/mu-model/tests/drafts.rs: a_delete_drops_the_failed_save_of_its_draft | covered | pass | 8 |
| A failed save and a later one | crates/mu-model/tests/drafts.rs: a_pull_waits_for_the_save_of_the_text_that_it_leaves | covered | pass | 8 |
| A file that does not open | crates/mu-model/tests/drafts.rs: a_client_whose_file_does_not_open_names_only_a_text_that_is_left | covered | pass | 8 |
| A pull that repairs a save | crates/mu-model/tests/drafts.rs: a_pull_of_another_draft_repairs_a_save | covered | pass | 8 |
| A delete that drops a save | crates/mu-model/tests/drafts.rs: a_delete_drops_the_failed_save_of_its_draft | covered | pass | 8 |
| The panes keep their place | crates/mu-tui/tests/app.rs: the_panes_keep_their_place | covered | pass | 8 |
| Events still show under the modal | crates/mu-cli/tests/client.rs: events_still_show_under_the_modal | covered | pass | 8 |
| The completion menu has no backdrop | crates/mu-tui/tests/app.rs: the_completion_menu_has_no_backdrop | covered | pass | 8 |
| The history search has no backdrop | crates/mu-tui/tests/history_search.rs: the_search_has_no_backdrop | covered | pass | 8 |
| The search view has no backdrop | crates/mu-tui/tests/search_view.rs: the_view_has_no_backdrop | covered | pass | 8 |
| The draft list has no backdrop | crates/mu-tui/tests/draft_list.rs: the_list_has_no_backdrop | covered | pass | 8 |
| A modal in the center | crates/mu-tui/tests/app.rs: a_modal_in_the_center | covered | pass | 8 |
| A screen too small for the help | crates/mu-tui/tests/app.rs: a_screen_too_small_for_the_help | covered | pass | 8 |
| The size follows a resize | crates/mu-tui/tests/app.rs: the_size_follows_a_resize | covered | pass | 8 |
| A menu narrower than its title | crates/mu-tui/tests/app.rs: the_menu_shows_its_whole_title | covered | pass | 8 |
| Page down in the help | crates/mu-tui/tests/update.rs: page_down_in_the_help | covered | pass | 8 |
| Down moves one line | crates/mu-tui/tests/update.rs: down_moves_one_line | covered | pass | 8 |
| The history search opens at its last line | crates/mu-tui/tests/history_search.rs: the_search_opens_at_its_last_line | covered | pass | 8 |
| The current world | crates/mu-tui/tests/draft_list.rs: the_current_world | covered | pass | 8 |
| The typed command is no draft | crates/mu-tui/tests/draft_list.rs: a_typed_command_is_no_draft | covered | pass | 8 |
| A named world | crates/mu-tui/tests/draft_list.rs: a_named_world | covered | pass | 8 |
| All worlds | crates/mu-tui/tests/draft_list.rs: all_worlds | covered | pass | 8 |
| An unknown name | crates/mu-tui/tests/draft_list.rs: an_unknown_name | covered | pass | 8 |
| The list of commands opens the list | crates/mu-tui/tests/draft_list.rs: the_list_of_commands_opens_the_list | covered | pass | 8 |
| A key with an argument | crates/mu-tui/tests/draft_list.rs: a_key_with_an_argument | covered | pass | 8 |
| No current world | crates/mu-tui/tests/draft_list.rs: no_current_world | covered | pass | 8 |
| No room | crates/mu-tui/tests/draft_list.rs: no_room | covered | pass | 8 |
| The order and the age | crates/mu-tui/tests/draft_list.rs: the_order_and_the_age | covered | pass | 8 |
| The steps of the age | crates/mu-tui/tests/draft_list.rs: the_steps_of_the_age | covered | pass | 8 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_draft_in_use | covered | pass | 8 |
| A world that the server does not list | crates/mu-tui/tests/draft_list.rs: a_world_that_the_server_does_not_list | covered | pass | 8 |
| No draft | crates/mu-tui/tests/draft_list.rs: no_draft | covered | pass | 8 |
| One round | crates/mu-tui/tests/draft_list.rs: one_round_of_the_worlds | covered | pass | 8 |
| The search text stays | crates/mu-tui/tests/draft_list.rs: the_search_text_stays | covered | pass | 8 |
| Ctrl+W in the history search | crates/mu-tui/tests/draft_list.rs: the_entries_of_the_list_do_nothing_in_the_history_search | covered | pass | 8 |
| The count of the other worlds | crates/mu-tui/tests/draft_list.rs: the_count_of_the_other_worlds | covered | pass | 8 |
| A delete that waits | crates/mu-tui/tests/draft_list.rs: a_delete_that_waits_takes_the_place_of_the_count | covered | pass | 8 |
| A word in a later line | crates/mu-tui/tests/draft_list.rs: a_word_in_a_later_line | covered | pass | 8 |
| Two equal texts | crates/mu-tui/tests/draft_list.rs: two_equal_texts | covered | pass | 8 |
| No match | crates/mu-tui/tests/draft_list.rs: no_match | covered | pass | 8 |
| An empty editor | crates/mu-tui/tests/draft_list.rs: an_empty_editor | covered | pass | 8 |
| An editor with a text | crates/mu-tui/tests/draft_list.rs: a_pull_keeps_the_old_text | covered | pass | 8 |
| The old text comes back | crates/mu-tui/tests/draft_list.rs: a_pull_keeps_the_old_text | covered | pass | 8 |
| An editor that shows an entry of the history | crates/mu-tui/tests/draft_list.rs: an_editor_that_shows_an_entry_of_the_history | covered | pass | 8 |
| A text that comes during the pull | crates/mu-tui/tests/draft_list.rs: a_text_that_comes_during_the_pull | covered | pass | 8 |
| A held Enter | crates/mu-tui/tests/draft_list.rs: a_held_enter | covered | pass | 8 |
| A quit during the pull | crates/mu-tui/tests/draft_list.rs: a_quit_during_the_pull | covered | pass | 8 |
| Two clients | crates/mu-cli/tests/drafts.rs: two_clients_pull_one_draft | covered | pass | 8 |
| An editor of another world | crates/mu-tui/tests/draft_list.rs: an_editor_of_another_world | covered | pass | 8 |
| An editor that the layout does not show | crates/mu-tui/tests/draft_list.rs: an_editor_that_the_layout_does_not_show | covered | pass | 8 |
| A text over the limit | crates/mu-tui/tests/draft_list.rs: a_text_over_the_limit_moves | covered | pass | 8 |
| The other editor shows an entry of the history | crates/mu-tui/tests/draft_list.rs: the_other_editor_shows_an_entry_of_the_history | covered | pass | 8 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_pull_of_a_draft_in_use | covered | pass | 8 |
| A draft that is gone | crates/mu-tui/tests/draft_list.rs: a_pull_of_a_draft_that_is_gone | covered | pass | 8 |
| A text that is not saved | crates/mu-tui/tests/draft_list.rs: a_pull_with_a_text_that_is_not_saved | covered | pass | 8 |
| A text over the limit in the target | crates/mu-tui/tests/draft_list.rs: a_pull_into_a_text_over_the_limit | covered | pass | 8 |
| No current world | crates/mu-tui/tests/draft_list.rs: no_current_world | covered | pass | 8 |
| A delete | crates/mu-tui/tests/draft_list.rs: a_delete | covered | pass | 8 |
| A held key | crates/mu-tui/tests/draft_list.rs: a_held_key | covered | pass | 8 |
| Esc keeps the draft | crates/mu-tui/tests/draft_list.rs: esc_keeps_the_draft | covered | pass | 8 |
| Another key keeps the draft | crates/mu-tui/tests/draft_list.rs: another_key_keeps_the_draft | covered | pass | 8 |
| A character and a paste keep the draft | crates/mu-tui/tests/draft_list.rs: a_character_and_a_paste_keep_the_draft | covered | pass | 8 |
| A draft in use | crates/mu-tui/tests/draft_list.rs: a_delete_of_a_draft_in_use | covered | pass | 8 |
| A draft of another editor | crates/mu-tui/tests/draft_list.rs: a_delete_of_a_draft_of_another_editor | covered | pass | 8 |
| A text that came back | crates/mu-tui/tests/draft_list.rs: a_text_that_came_back | covered | pass | 8 |
| A text that came back and was saved | crates/mu-tui/tests/draft_list.rs: a_text_that_came_back | covered | pass | 8 |
| A second Enter before the answer | crates/mu-tui/tests/draft_list.rs: a_second_enter_before_the_answer | covered | pass | 8 |
| A delete that fails | crates/mu-tui/tests/draft_list.rs: a_delete_that_fails | covered | pass | 8 |
| The current world leaves | crates/mu-tui/tests/draft_list.rs: the_current_world_leaves | covered | pass | 8 |
| A list that does not load | crates/mu-tui/tests/draft_list.rs: a_list_that_does_not_load | covered | pass | 8 |
| Esc closes the list | crates/mu-tui/tests/draft_list.rs: esc_closes_the_list | covered | pass | 8 |
| Before the drafts load | crates/mu-tui/tests/draft_list.rs: before_the_drafts_load | covered | pass | 8 |
| A save after a failed read | crates/mu-model/tests/drafts.rs: a_failed_read_has_its_own_warning_until_a_read_works | covered | pass | 8 |
| A failed save after a failed read | crates/mu-model/tests/drafts.rs: a_failed_read_has_its_own_warning_until_a_read_works | covered | pass | 8 |
| Two editors | crates/mu-model/tests/drafts.rs: an_open_file_whose_reads_fail | covered | pass | 8 |
| A file that does not open | crates/mu-model/tests/drafts.rs: a_file_that_does_not_open | covered | pass | 8 |
| A quit at once | crates/mu-cli/tests/drafts.rs: a_quit_at_once_after_a_key | covered | pass | 8 |
| A write that failed before | crates/mu-tui/tests/drafts.rs: a_quit_runs_a_failed_save_again | covered | pass | 8 |
| A save that does not end | crates/mu-cli/tests/drafts.rs: a_quit_while_the_file_takes_no_write | covered | pass | 8 |
| A failure that the person knows of | crates/mu-tui/tests/drafts.rs: a_quit_repeats_a_warning | covered | pass | 8 |
| Nothing to save | crates/mu-cli/tests/drafts.rs: a_quit_with_a_file_that_is_no_database | covered | pass | 8 |
| A failed read and a save that works | crates/mu-tui/tests/drafts.rs: a_quit_after_a_failed_read | covered | pass | 8 |
| A text over the limit at the quit | crates/mu-tui/tests/drafts.rs: a_quit_with_a_text_over_the_limit | covered | pass | 8 |
| A text over the limit that is gone | crates/mu-tui/tests/drafts.rs: a_quit_after_a_text_over_the_limit_that_is_gone | covered | pass | 8 |
| A send | crates/mu-cli/tests/drafts.rs: a_sent_draft_does_not_come_back | covered | pass | 8 |
| A send of an entry of the history | crates/mu-tui/tests/drafts.rs: a_send_of_an_entry_ends_the_draft | covered | pass | 8 |
| A refused text | crates/mu-tui/tests/drafts.rs: a_send_ends_the_draft_at_once | covered | pass | 8 |
| A clear | crates/mu-tui/tests/drafts.rs: a_clear_ends_the_draft_at_once | covered | pass | 8 |
| A file that is no file of the drafts | crates/mu-model/tests/drafts.rs: a_file_that_does_not_open | covered | pass | 8 |
| A file of a later format | crates/mu-drafts/tests/store.rs: a_file_of_a_later_format | covered | pass | 8 |
| A write that fails | crates/mu-model/tests/drafts.rs: a_failed_save_and_a_failed_end_run_again | covered | pass | 8 |
| One draft fails while another one is saved | crates/mu-model/tests/drafts.rs: one_draft_fails_while_another_one_is_saved | covered | pass | 8 |
| Ctrl+R again | crates/mu-tui/tests/history_search.rs: ctrl_r_again_moves_up | covered | pass | 8 |
| Another key moves the selection | crates/mu-tui/tests/history_search.rs: another_key_moves_the_selection | covered | pass | 8 |
| A move with no match | crates/mu-tui/tests/history_search.rs: a_move_with_no_match | covered | pass | 8 |
| A page and the ends of the list | crates/mu-tui/tests/history_search.rs: a_page_and_the_ends_of_the_list | covered | pass | 8 |
| The key of the search and a plain letter | crates/mu-tui/tests/history_search.rs: the_key_of_the_search_wins_over_a_plain_letter | covered | pass | 8 |
| A printable key types its character | crates/mu-tui/tests/history_search.rs: a_printable_key_types_its_character | covered | pass | 8 |
| The table of the modal keys wins | crates/mu-tui/tests/history_search.rs: the_modal_table_wins_over_the_key_of_the_search | covered | pass | 8 |
| Up and Down | crates/mu-tui/tests/history_search.rs: up_and_down | covered | pass | 8 |
| A move stops at each end | crates/mu-tui/tests/history_search.rs: a_move_stops_at_each_end | covered | pass | 8 |
| A key of the search view under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_search_view_under_the_key_of_the_search | covered | pass | 8 |
| A key of the draft list under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_draft_list_under_the_key_of_the_search | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `mise run check` (round 8)
- exit 0: `cargo nextest run -p mu-drafts -p mu-model -p mu-tui --test store --test drafts --test texts --test draft_list --locked` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --test history_search --test app --locked` (round 8)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked` (round 8)
- exit 0: `cargo nextest run -p mu-model --test commands --test texts --locked` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_interface_of_mu_model_holds_owned_values)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --test search_view --locked` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test keymap --test draft_list --locked` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked` (round 8)
- exit 0: `mise run docs:check` (round 8)
- exit 0: `mise run lint:changes` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_at_once_after_a_key)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_while_the_file_takes_no_write)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_a_file_that_is_no_database)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_sent_draft_does_not_come_back)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=two_clients_pull_one_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_file_of_a_later_format)'` (round 8)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_pulled_draft_is_the_newest_after_a_clock_that_went_back)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_client_whose_file_does_not_open_names_only_a_text_that_is_left)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_drops_the_failed_save_of_its_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_of_a_draft_whose_save_cannot_work)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_takes_one_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_read_has_its_own_warning_until_a_read_works)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_failed_save_and_a_failed_end_run_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_file_that_does_not_open)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_holds_the_save_just_before_it)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_names_a_moved_world_by_its_new_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_list_of_a_file_that_does_not_open)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_from_another_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_a_draft_that_is_in_use_or_gone)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_of_another_draft_repairs_a_save)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_waits_for_the_save_of_the_text_that_it_leaves)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=one_draft_fails_while_another_one_is_saved)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=only_a_write_that_works_lets_a_failed_one_warn_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_in_use)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_of_a_draft_of_another_editor)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_that_fails)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_draft_in_use)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_enter)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_held_key)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_key_with_an_argument)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_list_that_does_not_load)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_named_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_into_a_text_over_the_limit)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_keeps_the_old_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_in_use)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_of_a_draft_that_is_gone)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_pull_with_a_text_that_is_not_saved)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_quit_during_the_pull)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_second_enter_before_the_answer)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_over_the_limit_moves)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_came_back)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_text_that_comes_during_the_pull)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_typed_command_is_no_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_word_in_a_later_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_world_that_the_server_does_not_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=all_worlds)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_of_another_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_that_shows_an_entry_of_the_history)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_editor_that_the_layout_does_not_show)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_empty_editor)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=an_unknown_name)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=another_key_keeps_the_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=before_the_drafts_load)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_closes_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=esc_keeps_the_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_current_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_other_key_deletes)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=no_room)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=one_round_of_the_worlds)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_count_of_the_other_worlds)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_current_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_current_world_leaves)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_entries_of_the_list_do_nothing_in_the_history_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_list_of_commands_opens_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_order_and_the_age)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_other_editor_shows_an_entry_of_the_history)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_search_text_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_steps_of_the_age)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=two_equal_texts)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_clear_ends_the_draft_at_once)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_failed_read)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_after_a_text_over_the_limit_that_is_gone)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_repeats_a_warning)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_whose_second_try_works_gives_no_warning)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_with_a_text_over_the_limit)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_ends_the_draft_at_once)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_send_of_an_entry_ends_the_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_pull_does_not_leave_an_older_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=an_open_file_whose_reads_fail)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_core_with_no_file)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_quit_during_the_pull_after_a_clear)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_character_and_a_paste_keep_the_draft)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_no_data_directory)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=events_still_show_under_the_modal)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_modal_in_the_center)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_too_small_for_the_help)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_completion_menu_has_no_backdrop)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_its_whole_title)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_panes_keep_their_place)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_size_follows_a_resize)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=the_list_has_no_backdrop)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_draft_list_under_the_key_of_the_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_search_view_under_the_key_of_the_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_stops_at_each_end)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_with_no_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_page_and_the_ends_of_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_printable_key_types_its_character)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=another_key_moves_the_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=ctrl_r_again_moves_up)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_key_of_the_search_wins_over_a_plain_letter)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_modal_table_wins_over_the_key_of_the_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_search_has_no_backdrop)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_search_opens_at_its_last_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=up_and_down)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_view_has_no_backdrop)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_moves_one_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=page_down_in_the_help)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_delete_of_a_draft_that_another_client_changed)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_quit_runs_a_failed_save_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test draft_list --locked -E 'test(=a_delete_that_waits_takes_the_place_of_the_count)'` (round 8)

## Dropped

None.

## Lens notes

- verify: The spec says that the list holds each save that the client asked for before, and the comment of Core::list_drafts says each save that worked. A list does not run a failed save again, so it shows the older text of that draft. I read this as the first input of Not covered in design.md, a text that was never saved, so it lowers no grade.
- verify: I6 names crates/mu-model/src/drafts.rs as its place. That file handles the texts and logs nothing. The counter itself is made in crates/mu-model/src/telemetry.rs from a bool that crates/mu-model/src/drive.rs gives. The invariant holds in all three files.
- verify: The test each_step_of_the_file_counts sets its subscriber for the thread of the test only, so it does not see an event that the thread of the file would log. That thread logs nothing today.
- verify: unlisted-edge: a draft of the target editor whose time is the largest 64-bit integer. The pulled draft then gets the same time and not a later one. No client clock writes such a time.
- verify: Each task is done, and each read check of tasks 4.2 and 4.3 holds in the pages at head.
- verify: This session has no tool that loads the skill rust-best-practices, which a rule of the repository names for a review of Rust code. The review used the instructions of this agent alone.
- verify: No test opens the draft list with more drafts than its 10 rows, so its range on the frame and its scroll have no test of their own. No scenario asks for one. The list shares Modal::fit, search_area and draw_list_at_editor with the history search, whose tests cover them.
- verify: While a pull or a delete runs, the draft list does not take the move entries. The spec draft-list states this rule, so it is no break of the requirement about the scroll.
- verify: R-39 and R-40 are gone at head: the spec has its own requirement for the note of the search row, the code follows it, and a_delete_that_waits_takes_the_place_of_the_count proves it.
- verify: unlisted-edge: with a list of beta/bryn open and a saved draft in the target editor of alpha/aria, the note of the search row does not count that draft. I read the count as the drafts of the list, which excludes the draft of the target editor by the first requirement, so no grade is lower. One clause in the spec would settle it.
- verify: a_pull_with_a_text_that_is_not_saved (crates/mu-tui/tests/draft_list.rs:1482) checks only the end of the warning, which the earlier warning of the failed save shares. The core test at crates/mu-model/tests/drafts.rs:762 asserts the exact warning of the pull, so the scenario is proved.
- verify: D7 records that Enter starts no pull while a new editor still waits for its draft: the list loads again and the person presses Enter again. The spec does not state this exception.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not read them.
- verify: unlisted-edge: a sideways step of the wheel (ScrollLeft or ScrollRight) while a row asks does not end the question. The spec client-overlay says that every mouse event but wheel-up and wheel-down does nothing in a modal, so this is no defect.
- verify: If the other editor holds a text over the limit, or one whose save failed before the list was read, a delete of its older row keeps that text in the editor. This agrees with D8 and with the first item of Not covered.
- verify: The doc comment of asking_list in crates/mu-tui/tests/draft_list.rs line 837 says that a row asks, but the helper only opens the list. The test the_look_of_a_question presses Ctrl+X itself, so no result is wrong.
- verify: The tests of the three requirements run the client, the core and the fake file in one thread, so none of them relies on a wait for another component.
- verify: a_quit_while_the_file_takes_no_write expects the reason `the last save did not end`. The busy time of the file is 5 seconds, so a stall of over 4 seconds between the key and the quit gives the reason of SQLite in its place. No wait of the test is wrong, so this is no finding.
- verify: The defect ver-1 needs an edit of the target editor in the short time that a pull runs, and a pull that is refused. With no quit, only the id of the draft is wrong and no text is lost.
- verify: The behavior of ver-1 follows from a read of `modal_entry`, `Keymap::get` and `dispatch_key`. No recorded run shows it.
- verify: The guide `guides/client.md` line 948 says that such a binding does nothing in the history search, and that the key of `history-search` still moves the selection. That fits the narrow reading of the sentence. The proposal and D5 state the wide one.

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
| R-35 | 3 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An empty editor has no draft"] | accepted | ticket: none; reason: The owner accepts this as a known limit: it needs an edit of the target editor during a refused pull, and it loses no text. The section Not covered of design.md names it. | 3 | operator override |  | the requirement 'An empty editor has no draft' is PARTIAL: Each scenario holds and has a test. The sentence `WHEN an editor of a world becomes empty, the client SHALL remove its draft with no wait, unless a pull moved that draft to another editor` does not hold for one input: the user empties the target editor while a pull runs, quits before the answer, and the pull is refused. The draft stays in the file and comes back at the next start. See ver-2. |
| R-36 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client works with no file of the drafts"] | resolved | resolved in round 6 from fixed 1ad1b26e77750aaaaaaeadfabdb89b0d73f07b6e | 5 |  |  | the requirement 'The client works with no file of the drafts' is PARTIAL: The code holds for a file that does not open. No test proves `the client shows one warning` of the scenario `A file that is no file of the drafts`. There the failed read warns first, and the failed save of `one` must not warn again. a_file_that_does_not_open reads the alert only before that save, and the tests on the built binary only wait for a warning. If the failed read did not set the flag that the saves use, two warnings would show and no test would fail. Compare the id of the alert before and after the save in a_file_that_does_not_open. |
| R-37 | 5 | 6 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/drafts.rs",157] | resolved | resolved in round 6 from fixed 1ad1b26e77750aaaaaaeadfabdb89b0d73f07b6e | 5 |  | severity? should-fix 0.80 | A client with no data directory (no XDG_DATA_HOME and no HOME) shows no warning while it runs, although it saves no draft. ask_draft answers with no draft, save_draft only notes the id, and neither gives a notice. The person learns of it only from the line on stderr after the quit, when the text is lost. The requirement asks for one warning if the client cannot open the file, and the Not covered list of this design does not name this input. The archived design of the change editor-drafts excluded it, but this design does not repeat that. |
| R-38 | 5 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D4: The core says which text is not saved"],"gives the reason of the last answer that left a failed write, and none after an answer that left none."] | resolved | resolved in round 6 from fixed 1ad1b26e77750aaaaaaeadfabdb89b0d73f07b6e | 5 |  |  | D4 says that unsaved_draft gives none after an answer that left no failed write, and that save_last gives the text for a save that did not end. In the code, unsaved_draft itself also gives `the last save did not end` while any save or end still runs, with no failed write. D4 records the reason for a client with no file, but not this one, so a later client that asks during a normal save gets a reason that the design does not name. |
| R-39 | 7 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/draft_list.rs",382] | resolved | resolved in round 8 from fixed 19612d5d69f3ec6c429e079362081532a806592a | 7 |  | severity? should-fix 0.77 | While a row asks, the search row does not say how many drafts the other worlds have. The requirement asks for the count in each state of a list of one world. Input: the list shows alpha/aria, beta/bryn has one draft, and the user presses Ctrl+X. The search row then shows `any other key keeps the draft` and no `1 more in other worlds`. D6 of the design wants this text, so the spec and the design disagree, and the code follows the design. |
| R-40 | 7 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The list steps through the worlds"] | resolved | resolved in round 8 from fixed 19612d5d69f3ec6c429e079362081532a806592a | 7 |  |  | the requirement 'The list steps through the worlds' is PARTIAL: The order of the worlds, the search text, the default key and the other modals hold, and each scenario has a test. The sentence `While the list shows one world and other worlds have drafts, the search row SHALL say how many.` does not hold for one input: the list shows alpha/aria, beta/bryn has a draft, and the user presses Ctrl+X. The search row then shows `any other key keeps the draft` and no count. D6 of the design wants that, so the likely fix is one exception in the spec. See ver-1. |
| R-41 | 8 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/drafts.rs",246] | accepted | ticket: none; reason: The owner accepts this as a known limit: it needs an edit of the target editor during a refused pull, and it loses no text. The section Not covered of design.md names it. |  | operator override |  | An editor that becomes empty and gets a new text while its pull runs keeps its old draft id if the pull is refused. The editor holds the saved draft `one`, the pull of a draft in use runs, the user closes the list, sends or clears `one`, and types `x`. follow_drafts skips an editor with a pending pull, and nothing records that it was empty. After the refusal the next save writes `x` under the id of `one`, not as a new draft with a new id. The same gap at a quit before the refusal is worse: save_last_drafts sees the text `x`, drops the id of `one` and sends no End, so the sent or cleared `one` stays in the file beside `x`. The fix for an empty text at the quit does not reach a text typed after the clear. |
| R-42 | 8 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/update.rs",636] | fixed | fb6a075133f4c284683839761de3b4dcd4900b36 | 8 |  | severity? should-fix 0.76 | In the history search, a key that the modal context binds to an entry of another modal counts as not bound only if `[keys]` binds it to `history-search`. Each other such key still runs the entry, which does nothing. Input: `[keys.modal]` with `"x" = "draft-delete"`, Ctrl+R, then `x`. The key resolves to `draft-delete`, so `x` never reaches the search text. A key that is not bound types its character there. |
| R-43 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys move the selection"] | fixed | fb6a075133f4c284683839761de3b4dcd4900b36 | 8 |  |  | the requirement 'The keys move the selection' is PARTIAL: Each of the 11 scenarios holds and has a test that fails without its behavior. The sentence `A key that it binds to an entry that acts only in another modal, such as `search-range` or `draft-delete`, SHALL count as not bound.` does not hold for one input: `[keys.modal]` with `"x" = "draft-delete"`, and the user presses Ctrl+R and then `x`. The key runs `draft-delete`, which does nothing, and `x` does not go to the search text, as it does for a key that is not bound. The code applies the sentence only to a key that `[keys]` binds to `history-search`. Either the code has to follow the sentence, or the sentence has to name only that key. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-204744.764.yaml | c1d78d913f56e0efa1f6e6f39c2b13d4ac20c8cc | sha256:65bcdc3bf6924c8bbbfe248cf2f6b1e0ecfe832e5620dfa5760b8cf9ad6c4dee |
| .changes/unreleased/Fixed-20261229-204744.799.yaml | 4ea011586b908ce3110a23dfb8dd3e80fec8e4bc | sha256:457b0a2fe4fa9d4f2527fe5c936531d9b5b3258358c85782df760a528c1f8278 |
| crates/mu-cli/tests/drafts.rs | dcc072f3058c928cf41682d54a395e8dccf7871c | sha256:b8a3d50eb38a046db92fff104a9afbc731638f77d1a50fc53164d615663accbe |
| crates/mu-config/src/default-keys.toml | 5f376c25e1f18f5542b38a12efc8eecba289fe07 | sha256:92e22906929ea33fc2a37e8f8b839b8250bb6fb1d57b49e5240ad84487864ffb |
| crates/mu-config/src/entries.rs | 4adf9c0eac61ca9bd6ecb89052b79dd126f14f7d | sha256:7a8b13a3bbb135ca36c3326d8aaa461ec00d553ee784293ce6bdf4e0d1cf2bdc |
| crates/mu-config/src/theme.rs | 8000d286dbf7f6d39ff3f0c39cc69ebd16110c0c | sha256:7336bc222f96f6a12cf29b68bdcfc7f00cef97c6daf7b5ae5882081cbc707ad3 |
| crates/mu-drafts/src/lib.rs | 093d0e998c6bcc36663cc490a6073c4711946a91 | sha256:78a1855c0f41cc026e0cf96812ef4b4a799dbb2d638f67be9cd98b7d22b926a0 |
| crates/mu-drafts/tests/store.rs | 821af9ec7dd167351275cf8b403dcc40bf39278b | sha256:eb235106a69f144659f9ff8ebad66689222a73771a3c02f69020327616d9e0c4 |
| crates/mu-model/src/commands.rs | ee29a223449fee3ef57d53cba6917518f49317a9 | sha256:1d9ad924f522a2ef491a2d48f4a36af788c51ed96bdfe864a884b039b4f28f91 |
| crates/mu-model/src/core.rs | 0eb0a4d282f104497be5d39e833afcd34668d91c | sha256:8b248ab4a112ada1105ff543d9a31016d7b102e3a5320f1e260958f600518dff |
| crates/mu-model/src/drafts.rs | 3173f1e9738cd13555a16dccc0a0fceada1ed887 | sha256:d8deafb54fcef3bc92576af369e1fdabe0699804048bc04ba5569650f91d88fc |
| crates/mu-model/src/edge.rs | e9282d1718a29df7fcd30a3c40a6813f0c1f076b | sha256:d00ed6bace7a703471300db8c9a480b12ddae3e1931f1fbb04546769c746f5d0 |
| crates/mu-model/src/input.rs | cdf77b4d414d1f3b402cf9a200cca83289fe5ccb | sha256:f5e0c6651092d9b5e9b3f6c290f4fc120327fd1b7a16271ab1ff8f60d34f8c5b |
| crates/mu-model/src/key.rs | 3f4644e8640471fde4b5638875a5be1483e5291e | sha256:aaaccaf98fd07fb999ffb8b2cc6266fc8074b67c087f0880da5b3fd3cbe99b14 |
| crates/mu-model/src/lib.rs | 577b45a589e49c0cbe1ce53edad6afff1a3d249d | sha256:91090b8e8f949a19d95296c2ec0e99db0d90a984903e029c3d7eb30a13bca648 |
| crates/mu-model/src/state/drafts.rs | 7d502cf5418658eed4e8f252c18e3e857b87b2b2 | sha256:3cb88826fae04463f750314fb59424abb48e648b9b0d603fc837d2569e01d8ba |
| crates/mu-model/src/texts.rs | cf7c23b1fe19bc77c4e95d38721b406e92477cf0 | sha256:11840a575755798b45b01bb2dbfa9428d815dbfc1c9b1092fed13c87a33d126f |
| crates/mu-model/tests/commands.rs | db4b859c17a3f88766e640856a226f8363d09161 | sha256:baa0814ba272840d354f4a214bb6763cd067460381ea62194a0db592c330ef3a |
| crates/mu-model/tests/drafts.rs | 37b375c2e9cdf09932d034e37fa1ddc887d20167 | sha256:e77870975c7e5fc63fa03693d617e2dc0af57291b3f7d17114e72d46a9711086 |
| crates/mu-model/tests/texts.rs | c52d18dfd39d29b6523cc96a2670bfc0c3b3ffa1 | sha256:27136d8cf15a2f5aea1029471257d1ad6f1206034cf4d42caed005a6c19bfeba |
| crates/mu-tui/src/completion.rs | c69396b7dbfb79393a2f059345a4935cb1874c61 | sha256:cc093ff15e3ecc84ae4f5074690e99115a1143cf864fc16fd6b37754544bb6d4 |
| crates/mu-tui/src/dictionary.rs | c3bc113e6d0c5771cfc0186f8180d89ab43b8606 | sha256:b2f3cd80f6b77230c94a0ecd7b0f617f859ae106f8002a4e726f3ceed3da5a39 |
| crates/mu-tui/src/draft_list.rs | 8881be0c361ced0185d791f46b77dde8f3b18e99 | sha256:44dd7812f39023503e96bd1df312a38ae56420e436cd920dd992dab996d78546 |
| crates/mu-tui/src/drafts.rs | b3c9635730e9081861f61955c4654df16f7a4910 | sha256:8040c8ae0dcdfe7ddcb6af6510c68c24e7bb81f6b783d8ef68bcf88b41baa795 |
| crates/mu-tui/src/entry_view.rs | 256f60367631cbd8f660872609abf966a9a8077e | sha256:c9e6f9b072afc4ca1c12e6619c25877b980cb4395a7c4b02296268bb4325b4c5 |
| crates/mu-tui/src/history_search.rs | 903366b7d65d475e980f75e0db9333535c7c572c | sha256:23eb64a5cea1cabf3e14c94f02694d087cc67f34380748a5295615869f68c37c |
| crates/mu-tui/src/lib.rs | 69a9f3e4affeeeecb7c56f73cbe3fc28bbe3c2a5 | sha256:3ae2482fb127f839deb3814e0ac69a000416ae381e6518fd8eb6d715aaeeb52e |
| crates/mu-tui/src/modal.rs | af12b1b65a86f7e3e147b3d305a1ceb03c536495 | sha256:fd0968a2cddd7c52b8f1d1b4c177e2e16abcb92c8ecabe879fa787982197d641 |
| crates/mu-tui/src/model.rs | fc7c8a427809978fe0994c14f7b92963009f936b | sha256:8e97cbee6711e3b02712d9060694918f65df61419e4868491c9c98b36ec2daab |
| crates/mu-tui/src/registry.rs | b2546b05f10793aad4148de1bab538f054cd73d3 | sha256:cd0d344b07259da585c07dd2532a8ed9ec7a22422e319bb35b2ceaf5b4bc5d33 |
| crates/mu-tui/src/run.rs | e7327ac3eb969e9aba53468c71aba75f9d0ff38a | sha256:584c3c5c02b6b59506866006048915deac21a9ac3a1059ff9080da42aefa9d7d |
| crates/mu-tui/src/text_row.rs | 0e38cefc9080e7291ee960aed84c1021a0ff1bc3 | sha256:1e2734ffe8966af86e268e00859674273166ca5fbc681be3bccba2f9b7321f86 |
| crates/mu-tui/src/update.rs | f2634848515131415881cfd78bb9ced403c92168 | sha256:4785e2f28dabd0477f00445b3df11b7f4ce9ce6217d6f4d33bb4a226345e9ea0 |
| crates/mu-tui/src/view.rs | 9a69e1238729a41ad74d6814a3dedc9ab1eccd00 | sha256:9eefe04c8fb93e04934c0d775df5d52f440a518e6419d2a7c08d1ecf6bb413fc |
| crates/mu-tui/tests/draft_list.rs | 62f830f52e03f3e87bcf9a6feeeef0bc3b97d5d2 | sha256:22d4efb2c0fa6c90b983ca3a376a2eed87a061f645b8358722a55c32d4ab61c8 |
| crates/mu-tui/tests/drafts.rs | 6b0b165bdce31764e2445e83a5889dce4cf606fd | sha256:48fc4903d7bab90d3e9f0d947032b09f3dd57db25101f9d0526d7747c5f1ecda |
| crates/mu-tui/tests/history_search.rs | bb9ebd985b1711dc4f5fddd2d6841e13bb21b712 | sha256:edcb4c8c8275809b717a5fd70795e50191abdb54a0c40443f6836fb83d360e1a |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 85fd3a1d3621416dcdfe28d43d2aa5c09909d15f | sha256:6cf9f5c52e316075f817bc84db50ba14facd25fa0498b1f36b4b8fc40f8683d8 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 90eb04372c666477ccbd271f67934cae512d21cb | sha256:006f4c6ac48ddaed18f75b5bae532b2150f20271658335460e877fccd3d8b7f0 |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_a_question.snap | e90c40c30c90bca31b2d2cd5d513fb4323bed959 | sha256:fcf70da1609bc9360506fa017ca1417189de78838bf636efed43538c6628e51b |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_an_empty_draft_list.snap | 30122d7fb62f83df65624fa82dc203ae2082a43c | sha256:766bfccaeb707890db110096a354183a1e47710118ea3781d7091a318f56162b |
| crates/mu-tui/tests/snapshots/draft_list__the_look_of_the_draft_list.snap | 407404c654b2a6a2c6d7ee9d5c403d6dd0855c29 | sha256:4d61ef260f2ea89dc7d5b6f1a3d1e50367524b378fe4094c5e69250663f7cb21 |
| crates/mu-tui/tests/support/client.rs | 4cb24231367dd7e38495a1e14a87acfc30570487 | sha256:c3aaf2bca75f0bf2586542aaf20e8749c20949910272c5643e71c325b257cf9c |
| crates/mu-tui/tests/support/mod.rs | dcc0fc88fa3dd9972cc3f47226d507548c31038b | sha256:19fe510cf021e3c96bf7f9bd2a030954cd5bae68a67fc05e2ccef98e66755648 |
| crates/mu-tui/tests/support/rows.rs | 247e6452f3b865b0611829a958f4e703e12835fd | sha256:323c8fdd1dc10cc8672ec3ac166240e1113b31dd568943188eed1afb64490c81 |
| docs/src/content/docs/architecture/terminal-client.mdx | 55de3f94f596b26560aa4d2970032a76eb24070f | sha256:995290fd1db0f885e152325ff2d205e05f271bbdbcf8c9e99fe26fb8f1c4689b |
| docs/src/content/docs/contributing/stored-data.md | e93205a5f5676cb04f6d95d27c40691d5f5e537e | sha256:6d2c51972fc45ca0d0172e84dd1a22943cda3471c393a28136f3cbf2cf3e0ece |
| docs/src/content/docs/contributing/tui-style.md | 56480fb7c8d19263f4a0c923351cbe6ecdeb8541 | sha256:d268656f156a4a08fd5cefdcec2f81b94d862c14795dafe29583eca55ac23945 |
| docs/src/content/docs/decisions/command-names.md | 8c432d275fd01832c28a3be198f8e7175ac177c6 | sha256:436b299d35790b8e98ab5a0bfba31da123a32cf292b4d857f4ea24800cf0632f |
| docs/src/content/docs/glossary.md | 1c766a4ceca4c74ec6d66707aa18e4b0a4c12454 | sha256:0d3ea11078e129271a21db551ed1ac66d286a74bf8832c222ab89b533f2d62ed |
| docs/src/content/docs/guides/client.md | 0c9655128252330445655d0e34c1d1fefec83343 | sha256:31abde1ab385a1f4de929e023b7740b3eddd52bfe5812d1c2fe95947837ca25d |
| docs/src/content/docs/guides/commands.md | e3d41a93e3c9d5fdb73b5994f3fa1a5ac3da5691 | sha256:5a8f9edb29b02d71df4c62bf652ed221b9624960ab49aafad50cf762547878d7 |
| openspec/changes/draft-list/.openspec.yaml | 3b514ee775e7a232564a9e7d3c6ce24b84911e6a |  |
| openspec/changes/draft-list/clarify.md | 60c2f49cc5744c7544db26fa59f25c907f0921c6 |  |
| openspec/changes/draft-list/design.md | 216b7e727471e0a9214ec8ffc0ed37843f5d4e89 |  |
| openspec/changes/draft-list/explore.md | 9ff09bd07a0f04a39aa9ee987d56eed2568ae9df |  |
| openspec/changes/draft-list/proposal.md | fde2ed6f29e12a722409ba623a8889096da6b430 |  |
| openspec/changes/draft-list/specs/client-model/spec.md | 10799728331fca451e9b6f3fa9d43de81c082385 |  |
| openspec/changes/draft-list/specs/client-overlay/spec.md | 308e068c2d8460b04280b044c61b9fc18c5c90f3 |  |
| openspec/changes/draft-list/specs/draft-list/spec.md | e91bd32bb72df65812187d94fd613d266299034e |  |
| openspec/changes/draft-list/specs/editor-drafts/spec.md | 3957063d0051576f29e9142e5fb80af7edb3f099 |  |
| openspec/changes/draft-list/specs/history-search/spec.md | 93ba004a937836ecd68b3a0688e36ed6dd4ccd4c |  |
| openspec/changes/draft-list/tasks.md | sha256:bca8790d394a73cef8059d3307585e23d63b9b9843c20d2f25b1a07a04039e64 |  |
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
