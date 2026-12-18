---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-18T19:10:43+00:00
head: 55d281d0507f9117fce8f791b7311a975b213e6b
round: 3
next_id: 35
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
| R-20 | verify | blocker | in-change | The one waiting slot holds one target, so a request of one state replaces the waiting request of the other. With search `d` out, search `dr` waiting, and then Enter on a row (around), `ask` sets waits to Around. The answer of `d` is dropped, the core sends the around call, and the search `dr` is never sent: the search keeps the rows from before `d` under the text `dr` and says it does not read. The reverse (around out, around again, then a search) loses the second around the same way. The search view reaches the first case: Enter calls `around` while the rows of the earlier search still show. | crates/mu-model/src/state/search.rs:290 — "self.waits = Some(target);" | Let the slot hold a waiting request for each state (for example one flag per Target, or an ordered set of at most two), so a request of one state never displaces the waiting request of the other. When a call ends, send the waiting requests in turn. Add a test to crates/mu-model/tests/search.rs: search `d`, search `dr`, around, answer of `d`; the server gets the around call and, after its answers, the call for `dr`. |  | scope? beyond-scope 0.63; severity? should-fix 0.68 | unmet-requirement |
| R-21 | verify | blocker | in-change | When the first (older) call of the lines around a line ends while a search waits, `answered` sends the waiting search and drops the continuation of the around step, so the call with `after` equal to the event is never made and the lines around a line say they do not read. Input: around the event 50 of alpha/aria, then a search before the first answer, then the answer with the events 50 and 49. | crates/mu-model/src/state/search.rs:216 — "match self.waits.take() {" | When the around step goes on and a search waits, keep the around continuation queued and send it after the search (or before it), instead of dropping it. Add a test to crates/mu-model/tests/search.rs: around 50, search, answer with 50 and 49; the server later gets the call with `after` equal to 50. |  | severity? should-fix 0.70 | unmet-requirement |
| R-22 | verify | blocker | in-change | The move checkpoints the -wal file of the old journal into it before it compares the copy. So when a crashed server left frames in j.db-wal and a foreign j.db.format-<n> exists, the server exits 1 with j.db changed and its -wal file removed, though the requirement says it changes neither file. The order dates from the format 1 move, and this change extends it to every file of the format 2, the format that users run today. | specs/journal-migration/spec.md > Requirement: A migration never replaces a copy — "The server SHALL change neither file." | Decide the copy in migrate() before the checkpoint at line 277, while SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE is still set. If the copy exists and the -wal file holds frames or the bytes differ, return OpenError::Copy without a checkpoint. Add a test of a format 2 file whose -wal holds a frame, beside a j.db.format-2 that holds keep. It asserts exit 1 and unchanged bytes of j.db and j.db-wal. |  |  | wrong-behaviour |
| R-23 | verify | blocker | in-change | The core drops the rows of the search before at the first answer of a new search text, also when that answer holds no line and the read goes on. So the list shows `searching` before any line of the new text came. Input: a journal of 30,000 lines of alpha/aria where `a drake` is the newest line and `a dragon` the oldest; the list shows both for `dra`; the user types `g`. The first call examines 20,000 rows, gives no event and a `next`, and the list loses both rows until the second call gives `a dragon`. | specs/search-view/spec.md > Requirement: Typed text searches while the user types — "The list SHALL keep its rows until the first lines for the new text come." | In `Search::take`, keep the lines of the search before while an answer of the new text holds no event and gives a `next`: clear them at the first answer that holds an event or that reached the end. Let `SearchView::set_lines` treat that answer as the first one, so the last row is selected. Add a test to crates/mu-tui/tests/search_view.rs whose fake server stops at a step with no line, and asserts that the rows stay until the line comes. |  | severity? should-fix 0.75 | unmet-requirement |
| R-24 | verify | blocker | in-change | A move to the oldest loaded line of the lines around a line loads nothing while the first newer side still reads. The view asks once, around_more drops the ask because a read of Around runs, and the newer answer ends the step with no older call, so the selection sits on the oldest line with older lines in the journal. | specs/search-view/spec.md > Requirement: The view reads older and newer lines from the journal — "WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of th" | Let around_more queue the side when a read of Around runs (push (toward, STEP) to the back of sides), or let the view ask again after set_around when the oldest line is selected, older is true and no read runs. Add a test that opens the lines around t250 of 300, answers the older side only, presses Home, then answers the newer side, and asserts a call Before(151). |  |  | unmet-requirement |
| R-25 | verify | blocker | in-change | the_pane_stays gives the pane three lines on a 24-row screen, so the pane cannot scroll: a scroll or a jump to the chosen line keeps the anchor at the bottom and the same rows. A wrong Enter that scrolls the pane passes the test. | crates/mu-tui/tests/search_view.rs:850 — "for text in ["one", "two", "three"] {" | Give the pane more lines than its rows (for example 60, with the newest at the bottom) and open the lines around an old line that the pane does not show, so a scroll of the pane changes block_rows. |  |  | false-test |
| R-27 | verify | blocker | in-change | the requirement 'The newest search wins' is PARTIAL: The sentence 'WHEN that call ends, the core SHALL drop its answer, and it SHALL call the server for the newest search only' fails on: search `d` (out), search `dr` (waits), around on a row, then the answer of `d`. The core drops the answer and sends only the around call; `dr` is never called (ver-1). | review > requirement — "The newest search wins" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'The core reads the lines around a line' is PARTIAL: The sentence 'the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it' fails on: around the event 50, a search before the first answer, then the answer. The core sends the search and never the call with after equal to 50 (ver-2). A second around that waits is also lost when a search request replaces it in the slot (ver-1). | review > requirement — "The core reads the lines around a line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A migration never replaces a copy' is PARTIAL: The sentence 'The server SHALL change neither file.' fails for a format 2 j.db whose j.db-wal holds frames that a crashed server left, beside a j.db.format-2 that holds keep. migrate() runs PRAGMA wal_checkpoint(TRUNCATE) at line 278 and closes the old file at line 286. Only then does it compare the copy, at lines 291 to 298, so the exit 1 comes after the WAL frames have gone into j.db and the -wal file has been removed. Each scenario and its test hold, because the fixtures have no WAL. | review > requirement — "A migration never replaces a copy" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'The entry search opens the search view' is PARTIAL: The code holds for each scenario. The scenario `Another key opens the view` has no test that fails without its behavior: its GIVEN is a [keys] table in clients/global.toml, which check_keys of mu-config must accept for `search`. The test applies a config reply with bind_keys and skips that check, so `modal("search")` in ENTRY_NAMES breaks the scenario with every test green. Add a test that check_keys accepts `"alt+s" = "search"` in the panes. | review > requirement — "The entry search opens the search view" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'Typed text searches while the user types' is PARTIAL: The sentence says: The list SHALL keep its rows until the first lines for the new text come. Input: rows `a dragon` and `a drake` for `dra` in a journal of 30,000 lines where `a dragon` is the oldest; the user types `g`. The first call stops at its step of 20,000 rows with no line and a `next`, and Search::take clears the lines, so the list shows `searching` before the first line of `drag` comes (ver-1). Both scenarios hold and are tested. | review > requirement — "Typed text searches while the user types" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-32 | verify | blocker | in-change | the requirement 'Enter shows a line among the lines around it' is PARTIAL: The code holds: modal_run opens the lines around with kinds All and touches no pane. The scenario The pane stays has no test that fails when Enter scrolls the pane: the pane of the_pane_stays holds three lines and cannot scroll (ver-2). | review > requirement — "Enter shows a line among the lines around it" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-33 | verify | blocker | in-change | the requirement 'The view reads older and newer lines from the journal' is PARTIAL: The sentence says: WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them. Input: the lines around t250 of t1..t300; the older side answers, Home selects t151 while the newer side still reads; around_more drops the ask and the newer answer ends the step, so no older lines load (ver-1). The scenarios Older lines and Newer lines than the search are tested. | review > requirement — "The view reads older and newer lines from the journal" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-34 | verify | blocker | in-change | the requirement 'The kinds and the scope have modal entries' is PARTIAL: The code holds: both entries are in the group Modal and are modal in ENTRY_NAMES. The scenario Another key for the kinds starts from clients/global.toml, but another_key_for_the_kinds gives the client the binding through bind_keys, past the context check of crates/mu-config/src/layer.rs:427; with search-kinds as plain in ENTRY_NAMES the file is refused and every test still passes. Add a test that loads [keys.modal] with "f2" = "search-kinds" through mu-config (or a mu-cli client test with the file). | review > requirement — "The kinds and the scope have modal entries" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 7c8f402a9a913c8b4ef1f6bc907baf732d39eb31 | 2ca399ad328ff2cf4bf5664dc68b7b9ff684bc38db88499000bb693048092c2e | 12510e2cd763 | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 69e48faba75b7137b91e1fa00014406c46ff69c7 | bcf1d4a67853dbeabee4753229f16c2e8206c46357ed634f177a6a39f01f029c | 9dbf38d00e95 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 55d281d0507f9117fce8f791b7311a975b213e6b | 32386d4cc01904f1934061b3e4df88b4f2f64e570b71d69ec13706cc9d948bb4 | 088fa1bb39ec | changes-requested | 14 | 0 | 0 | 19 |  |

## Judge

judge: 12 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The core searches the journal for a client | MET | crates/mu-model/src/state/search.rs:98 — "self.search = Some(Search {"; crates/mu-model/src/state/search.rs:371 — "(limit > 0).then(\|\| Effect::SearchLines {"; crates/mu-model/tests/search.rs:159 — "vec![call("dragon", SearchFrom::Newest, 100)],"; crates/mu-model/tests/search.rs:192 — "(vec!["a dragon".to_owned()], Vec::new())" |  | 3 |
| A page gives the lines of a search | MET | crates/mu-model/src/state/search.rs:470 — "let text = line_break.map_or_else(\|\| text.to_string(), \|it\| text.replace(it, "\\n"));"; crates/mu-model/src/state/search.rs:476 — "let places = query.and_then(\|query\| query.find(&text));"; crates/mu-model/tests/search.rs:212 — "matched: vec![2, 3, 4, 5, 6, 7],"; crates/mu-model/tests/search.rs:257 — "("Aria waves.\\nShe sits down.", vec![16, 17, 18, 19])" |  | 3 |
| The newest search wins | PARTIAL | crates/mu-model/src/state/search.rs:290 — "self.waits = Some(target);"; crates/mu-model/tests/search.rs:300 — "vec![call("d", SearchFrom::Newest, 100)]," | The sentence 'WHEN that call ends, the core SHALL drop its answer, and it SHALL call the server for the newest search only' fails on: search `d` (out), search `dr` (waits), around on a row, then the answer of `d`. The core drops the answer and sends only the around call; `dr` is never called (ver-1). | 3 |
| A search reads on to 100 lines | MET | crates/mu-model/src/state/search.rs:370 — "let limit = (STEP - self.step.min(STEP)).min(LINES_MAX - held.min(LINES_MAX));"; crates/mu-model/tests/search.rs:341 — "assert_eq!(calls(&rig), [call("", SearchFrom::Before(7), 70)]);"; crates/mu-model/tests/search.rs:332 — "assert_eq!(rig.changed(), [parts(&[StatePart::Search])]);" |  | 3 |
| A client asks for more lines of a search | MET | crates/mu-model/src/state/search.rs:356 — "let more = !self.answered \|\| (self.next.is_some() && self.lines.len() < LINES_MAX);"; crates/mu-model/tests/search.rs:377 — "(950, vec![call("", SearchFrom::Before(40), 50)])"; crates/mu-model/tests/search.rs:388 — "(1000, true, Vec::new())" |  | 3 |
| The core reads the lines around a line | PARTIAL | crates/mu-model/src/state/search.rs:217 — "Some(waits) => self.send(waits),"; crates/mu-model/tests/search.rs:464 — "vec![call("", SearchFrom::After(50), 100)]" | The sentence 'the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it' fails on: around the event 50, a search before the first answer, then the answer. The core sends the search and never the call with after equal to 50 (ver-2). A second around that waits is also lost when a search request replaces it in the slot (ver-1). | 3 |
| A page gives the lines around a line | MET | crates/mu-model/src/state/search.rs:430 — ".map(\|event\| line(event, None, line_breaks));"; crates/mu-model/tests/search.rs:485 — "assert_eq!((around_seqs(&rig), matched), (vec![49, 50, 51], false));" |  | 3 |
| A client asks for older or newer lines | MET | crates/mu-model/src/state/search.rs:436 — "self.lines.truncate(LINES_MAX);"; crates/mu-model/src/state/search.rs:446 — "self.lines.drain(..over);"; crates/mu-model/tests/search.rs:510 — "assert_eq!(calls(&rig), [call("", SearchFrom::After(50), 100)]);"; crates/mu-model/tests/search.rs:542 — "(1801..=2800).collect::<Vec<_>>()" |  | 3 |
| A new journal ends a search | MET | crates/mu-model/src/state/search.rs:227 — "if held.is_some_and(\|held\| held != id) {"; crates/mu-model/src/state/search.rs:200 — "if held.is_some_and(\|held\| held != answer.journal_id) {"; crates/mu-model/src/server.rs:315 — ".keep_worlds(\|id\| session.shown().any(\|(_, world)\| world.id() == id));"; crates/mu-model/tests/search.rs:576 — "names(&rig.changed(), StatePart::Search),"; crates/mu-model/tests/search.rs:609 — "assert_eq!((snapshot.search, snapshot.search_failed), (None, false));"; crates/mu-model/tests/search.rs:633 — "assert_eq!((snapshot.search, snapshot.around), (None, None));" |  | 3 |
| A failed call of a search gives its reason | MET | crates/mu-model/src/state/search.rs:188 — "self.waits = None;"; crates/mu-model/src/state/search.rs:250 — "self.failure.take()"; crates/mu-model/tests/search.rs:410 — "[Some("the server is gone".to_owned()), None],"; crates/mu-model/tests/search.rs:706 — "(Some("down"), 50, false, Vec::new())" |  | 3 |
| A snapshot says what a search holds | MET | crates/mu-model/src/state.rs:338 — "search: self.searches.search_info(),"; crates/mu-model/src/edge.rs:276 — "pub lines: u32,"; crates/mu-model/tests/search.rs:651 — "(Some(3), None)" |  | 3 |
| Each other change names its parts | MET | crates/mu-model/src/state.rs:632 — "StatePart::Search => a.search != b.search \|\| a.search_failed != b.search_failed,"; crates/mu-model/src/state.rs:247 — "StatePart::Search,"; crates/mu-model/tests/changes.rs:204 — "assert_eq!(rig.changed(), [parts(&[StatePart::Search])]);"; crates/mu-model/tests/changes.rs:167 — "[parts(&[StatePart::Worlds, StatePart::Focus])]"; crates/mu-model/tests/pictures.rs:289 — "assert_eq!(rig.changed(), [parts(&[StatePart::Pictures])]);" |  | 3 |
| Completion offers names and then values | MET | crates/mu-model/src/matches.rs:72 — "rank_words(word.text, &refs)"; crates/mu-model/src/rank.rs:19 — "let Some(places) = query.find(text) else {"; crates/mu-tui/tests/app.rs:6465 — "fn no_loose_match_of_a_name() {"; crates/mu-tui/tests/app.rs:6893 — "assert_eq!(app.input(), "/focus ");"; crates/mu-cli/tests/client.rs:4597 — "client.send(b"/disconnect be\\t\\r");" |  | 3 |
| The ghost text shows the best match | MET | crates/mu-tui/src/completion.rs:46 — ".map_or_else(\|\| format!(" \\u{2192} {text}"), str::to_owned);"; crates/mu-tui/src/completion.rs:172 — "matches_at_end(model, GHOST_WORD).is_some_and(\|found\| !found.found.is_empty())"; crates/mu-tui/tests/app.rs:6195 — "assert_eq!(editor_row(&mut app), "/isconn \\u{2192} disconnect");"; crates/mu-tui/tests/app.rs:6187 — "("/disconnect", vec![ghost_fg(); 6], 5, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:6202 — "assert_eq!(editor_row(&mut app), "/focus beta/bryn");" |  | 3 |
| Complete accepts the best match | MET | crates/mu-tui/src/completion.rs:208 — "held.or_else(\|\| matches(model, &text, cursor).map(\|found\| (found, 0)))"; crates/mu-model/src/matches.rs:85 — "let after = if spaced && takes { " " } else { "" };"; crates/mu-tui/tests/app.rs:5983 — "assert_eq!(app.input(), "/disconnect ");"; crates/mu-tui/tests/app.rs:6040 — "assert_eq!(undone, ["/isconn", "/disc"]);"; crates/mu-tui/tests/app.rs:6007 — "assert_eq!(app.input(), "/zzz");" |  | 3 |
| A name that is nearer to the filter ranks first | MET | crates/mu-model/src/rank.rs:23 — "let part = if text == query.text() {"; crates/mu-model/src/rank.rs:30 — "found.push((place, (part, Reverse(places.score)), places.marked));"; crates/mu-model/src/rank.rs:32 — "found.sort_by_key(\|(_, rank, _)\| *rank);"; crates/mu-config/src/matching.rs:153 — "Some(c) if c.is_alphanumeric() => 0,"; crates/mu-tui/src/entry_view.rs:597 — "add_tier(&mut ranked, rank_words(filter, &texts));"; crates/mu-tui/tests/app.rs:5906 — "assert!(connect < disconnect, "{connect} {disconnect}");"; crates/mu-tui/tests/app.rs:5916 — "row.starts_with("focus ") && next > modal_area(&app, &buffer).y + 2," |  | 3 |
| The filter ranks the entries that match | MET | crates/mu-tui/src/entry_view.rs:516 — "let ranked = rank_entries(&self.filter, &ids);"; crates/mu-tui/src/entry_view.rs:518 — "vec![Row::NoMatch]"; crates/mu-tui/src/entry_view.rs:629 — "format!("{} {}", entry.name, entry.description)"; crates/mu-config/src/matching.rs:35 — "let reads_case = text.chars().any(char::is_uppercase);"; crates/mu-config/src/matching.rs:74 — "if !self.words().all(\|word\| text.contains(word)) {"; crates/mu-tui/tests/update.rs:3395 — "first_entry(&model).starts_with("disconnect") && !rows.iter().any(\|row\| row.contains("──")),"; crates/mu-tui/tests/update.rs:3411 — "upper == ["no match"] && first_entry(&model).starts_with("undo "),"; crates/mu-tui/tests/app.rs:5890 — "assert!(row.starts_with("focus-next "), "{row}");"; crates/mu-tui/tests/app.rs:5897 — "assert_eq!(first_palette_row(&app, &buffer).trim_end(), "no match");" |  | 3 |
| The check of a restart reads the journal file | MET | crates/mu-cli/src/server.rs:410 — "Some(path) if args.check => check_journal(&path)?,"; crates/mu-cli/src/journal.rs:180 — "FileJournal::check_header(path).map_err(\|error\| error.to_string())"; crates/mu-core/src/journal/migrate.rs:177 — "Some(found) if found > FORMAT => State::TooNew {"; crates/mu-core/src/journal/file.rs:36 — "pub const FORMAT: i64 = 3;"; crates/mu-core/src/journal/file.rs:774 — "State::Missing \| State::Current \| State::Pending { .. } => Ok(()),"; crates/mu-cli/tests/journal.rs:1188 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/journal.rs:1210 — "text.contains(&path.display().to_string()) && text.contains("format 4"),"; crates/mu-cli/tests/journal.rs:1227 — "assert!(!mu.exists());" |  | 3 |
| The best match is at the bottom | MET | crates/mu-model/src/rank.rs:19 — "let Some(places) = query.find(text) else {"; crates/mu-model/src/rank.rs:30 — "found.push((place, (part, Reverse(places.score)), places.marked));"; crates/mu-tui/src/history_search.rs:210 — "self.rows = rank_words(&self.filter, &texts)"; crates/mu-tui/src/history_search.rs:224 — "/// Each different text of `history` at its newest place, the newest first."; crates/mu-config/src/matching.rs:147 — "fn start_score(text: &[&str], place: usize) -> u32 {"; crates/mu-tui/tests/history_search.rs:296 — "assert_eq!(found(&texts, "wave"), ["wave ann", "wave bob"]);"; crates/mu-tui/tests/history_search.rs:302 — "assert_eq!(found(&["look", "look bob"], "look"), ["look bob", "look"]);"; crates/mu-tui/tests/history_search.rs:136 — "assert_eq!(ranked("bob", &texts), ["say bob", "a-bob", "kabob"]);"; crates/mu-tui/tests/history_search.rs:145 — "assert_eq!(list_rows(&app, &buffer), ["no match"]);" |  | 3 |
| The match covers the whole text | MET | crates/mu-config/src/matching.rs:77 — "let graphemes: Vec<&str> = text.graphemes(true).collect();"; crates/mu-config/src/matching.rs:106 — "self.text.split_whitespace()"; crates/mu-model/src/rank.rs:16 — "let query = Query::new(filter);"; crates/mu-tui/tests/history_search.rs:329 — "assert_eq!(found(&[pose, "look"], "waves sits"), [pose]);"; crates/mu-tui/tests/history_search.rs:342 — "assert_eq!(found(&texts, "lantern"), [plain.as_str(), &accent]);"; crates/mu-tui/tests/history_search.rs:109 — "assert_eq!(ranked(" ", &texts), texts);"; crates/mu-tui/tests/history_search.rs:1368 — "assert_eq!(list_rows(&app, &buffer), [format!("{}…", "w".repeat(75))]);" |  | 3 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:36 — "pub const FORMAT: i64 = 3;"; crates/mu-core/src/journal/migrate.rs:103 — "M::up_with_hook(FORMAT_3, fill_index),"; crates/mu-core/src/journal/migrate.rs:308 — "if (after.id, after.first, after.last) != (before.id, before.first, before.last) {"; crates/mu-cli/tests/journal_migration.rs:339 — "held_by(&server, &old).await;"; crates/mu-cli/tests/journal_migration.rs:365 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 0));" |  | 3 |
| A migration keeps a copy of the old file | MET | crates/mu-core/src/journal/migrate.rs:95 — "format!(".format-{from}")"; crates/mu-core/src/journal/migrate.rs:326 — ".mode(0o600)"; crates/mu-core/src/journal/migrate.rs:332 — "fs::rename(part, copy).map_err(io(copy))?;"; crates/mu-cli/tests/journal_migration.rs:421 — "assert_eq!("; crates/mu-cli/tests/journal_migration.rs:409 — "assert_eq!(computed, row.hash, "event {}", row.seq);"; crates/mu-cli/tests/journal_migration.rs:442 — "assert_eq!(fs::read(&copy).unwrap(), before);" |  | 3 |
| A migration never replaces a copy | PARTIAL | crates/mu-core/src/journal/migrate.rs:278 — ".query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], \|row\| row.get(0))"; crates/mu-core/src/journal/migrate.rs:294 — "return Err(OpenError::Copy {"; crates/mu-cli/tests/journal_migration.rs:463 — "assert!(text.contains(&copy.display().to_string()), "{text}");"; crates/mu-cli/tests/journal_migration.rs:475 — "assert_eq!(fs::read_to_string(&older).unwrap(), "keep");" | The sentence 'The server SHALL change neither file.' fails for a format 2 j.db whose j.db-wal holds frames that a crashed server left, beside a j.db.format-2 that holds keep. migrate() runs PRAGMA wal_checkpoint(TRUNCATE) at line 278 and closes the old file at line 286. Only then does it compare the copy, at lines 291 to 298, so the exit 1 comes after the WAL frames have gone into j.db and the -wal file has been removed. Each scenario and its test hold, because the fixtures have no WAL. | 3 |
| The server reports a migration | MET | crates/mu-core/src/journal/migrate.rs:232 — ""the journal {} moved from format {from} to format {to}, and the copy of the old file is {}","; crates/mu-cli/tests/journal_migration.rs:631 — "assert_eq!(lines.len(), 1, "{lines:?}");"; crates/mu-cli/tests/journal_migration.rs:655 — "assert_eq!(lines, Vec::<String>::new());" |  | 3 |
| A journal file of a later format stops the start | MET | crates/mu-core/src/journal/migrate.rs:177 — "Some(found) if found > FORMAT => State::TooNew {"; crates/mu-core/src/journal/file.rs:102 — "#[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]"; crates/mu-core/src/journal/file.rs:877 — "conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)"; crates/mu-cli/tests/journal_migration.rs:671 — "let text = refused(on(&dir, &path), &path).await;"; crates/mu-cli/tests/journal_migration.rs:674 — "&& text.contains("format 4")" |  | 3 |
| SearchLines gives the lines that match | MET | crates/mu-server/src/service.rs:1559 — "convert::event(event, &found, image_urls)"; crates/mu-server/src/service.rs:1563 — "journal_id: journal_id.to_string(),"; crates/mu-core/src/journal.rs:157 — "&& self.query.find(&plain(&event.text)).is_some()"; crates/mu-cli/tests/search.rs:207 — "assert_eq!(reply.events, [streamed]);"; crates/mu-cli/tests/search.rs:221 — "assert_eq!(texts(&reply), ["a \\x1b[31mred\\x1b[0m dragon"]);"; crates/mu-cli/tests/search.rs:228 — "assert_eq!(reply.journal_id, journal_id(&session.server).await);"; crates/mu-core/src/journal/contract.rs:799 — "assert_eq!(journal.read(Seq(1), 10).unwrap(), before);" |  | 3 |
| The match reads the text as the screen shows it | MET | crates/mu-config/src/ansi.rs:72 — "pub fn plain(line: &str) -> Cow<'_, str> {"; crates/mu-core/src/journal/file.rs:387 — ".execute(params![sql_seq(event.seq), fold(&plain(&event.text))])?;"; crates/mu-cli/tests/search.rs:244 — "assert_eq!(texts(&reply), ["a dra\\x1b[31mgon"]);"; crates/mu-cli/tests/search.rs:257 — "let reply = search(&session.server, lines_of(ARIA, "31m")).await;"; crates/mu-core/src/journal/contract.rs:896 — "assert_eq!(found_among(make, &["\\u{1b}[31ma dragon"], "31m"), [""; 0]);" |  | 3 |
| A line is a line of the game or a sent line | MET | crates/mu-core/src/journal.rs:113 — "(EventKind::Line, Source::Game) => self.game,"; crates/mu-server/src/service.rs:768 — "Some(proto::LineKind::LINE_KIND_UNSPECIFIED) \| None => {"; crates/mu-server/src/service.rs:776 — "if request.kinds.is_empty() {"; crates/mu-cli/tests/search.rs:285 — "assert_eq!(texts(&reply), ["wave bob", "Bob waves."]);"; crates/mu-cli/tests/search.rs:303 — "kinds: vec![7.into()],"; crates/mu-cli/tests/search.rs:355 — "assert_eq!(texts(&reply), ["two", "one"]);"; crates/mu-cli/tests/search.rs:378 — "[(EventKind::EVENT_KIND_LINE, "Welcome, aria.")]" |  | 3 |
| A search reads one world or each world | MET | crates/mu-server/src/service.rs:739 — "portal"; crates/mu-server/src/service.rs:741 — ".map_err(\|error\| convert::status(&error))?;"; crates/mu-core/src/journal.rs:155 — ".is_none_or(\|world\| *world == event.world)"; crates/mu-cli/tests/search.rs:396 — "assert_eq!(texts(&reply), ["a dragon"]);"; crates/mu-cli/tests/search.rs:408 — "assert_eq!(lines, [("two dragons", BRYN), ("a dragon", ARIA)]);"; crates/mu-cli/tests/search.rs:415 — "assert_eq!(refusal, Refusal::NotFound);" |  | 3 |
| A request names where the read starts | MET | crates/mu-core/src/journal/file.rs:420 — "SearchStart::After(seq) => (seq, ">", "ASC"),"; crates/mu-core/src/journal.rs:610 — "run.walk(inner.events.range(below(seq.0.saturating_add(1))..))"; crates/mu-cli/tests/search.rs:429 — "(vec!["dragon 3", "dragon 2", "dragon 1"], 0)"; crates/mu-cli/tests/search.rs:443 — "assert_eq!(texts(&reply), ["three", "four"]);"; crates/mu-core/src/journal/contract.rs:885 — "assert_eq!(lines(SearchStart::Before(Seq(3))), ["two", "one"]);" |  | 3 |
| The lines come in pages | MET | crates/mu-server/src/service.rs:752 — "Ok(limit) if limit <= SEARCH_LIMIT_MOST => limit,"; crates/mu-core/src/journal.rs:240 — "self.page.next = if ran_out { None } else { self.last };"; crates/mu-cli/tests/search.rs:483 — "assert_eq!(first.next, first.events.last().unwrap().seq);"; crates/mu-cli/tests/search.rs:513 — "assert_eq!(texts(&reply), dragons_down(250, 51));"; crates/mu-cli/tests/search.rs:528 — "assert_eq!((texts(&second), second.next), (vec![], 0));"; crates/mu-cli/tests/search.rs:502 — "assert_eq!(refusal, Refusal::InvalidArgument);" |  | 3 |
| A call examines a limited count of lines | MET | crates/mu-server/src/service.rs:727 — "const SEARCH_STEP: usize = 20_000;"; crates/mu-core/src/journal.rs:209 — "self.page.events.len() < self.request.limit.max(1) && self.page.examined < self.step()"; crates/mu-server/src/service.rs:1566 — "reached_time_ms: page.reached.map_or(0, convert::time_ms),"; crates/mu-cli/tests/search.rs:552 — "(vec![], seq, time_ms)"; crates/mu-cli/tests/search.rs:560 — "assert_eq!((texts(&first), first.next), (vec![], lines[0].0));"; crates/mu-core/src/journal/contract.rs:954 — "assert_eq!(next_of(4, "zz", 4, 100), [Some(Seq(1)), None]);" |  | 3 |
| A query has a limit | MET | crates/mu-server/src/service.rs:745 — "if bytes > QUERY_BYTES {"; crates/mu-server/src/service.rs:747 — ""the query has {bytes} bytes, and the most is {QUERY_BYTES}""; crates/mu-cli/tests/search.rs:572 — "assert!(message.contains("1024"), "{message}");"; crates/mu-cli/tests/search.rs:581 — "assert_eq!(texts(&reply), [line]);" |  | 3 |
| A search finds each line of the journal | MET | crates/mu-core/src/journal/file.rs:384 — "pub(super) fn index_line(tx: &Connection, event: &Event) -> rusqlite::Result<()> {"; crates/mu-core/src/journal/file.rs:1290 — "None => inner.read_in_steps(&self.path, key, request.start, &mut run)?,"; crates/mu-cli/tests/search.rs:599 — "assert_eq!(texts(&reply), ["The ox sleeps."]);"; crates/mu-cli/tests/search.rs:630 — "vec![(EventKind::EVENT_KIND_INPUT, "look")]"; crates/mu-cli/tests/search.rs:691 — "assert_eq!(texts(&reply), [DRAGON]);"; crates/mu-cli/tests/search.rs:711 — "assert_eq!(texts(&reply), ["An oxcart passes."]);"; crates/mu-core/src/journal/contract.rs:689 — "pub fn a_search_gives_what_the_match_rule_gives(make: Make<'_>) {" |  | 3 |
| The entry search opens the search view | PARTIAL | crates/mu-tui/src/update.rs:659 — "let view = SearchView::new(world, text.unwrap_or_default(), model.zone.clone(), anchor);"; crates/mu-tui/src/keymap.rs:701 — "keymap.bind(Chord::ctrl('f'), EntryId::of("search"));"; crates/mu-config/src/entries.rs:179 — "plain("search"),"; crates/mu-tui/tests/search_view.rs:377 — "fn another_key_opens_the_view() {"; crates/mu-tui/tests/support/mod.rs:52 — "model.apply_config(reply);" | The code holds for each scenario. The scenario `Another key opens the view` has no test that fails without its behavior: its GIVEN is a [keys] table in clients/global.toml, which check_keys of mu-config must accept for `search`. The test applies a config reply with bind_keys and skips that check, so `modal("search")` in ENTRY_NAMES breaks the scenario with every test green. Add a test that check_keys accepts `"alt+s" = "search"` in the panes. | 3 |
| The newest line is at the bottom | MET | crates/mu-tui/src/search_view.rs:400 — "self.selected = self.lines.len().checked_sub(1);"; crates/mu-tui/src/search_view.rs:432 — "self.selected = found.or_else(\|\| self.lines.len().checked_sub(1));"; crates/mu-tui/tests/search_view.rs:430 — "assert_eq!(ends, ["one", "two", "three"]);"; crates/mu-tui/tests/search_view.rs:439 — "assert_eq!((reversed(two), reversed(three)), (false, true));" |  | 3 |
| A list with no line says why | MET | crates/mu-tui/src/view.rs:538 — "let waits = if view.reads() {"; crates/mu-tui/tests/search_view.rs:446 — "assert_eq!(list_rows(&mut app), ["no match"]);"; crates/mu-tui/tests/search_view.rs:460 — "assert_eq!(list_rows(&mut app), ["searching"]);" |  | 3 |
| The search row holds the search text | MET | crates/mu-tui/src/update.rs:382 — "open.type_text(clean.split('\\n').next().unwrap_or_default());"; crates/mu-tui/src/view.rs:576 — "draw_line(frame, &filter_line(text, styles), row, profile);"; crates/mu-tui/tests/search_view.rs:469 — "assert_eq!(search_row(&mut app), "> dragon");" |  | 3 |
| The search text has a limit | MET | crates/mu-tui/src/search_view.rs:643 — "let mut end = more.len().min(TEXT_MAX.saturating_sub(text.len()));"; crates/mu-tui/src/search_view.rs:264 — "push_limited(&mut view.text, &one_line(text));"; crates/mu-tui/tests/search_view.rs:482 — "assert_eq!(found(&app).text(), format!("{}b", "a".repeat(1023)));"; crates/mu-tui/tests/search_view.rs:499 — "assert_eq!(found(&app).text(), "a".repeat(1024));" |  | 3 |
| Typed text searches while the user types | PARTIAL | crates/mu-tui/src/search_view.rs:362 — "if self.around.is_none() && push_limited(&mut self.text, &one_line(text)) {"; crates/mu-model/src/state/search.rs:383 — "self.lines.clear();"; crates/mu-tui/tests/search_view.rs:526 — "assert_eq!(texts(&app), ["a dragon", "a drake"]);"; crates/mu-tui/tests/search_view.rs:528 — "assert_eq!(texts(&app), ["a dragon"]);" | The sentence says: The list SHALL keep its rows until the first lines for the new text come. Input: rows `a dragon` and `a drake` for `dra` in a journal of 30,000 lines where `a dragon` is the oldest; the user types `g`. The first call stops at its step of 20,000 rows with no line and a `next`, and Search::take clears the lines, so the list shows `searching` before the first line of `drag` comes (ver-1). Both scenarios hold and are tested. | 3 |
| A row shows the time and the kind of a line | MET | crates/mu-tui/src/search_view.rs:598 — "let mut lead = format!("{}  ", self.time(line.time_ms, MINUTE));"; crates/mu-tui/src/search_view.rs:604 — "lead.push_str("> ");"; crates/mu-tui/src/run.rs:109 — "let zone = TimeZone::try_system().unwrap_or(TimeZone::UTC);"; crates/mu-tui/tests/search_view.rs:549 — "assert_eq!(list_rows(&mut app), ["2026-11-29 21:14  a dragon"]);"; crates/mu-tui/tests/search_view.rs:559 — "assert_eq!(list_rows(&mut app), ["2026-12-17 20:03  > look"]);" |  | 3 |
| A row shows the text of a line in one row | MET | crates/mu-tui/src/search_view.rs:690 — "spans.push(Span::styled(BREAK, style));"; crates/mu-tui/src/search_view.rs:664 — "let (start, end) = window(&cells, first, room, profile.width(ELLIPSIS));"; crates/mu-config/src/ansi.rs:17 — "keep: &[('\\t', ' ')],"; crates/mu-tui/tests/search_view.rs:576 — "assert_eq!(marked("drag"), [true; 4]);"; crates/mu-tui/tests/search_view.rs:590 — "assert!(text.starts_with('…'), "{row}");"; crates/mu-tui/tests/search_view.rs:602 — "rows[0].ends_with("  > Aria waves.⏎She sits down.")," |  | 3 |
| The top row of the frame names the scope and the kinds | MET | crates/mu-tui/src/search_view.rs:526 — "return format!(": {}, {kinds}", self.scope().unwrap_or("all worlds"));"; crates/mu-tui/tests/search_view.rs:654 — "for part in ["Search", ARIA, "all lines"] {" |  | 3 |
| The bottom row of the frame shows the reach of the search | MET | crates/mu-tui/src/search_view.rs:558 — "if self.info.more {"; crates/mu-tui/src/search_view.rs:561 — "text.push_str(" back to ");"; crates/mu-tui/tests/search_view.rs:664 — "assert!(bottom.contains("1-3/3"), "{bottom}");"; crates/mu-tui/tests/search_view.rs:679 — "assert!(bottom.contains("back to 2026-11-12"), "{bottom}");" |  | 3 |
| The view loads the lines in pages | MET | crates/mu-tui/src/search_view.rs:513 — "self.want = (self.selected == Some(0) && more).then_some(Want::Search);"; crates/mu-tui/src/search_view.rs:566 — "text.push_str(", narrow the search");"; crates/mu-tui/tests/search_view.rs:691 — "assert_eq!((texts(&app).len(), selected(&app)), (150, Some("t51")));"; crates/mu-tui/tests/search_view.rs:708 — "assert!(bottom.contains("narrow the search"), "{bottom}");" |  | 3 |
| A key cycles the kinds of line | MET | crates/mu-tui/src/search_view.rs:379 — "self.kinds = match self.kinds {"; crates/mu-tui/src/keymap.rs:517 — "keymap.bind(Chord::plain(KeyCode::Tab), EntryId::of("search-kinds"));"; crates/mu-tui/src/update.rs:691 — "if let Some(view) = model.modal.as_mut().and_then(Modal::search_view_mut) {"; crates/mu-tui/tests/search_view.rs:721 — "assert_eq!(texts(&app), ["Bob waves."]);"; crates/mu-tui/tests/search_view.rs:741 — "assert_eq!(draw(&mut app), before);" |  | 3 |
| A key switches between one world and all worlds | MET | crates/mu-tui/src/search_view.rs:390 — "if self.around.is_none() && self.world.is_some() {"; crates/mu-tui/src/keymap.rs:518 — "keymap.bind(Chord::ctrl('a'), EntryId::of("search-worlds"));"; crates/mu-tui/tests/search_view.rs:768 — "assert_eq!(texts(&app), ["a dragon", "two dragons"]);"; crates/mu-tui/tests/search_view.rs:771 — "assert_eq!(texts(&app), ["a dragon"]);" |  | 3 |
| A row names its world in a search of all worlds | MET | crates/mu-tui/src/search_view.rs:599 — "if self.all {"; crates/mu-tui/tests/search_view.rs:782 — ""2026-12-17 20:03  alpha/aria  a dragon"," |  | 3 |
| Enter shows a line among the lines around it | PARTIAL | crates/mu-tui/src/update.rs:1144 — "if let Some((world, event)) = view.and_then(SearchView::enter) {"; crates/mu-model/src/state/search.rs:413 — "kinds: SearchKinds::All,"; crates/mu-tui/tests/search_view.rs:816 — "assert_eq!(inner_rows(&app, &buffer, 0), ["one", "a dragon", "three"]);" | The code holds: modal_run opens the lines around with kinds All and touches no pane. The scenario The pane stays has no test that fails when Enter scrolls the pane: the pane of the_pane_stays holds three lines and cannot scroll (ver-2). | 3 |
| The lines around a line show as the pane shows them | MET | crates/mu-tui/src/search_view.rs:68 — "vec![(line.text.clone(), spans_of(&line.runs))]"; crates/mu-tui/src/search_view.rs:529 — "Some(line) => format!(": {}, {}", around.world, self.time(line.time_ms, MINUTE)),"; crates/mu-tui/tests/search_view.rs:884 — "assert_eq!(colors(&buffer), of_the_pane);"; crates/mu-tui/tests/search_view.rs:909 — "assert_eq!(rows.len(), 2, "{rows:?}");"; crates/mu-tui/tests/search_view.rs:900 — "assert!(top.contains("2026-11-28 09:30"), "{top}");" |  | 3 |
| The lines around a line move with the selection | MET | crates/mu-tui/src/search_view.rs:362 — "if self.around.is_none() && push_limited(&mut self.text, &one_line(text)) {"; crates/mu-tui/src/search_view.rs:448 — "if self.around.is_some() {"; crates/mu-tui/tests/search_view.rs:948 — "assert_eq!(found(&app).selected_event(), Some(3));"; crates/mu-tui/tests/search_view.rs:958 — "assert_eq!(draw(&mut app), before);" |  | 3 |
| The view reads older and newer lines from the journal | PARTIAL | crates/mu-model/src/state/search.rs:152 — "if self.reads(Target::Around) {"; crates/mu-tui/tests/search_view.rs:987 — "assert_eq!(found(&app).selected_event(), Some(51));"; crates/mu-tui/tests/search_view.rs:997 — "assert_eq!(around_rows(&mut app), ["t1", "t2"]);" | The sentence says: WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them. Input: the lines around t250 of t1..t300; the older side answers, Home selects t151 while the newer side still reads; around_more drops the ask and the newer answer ends the step, so no older lines load (ver-1). The scenarios Older lines and Newer lines than the search are tested. | 3 |
| Esc goes back and then closes | MET | crates/mu-tui/src/update.rs:1083 — "\|\| open.search_view_mut().is_some_and(SearchView::leave)"; crates/mu-tui/src/model.rs:250 — "self.core.search_close();"; crates/mu-tui/tests/search_view.rs:1015 — "(vec!["t1", "t2", "t3"], Some("t2"))"; crates/mu-tui/tests/search_view.rs:1030 — "assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));"; crates/mu-tui/tests/search_view.rs:1041 — "assert_eq!(search_row(&mut app), "> type to filter");" |  | 3 |
| The search view uses the modal context | MET | crates/mu-tui/src/update.rs:527 — "if open.search_view().is_some() && opens("search") {"; crates/mu-tui/src/update.rs:382 — "open.type_text(clean.split('\\n').next().unwrap_or_default());"; crates/mu-tui/tests/search_view.rs:1055 — "assert_eq!((title(&app), app.input()), (None, String::new()));"; crates/mu-tui/tests/search_view.rs:1063 — "assert_eq!(search_row(&mut app), "> dragon");" |  | 3 |
| The keys move the selection of the list | MET | crates/mu-tui/src/search_view.rs:511 — "self.selected = step.target(self.selected, self.lines.len(), rows);"; crates/mu-tui/tests/search_view.rs:1090 — "assert_eq!(selected(&app), Some("two"));" |  | 3 |
| The kinds and the scope have modal entries | PARTIAL | crates/mu-config/src/entries.rs:259 — "modal("search-kinds"),"; crates/mu-tui/src/registry.rs:621 — "Group::Modal,"; crates/mu-tui/tests/search_view.rs:1097 — "bind_keys(&mut app, &[(KeyContext::Modal, &[("f2", "search-kinds")])]);"; crates/mu-tui/tests/search_view.rs:1109 — "assert_eq!(app.input(), "/search-kinds");" | The code holds: both entries are in the group Modal and are modal in ENTRY_NAMES. The scenario Another key for the kinds starts from clients/global.toml, but another_key_for_the_kinds gives the client the binding through bind_keys, past the context check of crates/mu-config/src/layer.rs:427; with search-kinds as plain in ENTRY_NAMES the file is refused and every test still passes. Add a test that loads [keys.modal] with "f2" = "search-kinds" through mu-config (or a mu-cli client test with the file). | 3 |
| The search view takes the room next to the editor | MET | crates/mu-tui/src/update.rs:661 — "if !view.has_room(model.screen_rect()) {"; crates/mu-tui/src/view.rs:153 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/tests/search_view.rs:1149 — "assert_eq!(area.bottom() + 1, editor.y);"; crates/mu-tui/tests/search_view.rs:1169 — "assert_eq!((title(&app), app.input()), (None, "a\\nb".to_owned()));" |  | 3 |
| The search view follows its world and its journal | MET | crates/mu-tui/src/model.rs:285 — "modal.menu().is_some() \|\| modal.search().is_some() \|\| modal.search_view().is_some()"; crates/mu-model/src/state/search.rs:227 — "if held.is_some_and(\|held\| held != id) {"; crates/mu-tui/tests/search_view.rs:1179 — "assert_eq!(texts(&app), ["a dragon"]);"; crates/mu-tui/tests/search_view.rs:1189 — "assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));"; crates/mu-tui/tests/search_view.rs:1229 — "assert_eq!(title(&app), None);" |  | 3 |
| A failed search says so | MET | crates/mu-model/src/state/search.rs:187 — "Err(reason) => {"; crates/mu-model/src/state/search.rs:188 — "self.waits = None;"; crates/mu-tui/src/model.rs:237 — "&format!("the search failed: {reason}"),"; crates/mu-model/src/calls.rs:241 — "Input::Searched(found.map(Box::new).map_err(\|error\| error.reason()))"; crates/mu-tui/tests/search_view.rs:1255 — "assert_eq!(update(&mut app, failed), []);"; crates/mu-tui/tests/search_view.rs:1256 — "assert_eq!(texts(&app), ["a dragon"]);"; crates/mu-tui/tests/search_view.rs:1265 — "let warning = support::warning("the search failed: the server is gone");"; crates/mu-model/tests/search.rs:445 — "fn more_after_a_failure_makes_the_call_again() {" |  | 3 |
| Help replaces the search view | MET | crates/mu-tui/src/update.rs:1075 — "Action::Help => open_view(model, Layout::Help),"; crates/mu-tui/src/update.rs:1368 — "model.modal = Some(Modal::new(view));"; crates/mu-tui/src/keymap.rs:502 — "(KeyCode::Function(1), "help"),"; crates/mu-tui/src/update.rs:242 — "model.end_search();"; crates/mu-tui/tests/search_view.rs:1276 — "assert_eq!(title(&app), Some("Help"));"; crates/mu-tui/tests/search_view.rs:1278 — "assert_eq!(view.filter(), "");"; crates/mu-tui/tests/search_view.rs:1280 — "assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));" |  | 3 |
| The span of a search carries its counts | MET | crates/mu-server/src/service.rs:490 — "mu.search.examined = tracing::field::Empty,"; crates/mu-server/src/service.rs:1542 — "span.record("mu.search.examined", count(page.examined));"; crates/mu-server/src/service.rs:1544 — "span.record("mu.search.indexed", page.indexed);"; crates/mu-core/src/journal/file.rs:1277 — "let mut run = SearchRun::new(request, expression.is_some());"; crates/mu-cli/tests/telemetry.rs:1308 — "(Some(Value::IntValue(1)), Some(Value::BoolValue(true)))"; crates/mu-cli/tests/telemetry.rs:1322 — "Some(Value::BoolValue(false))" |  | 3 |
| No password and no line text in the telemetry | MET | crates/mu-server/src/service.rs:501 — "span.record("rpc.connect_rpc.error_code", error.code.as_str());"; crates/mu-server/src/service.rs:747 — ""the query has {bytes} bytes, and the most is {QUERY_BYTES}""; crates/mu-cli/tests/telemetry.rs:1346 — "stays_out(&collector, &run, "marker-9c2e");"; crates/mu-cli/tests/telemetry.rs:1359 — "refusal: Refusal::InvalidArgument,"; crates/mu-cli/tests/telemetry.rs:1242 — "assert!(!in_a_body(&collector, PW), "a body holds the password");" |  | 3 |
| A span for a migration of the journal | MET | crates/mu-core/src/journal/migrate.rs:211 — ""journal.migration","; crates/mu-core/src/journal/migrate.rs:103 — "M::up_with_hook(FORMAT_3, fill_index),"; crates/mu-core/src/journal/migrate.rs:222 — "span.record("otel.status_code", "ERROR");"; crates/mu-cli/tests/telemetry.rs:905 — "(Some(Value::IntValue(1)), Some(Value::IntValue(3)))"; crates/mu-cli/tests/telemetry.rs:920 — "(Some(Value::IntValue(2)), Some(Value::IntValue(3)))"; crates/mu-cli/tests/telemetry.rs:954 — "assert_eq!(spans_named(&collector, "journal.migration").len(), 0);" |  | 3 |
| A text that holds each word in order matches | MET | crates/mu-config/src/matching.rs:106 — "self.text.split_whitespace()"; crates/mu-config/src/matching.rs:142 — "text.get(at..at + word.len()) == Some(word)"; crates/mu-core/src/journal.rs:157 — "&& self.query.find(&plain(&event.text)).is_some()"; crates/mu-cli/tests/search.rs:735 — "assert_eq!(found(&lines, &["drag cav"]).await, [[DRAGON]]);"; crates/mu-cli/tests/search.rs:752 — "assert_eq!(found(&lines, &["nan ana"]).await, [["nanana"]]);"; crates/mu-config/src/matching.rs:186 — "[matches("drag", "a dark rage"), matches("drag", "a dragon")]," |  | 3 |
| An uppercase letter makes the match read case | MET | crates/mu-config/src/matching.rs:35 — "let reads_case = text.chars().any(char::is_uppercase);"; crates/mu-config/src/matching.rs:59 — "if self.reads_case {"; crates/mu-core/src/journal/file.rs:387 — ".execute(params![sql_seq(event.seq), fold(&plain(&event.text))])?;"; crates/mu-cli/tests/search.rs:784 — "assert_eq!(found(&lines, &["Bob"]).await, [["wave Bob"]]);"; crates/mu-cli/tests/search.rs:790 — "assert_eq!(found(&lines, &["Bob waves"]).await, [["Bob waves"]]);" |  | 3 |
| Each character stands for itself | MET | crates/mu-config/src/matching.rs:77 — "let graphemes: Vec<&str> = text.graphemes(true).collect();"; crates/mu-core/src/journal/file.rs:406 — "let quoted = format!("\\"{}\\"", window.replace('"', "\\"\\""));"; crates/mu-cli/tests/search.rs:810 — "assert_eq!(replies, [vec![], vec![line]]);"; crates/mu-config/src/matching.rs:292 — "[true, false, false, true, false, true, false, false]"; crates/mu-core/src/journal/contract.rs:1001 — "assert_eq!(found_among(make, lines, query), expected, "{query}");" |  | 3 |
| The match gives the characters that the words took | MET | crates/mu-config/src/matching.rs:124 — "*latest = (0..=last).rev().find(\|&at\| holds(text, at, word))?;"; crates/mu-config/src/matching.rs:132 — ".map(\|at\| (start_score(text, at), Reverse(at)))"; crates/mu-model/src/rank.rs:19 — "let Some(places) = query.find(text) else {"; crates/mu-tui/tests/history_search.rs:1494 — "assert_eq!(marked_cells(&mut app)[..10], expected);"; crates/mu-tui/tests/history_search.rs:1503 — "[false, true, true, false, false, true, false]" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A search | crates/mu-model/tests/search.rs: a_search | covered | pass | 3 |
| A search of all worlds | crates/mu-model/tests/search.rs: a_search_of_all_worlds | covered | pass | 3 |
| A new search replaces the one before it | crates/mu-model/tests/search.rs: a_new_search_replaces_the_one_before_it | covered | pass | 3 |
| The fields of a line | crates/mu-model/tests/search.rs: the_fields_of_a_line | covered | pass | 3 |
| The newest line last | crates/mu-model/tests/search.rs: the_newest_line_is_the_last_one | covered | pass | 3 |
| A sent line | crates/mu-model/tests/search.rs: a_sent_line | covered | pass | 3 |
| A line with a color | crates/mu-model/tests/search.rs: a_line_with_a_color | covered | pass | 3 |
| A sent text of two lines | crates/mu-model/tests/search.rs: a_sent_text_of_two_lines | covered | pass | 3 |
| Three quick texts | crates/mu-model/tests/search.rs: the_newest_search_wins | covered | pass | 3 |
| A read in two calls | crates/mu-model/tests/search.rs: a_read_in_two_calls | covered | pass | 3 |
| A step in two calls asks for the rest | crates/mu-model/tests/search.rs: a_step_in_two_calls_asks_for_the_rest | covered | pass | 3 |
| The end of the journal | crates/mu-model/tests/search.rs: the_end_of_the_journal | covered | pass | 3 |
| More lines | crates/mu-model/tests/search.rs: more_lines | covered | pass | 3 |
| More lines near the limit | crates/mu-model/tests/search.rs: more_lines_near_the_limit | covered | pass | 3 |
| The limit of a search | crates/mu-model/tests/search.rs: the_limit_of_a_search | covered | pass | 3 |
| The two calls | crates/mu-model/tests/search.rs: the_two_calls_of_the_lines_around_a_line | covered | pass | 3 |
| The search stays | crates/mu-model/tests/search.rs: the_search_stays_beside_the_lines_around_a_line | covered | pass | 3 |
| The order of the journal | crates/mu-model/tests/search.rs: the_lines_around_a_line_are_in_the_order_of_the_journal | covered | pass | 3 |
| Newer lines | crates/mu-model/tests/search.rs: newer_lines | covered | pass | 3 |
| The limit of the lines | crates/mu-model/tests/search.rs: the_limit_of_the_lines_around_a_line | covered | pass | 3 |
| A restored journal | crates/mu-model/tests/search.rs: a_restored_journal | covered | pass | 3 |
| An answer of another journal | crates/mu-model/tests/search.rs: an_answer_of_another_journal | covered | pass | 3 |
| The server is gone | crates/mu-model/tests/search.rs: the_server_is_gone | covered | pass | 3 |
| An open search | crates/mu-model/tests/search.rs: an_open_search | covered | pass | 3 |
| The focus moves | crates/mu-model/tests/changes.rs: a_move_of_the_focus_names_its_parts | covered | pass | 3 |
| A prompt changes | crates/mu-model/tests/changes.rs: a_prompt_names_its_pane | covered | pass | 3 |
| The theme changes | crates/mu-model/tests/changes.rs: a_theme_names_the_configuration | covered | pass | 3 |
| A notice goes after its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 3 |
| A notice shows until its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 3 |
| A picture comes | crates/mu-model/tests/pictures.rs: a_picture_names_its_part | covered | pass | 3 |
| The lines of a search come | crates/mu-model/tests/changes.rs: the_lines_of_a_search_name_the_search | covered | pass | 3 |
| Names that run as a command | crates/mu-tui/tests/app.rs: undo_is_no_completion | covered | pass | 3 |
| The values of a world argument | crates/mu-cli/tests/client.rs: tab_completes_a_world | covered | pass | 3 |
| The values of a block argument | crates/mu-tui/tests/app.rs: tab_completes_a_block_id | covered | pass | 3 |
| A whole name ranks first | crates/mu-tui/tests/app.rs: tab_takes_a_whole_name_first | covered | pass | 3 |
| A prefix ranks first | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_and_does_not_run | covered | pass | 3 |
| No loose match of a name | crates/mu-tui/tests/app.rs: no_loose_match_of_a_name | covered | pass | 3 |
| The rest of a name | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_name | covered | pass | 3 |
| A match that is not a prefix | crates/mu-tui/tests/app.rs: the_ghost_text_names_a_match_that_is_not_a_prefix | covered | pass | 3 |
| The rest of a value | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_value | covered | pass | 3 |
| Tab before the pause | crates/mu-cli/tests/client.rs: tab_completes_before_the_pause | covered | pass | 3 |
| A space after a name with an argument | crates/mu-tui/tests/app.rs: tab_adds_a_space_after_a_name_with_an_argument | covered | pass | 3 |
| A match that is not a prefix | crates/mu-tui/tests/app.rs: tab_completes_a_match_that_is_not_a_prefix; one_undo_removes_a_completion | covered | pass | 3 |
| An empty argument | crates/mu-tui/tests/app.rs: tab_takes_the_first_value_of_an_empty_argument | covered | pass | 3 |
| No match | crates/mu-tui/tests/app.rs: tab_with_no_match_keeps_the_text; crates/mu-cli/tests/client.rs: tab_with_no_match_keeps_the_text | covered | pass | 3 |
| A name that starts with the filter | crates/mu-tui/tests/app.rs: a_name_that_starts_with_the_filter | covered | pass | 3 |
| An equal name | crates/mu-tui/tests/app.rs: an_equal_name | covered | pass | 3 |
| A filter in the help | crates/mu-tui/tests/update.rs: a_filter_in_the_help | covered | pass | 3 |
| Case does not matter | crates/mu-tui/tests/update.rs: case_does_not_matter | covered | pass | 3 |
| Two words of a name | crates/mu-tui/tests/app.rs: two_words_of_a_name | covered | pass | 3 |
| No loose match | crates/mu-tui/tests/app.rs: no_loose_match_in_the_list_of_commands | covered | pass | 3 |
| A file that is not a journal fails the check | crates/mu-cli/tests/journal.rs: the_check_of_a_restart_reads_the_file | covered | pass | 3 |
| A missing directory passes the check | crates/mu-cli/tests/journal.rs: a_missing_directory_passes_the_check | covered | pass | 3 |
| An older format passes the check | crates/mu-cli/tests/journal.rs: an_older_format_passes_the_check | covered | pass | 3 |
| The format 2 passes the check | crates/mu-cli/tests/journal.rs: the_format_2_passes_the_check | covered | pass | 3 |
| A later format fails the check | crates/mu-cli/tests/journal.rs: a_later_format_fails_the_check | covered | pass | 3 |
| The newer of two equal matches | crates/mu-tui/tests/history_search.rs: the_newer_of_two_equal_matches | covered | pass | 3 |
| An equal text before a newer text | crates/mu-tui/tests/history_search.rs: an_equal_text_before_a_newer_text | covered | pass | 3 |
| A text that starts with two words | crates/mu-tui/tests/history_search.rs: a_text_that_starts_with_two_words | covered | pass | 3 |
| A backslash before a space | crates/mu-tui/tests/history_search.rs: a_backslash_before_a_space | covered | pass | 3 |
| The start of a word before its middle | crates/mu-tui/tests/history_search.rs: a_word_start_before_the_middle_of_a_word | covered | pass | 3 |
| A loose match | crates/mu-tui/tests/history_search.rs: a_loose_match | covered | pass | 3 |
| The words in another order | crates/mu-tui/tests/history_search.rs: the_words_in_another_order | covered | pass | 3 |
| A word on the second line | crates/mu-tui/tests/history_search.rs: a_word_on_the_second_line | covered | pass | 3 |
| Two words on two lines | crates/mu-tui/tests/history_search.rs: two_words_on_two_lines | covered | pass | 3 |
| A word at the end of a long pose | crates/mu-tui/tests/history_search.rs: a_word_at_the_end_of_a_long_pose | covered | pass | 3 |
| The limit of a loose match | crates/mu-tui/tests/history_search.rs: a_loose_match_stops_at_256_bytes | covered | pass | 3 |
| Spaces in the search text | crates/mu-tui/tests/history_search.rs: spaces_in_the_search_text | covered | pass | 3 |
| A very long word in the search text | crates/mu-tui/tests/history_search.rs: a_very_long_word_in_the_editor | covered | pass | 3 |
| A journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_1_opens | covered | pass | 3 |
| A journal of the format 2 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_2 | covered | pass | 3 |
| The journal goes on after a migration | crates/mu-cli/tests/journal_migration.rs: the_journal_goes_on_after_a_migration | covered | pass | 3 |
| An empty journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: an_empty_journal_of_the_format_1_opens | covered | pass | 3 |
| The copy of a migration | crates/mu-cli/tests/journal_migration.rs: the_copy_of_a_migration | covered | pass | 3 |
| The copy of a file of the format 2 | crates/mu-cli/tests/journal_migration.rs: the_copy_of_a_file_of_the_format_2 | covered | pass | 3 |
| The copy outlives a restart | crates/mu-cli/tests/journal_migration.rs: the_copy_outlives_a_restart | covered | pass | 3 |
| A copy of another journal | crates/mu-cli/tests/journal_migration.rs: a_copy_of_another_journal_stops_the_start | covered | pass | 3 |
| A copy of another journal beside a file of the format 2 | crates/mu-cli/tests/journal_migration.rs: a_copy_of_another_journal_beside_a_file_of_the_format_2 | covered | pass | 3 |
| An equal copy of an earlier try | crates/mu-cli/tests/journal_migration.rs: an_equal_copy_of_an_earlier_try | covered | pass | 3 |
| The copy of an older move stays | crates/mu-cli/tests/journal_migration.rs: the_copy_of_an_older_move_stays | covered | pass | 3 |
| The line of a migration | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_migration | covered | pass | 3 |
| The line of a move from the format 2 | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_move_from_the_format_2 | covered | pass | 3 |
| No line for a current file | crates/mu-cli/tests/journal_migration.rs: no_line_for_a_current_file | covered | pass | 3 |
| A journal of the format 3 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_a_later_format_stops_the_start | covered | pass | 3 |
| A line of an earlier run of the server | crates/mu-cli/tests/search.rs: a_line_of_an_earlier_run_of_the_server | covered | pass | 3 |
| The line keeps its colors | crates/mu-cli/tests/search.rs: the_line_keeps_its_colors | covered | pass | 3 |
| The reply names the journal | crates/mu-cli/tests/search.rs: the_reply_names_the_journal | covered | pass | 3 |
| A color in the middle of a word | crates/mu-cli/tests/search.rs: a_color_in_the_middle_of_a_word | covered | pass | 3 |
| The digits of a color code | crates/mu-cli/tests/search.rs: the_digits_of_a_color_code | covered | pass | 3 |
| Two kinds named | crates/mu-cli/tests/search.rs: two_kinds_named | covered | pass | 3 |
| An unspecified kind | crates/mu-cli/tests/search.rs: an_unspecified_kind | covered | pass | 3 |
| An unknown kind | crates/mu-cli/tests/search.rs: an_unknown_kind | covered | pass | 3 |
| A sent line | crates/mu-cli/tests/search.rs: a_sent_line | covered | pass | 3 |
| Only the lines of the game | crates/mu-cli/tests/search.rs: only_the_lines_of_the_game | covered | pass | 3 |
| Only the sent lines, from the newest one | crates/mu-cli/tests/search.rs: only_the_sent_lines_from_the_newest_one | covered | pass | 3 |
| A prompt is no line | crates/mu-cli/tests/search.rs: a_prompt_is_no_line | covered | pass | 3 |
| The login line is no line | crates/mu-cli/tests/search.rs: the_login_line_is_no_line | covered | pass | 3 |
| One world | crates/mu-cli/tests/search.rs: one_world | covered | pass | 3 |
| Each world | crates/mu-cli/tests/search.rs: each_world | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/search.rs: an_unknown_world | covered | pass | 3 |
| The newest line first | crates/mu-cli/tests/search.rs: the_newest_line_first | covered | pass | 3 |
| The lines after a line | crates/mu-cli/tests/search.rs: the_lines_after_a_line | covered | pass | 3 |
| Two pages | crates/mu-cli/tests/search.rs: two_pages | covered | pass | 3 |
| A limit above 200 | crates/mu-cli/tests/search.rs: a_limit_above_200 | covered | pass | 3 |
| A limit of 200 | crates/mu-cli/tests/search.rs: a_limit_of_200 | covered | pass | 3 |
| As many lines as the limit | crates/mu-cli/tests/search.rs: as_many_lines_as_the_limit | covered | pass | 3 |
| A long read stops and goes on | crates/mu-cli/tests/search.rs: a_long_read_stops_and_goes_on | covered | pass | 3 |
| A journal with as many lines as the count | crates/mu-cli/tests/search.rs: a_journal_with_as_many_lines_as_the_count | covered | pass | 3 |
| A query of 1025 bytes | crates/mu-cli/tests/search.rs: a_query_of_1025_bytes | covered | pass | 3 |
| A query of 1024 bytes | crates/mu-cli/tests/search.rs: a_query_of_1024_bytes | covered | pass | 3 |
| A journal in memory | crates/mu-cli/tests/search.rs: a_journal_in_memory | covered | pass | 3 |
| A short word in a journal file | crates/mu-cli/tests/search.rs: a_short_word_in_a_journal_file | covered | pass | 3 |
| A line of a file of the format 2 | crates/mu-cli/tests/search.rs: a_line_of_a_file_of_the_format_2 | covered | pass | 3 |
| A line of a file of the format 1 | crates/mu-cli/tests/search.rs: a_line_of_a_file_of_the_format_1 | covered | pass | 3 |
| A line of a restored journal | crates/mu-cli/tests/search.rs: a_line_of_a_restored_journal | covered | pass | 3 |
| A line after a restart | crates/mu-cli/tests/search.rs: a_line_after_a_restart | covered | pass | 3 |
| Ctrl+F opens the view | crates/mu-tui/tests/search_view.rs: ctrl_f_opens_the_view | covered | pass | 3 |
| The command gives the text | crates/mu-tui/tests/search_view.rs: the_command_gives_the_text | covered | pass | 3 |
| Another key opens the view | crates/mu-tui/tests/search_view.rs: another_key_opens_the_view | partial | pass | 3 |
| The list of commands opens the view | crates/mu-tui/tests/search_view.rs: the_list_of_commands_opens_the_view | covered | pass | 3 |
| The text of the editor stays | crates/mu-tui/tests/search_view.rs: the_text_of_the_editor_stays | covered | pass | 3 |
| No world in focus | crates/mu-tui/tests/search_view.rs: no_world_in_focus | covered | pass | 3 |
| An empty search text | crates/mu-tui/tests/search_view.rs: an_empty_search_text | covered | pass | 3 |
| No match | crates/mu-tui/tests/search_view.rs: no_match | covered | pass | 3 |
| A search that still runs | crates/mu-tui/tests/search_view.rs: a_search_that_still_runs | covered | pass | 3 |
| A paste goes to the search text | crates/mu-tui/tests/search_view.rs: a_paste_goes_to_the_search_text | covered | pass | 3 |
| A wide character at the limit | crates/mu-tui/tests/search_view.rs: a_wide_character_at_the_limit | covered | pass | 3 |
| A paste past the limit | crates/mu-tui/tests/search_view.rs: a_paste_past_the_limit | covered | pass | 3 |
| A long text of the command | crates/mu-tui/tests/search_view.rs: a_long_text_of_the_command | covered | pass | 3 |
| A search text at the limit | crates/mu-tui/tests/search_view.rs: a_search_text_at_the_limit | covered | pass | 3 |
| Each character narrows the list | crates/mu-tui/tests/search_view.rs: each_character_narrows_the_list | covered | pass | 3 |
| Backspace widens the list | crates/mu-tui/tests/search_view.rs: backspace_widens_the_list | covered | pass | 3 |
| The time of a line | crates/mu-tui/tests/search_view.rs: the_time_of_a_line | covered | pass | 3 |
| A sent line | crates/mu-tui/tests/search_view.rs: a_sent_line | covered | pass | 3 |
| The matched characters | crates/mu-tui/tests/search_view.rs: the_matched_characters | covered | pass | 3 |
| A match at the end of a long line | crates/mu-tui/tests/search_view.rs: a_match_at_the_end_of_a_long_line | covered | pass | 3 |
| A sent text of two lines | crates/mu-tui/tests/search_view.rs: a_sent_text_of_two_lines | covered | pass | 3 |
| The scope and the kinds | crates/mu-tui/tests/search_view.rs: the_scope_and_the_kinds | covered | pass | 3 |
| A search that reached the oldest line | crates/mu-tui/tests/search_view.rs: a_search_that_reached_the_oldest_line | covered | pass | 3 |
| Older lines can match | crates/mu-tui/tests/search_view.rs: older_lines_can_match | covered | pass | 3 |
| The next 100 lines | crates/mu-tui/tests/search_view.rs: the_next_100_lines | covered | pass | 3 |
| The limit of the loaded lines | crates/mu-tui/tests/search_view.rs: the_limit_of_the_loaded_lines | covered | pass | 3 |
| Three steps | crates/mu-tui/tests/search_view.rs: three_steps | covered | pass | 3 |
| Tab in the list of commands | crates/mu-tui/tests/search_view.rs: tab_in_the_list_of_commands | covered | pass | 3 |
| All worlds and back | crates/mu-tui/tests/search_view.rs: all_worlds_and_back | covered | pass | 3 |
| The rows of two worlds | crates/mu-tui/tests/search_view.rs: the_rows_of_two_worlds | covered | pass | 3 |
| The lines around a line | crates/mu-tui/tests/search_view.rs: the_lines_around_a_line | covered | pass | 3 |
| A line of another world | crates/mu-tui/tests/search_view.rs: a_line_of_another_world | covered | pass | 3 |
| The pane stays | crates/mu-tui/tests/search_view.rs: the_pane_stays | partial | pass | 3 |
| The colors of the game | crates/mu-tui/tests/search_view.rs: the_colors_of_the_game | covered | pass | 3 |
| The date follows the selection | crates/mu-tui/tests/search_view.rs: the_date_follows_the_selection | covered | pass | 3 |
| A long line wraps | crates/mu-tui/tests/search_view.rs: a_long_line_wraps | covered | pass | 3 |
| Up and Down in the lines | crates/mu-tui/tests/search_view.rs: up_and_down_in_the_lines | covered | pass | 3 |
| Typed text and Enter | crates/mu-tui/tests/search_view.rs: typed_text_and_enter | covered | pass | 3 |
| Older lines | crates/mu-tui/tests/search_view.rs: older_lines | covered | pass | 3 |
| Newer lines than the search | crates/mu-tui/tests/search_view.rs: newer_lines_than_the_search | covered | pass | 3 |
| Back to the list | crates/mu-tui/tests/search_view.rs: back_to_the_list | covered | pass | 3 |
| A second Esc | crates/mu-tui/tests/search_view.rs: a_second_esc | covered | pass | 3 |
| A new search starts empty | crates/mu-tui/tests/search_view.rs: a_new_search_starts_empty | covered | pass | 3 |
| Typed text does not reach the editor | crates/mu-tui/tests/search_view.rs: typed_text_does_not_reach_the_editor | covered | pass | 3 |
| Ctrl+F in the view | crates/mu-tui/tests/search_view.rs: ctrl_f_in_the_view | covered | pass | 3 |
| Up and Down | crates/mu-tui/tests/search_view.rs: up_and_down | covered | pass | 3 |
| Another key for the kinds | crates/mu-tui/tests/search_view.rs: another_key_for_the_kinds | partial | pass | 3 |
| A modal entry is no command | crates/mu-tui/tests/search_view.rs: a_modal_entry_is_no_command | covered | pass | 3 |
| Above the editor | crates/mu-tui/tests/search_view.rs: above_the_editor | covered | pass | 3 |
| No room | crates/mu-tui/tests/search_view.rs: no_room | covered | pass | 3 |
| A resize closes the view | crates/mu-tui/tests/search_view.rs: a_resize_closes_the_view | covered | pass | 3 |
| A new line does not come into the list | crates/mu-tui/tests/search_view.rs: a_new_line_does_not_come_into_the_list | covered | pass | 3 |
| The world leaves the list | crates/mu-tui/tests/search_view.rs: the_world_leaves_the_list | covered | pass | 3 |
| A new journal | crates/mu-tui/tests/search_view.rs: a_new_journal | covered | pass | 3 |
| The server is gone | crates/mu-tui/tests/search_view.rs: the_server_is_gone | covered | pass | 3 |
| F1 in the search view | crates/mu-tui/tests/search_view.rs: f1_in_the_search_view | covered | pass | 3 |
| The span of a search | crates/mu-cli/tests/telemetry.rs: the_span_of_a_search | covered | pass | 3 |
| A search with a short word | crates/mu-cli/tests/telemetry.rs: a_search_with_a_short_word | covered | pass | 3 |
| The password stays out | crates/mu-cli/tests/telemetry.rs: password_stays_out | covered | pass | 3 |
| The line text stays out | crates/mu-cli/tests/telemetry.rs: line_text_stays_out | covered | pass | 3 |
| The query stays out | crates/mu-cli/tests/telemetry.rs: the_query_stays_out | covered | pass | 3 |
| The query of a refused search stays out | crates/mu-cli/tests/telemetry.rs: the_query_of_a_refused_search_stays_out | covered | pass | 3 |
| The span of a migration | crates/mu-cli/tests/telemetry.rs: span_of_a_migration | covered | pass | 3 |
| The span of a move from the format 2 | crates/mu-cli/tests/telemetry.rs: the_span_of_a_move_from_the_format_2 | covered | pass | 3 |
| No span for a current file | crates/mu-cli/tests/telemetry.rs: no_migration_span_for_a_current_file | covered | pass | 3 |
| The words in the order of the search text | crates/mu-cli/tests/search.rs: the_words_in_the_order_of_the_search_text | covered | pass | 3 |
| A word is one piece | crates/mu-config/src/matching.rs: a_word_is_one_piece; crates/mu-cli/tests/search.rs: a_word_is_one_piece | covered | pass | 3 |
| A piece in the middle of a word | crates/mu-cli/tests/search.rs: a_piece_in_the_middle_of_a_word | covered | pass | 3 |
| Two pieces share no character | crates/mu-cli/tests/search.rs: two_pieces_share_no_character | covered | pass | 3 |
| The same word two times | crates/mu-cli/tests/search.rs: the_same_word_two_times | covered | pass | 3 |
| Spaces around the words | crates/mu-cli/tests/search.rs: spaces_around_the_words | covered | pass | 3 |
| A search text with no word | crates/mu-cli/tests/search.rs: a_search_text_with_no_word | covered | pass | 3 |
| No uppercase letter | crates/mu-cli/tests/search.rs: no_uppercase_letter | covered | pass | 3 |
| An uppercase letter | crates/mu-cli/tests/search.rs: an_uppercase_letter | covered | pass | 3 |
| An uppercase letter in one word | crates/mu-cli/tests/search.rs: an_uppercase_letter_in_one_word | covered | pass | 3 |
| A capital letter with an accent | crates/mu-cli/tests/search.rs: a_capital_letter_with_an_accent | covered | pass | 3 |
| An accent in a text | crates/mu-core/src/journal/contract.rs: a_search_reads_each_character_as_itself; crates/mu-cli/tests/search.rs: an_accent_in_a_text | covered | pass | 3 |
| An accent as a character of its own | crates/mu-cli/tests/search.rs: an_accent_as_a_character_of_its_own | covered | pass | 3 |
| A percent sign and an underscore | crates/mu-core/src/journal/contract.rs: a_search_reads_each_character_as_itself; crates/mu-cli/tests/search.rs: a_percent_sign_and_an_underscore | covered | pass | 3 |
| Quotes, a star and an exclamation mark | crates/mu-core/src/journal/contract.rs: a_search_reads_each_character_as_itself; crates/mu-cli/tests/search.rs: quotes_a_star_and_an_exclamation_mark | covered | pass | 3 |
| A place at the start of a word | crates/mu-tui/tests/history_search.rs: a_place_at_the_start_of_a_word | covered | pass | 3 |
| A place that leaves room for the next word | crates/mu-tui/tests/history_search.rs: a_place_that_leaves_room_for_the_next_word | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked -E 'test(matching)'` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-tui -p mu-cli --locked -E 'package(mu-model) + package(mu-tui) + binary(workspace_boundary)' && mise run deny` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-core --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(journal_migration) + (binary(journal) & test(the_check))'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(telemetry) & test(migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(telemetry)'` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-cli --locked -E 'package(mu-model) + test(the_interface_of_mu_model_holds_owned_values)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(workspace_boundary)' && mise run deny` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(client) & test(the_search_view_finds_a_line_of_an_earlier_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(the_guide_lists_every_default_key)' && mise run docs:check` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check && mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search_of_all_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_new_search_replaces_the_one_before_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_fields_of_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_line_is_the_last_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_sent_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_line_with_a_color)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_sent_text_of_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_search_wins)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_read_in_two_calls)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_step_in_two_calls_asks_for_the_rest)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_end_of_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=more_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=more_lines_near_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_limit_of_a_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_two_calls_of_the_lines_around_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_search_stays_beside_the_lines_around_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_lines_around_a_line_are_in_the_order_of_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=newer_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_limit_of_the_lines_around_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_restored_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_answer_of_another_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_server_is_gone)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_open_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_move_of_the_focus_names_its_parts)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_prompt_names_its_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_theme_names_the_configuration)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=an_expired_notice_names_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test pictures --locked -E 'test(=a_picture_names_its_part)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=the_lines_of_a_search_name_the_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=undo_is_no_completion)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_completes_a_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_a_block_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_a_whole_name_first)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_in_the_menu_accepts_and_does_not_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_of_a_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_the_rest_of_a_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_names_a_match_that_is_not_a_prefix)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_the_rest_of_a_value)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_completes_before_the_pause)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_adds_a_space_after_a_name_with_an_argument)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_a_match_that_is_not_a_prefix)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_the_first_value_of_an_empty_argument)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_with_no_match_keeps_the_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_with_no_match_keeps_the_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_that_starts_with_the_filter)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_equal_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_filter_in_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=case_does_not_matter)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_words_of_a_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_in_the_list_of_commands)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_check_of_a_restart_reads_the_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_missing_directory_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_older_format_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_2_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_later_format_fails_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_newer_of_two_equal_matches)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=an_equal_text_before_a_newer_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_text_that_starts_with_two_words)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_backslash_before_a_space)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_word_start_before_the_middle_of_a_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_loose_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_words_in_another_order)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_word_on_the_second_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=two_words_on_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_word_at_the_end_of_a_long_pose)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_loose_match_stops_at_256_bytes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=spaces_in_the_search_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_very_long_word_in_the_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_1_opens)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_journal_goes_on_after_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=an_empty_journal_of_the_format_1_opens)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_file_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_copy_of_another_journal_stops_the_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_copy_of_another_journal_beside_a_file_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=an_equal_copy_of_an_earlier_try)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_an_older_move_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_move_from_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=no_line_for_a_current_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_a_later_format_stops_the_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_of_an_earlier_run_of_the_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_line_keeps_its_colors)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_reply_names_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_color_in_the_middle_of_a_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_digits_of_a_color_code)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=two_kinds_named)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_unspecified_kind)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_unknown_kind)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_sent_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=only_the_lines_of_the_game)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=only_the_sent_lines_from_the_newest_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_prompt_is_no_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_login_line_is_no_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=one_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_unknown_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_newest_line_first)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_lines_after_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=two_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_limit_above_200)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_limit_of_200)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=as_many_lines_as_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_long_read_stops_and_goes_on)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_journal_with_as_many_lines_as_the_count)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_query_of_1025_bytes)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_query_of_1024_bytes)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_journal_in_memory)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_short_word_in_a_journal_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_of_a_file_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_of_a_file_of_the_format_1)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_of_a_restored_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_opens_the_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_gives_the_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_opens_the_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_list_of_commands_opens_the_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_text_of_the_editor_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_in_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_search_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_search_that_still_runs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_paste_goes_to_the_search_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_wide_character_at_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_paste_past_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_text_of_the_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_search_text_at_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=each_character_narrows_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=backspace_widens_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_time_of_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_matched_characters)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_at_the_end_of_a_long_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_text_of_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_scope_and_the_kinds)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_search_that_reached_the_oldest_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=older_lines_can_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_next_100_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_limit_of_the_loaded_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=three_steps)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_in_the_list_of_commands)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=all_worlds_and_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_rows_of_two_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_lines_around_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_of_another_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_pane_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_colors_of_the_game)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_date_follows_the_selection)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_wraps)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=up_and_down_in_the_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_and_enter)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=older_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=newer_lines_than_the_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=back_to_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_second_esc)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_search_starts_empty)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_does_not_reach_the_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_in_the_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=up_and_down)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_kinds)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_modal_entry_is_no_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=above_the_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_room)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_resize_closes_the_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_line_does_not_come_into_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_leaves_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_server_is_gone)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=f1_in_the_search_view)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_search_with_a_short_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=password_stays_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=line_text_stays_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_query_stays_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_query_of_a_refused_search_stays_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=no_migration_span_for_a_current_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_words_in_the_order_of_the_search_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_word_is_one_piece$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_word_is_one_piece)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_piece_in_the_middle_of_a_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=two_pieces_share_no_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_same_word_two_times)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=spaces_around_the_words)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_search_text_with_no_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=no_uppercase_letter)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_uppercase_letter)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_uppercase_letter_in_one_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_capital_letter_with_an_accent)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_search_reads_each_character_as_itself$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_accent_in_a_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_accent_as_a_character_of_its_own)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_percent_sign_and_an_underscore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=quotes_a_star_and_an_exclamation_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_place_at_the_start_of_a_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_place_that_leaves_room_for_the_next_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_undo_removes_a_completion)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Read checks of tasks 1.4 and 5.5 (guides/client.md), 2.6 (decisions/journal-storage.md and guides/journal-backup.md), 3.4 (architecture/server-and-clients.mdx) and 4.3 (architecture/model.c4) hold at head.
- verify: Read check of task 2.1 asks whether D4 contradicts the documentation of FTS5 and rusqlite_migration. This agent has no tool to read that documentation, so it judged D4 only against what it knows and found no contradiction. No finding.
- verify: Several tests do not carry the name of their scenario, which tasks.md asks for: the_lines_of_a_search_name_the_search (The lines of a search come), the_newest_line_is_the_last_one, the_two_calls_of_the_lines_around_a_line, the_search_stays_beside_the_lines_around_a_line, the_lines_around_a_line_are_in_the_order_of_the_journal, the_limit_of_the_lines_around_a_line. Each one decides its scenario.
- verify: unlisted-edge: a new search keeps `next` and `reached_ms` of the search before it until its first answer (crates/mu-model/src/state/search.rs line 105), so during the first call SearchInfo reports whether older lines can match and the reach of the older text.
- verify: The tests of this batch are synchronous unit tests of the core with no wait, so no unproven-wait applies.
- verify: The completion code in crates/mu-model/src/matches.rs and crates/mu-tui/src/completion.rs is unchanged; the change reaches it through rank_words, which now calls Query::find of crates/mu-config/src/matching.rs.
- verify: The verification run `mise run check` passed, and its test task runs `cargo nextest run --workspace --locked`, so the tests of crates/mu-cli/tests/client.rs cited in the matrix ran and passed.
- verify: The scenario A prefix ranks first types `/disc`, which only `disconnect` matches, so its own test cannot see the rank. The rank of a prefix is proved by the direct rank tests in crates/mu-tui/tests/update.rs.
- verify: unlisted-edge: a value whose case differs from a lowercase word, such as a world `Beta/bryn` and the word `be`, matches by the case rule, but `Completion::ghost` strips the word as a byte prefix and so shows ` → Beta/bryn` and not the rest. No scenario and no line of Not covered states it, and the behaviour predates the change.
- verify: a_name_that_starts_with_the_filter: with the filter conn, the start score (2 for connect, 0 for disconnect) and the registry order (connect at registry.rs:429 before disconnect at :430) give the same order as the starts-with part. For a name with no white space and a one-word filter, a start score of 2 holds exactly when the name starts with the filter, so the part adds nothing that a name input can show. The test still fails if the parts are ranked in the wrong order, so the scenario is graded covered.
- verify: an_equal_name is not masked: focus-1 to focus-9 come before focus in the registry (registry.rs:409 and :428) and also start with focus, so without the equal part focus-1 would be the first row and the test would fail.
- verify: unlisted-edge: rank_words compares the name with query.text(), which keeps the white space of the filter. So with the filter `focus ` (a trailing space, typed before a second word), focus is no longer equal to the filter or a prefix of it, and focus-1 ranks above focus. Read literally, the requirement does not count that filter as equal to focus, so this is not a defect.
- verify: unlisted-edge: a filter of white space alone is not empty, so build() takes the rank path. Each entry matches the query with no word, and the list is flat and in registry order with no headings. No scenario covers this input.
- verify: The fixture crates/mu-cli/tests/fixtures/journal-format-2.db.hex holds user_version 2 at byte 60 and application_id mujl at byte 68, so the_format_2_passes_the_check reads a real file of the format 2.
- verify: The five tests of the requirement run under verification run 7 (binary(journal) & test(the_check)), which passed. Each one waits only for the exit of the server process, so no wait races.
- verify: Masked-check probe: if the TooNew arm of migrate::state were removed, the format 4 would fall to Pending and pass the check, so a_later_format_fails_the_check fails. If the check migrated the file, the byte comparisons of the two older-format tests fail.
- verify: unlisted-edge: the tiers of rank_words compare a text with query.text(), the raw search text with its white space, so a search text with a leading space or two spaces between words (such as ' page' or 'page  bob') never puts an equal or starting text in the first two tiers. No scenario states the rank for such a search text, and the match itself only uses the words.
- verify: The test of the scenario The limit of a loose match keeps the name a_loose_match_stops_at_256_bytes, where task 1.2 says to change it to the new scenario. Its assertions check the THEN of the scenario.
- verify: The tests of A text that starts with two words, A backslash before a space, The start of a word before its middle and Spaces in the search text call rank_words directly with the texts newest first. The reverse into rows, bottom best, is asserted by the_newer_of_two_equal_matches and an_equal_text_before_a_newer_text through Search.
- verify: Batch 6 is not batch 1, so it reads no read check of tasks.md. apply.json lists all 24 tasks as done, and tasks.md has no Post-merge group.
- verify: Every scenario of the batch is decided by a test in crates/mu-cli/tests/journal_migration.rs, and verification run 7 passed that binary.
- verify: no_line_for_a_current_file asserts the THEN of its scenario, that no line holds format 2. A wrong move of a current file would write format 3 to format 3 and a .format-3 copy, which neither the scenario nor the test checks. State::Current in migrate.rs line 176 matches before State::Pending, so the code holds today.
- verify: The waits of the batch's tests prove server state: holds() polls the Hello of the server until last_seq reaches the count, and stderr is read after wait_exit.
- verify: Batch 7 grades the nine requirements of line-search. No task is open, so no open-task finding. Read checks belong to batch 1.
- verify: Each row of prior.json is a fixed row about the plan artifacts, and none belongs to the requirements of this batch as a code defect, so no row is raised again.
- verify: The waits of crates/mu-cli/tests/search.rs hold: Session::line and Session::kind read a stream from the journal, and Send returns after session.rs records the input (record of EventKind::Input before Ok(Some(event.seq))), so a search after send_text sees the sent line.
- verify: unlisted-edge: the handler of SearchLines makes a new NameFinder for each call (crates/mu-server/src/service.rs:1546), while Subscribe keeps one finder for the whole stream. If the guard of a name pattern trips in a stream, the names of a line can differ between the two. No scenario covers it.
- verify: unlisted-edge: on the walk path, reached_time_ms is the time of the last row examined, which can be a row of another kind (for example a connect event), while the requirement says the time of the last line. D3 counts each row as examined, and no scenario has a non-line row last.
- verify: unlisted-edge: a first call of a search that fails while no line is loaded leaves an empty list that does not read, so view.rs draws `no match` though the read never reached the end (crates/mu-tui/src/view.rs:538-542). No scenario covers a failure before the first line.
- verify: The fake server `Journal::answer` of crates/mu-tui/tests/search_view.rs filters with `Query::find` and `plain`, the helpers of the real server. That is no tautology for these requirements: the view does not decide the match, and each test asserts literal rows, cells or texts. The fake never stops at a step of rows, so no view test gets an answer with no line and a `next` (see ver-1).
- verify: All 18 verification runs passed, including `cargo nextest run -p mu-tui --locked -E 'binary(search_view)'` and the whole mu-tui package.
- verify: ctrl_f_in_the_view passes with the branch `if open.search_view().is_some() && opens("search")` of crates/mu-tui/src/update.rs:527 removed, because the default modal keymap binds neither Ctrl+F nor F and Ctrl+F is not printable. The scenario holds at the default keys, so no finding; the branch matters for a [keys] key whose plain form the modal keymap binds, such as Ctrl+Up, which no test covers.
- verify: unlisted-edge: Down at the newest loaded line while the older side of the first read still runs is dropped by around_more, but the newer side that follows loads the newer lines anyway, so no requirement gives a wrong result on it.
- verify: Verification runs: all 18 recorded runs exited 0, including `cargo nextest run -p mu-tui --locked -E 'binary(search_view)'` and `cargo nextest run -p mu-model --locked`.
- verify: unlisted-edge: a failure of the first call of a search with no line loaded. The list showed the row searching, and after the failure view.reads() is false, so crates/mu-tui/src/view.rs:538-541 draws no match while the warning says the search failed. No scenario covers it and Not covered of design.md does not list it.
- verify: The sentence part 'The next change of the search text, of the kinds or of the scope SHALL search again' holds in the code: Searches::answered takes the slot (crates/mu-model/src/state/search.rs:184) before the Err branch, so the next Searches::search sends at once. The Backspace step of the_server_is_gone asserts only that the rows stay, not that a call went out; more_after_a_failure_makes_the_call_again in crates/mu-model/tests/search.rs:445 asserts a new call after a failure for search_more.
- verify: No wait: both tests drive update synchronously and answer each SearchLines effect in serve, so no unproven-wait applies.
- verify: Batch 10 reads no read check of tasks.md, as only batch 1 does.
- verify: The scenario The span of a search sends say marker-5 and searches both kinds, but the fake game answers with a line that holds the same words, so the scenario as written can give mu.search.matches 2. The test the_span_of_a_search adds the kind SENT to make the count fixed; the code records the count of the reply lines either way. The spec text could name the kind.
- verify: unlisted-edge: FileJournal::search sets indexed from index_expression before it looks up the world, so a search of a named world with no event and a word of 3 characters reports mu.search.indexed true with mu.search.examined 0 (crates/mu-core/src/journal/file.rs:1277 and 1283). No scenario covers it, and the requirement does not say what a call that examined no row reports.
- verify: Wait in the_span_of_a_search and a_search_with_a_short_word: the search follows send_text, whose reply carries the seq that Portal::send returns from the journal, so the sent line is in the journal before SearchLines runs. No unproven wait found.
- verify: Batch 11 is not batch 1, so it reads no read check of tasks.md. apply.json lists all 24 tasks as done.
- verify: The tests of crates/mu-cli/tests/search.rs for A word is one piece, An accent in a text, A percent sign and an underscore, and the query !bob run on a journal file, where the trigram index alone already leaves out the line that must not match (no window dra in a dark rage, no afe in one café, no 00% in 100 sure, no a_b in axb, no !bo in page bob). On those inputs they do not reach Query::find for that line. The scenarios are still decided by the unit tests of crates/mu-config/src/matching.rs (a_word_is_one_piece, a_letter_does_not_match_the_letter_with_an_accent, no_character_is_special) and by the contract test a_search_reads_each_character_as_itself on MemoryJournal, where Query::find alone decides. So no grade is lowered.
- verify: The wait of found() in crates/mu-cli/tests/search.rs is Session::line, which reads the Subscribe stream to the last line. Session::record in crates/mu-core/src/session.rs appends the event, which commits it and its index entry, before recorded() sends it to subscribers, so the wait proves that the journal file holds each line.
- verify: D1 says the check that leaves room is greedy forward. starts() in crates/mu-config/src/matching.rs computes the latest place of each word from the end and then takes the best start up to it. Both give the same set of places, so this is no drift.
- verify: No test decides the tie of the sentence of The match gives the characters that the words took, the first place among places with the same best start. The code takes it with Reverse(at) in starts(); both scenarios of the requirement have tests that fail without the best start and without the room check.
- verify: unlisted-edge: the fold is char::to_lowercase per character, so a query with the Greek final sigma does not match a text with an uppercase sigma at the end of a word, which folds to the other sigma.
- verify: unlisted-edge: a word that is only a combining accent, such as U+0301, never matches, because the match compares graphemes and the accent is part of the grapheme of its letter.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/search-view/spec.md","Scenario: Older lines"],"**THEN** the row of `t150` is selected first, and then the row of `t50`"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  | severity? should-fix 0.61 | The search-view scenario Older lines needs 100 lines before the chosen line, but the core that D6 builds reads 100 lines up to and including it, so Home selects t151 and then t51, not t150 and t50. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The core holds the search"],"`Changed` in `crates/mu-model/src/edge.rs` gets `Search` and `Around`."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D6 adds Search and Around as variants of Changed in the form of the pictures, but at head the pictures are a StatePart inside Changed::Parts, and the requirement names the search as a part of one change. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The index is a contentless FTS5 table in the journal file"],"`COPY_SUFFIX` becomes a function of that format."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D4 names COPY_SUFFIX as the one tie of the move to the format 1, but at head the move also checks the old file with Chain::V1, which refuses any format but 1, and writes a literal .format-1.part. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The search view of the terminal client"],"The entries `search`, `search-kinds` and `search-worlds` go into `crates/mu-tui/src/registry.rs`."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D7 puts the three entries in the registry of mu-tui alone, but a [keys] or [keys.modal] layer is checked against ENTRY_NAMES of mu-config with its key contexts, so Alt+S and F2 bindings are refused. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","1. One match rule"],"change the two tests that type `/fon` to type `/isconn` and to expect `disconnect`"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | Task 1.3 changes two tests that type /fon, but at head five tests depend on the loose match of /fon, and task 1.2 forbids any other change of an expected value. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","1. One match rule"],"add `the_words_in_another_order`, `two_words_on_two_lines`"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | Task 1.2 adds the test the_words_in_another_order, but a test of that name exists at head and asserts that the words in another order match. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The journal"],"Covers: A search finds each line of the journal; Each character stands for itself"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The scenarios of `Each character stands for itself` and the case rule never reach the FTS5 index: the tests of 3.2 run on the memory journal that the test support sets, and 2.3 covers the requirement with three tests that decide none of its scenarios. A defect in the quoting of a window with `"` or in the fold of the pieces for a query with an uppercase letter passes every planned test. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The journal"],"`a_search_gives_what_the_match_rule_gives` of I1 as a property test"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The property test of I1 names no strategy. A strategy of random strings almost never makes a word of 3 characters that a line holds, so the index path, the start `after`, an uppercase query and a step below the count of candidates can all stay untested while the test passes. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The index is a contentless FTS5 table in the journal file"],"WHERE line_index MATCH ?1 AND i.rowid < ?2"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The start `after` has no enforcement point on the index path. D4 gives the one statement `i.rowid < ?2 ORDER BY i.rowid DESC`, and 2.3 says only that `FileJournal::search` uses the index. A read after a number with a word of 3 characters has no planned statement and no planned test on the file journal. The scenario `The lines after a line` uses an empty query, so it takes the walk path. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/line-search/spec.md","Requirement: A call examines a limited count of lines"],"IF it reaches that count, THEN it SHALL stop and give the lines that it found, with `next` as the number of the last line that it examined."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | At the equality of the step the requirement gives two values of `next`. A read whose last examined row is both row `step` and the last row of the journal reaches the count, so `next` is that row. It also did not stop before the end, so `next` is 0. No planned test reads exactly `step` rows, so either choice passes. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/line-search/spec.md","Requirement: The lines come in pages"],"IF the limit is above 200, THEN the call SHALL fail with `invalid_argument`."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The limit of a call is tested on one side only. The scenario refuses 201, and no test asks for 200 lines, so a check written as `>= 200` passes every planned test. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The call `SearchLines`"],"or the kind `LINE_KIND_UNSPECIFIED`"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D5 refuses the kind `LINE_KIND_UNSPECIFIED`, but no scenario states it and 3.1 plans tests only for scenarios. A value that no enum name has, such as 7, decodes as an integer in proto3, and the design does not say whether the server refuses it. So the handler can read either value as `both` and no test fails. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A client asks for more lines of a search"],"A search SHALL hold at most 1000 lines, and a request for more past that SHALL make no call."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The cap of 1000 lines of a search is tested only from exactly 1000. Each call asks for 100 lines, so a search that holds 950 lines and asks for more can hold 1050. A step that the server ends early and that the core goes on with can also pass 100 lines. Neither D6 nor a task gives the limit of a call near the cap. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The search row holds the search text"],"The search text SHALL hold at most 1024 bytes, and a character past that SHALL NOT go into it."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The 1024-byte cap of the search text is tested only with ASCII letters typed one at a time. The code that the view reuses has no cap: the history search appends with `push_str`. A wide character that crosses byte 1024, a paste past the cap, and `/search` with a longer text are not tested. A cap made with `String::truncate(1024)` panics when byte 1024 falls inside a character. |
| R-15 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I6: No field of a span, a metric or a log line holds the query."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | I6 is tested only on the success path. `the_query_stays_out` sends a query that the server accepts. The refusal of a query over 1024 bytes and a failed search of the journal are the paths where the server writes an error. The handler already writes the text of a journal error to stderr for a restore. |
| R-16 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The trait `Journal` gets `search`"],"`plain` stays in `mu-core`, because the client gets the plain text from its own walk of the same code in `mu-config`."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The client needs the plain text of a line, and D3 keeps `plain` in mu-core, so the client gets a second plain-text walk next to the existing one. The server and the client can then match different text. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: The call `SearchLines`"],"runs `Journal::search` through the helper `blocking`"] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D5 runs the search through the helper blocking, but that helper is private to the store module and maps a panic to a WriteError of a write. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: The documentation and the model"],"the row of `SearchLines` in the table of the calls."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D9 and task 3.4 add SearchLines to the table of the calls, but the one table of server-and-clients.mdx lists the calls for the configuration. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: The core holds the search"],"When the answer comes, the core drops it if a newer search waits, and it sends the request of the slot."] | resolved | resolved in round 3 from fixed 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The one slot that the search and the lines around a line share has two edges that no scenario covers and `## Not covered` does not list. In the first, a search answer comes while a request for the lines around a line waits. If the core drops that answer, the search loses lines, which the requirement forbids. In the second, a call fails while a newer search waits in the slot. Then the wait can be sent or dropped, and the reason can be shown or not. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/search.rs",290] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  | scope? beyond-scope 0.63; severity? should-fix 0.68 | The one waiting slot holds one target, so a request of one state replaces the waiting request of the other. With search `d` out, search `dr` waiting, and then Enter on a row (around), `ask` sets waits to Around. The answer of `d` is dropped, the core sends the around call, and the search `dr` is never sent: the search keeps the rows from before `d` under the text `dr` and says it does not read. The reverse (around out, around again, then a search) loses the second around the same way. The search view reaches the first case: Enter calls `around` while the rows of the earlier search still show. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/search.rs",216] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  | severity? should-fix 0.70 | When the first (older) call of the lines around a line ends while a search waits, `answered` sends the waiting search and drops the continuation of the around step, so the call with `after` equal to the event is never made and the lines around a line say they do not read. Input: around the event 50 of alpha/aria, then a search before the first answer, then the answer with the events 50 and 49. |
| R-22 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/journal-migration/spec.md","Requirement: A migration never replaces a copy"],"The server SHALL change neither file."] | fixed | 4ac8ba98b7c3cfbfd2974ff3b7dc495d14735205 | 3 |  |  | The move checkpoints the -wal file of the old journal into it before it compares the copy. So when a crashed server left frames in j.db-wal and a foreign j.db.format-<n> exists, the server exits 1 with j.db changed and its -wal file removed, though the requirement says it changes neither file. The order dates from the format 1 move, and this change extends it to every file of the format 2, the format that users run today. |
| R-23 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/search-view/spec.md","Requirement: Typed text searches while the user types"],"The list SHALL keep its rows until the first lines for the new text come."] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  | severity? should-fix 0.75 | The core drops the rows of the search before at the first answer of a new search text, also when that answer holds no line and the read goes on. So the list shows `searching` before any line of the new text came. Input: a journal of 30,000 lines of alpha/aria where `a drake` is the newest line and `a dragon` the oldest; the list shows both for `dra`; the user types `g`. The first call examines 20,000 rows, gives no event and a `next`, and the list loses both rows until the second call gives `a dragon`. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/search-view/spec.md","Requirement: The view reads older and newer lines from the journal"],"WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them."] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | A move to the oldest loaded line of the lines around a line loads nothing while the first newer side still reads. The view asks once, around_more drops the ask because a read of Around runs, and the newer answer ends the step with no older call, so the selection sits on the oldest line with older lines in the journal. |
| R-25 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",850] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | the_pane_stays gives the pane three lines on a 24-row screen, so the pane cannot scroll: a scroll or a jump to the chosen line keeps the anchor at the bottom and the same rows. A wrong Enter that scrolls the pane passes the test. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The newest search wins"] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | the requirement 'The newest search wins' is PARTIAL: The sentence 'WHEN that call ends, the core SHALL drop its answer, and it SHALL call the server for the newest search only' fails on: search `d` (out), search `dr` (waits), around on a row, then the answer of `d`. The core drops the answer and sends only the around call; `dr` is never called (ver-1). |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The core reads the lines around a line"] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | the requirement 'The core reads the lines around a line' is PARTIAL: The sentence 'the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it' fails on: around the event 50, a search before the first answer, then the answer. The core sends the search and never the call with after equal to 50 (ver-2). A second around that waits is also lost when a search request replaces it in the slot (ver-1). |
| R-29 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A migration never replaces a copy"] | fixed | 4ac8ba98b7c3cfbfd2974ff3b7dc495d14735205 | 3 |  |  | the requirement 'A migration never replaces a copy' is PARTIAL: The sentence 'The server SHALL change neither file.' fails for a format 2 j.db whose j.db-wal holds frames that a crashed server left, beside a j.db.format-2 that holds keep. migrate() runs PRAGMA wal_checkpoint(TRUNCATE) at line 278 and closes the old file at line 286. Only then does it compare the copy, at lines 291 to 298, so the exit 1 comes after the WAL frames have gone into j.db and the -wal file has been removed. Each scenario and its test hold, because the fixtures have no WAL. |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The entry search opens the search view"] | fixed | 0d34057eb95991665bb4a1d6f84439cc2ea215fa | 3 |  |  | the requirement 'The entry search opens the search view' is PARTIAL: The code holds for each scenario. The scenario `Another key opens the view` has no test that fails without its behavior: its GIVEN is a [keys] table in clients/global.toml, which check_keys of mu-config must accept for `search`. The test applies a config reply with bind_keys and skips that check, so `modal("search")` in ENTRY_NAMES breaks the scenario with every test green. Add a test that check_keys accepts `"alt+s" = "search"` in the panes. |
| R-31 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Typed text searches while the user types"] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | the requirement 'Typed text searches while the user types' is PARTIAL: The sentence says: The list SHALL keep its rows until the first lines for the new text come. Input: rows `a dragon` and `a drake` for `dra` in a journal of 30,000 lines where `a dragon` is the oldest; the user types `g`. The first call stops at its step of 20,000 rows with no line and a `next`, and Search::take clears the lines, so the list shows `searching` before the first line of `drag` comes (ver-1). Both scenarios hold and are tested. |
| R-32 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Enter shows a line among the lines around it"] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | the requirement 'Enter shows a line among the lines around it' is PARTIAL: The code holds: modal_run opens the lines around with kinds All and touches no pane. The scenario The pane stays has no test that fails when Enter scrolls the pane: the pane of the_pane_stays holds three lines and cannot scroll (ver-2). |
| R-33 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The view reads older and newer lines from the journal"] | fixed | 28593229924e130d8ea64396cf973fa47ae6b6ff | 3 |  |  | the requirement 'The view reads older and newer lines from the journal' is PARTIAL: The sentence says: WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them. Input: the lines around t250 of t1..t300; the older side answers, Home selects t151 while the newer side still reads; around_more drops the ask and the newer answer ends the step, so no older lines load (ver-1). The scenarios Older lines and Newer lines than the search are tested. |
| R-34 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The kinds and the scope have modal entries"] | fixed | 0d34057eb95991665bb4a1d6f84439cc2ea215fa | 3 |  |  | the requirement 'The kinds and the scope have modal entries' is PARTIAL: The code holds: both entries are in the group Modal and are modal in ENTRY_NAMES. The scenario Another key for the kinds starts from clients/global.toml, but another_key_for_the_kinds gives the client the binding through bind_keys, past the context check of crates/mu-config/src/layer.rs:427; with search-kinds as plain in ENTRY_NAMES the file is refused and every test still passes. Add a test that loads [keys.modal] with "f2" = "search-kinds" through mu-config (or a mu-cli client test with the file). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261218-135428.315.yaml | 7222b6595191c8ae83112f9921736213b9890660 | sha256:3874f28192a27a6a9714b363c6b89a0088b54785f2e27b206d6be5851defb9af |
| .changes/unreleased/Changed-20261218-135429.351.yaml | 4ead078e5fe21781a46c7fa5526f7baa7f03c7f9 | sha256:cb357c9c92484176f144f1986d6618a2f53a6c41b1ab6ce7ce94496812447575 |
| Cargo.lock | cb7762d081b57586667ad8ca284e45cbfb665ef8 | sha256:72f11bfc39761f65206d329163f5361a4d6822c21782ab20ea2b406f53abdd19 |
| Cargo.toml | b03bcca24a35f28a81c7a64f32f10dee77c71ba2 | sha256:bc04f82d0eacb2ba2cf3119a3faf1801e5f55556a24ea220ab214037a4ed1498 |
| architecture/model.c4 | 097463f959b01c81f3982bf8068ea7aa7061c907 | sha256:6029a3524758f8a5dfabc341800c02c8d4af4a708159e3d8f0676c41dcc31eae |
| crates/mu-cli/tests/client.rs | dcdf197b25eb16f1657a801ae8d59b22c6ece062 | sha256:0eb68369841648e00ef68d1bce60947d1b70c8cd51073e4a324a8f068c3a7a4f |
| crates/mu-cli/tests/fixtures/journal-format-2.db.hex | a342d565ca01aead1c34c20993ff9500992a7ff2 | sha256:38020f084b88cd1ea82b0295a60d885e9ed1eb720d20741afcdcb1cf4c39af16 |
| crates/mu-cli/tests/journal.rs | bbfeae7163b87dc90f81d11b19c37d34429afe67 | sha256:3608c0414c17de29b83950b7c68fae2674bb91c5b9b4c92a70a00c1412d5d2ef |
| crates/mu-cli/tests/journal_migration.rs | c98db33c177a39faa9b924d37bf2e392425b4c04 | sha256:4536f42a7bb29017b14388d2695ab99d042b37e63bd0eaae0e7d6c45658c1725 |
| crates/mu-cli/tests/screen_text.rs | dcd5696317c25788d388d1097fda2a6233b384de | sha256:e8b2336733552ecec5e40cef044cceea433731e5f38632b264abb2dd85bd1956 |
| crates/mu-cli/tests/search.rs | b5116aa00248bbd5f5b88c3f2607b64bfaba6b1f | sha256:bf97697e406c5de75a9b617a6900c1b0402d035f6f2c4264d438a8aea62be1a4 |
| crates/mu-cli/tests/telemetry.rs | b4a26a7c3e78bc883f883dac9bb67ac46ba746ef | sha256:d0e6d71fffe34ccd883c89e630578e45c712538c3ab3e392a56c5f40f4d5aaeb |
| crates/mu-cli/tests/telemetry_engine.rs | 804ac0f99290ae4880deea15437156d561cb7a1a | sha256:5fd31b347ba5107f793ed3ecf59d48b46abd459d7b39593977cf8a539732fa90 |
| crates/mu-cli/tests/workspace_boundary.rs | 90f2f7e653d56b005d2265819c3e8510a6e8cca7 | sha256:9e2730fec0959176fa8497f05397f287f8af6ab73698f62df9f303535df319fe |
| crates/mu-client/src/client.rs | 93c5f746fbde2cad2bbcc3c348f2c2e57f74bdd1 | sha256:125d74adc02d209b3bb7e4d6cd7e003131fecde5da9a0d18cae0283307c001f8 |
| crates/mu-config/src/ansi.rs | 775ead88735cdd8d14b631a68fc6437692276727 | sha256:54d52f88cc46cb2b6816fc5ca7dbca1de090d4c8b61b5eb7efa1506c32dca3a4 |
| crates/mu-config/src/entries.rs | 3af170dd62207cd1f1534fa0b480aa746a0b5ba6 | sha256:4b59d6ac743bd33252302af4be5e6c564f8468e18c2c3dcaa336a8b01d3a0aa4 |
| crates/mu-config/src/lib.rs | c1711f0686caad0fbccddc8798bfd0f87ac67200 | sha256:079d5b94ff7b7de3aec7893c1ba0f51bcd0bd3eef8892c4510e37c56f3adc63b |
| crates/mu-config/src/matching.rs | dbdb6126a86491691cf8b05acfa60e6755e03515 | sha256:5f490e10114b1f1be4c1054940ff9d82518715d773d72f4d2e9b5cc6dfba1150 |
| crates/mu-config/tests/ansi.rs | dee6f5779da9dc90851763845f3158cb8082fe5e | sha256:441bed7fd41052ce7694081e0dad26d153d11ccb8aefe371b2fde1e9d3de12de |
| crates/mu-core/src/journal.rs | b7ccceaf57da4681c7292841a205b13606ef1c46 | sha256:aae43a2fe6794c22a71f0123a6c229bde3045a1f7f9c5bcc44bb4929d892ebc3 |
| crates/mu-core/src/journal/contract.rs | b175bae09dc257d7f42697909f822e737b43829d | sha256:66008ee1e8beaead1f7673b394b8347a2b01d85b61be7991bead5e9c67d5fe50 |
| crates/mu-core/src/journal/file.rs | 01db51b77cb3f994bacbe9adf07b7f7b503b22e6 | sha256:2757763362de08a5e9b14f961c78a58e86165d2a1e53fb451823837ad6423ebf |
| crates/mu-core/src/journal/migrate.rs | a5771707546557e5e20f02da010e23c5c5baa097 | sha256:77378a5c2e37dd673916cabfc2b6a5b6fd9af2b261ceb18a4a969fa8952035c7 |
| crates/mu-core/src/lib.rs | 60f07d8eab2a71a760c664a95eb37f1ffc04db62 | sha256:4df7a0fe08bb7ad6e73263d39ea337660951e4f1ad19e3a8d01a269e9db41dab |
| crates/mu-core/src/player_names.rs | 45d3d128d170367cf3a0390a4ebd45dfee7e5c6c | sha256:a664d706b92172344b45092ef36be5eba766555c3556af953545419bcfbbb5ac |
| crates/mu-core/src/rules.rs | f68c997cf6832a29e3115b01a07846768b3df6ce | sha256:4bf04d9247b1ac42110106eccefeb55c367b23937130d17e00638921ee917070 |
| crates/mu-core/src/session.rs | 715de3d6d1ce160e04a25246c7f564e81b97b2fd | sha256:fd05ff01d5973d9bb7cab0bf162e001927b0acefcd5f1ec9d7cb9ba1c7d19eea |
| crates/mu-core/tests/support/mod.rs | 7e2a13ea1263e12573acd7c7cdd0142b30f7b4ba | sha256:79e329cf22973427fed9c8da2e12f475880a769cc15249015768eec9b943c9f2 |
| crates/mu-model/Cargo.toml | cb7370ae0579e95ddabd26db31df3dab319bba89 | sha256:f77b694e9afaae003c1c42bd84ba373e1b3aa6083bc31eef26e4db6ff5052a35 |
| crates/mu-model/src/calls.rs | c04d448be062c56c6ca414cf7510cc3c581bca6f | sha256:00359dae81633d49c862435e3e5fcf4ae0b5e7a8986b1bd14b38da2b8d37557c |
| crates/mu-model/src/core.rs | a0e9d11a08a5309c252cfce084c55c822313507b | sha256:1c5ec49ac88ac1e7891bf0ef9d4e8387cc680a15729337987538b911741830cf |
| crates/mu-model/src/edge.rs | 2d2ced9b33745eac2034bdc084c5887bdeba385f | sha256:8075ad1e67c505d6c4b088f6ca2c55b1d4d9eb7da134b131db10029c61ac2105 |
| crates/mu-model/src/input.rs | eb41de36763a25e9a017284c934fc7759eb5f6ef | sha256:73eb2ce15cfc789cfae1ca7c6bbc8708620b16efbd6b2e989d5bc3c52efef565 |
| crates/mu-model/src/lib.rs | 4d1e92a46fe4b6fc4e338237e4fc7488439abcf9 | sha256:a1ba2ab71c12d290e64cda3db237a67e685b0427a53656999cf505e391035076 |
| crates/mu-model/src/outbox.rs | bb3298c1c1ec3cc5c5f6ca2e8816366978d29997 | sha256:4af40e42e5638689bdf1d8d44eea8af38d144d07411ea4149d17e0428432d2d2 |
| crates/mu-model/src/rank.rs | b8c8df58fb64807b16b86bead3574ab0769c9a00 | sha256:95ee9b4027fb033f62ca8ba1bf732a491d5912e36fd8b719e73c0943efd7c7ce |
| crates/mu-model/src/server.rs | b2a3f2fc85e3948e11d08e4c692dfa2c8966324a | sha256:162df69a6c78f4235c734edc805e569bede6c52f2dc43544e4a3ab969c85ac47 |
| crates/mu-model/src/state.rs | fe35106771db896cb4be614653736a9349136dd8 | sha256:6fb1011b385d97532792f73581e450fe6ed4dddadc534598f341be5afc6c03aa |
| crates/mu-model/src/state/search.rs | 607d675dfeb88831058069ce5622f694017bdab8 | sha256:1bf1899ba314fda5f606c9ee9ae1f44c7a0eec3e9a2b80fab6dd1972b4de5b16 |
| crates/mu-model/tests/changes.rs | 2a925daa23b583a9f163e41defdd5b2f09f84880 | sha256:b73991adb1afbb5cb9aacbc5cab490cd3a783091aac2fed4cee7dfc54f0e5076 |
| crates/mu-model/tests/search.rs | e1576b1d9900262a79d67379ca62041bf234960e | sha256:79cb59198cdcb455a9c147a94c91149f1b11d815831ccc0cf0830157625fc05f |
| crates/mu-model/tests/support/mod.rs | 0f654cabf240bb2abf55f5b905d10537eb6d5a96 | sha256:a2aae4aee61acff01ee40b342865d7c8e0d18360539b68f5708f4c85c5835fec |
| crates/mu-proto/proto/mu/v1/portal.proto | c1ff195966f8b0dea7bcb51b31de4c2446ba3fba | sha256:f0775f0338f7a17ac98f050b4b5c2738a164150fa3d1b1b8a142a514a8f140cf |
| crates/mu-server/src/images.rs | 44f00f21fd3a12dcdd4b5636243477d2d44ecb42 | sha256:36746a9c84308d283af30266e7aa950d56f5b1eb0523de85932496d74e46c17e |
| crates/mu-server/src/images/tests.rs | ff75f276a6e760616ab254539309d45a03548807 | sha256:2bbcf49f7de7b0367b368050d88d9142d352e7d553337fb1f40a208f20707593 |
| crates/mu-server/src/service.rs | 2746ed0a8365159a99fe9e2a5f9cf636a67c2d08 | sha256:c5b82b3d3d4c6e9fc262cfb699a9d776b1c7fd781c558286dcad198dc781d6a8 |
| crates/mu-server/tests/store.rs | 5d49e73ffcc62390c95e10b54bbb2b4ec29ce47b | sha256:981ab08ce7d731e8d1047d1655b2e86efa7410e91ef07d32b40ea8a01c892507 |
| crates/mu-tui/Cargo.toml | 611ab5722ee645d9c5283855090720828036ec7e | sha256:1ccc5bd6ba9d1b7474e47b7a56680886ba8acff4683f6150e4a9d28eac845a22 |
| crates/mu-tui/src/entry_view.rs | 74b139e6f767c5e99452d4bee0c93fd3eaa50d29 | sha256:212da1160b70cc34f26e9389e2504759a10439869476fd89cb8606af7632f544 |
| crates/mu-tui/src/history_search.rs | fd83defbb2f6b06f5c6e8f5e06eeb579aebbc902 | sha256:845d71e30844b03ffd05250ca8c6350e94052606480d39bfc28580454054929f |
| crates/mu-tui/src/keymap.rs | 6d62d6fb8d8d2e27644382108a40ca424e0a82a9 | sha256:5626d8dbe70901ea1d81df9e6882c147ce74488d76eaa67dcfaff0a7682b53a5 |
| crates/mu-tui/src/lib.rs | 85c6401bf42c67d0235c2601ec4278266d371172 | sha256:e79a281f14e1d09a035ab7c32155f7d4683ba0d94ae5dc97824abe9cdb6d6ac9 |
| crates/mu-tui/src/modal.rs | 3e0401d755176ac52f85390be7a2f8c53a74ed52 | sha256:fd042dbbef46592389045051233069bc58dbb713d024f015ff365a0678b56345 |
| crates/mu-tui/src/model.rs | ea8905555e9246b2e9eef5a1a4f389f27c78ed91 | sha256:12200f30343ad20c78b6cf09a063bcc0c9b16702e3ebe13c37807cbe42804a39 |
| crates/mu-tui/src/pane.rs | 295ce52604229135f42594ae402c1343a62e11f9 | sha256:fc14abadc7ecab9cf7227c8d651cc7499d749b3df3754b2d287a86b86ec1747f |
| crates/mu-tui/src/registry.rs | 7d2c25b4a202747ece818f2551d2c5240edb0787 | sha256:9bfd6782049799584741c6caedd01b9717a555d48095fc106ca68e5b1c1d3aa7 |
| crates/mu-tui/src/run.rs | 37130eedd4eeb5e130e20d4b94a7d4389721b79d | sha256:0ea8496cf5f30bd54e1824c9443a05b6a68258b0a23074bd0c4dc566882e9bcc |
| crates/mu-tui/src/search_view.rs | c15b124bdf8458c640ffbb4ec7dbc27786e4deea | sha256:f550b45d92341049c6346fbbf0c83bc99cc842ab50c9e94be63fbb17da56c11b |
| crates/mu-tui/src/update.rs | 7cd4c1f801372a60162bdf589972421ec321d934 | sha256:f1fc8caeaa37c21cb413ac5c6ebaf72a2e8f5822f1cb6f96682db7ba6128ab0c |
| crates/mu-tui/src/view.rs | 2e45b1ad1116a7518b873e51bae026e994a05eab | sha256:d5e083cb861817964f8aa959f5abf4560ea59b66fbdc22aaadba3d60e50777f5 |
| crates/mu-tui/tests/app.rs | f863abe9180267811f8c0fe96c85f75b5b0b818a | sha256:0b979187950ed917c37f55e4fcfb0a6182132056382f12c2d8f12346fda41aeb |
| crates/mu-tui/tests/history_search.rs | 3c53d704547b040063659d9b4b37e3b4147520c9 | sha256:b96aae347e0515cdef0b78f0125fe363ee3045c50d0b0243d146b8ed72358b12 |
| crates/mu-tui/tests/search_view.rs | d0c01ddeafcf784445cc5eb2c4c71b6f064f2c55 | sha256:9a300067314ade4a785d6667af9465116b4e6f5582078b58897f421395a59251 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | f3fa15a20328a3f6ee7c0ebc39213a532b68e144 | sha256:3406f340b6e4d96c8fdca8824b760530f6711180ad0a5c31f2f9671aab9d3e95 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 31a2d4be2c028d4ab86cfa13d064d63dc9568151 | sha256:eeeb37179b99e96b8a340ba3d904b3d1a2ff0c6a141c7fc6b2b0edd8772d0a7b |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | 83dc906227fa0991a3f8e1cc129f73a2271d4cd0 | sha256:ca60bc3864180e4500c010be2300851ca33b81300098a47ef10f63b5cda5062a |
| crates/mu-tui/tests/support/client.rs | a6251e5046845cd72b24144d225259e65e2337e5 | sha256:dc0cb73e17c194834cf85067417e2c0cfb1ef850046b4060b395dc2a507ba330 |
| crates/mu-tui/tests/update.rs | 4f0a85a5f5f3e85ead06a67e402e3e6eec87400f | sha256:5a8662cba6a8b3a6a1299f1461940a88b4fb313e57fec514b63d8763b92682c1 |
| deny.toml | 1db0100ee7c7f7a140222b9767361b9711646c5e | sha256:abb28f29931889079632414451a82f00ff47644ad5007163eea4c34d27c0bcb2 |
| docs/src/content/docs/architecture/server-and-clients.mdx | e9b21a616b829407eb452bd7d1e5fc8a00f2ee7f | sha256:a4ac940a8e3212f5a8f0f71ef94d69335dfed5b64406ed1bf3fe13605f79ed06 |
| docs/src/content/docs/architecture/terminal-client.mdx | 5cf0eded774007c7a044934c6f5cd523d78b5cff | sha256:a6d0ea09c792d4b6e527ed22721c7972063b35e016e3497662456d152e2a1d45 |
| docs/src/content/docs/decisions/input-editor.md | 41fe42df31bfd2b7014c14c05c0a68e2199a30c3 | sha256:34a759f208abe7695fc3eedf68f9397d636488d8fab7c6ffcf71bf247bcbcece |
| docs/src/content/docs/decisions/journal-storage.md | e4b56a8daa218ea293db73c85d027379a509135d | sha256:26be6fa47187781f5b6ca8e7aa327eb4f857deb3fd34138ef7c5e4b8a9b0a82a |
| docs/src/content/docs/guides/client.md | 8d478de9ca1cfbd95daf2f2cee4e8cd3673e8a7e | sha256:5087de222daca37b945b43abda7cba7978f8a918e2929a591d7ec736ddeec48a |
| docs/src/content/docs/guides/first-run.md | dc077840148ec824c79256af05a46c1a4109ff15 | sha256:587949e57d44c51bf797f88c20139e1a2416d74a11062ce7acdacb401c1dfed2 |
| docs/src/content/docs/guides/journal-backup.md | 494408b9cb84c83b6ef10c005d233ee5abc01ad8 | sha256:b05413f55c3865992e56f36dd8596c5a66dce87caaeb18a20903ee6fcddba2fe |
| openspec/changes/search/.openspec.yaml | 6fc48fb3720f285f33ff37ab121782d397597c5e |  |
| openspec/changes/search/clarify.md | d13a0c13f37ec9d898a2932dda5db39c2665f036 |  |
| openspec/changes/search/design.md | 1ce5f29dfe04b28d5980a98b6f54b2860c539009 |  |
| openspec/changes/search/explore.md | b2d4036cdbccd6a2291da10a90e29f0523285d1d |  |
| openspec/changes/search/proposal.md | 1d2ee609375b11afd6c50af690edd219d89b74f1 |  |
| openspec/changes/search/specs/client-model/spec.md | 7094befee4b4e983bf26e4e0d39315a2fd090b90 |  |
| openspec/changes/search/specs/command-completion/spec.md | 0dd9e060b840cb72e05e29f3df054f4115b12d7b |  |
| openspec/changes/search/specs/entry-view/spec.md | d59f9596795632fbfc27c8e7c5ee86398667847c |  |
| openspec/changes/search/specs/event-journal/spec.md | 6e22d420d13493d67ab735608eeca66bb39b8420 |  |
| openspec/changes/search/specs/history-search/spec.md | 612e5e9b17e3ee47e32333024ec86db36a9745b7 |  |
| openspec/changes/search/specs/journal-migration/spec.md | 7550ff9b2419af0c875e0980aae1677f461ff114 |  |
| openspec/changes/search/specs/line-search/spec.md | 5f78217a36341144da12bbb4053fba00ed1f24dc |  |
| openspec/changes/search/specs/search-view/spec.md | 17e1db3d978d8a84635e1a9002bb132bae434598 |  |
| openspec/changes/search/specs/telemetry/spec.md | a4cda1087f2796461f36244279660f148ca075f3 |  |
| openspec/changes/search/specs/text-match/spec.md | 3ff620a20ae01f06500c9dfbb22b1d13160930f7 |  |
| openspec/changes/search/tasks.md | sha256:3824cbb3d90d52f4161f06176e3f0f52953c9d3c37e9e592790f34477ff4d993 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-18)

Verdict approve at head 69e48faba75b7137b91e1fa00014406c46ff69c7.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
