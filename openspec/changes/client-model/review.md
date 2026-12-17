---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-17T13:05:13+00:00
head: c6e0a1e82543d237edfce70fd303f09e377751b8
round: 8
next_id: 29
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
| R-28 | verify | blocker | in-change | the requirement 'An edit of the layout has one owner' is PARTIAL: The code holds: State::set_focus drops the edit before it moves the focus, so the layout from before the edit goes back under alpha/aria. But the scenario 'The focus moves during an edit' has no test that fails without that behavior. a_move_of_the_focus_ends_an_edit compares the layout of beta/bryn, which is on the screen after the move, with the layout from before the edit. Both worlds share one layout there, so a core that put the layout back under beta/bryn passes too (ver-1). The other four scenarios are covered. | review > requirement — "An edit of the layout has one owner" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-27 | verify | should-fix | in-change | The test of the scenario 'The focus moves during an edit' checks the layout on the screen after the move, and that is the layout of beta/bryn. The Rig has no world layout, so both worlds share one layout, and the test cannot tell whether the core put the layout back under alpha/aria. Suppose State::set_focus called drop_edit after focus_on. Then the layout from before the edit would go to beta/bryn, and with a world layout for alpha/aria that world would keep the edited layout. This test would still pass. The old test a_focus_move_ends_arrange_mode_and_puts_the_layout_back in crates/mu-tui/tests/arrange.rs has the same gap, and says so in its comment. | crates/mu-model/tests/layout_edit.rs:31 — "assert_eq!((snapshot.edit, &snapshot.layout.layout), (None, before));" | In a_move_of_the_focus_ends_an_edit, give alpha/aria a world layout of its own in the configuration of the Rig. After the move, also assert that beta/bryn shows its own layout. Then give the focus back to alpha/aria, and assert that its layout is the one from before the edit. |  |  | false-test |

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
| 3 | plan | check | ce5e16aee6534cf7971c5eb18ba39e57152f1397 | 64615834e8bd6648520dc113a691a4d9a1495d05c4aeddf1fd50646056498d46 | 7d90cd1ad7ec | approve | 0 | 0 | 0 | 0 |  |
| 4 | plan | check | 4f28d6694e75a8558fa5205b8d24e2551c4f146c | 5f561c998207ee18d69b968bfec5210adf139e19a0d347aaab2e9093fd8e0733 | 7d90cd1ad7ec | approve | 0 | 0 | 0 | 0 |  |
| 5 | implementation | pass | db94f312be06b86f5a231ddc2bcf6b8ba0340d52 | d2d7ee84c778b455f0371a9fde73daddee86d9a8364b24b9f73a00001650120e | decb166a2a20 | changes-requested | 5 | 0 | 0 | 0 |  |
| 6 | implementation | retry | d48a737ce9653c03776b84c04d89413d3d3f45ef | 635d12803650b350a09b44d56610c542d5a84df1e8837b1ae8c1d0b974253963 | decb166a2a20 | changes-requested | 1 | 0 | 1 | 20 |  |
| 7 | implementation | retry | 4646883c148ef1be95721d97ddc21bdf02ef6885 | fba10d76d325067cf19e52d09cec6ffb9c6bc433c2e5f51e62cc0b33f1bb664f | decb166a2a20 | changes-requested | 0 | 0 | 2 | 0 | escalated: the operator picks spec, code or test |
| 8 | implementation | pass | c6e0a1e82543d237edfce70fd303f09e377751b8 | 1b75616378a1bcd5c321e03b1849616959b7ad9dd0e8e5bc337e331da32f5f93 | 377b5b185231 | changes-requested | 2 | 0 | 0 | 2 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The verbs take the client rules from the client library | MET | crates/mu-cli/src/client.rs:175 — "match mu_tui::run(core, mu_model::system_ms, drive).await {"; crates/mu-cli/src/config_verb.rs:220 — "let file = mu_model::layout_file(&reply.layout);"; crates/mu-cli/src/layout_verb.rs:339 — "let file = mu_model::layout_file(&layout.plan);"; crates/mu-cli/src/client.rs:79 — "mu_client::within(wait, call)"; crates/mu-cli/tests/source_rules.rs:69 — "const TUI_PARTS: [&str; 1] = ["run"];"; crates/mu-cli/tests/source_rules.rs:883 — "[tui_hit(1, "mu_tui::layout_file")]"; crates/mu-cli/tests/source_rules.rs:891 — "[tui_hit(1, "mu_tui::system_ms")]"; crates/mu-cli/tests/source_rules.rs:598 — ".flat_map(\|(name, text)\| scan(&format!("crates/mu-cli/{name}"), text, Rules::MU_CLI))" |  | 8 |
| A snapshot gives the present state | MET | crates/mu-model/src/state.rs:248 — "revision: self.outbox.close(),"; crates/mu-model/src/state/lines.rs:96 — "newest: (self.end > self.first).then(\|\| self.end - 1),"; crates/mu-model/src/state/lines.rs:189 — "self.first = self.end;"; crates/mu-model/tests/snapshot.rs:68 — "fn a_pane_that_a_reset_cleared() {"; crates/mu-model/tests/snapshot.rs:111 — "assert_eq!((rig.pane("side"), with_the_id), (side, 1));" |  | 8 |
| A page gives lines by their number | MET | crates/mu-model/src/state/lines.rs:230 — ".saturating_sub(u64::from(count.min(PAGE_MAX)))"; crates/mu-model/src/state/lines.rs:354 — "let Some(pane) = self.get(id).filter(\|_\| count > 0) else {"; crates/mu-model/src/state/lines.rs:22 — "pub const CAPACITY: usize = 100_000;"; crates/mu-model/tests/lines.rs:87 — "assert_eq!(world.lines(Some(12), 5), each(10..=11));"; crates/mu-model/tests/lines.rs:93 — "assert_eq!(world.lines(None, 5000), each(1000..=1999));" |  | 8 |
| The newest page holds the unfinished line | MET | crates/mu-model/src/state/lines.rs:333 — "pane.unfinished = None;"; crates/mu-model/src/state/lines.rs:359 — "unfinished: pane.unfinished.clone().filter(\|_\| before.is_none()),"; crates/mu-model/tests/lines.rs:148 — "(Some("HP: 10>".to_owned()), each([0]))"; crates/mu-model/tests/lines.rs:160 — "(None, vec![(1, "You rest.".to_owned())])" |  | 8 |
| A line has a kind and no part of the theme | MET | crates/mu-model/src/state.rs:565 — "self.push_to(key, owner, LineKind::Notice(level), &text.into());"; crates/mu-model/src/state/lines.rs:334 — "let owner = owner.world().filter(\|_\| pane.key.owner == Owner::All);"; crates/mu-model/tests/lines.rs:171 — "(LineKind::Notice(Level::Warning), "unknown command /nosuch")"; crates/mu-model/tests/lines.rs:188 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));" |  | 8 |
| Each change has the next revision number | MET | crates/mu-model/src/outbox.rs:178 — "self.revision += 1;"; crates/mu-model/src/state.rs:234 — "end(&mut self.outbox, &\|part\| differs(part, &seen, &self.seen));"; crates/mu-model/tests/changes.rs:53 — "assert_eq!(numbers, [revision + 1, revision + 2]);"; crates/mu-model/tests/changes.rs:86 — "assert_eq!(rig.changed(), []);"; crates/mu-model/tests/changes.rs:531 — "prop_assert_eq!(state, want);" |  | 8 |
| New lines come with their text | MET | crates/mu-model/src/outbox.rs:99 — "parts.append(&mut self.made);"; crates/mu-model/src/outbox.rs:159 — "let last = self.changes.back_mut().filter(\|_\| !self.closed);"; crates/mu-model/tests/changes.rs:97 — "assert_eq!(changed[0], parts(&[west, east].map(StatePart::Pane)));"; crates/mu-model/tests/changes.rs:110 — "let want = [(west, "one"), (east, "one"), (west, "two"), (east, "two")];"; crates/mu-model/tests/changes.rs:122 — "assert_eq!(got, [Some((rig.main(ARIA), vec!["one", "two", "three"]))]);" |  | 8 |
| Each other change names its parts | MET | crates/mu-model/src/state.rs:582 — "StatePart::Notices => a.status != b.status \|\| a.alert != b.alert,"; crates/mu-model/src/state.rs:203 — "let due = now < self.now \|\| self.next_end().is_some_and(\|end\| end <= now);"; crates/mu-model/tests/changes.rs:154 — "[parts(&[StatePart::Worlds, StatePart::Focus])]"; crates/mu-model/tests/changes.rs:192 — "assert_eq!((rig.changed(), rig.snapshot().alert), (vec![], warning));"; crates/mu-model/tests/changes.rs:175 — "assert_eq!(rig.changed(), [parts(&[StatePart::Configuration])]);" |  | 8 |
| The load of a journal gives one change for its lines | MET | crates/mu-model/src/state.rs:171 — "(true, true) if is_event => self.outbox.gather(),"; crates/mu-model/src/server.rs:116 — "self.outbox.gather_panes();"; crates/mu-model/src/load.rs:52 — "let count = \|seq: u64\| seq.saturating_add(1).saturating_sub(self.first);"; crates/mu-model/tests/load.rs:27 — "(vec![parts(&[StatePart::Load])], vec![parts(&end)])"; crates/mu-model/tests/load.rs:37 — "assert_eq!(rig.snapshot().load, Some(LoadInfo { read: 2, all: 3 }));"; crates/mu-model/tests/load.rs:152 — "parts(&[StatePart::Worlds, StatePart::Returned])," |  | 8 |
| The cause of a notice decides when it comes during a load | MET | crates/mu-model/src/server.rs:116 — "self.outbox.gather_panes();"; crates/mu-model/src/outbox.rs:100 — "parts.extend(got.intersection(&self.gathered));"; crates/mu-model/src/state.rs:174 — "self.flush(Outbox::flush_load);"; crates/mu-model/tests/load.rs:136 — "assert_eq!((during, rig.changed()), (vec![], vec![parts(&end)]));"; crates/mu-model/tests/load.rs:86 — "assert_eq!(lines, [Some((main, vec!["unknown command /nosuch"]))]);"; crates/mu-model/tests/load.rs:120 — "assert_eq!(lines, [Some((main, vec![notice]))]);" |  | 8 |
| A call does not wait for the listener | MET | crates/mu-model/src/drive.rs:147 — "let Taken { effects, change } = port.take();"; crates/mu-model/src/drive.rs:154 — "listener.changed(change);"; crates/mu-model/tests/drive.rs:100 — "assert_eq!((first, focus.as_deref()), (1, Some(ARIA)));"; crates/mu-model/tests/drive.rs:119 — "assert_eq!(receiver.recv().await, Some((1, 1, Some(BRYN.to_owned()))));"; crates/mu-model/tests/drive.rs:134 — "assert_eq!(revisions, (1..=last).collect::<Vec<_>>());" |  | 8 |
| A text runs a command or goes to the world in focus | MET | crates/mu-model/src/commands.rs:277 — "let sent = match command::parse(text, text.len()) {"; crates/mu-model/src/texts.rs:39 — "self.session.at_mut(index).record(text);"; crates/mu-model/tests/commands.rs:42 — "assert_eq!(rig.core.history(ARIA.to_owned()), ["look"]);"; crates/mu-model/tests/commands.rs:91 — "(Sent::Taken, Some(BRYN))"; crates/mu-model/tests/commands.rs:102 — "Some(notice(Level::Warning, "unknown command /nosuch"))"; crates/mu-model/tests/commands.rs:114 — "assert!(alert.text.contains("the line goes nowhere"), "{alert:?}");" |  | 8 |
| A client adds its own commands | MET | crates/mu-model/src/commands.rs:236 — "Self::Own(_) => Checked::Entry(EntryCall { name, arg }),"; crates/mu-model/src/commands.rs:334 — "let given = arity(entry.arg(), given.map(str::to_owned), &shown)?;"; crates/mu-model/tests/commands.rs:124 — "assert_eq!(rig.send("/scroll-top"), Sent::Entry(call));"; crates/mu-model/tests/commands.rs:134 — "Some(notice(Level::Warning, "/scroll-top takes no argument"))"; crates/mu-model/tests/commands.rs:146 — "Some(notice(Level::Warning, "unknown command /scroll-top"))"; crates/mu-model/tests/commands.rs:156 — "["editor-next", "focus-next"]" |  | 8 |
| A refused text waits for the client | MET | crates/mu-model/src/texts.rs:146 — "let held = world.history_mut().end_walk().unwrap_or(typed);"; crates/mu-model/src/texts.rs:96 — "&format!("{reason}{}", in_history(kept)),"; crates/mu-model/tests/texts.rs:36 — "assert_eq!(rig.take_returned(&[(ARIA, "three")]), [pair(ARIA, "one")]);"; crates/mu-model/tests/texts.rs:49 — "assert_eq!(returned(&with_a_refusal()), [ARIA]);"; crates/mu-model/tests/texts.rs:78 — "assert_eq!((rig.changed(), returned(&rig)), (vec![], vec![]));"; crates/mu-model/tests/texts.rs:93 — "[vec!["down".to_owned()], vec!["gone".to_owned()]]"; crates/mu-tui/tests/update.rs:5258 — "assert_eq!(model.input_of("alpha/aria").as_deref(), Some("hi"));" |  | 8 |
| The core walks the history of a world | MET | crates/mu-model/src/texts.rs:161 — "history.older(\|\| draft).map(str::to_owned)"; crates/mu-model/src/texts.rs:166 — "self.history_mut(world)?.newer()"; crates/mu-model/tests/texts.rs:135 — "(Some("two".to_owned()), Some("draft".to_owned()))"; crates/mu-model/tests/texts.rs:173 — "Rig::new().core.older(ARIA.to_owned(), "draft".to_owned())," |  | 8 |
| A text and a walk name their world | MET | crates/mu-model/src/texts.rs:37 — "let index = self.session.find_shown(&id);"; crates/mu-model/src/texts.rs:160 — "let history = self.history_mut(world)?;"; crates/mu-model/tests/commands.rs:53 — "(Some(ARIA), vec![])"; crates/mu-model/tests/commands.rs:67 — ""no world is named alpha/aria, so the line goes nowhere""; crates/mu-model/tests/texts.rs:147 — "(Some("/focus beta/bryn"), None)" |  | 8 |
| An edit of the layout has one owner | PARTIAL | crates/mu-model/src/layouts.rs:75 — "if self.layouts.edit().is_none_or(\|edit\| edit.id != id) {"; crates/mu-model/src/state.rs:396 — "self.drop_edit()"; crates/mu-model/tests/layout_edit.rs:50 — "assert_eq!(plans, [with_side(&before).file()]);"; crates/mu-model/tests/layout_edit.rs:120 — "(before, Some(second))"; crates/mu-model/tests/layout_edit.rs:31 — "assert_eq!((snapshot.edit, &snapshot.layout.layout), (None, before));" | The code holds: State::set_focus drops the edit before it moves the focus, so the layout from before the edit goes back under alpha/aria. But the scenario 'The focus moves during an edit' has no test that fails without that behavior. a_move_of_the_focus_ends_an_edit compares the layout of beta/bryn, which is on the screen after the move, with the layout from before the edit. Both worlds share one layout there, so a core that put the layout back under beta/bryn passes too (ver-1). The other four scenarios are covered. | 8 |
| The interface holds only owned values | MET | crates/mu-cli/tests/source_rules.rs:72 — "const INTERFACE: [&str; 2] = ["src/core.rs", "src/edge.rs"];"; crates/mu-model/src/core.rs:88 — "pub fn send(&self, world: Option<String>, text: String, mode: SendMode) -> Sent {"; crates/mu-cli/tests/source_rules.rs:1330 — "assert_eq!(interface_hits("src/core.rs", text), ["send(text): &"]);"; crates/mu-cli/tests/source_rules.rs:1342 — "assert_eq!(interface_hits("src/core.rs", text), ["changes: impl"]);"; crates/mu-cli/tests/source_rules.rs:1404 — "assert_eq!(hits, Vec::<&Hit>::new());" |  | 8 |
| The core counts the changes for the listener | MET | crates/mu-model/src/telemetry.rs:15 — ""monotonic_counter.mu.client.changes" = 1_u64,"; crates/mu-model/src/telemetry.rs:21 — ""histogram.mu.client.listener.duration" = took.as_secs_f64() * 1000.0,"; crates/mu-cli/tests/client_library.rs:569 — "(Some(1), Some(1), 2)"; crates/mu-cli/tests/client_library.rs:613 — "assert!(!metrics.contains("secret"), "{metrics}");" |  | 8 |
| An older line takes the theme in use | MET | crates/mu-tui/src/window.rs:79 — "LineKind::Notice(level) => {"; crates/mu-tui/src/window.rs:73 — "LineKind::Game \| LineKind::Echo(Sender::Player) => (line.text, spans_of(&line.runs)),"; crates/mu-tui/src/window.rs:287 — "self.look = look;"; crates/mu-tui/src/model.rs:574 — "self.panes.draw_with(&self.theme, &self.caps);"; crates/mu-tui/tests/app.rs:4411 — "vec![Color::Magenta; 26]"; crates/mu-tui/tests/app.rs:4424 — "assert_eq!((before, after), (red.clone(), red));"; crates/mu-tui/tests/app.rs:4440 — "vec!["!!!! unknown command".to_owned(), command]" |  | 8 |
| The alert bar and the statusline notice do not come back | MET | crates/mu-model/src/server.rs:72 — "self.replay_notices();"; crates/mu-model/src/state.rs:485 — "push_to(panes, outbox, key, owner, kind, &kept.text().into());"; crates/mu-model/src/server.rs:306 — "self.notice(Level::Error, &format!("{world}: {reason}"));"; crates/mu-model/src/texts.rs:93 — "self.keep_notice("; crates/mu-tui/tests/update.rs:2511 — "(1, false),"; crates/mu-tui/tests/update.rs:2526 — "&& top.contains("2 lines that waited"),"; crates/mu-tui/tests/update.rs:2613 — "count(&rows, \|row\| row == support::error("alpha/aria: boom"))," |  | 8 |
| The sub-models of the terminal client keep their fields private | MET | crates/mu-cli/tests/source_rules.rs:331 — "if rules.private_fields && name == "struct" {"; crates/mu-cli/tests/source_rules.rs:1080 — "files.iter().any(\|(name, _)\| *name == file),"; crates/mu-cli/tests/source_rules.rs:1098 — "let sub_models = ["session", "layout_set", "notices", "lines"];"; crates/mu-cli/tests/source_rules.rs:1110 — "[field_hit(file, "focus")]" |  | 8 |
| The terminal client changes its model without the view | MET | crates/mu-cli/tests/source_rules.rs:79 — "const VIEW_USERS: [&str; 2] = ["src/run.rs", "src/lib.rs"];"; crates/mu-cli/tests/source_rules.rs:146 — "parts: Parts::Forbidden(&["view"]),"; crates/mu-cli/tests/source_rules.rs:988 — "let hits: Vec<Hit> = mu_tui_sources()"; crates/mu-cli/tests/source_rules.rs:1001 — "[view_hit("src/update.rs", "crate::view")]" |  | 8 |
| The crate of the screen rules links no terminal | MET | crates/mu-model/Cargo.toml:16 — "mu-client = { path = "../mu-client" }"; crates/mu-cli/tests/workspace_boundary.rs:152 — ""mu-model","; crates/mu-cli/tests/workspace_boundary.rs:900 — "forbidden_crate("mu-model", "ratatui")"; crates/mu-cli/tests/workspace_boundary.rs:1352 — ".filter(\|library\| links(&graph, "mu-model", library))" |  | 8 |
| The terminal client reaches the server through the screen rules | MET | crates/mu-tui/Cargo.toml:21 — "mu-model = { path = "../mu-model" }"; crates/mu-cli/tests/workspace_boundary.rs:28 — "("mu-tui", &["mu-config", "mu-model"]),"; crates/mu-cli/tests/workspace_boundary.rs:50 — "("mu-tui", &["mu-client", "mu-proto"]),"; crates/mu-cli/tests/workspace_boundary.rs:789 — "assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-client"));"; crates/mu-cli/tests/workspace_boundary.rs:886 — "assert_eq!(violations(fixture.root()), forbidden("mu-model", "mu-tui"));" |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A client rule from the terminal client | crates/mu-cli/tests/source_rules.rs: a_client_rule_from_mu_tui_is_reported | covered | pass | 8 |
| A client rule in a group of imports | crates/mu-cli/tests/source_rules.rs: a_grouped_use_of_a_client_rule_is_reported | covered | pass | 8 |
| An import of each name | crates/mu-cli/tests/source_rules.rs: a_glob_of_mu_tui_is_reported | covered | pass | 8 |
| Another name for the terminal client | crates/mu-cli/tests/source_rules.rs: a_rename_of_mu_tui_is_reported | covered | pass | 8 |
| Another name inside a group | crates/mu-cli/tests/source_rules.rs: a_self_rename_in_a_group_is_reported | covered | pass | 8 |
| A part that the verbs can name | crates/mu-cli/tests/source_rules.rs: the_allowed_parts_of_mu_tui_pass | covered | pass | 8 |
| The writer of a layout file from the terminal client | crates/mu-cli/tests/source_rules.rs: the_writer_of_a_layout_file_from_mu_tui_is_reported | covered | pass | 8 |
| The clock from the terminal client | crates/mu-cli/tests/source_rules.rs: the_clock_from_mu_tui_is_reported | covered | pass | 8 |
| The source as it is | crates/mu-cli/tests/source_rules.rs: source_of_mu_cli_keeps_its_rules | covered | pass | 8 |
| A world with lines | crates/mu-model/tests/snapshot.rs: a_world_with_lines | covered | pass | 8 |
| No world | crates/mu-model/tests/snapshot.rs: no_world | covered | pass | 8 |
| A pane with no line | crates/mu-model/tests/snapshot.rs: a_pane_that_a_reset_cleared | covered | pass | 8 |
| A pane that the layout hides and shows again | crates/mu-model/tests/snapshot.rs: a_hidden_pane_keeps_its_id | covered | pass | 8 |
| A world without the focus gets a line | crates/mu-model/tests/snapshot.rs: an_unseen_world | covered | pass | 8 |
| The newest lines | crates/mu-model/tests/lines.rs: the_newest_lines | covered | pass | 8 |
| The lines before a line | crates/mu-model/tests/lines.rs: the_lines_before_a_line | covered | pass | 8 |
| Fewer lines than the client asks for | crates/mu-model/tests/lines.rs: fewer_lines_than_the_count | covered | pass | 8 |
| The oldest lines are gone | crates/mu-model/tests/lines.rs: the_oldest_lines_are_gone | covered | pass | 8 |
| A page before the oldest line | crates/mu-model/tests/lines.rs: a_page_before_the_oldest_line_is_empty | covered | pass | 8 |
| A page before the first line | crates/mu-model/tests/lines.rs: a_page_before_line_0_is_empty | covered | pass | 8 |
| A page with no line | crates/mu-model/tests/lines.rs: a_count_of_0_gives_an_empty_page | covered | pass | 8 |
| A large page | crates/mu-model/tests/lines.rs: a_page_holds_at_most_1000_lines | covered | pass | 8 |
| A line number past the end | crates/mu-model/tests/lines.rs: a_number_past_the_end | covered | pass | 8 |
| A pane that the core does not hold | crates/mu-model/tests/lines.rs: an_unknown_pane_has_an_empty_page | covered | pass | 8 |
| The numbers after a reset | crates/mu-model/tests/lines.rs: the_numbers_go_on_after_a_reset | covered | pass | 8 |
| A prompt | crates/mu-model/tests/lines.rs: a_prompt_is_the_unfinished_line | covered | pass | 8 |
| The line after a prompt | crates/mu-model/tests/lines.rs: the_next_line_removes_the_prompt | covered | pass | 8 |
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 8 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 8 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 8 |
| Two changes | crates/mu-model/tests/changes.rs: two_changes_have_two_numbers | covered | pass | 8 |
| A snapshot includes a change that the listener did not get yet | crates/mu-model/tests/changes.rs: a_snapshot_holds_a_waiting_change | covered | pass | 8 |
| A state from a snapshot and the later changes | crates/mu-model/tests/changes.rs: a_snapshot_and_the_later_changes_give_the_state | covered | pass | 8 |
| A command that changes nothing | crates/mu-model/tests/changes.rs: a_command_with_no_effect_gives_no_change | covered | pass | 8 |
| A line in two panes | crates/mu-model/tests/changes.rs: a_line_in_two_panes | covered | pass | 8 |
| The first line of a new pane | crates/mu-model/tests/changes.rs: a_line_in_two_panes | covered | pass | 8 |
| Lines that wait for the listener | crates/mu-model/tests/changes.rs: waiting_lines_are_one_change | covered | pass | 8 |
| Two lines in two panes | crates/mu-model/tests/changes.rs: two_lines_in_two_panes_are_four_changes | covered | pass | 8 |
| A snapshot between two lines | crates/mu-model/tests/changes.rs: a_snapshot_closes_a_change | covered | pass | 8 |
| The focus moves | crates/mu-model/tests/changes.rs: a_move_of_the_focus_names_its_parts | covered | pass | 8 |
| A prompt changes | crates/mu-model/tests/changes.rs: a_prompt_names_its_pane | covered | pass | 8 |
| The theme changes | crates/mu-model/tests/changes.rs: a_theme_names_the_configuration | covered | pass | 8 |
| A notice goes after its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 8 |
| A notice shows until its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 8 |
| A journal with 3 events | crates/mu-model/tests/load.rs: a_load_gives_one_change_at_its_end | covered | pass | 8 |
| A refused text during the load | crates/mu-model/tests/load.rs: a_refused_text_during_a_load | covered | pass | 8 |
| A snapshot during the load | crates/mu-model/tests/load.rs: a_snapshot_counts_the_load | covered | pass | 8 |
| A load between two snapshots | crates/mu-model/tests/load.rs: a_snapshot_after_the_load_counts_it | covered | pass | 8 |
| The first line after the load | crates/mu-model/tests/load.rs: the_first_line_after_the_load | covered | pass | 8 |
| A hint about a line of the journal | crates/mu-model/tests/load.rs: a_hint_about_a_line_of_the_journal_waits_for_the_end | covered | pass | 8 |
| A command during the load | crates/mu-model/tests/load.rs: a_notice_during_a_load_names_a_pane_that_the_load_filled | covered | pass | 8 |
| An edit that the load ended | crates/mu-model/tests/load.rs: the_notice_of_an_edit_that_a_load_ended_comes_with_its_text | covered | pass | 8 |
| A listener that does not return | crates/mu-model/tests/drive.rs: a_call_returns_while_the_listener_waits | covered | pass | 8 |
| A listener that takes a snapshot | crates/mu-model/tests/drive.rs: a_listener_takes_a_snapshot | covered | pass | 8 |
| A line for the game | crates/mu-model/tests/commands.rs: a_line_goes_to_the_world_in_focus | covered | pass | 8 |
| A command that every client has | crates/mu-model/tests/commands.rs: a_shared_command_runs | covered | pass | 8 |
| A bad command | crates/mu-model/tests/commands.rs: an_unknown_command_is_refused | covered | pass | 8 |
| No world has the focus | crates/mu-model/tests/commands.rs: a_line_with_no_world_is_refused | covered | pass | 8 |
| A command of the client | crates/mu-model/tests/commands.rs: an_entry_of_the_client_comes_back | covered | pass | 8 |
| An argument that a command of the client does not take | crates/mu-model/tests/commands.rs: an_entry_of_the_client_takes_no_argument | covered | pass | 8 |
| A command that another client has | crates/mu-model/tests/commands.rs: an_entry_of_another_client_is_unknown | covered | pass | 8 |
| The matches of a command | crates/mu-model/tests/commands.rs: the_matches_hold_both_tables | covered | pass | 8 |
| The server refuses a line | crates/mu-model/tests/texts.rs: a_refused_text_goes_to_the_editor | covered | pass | 8 |
| A client that missed the change | crates/mu-model/tests/texts.rs: a_snapshot_names_a_returned_text | covered | pass | 8 |
| A refused text of a world that left the list | crates/mu-tui/tests/update.rs: a_returned_text_waits_in_an_editor_of_the_layout_of_its_world | covered | pass | 8 |
| A second take | crates/mu-model/tests/texts.rs: a_second_take_gives_nothing | covered | pass | 8 |
| Two refusals before one take | crates/mu-model/tests/texts.rs: two_worlds_in_one_take | covered | pass | 8 |
| One step back and forward | crates/mu-model/tests/texts.rs: a_walk_gives_the_draft_back | covered | pass | 8 |
| No older text | crates/mu-model/tests/texts.rs: an_empty_history_gives_no_text | covered | pass | 8 |
| The focus moved before the line came | crates/mu-model/tests/commands.rs: a_line_goes_to_the_world_of_its_editor | covered | pass | 8 |
| A line of a world that left the list | crates/mu-model/tests/commands.rs: a_line_of_a_world_that_left_the_list_is_refused | covered | pass | 8 |
| The focus moved before a step of the history | crates/mu-model/tests/texts.rs: a_walk_is_in_the_named_world | covered | pass | 8 |
| An edit that the client saves | crates/mu-model/tests/layout_edit.rs: an_edit_ends_with_a_save | covered | pass | 8 |
| An edit that the client gives up | crates/mu-model/tests/layout_edit.rs: an_edit_ends_with_no_save | covered | pass | 8 |
| The focus moves during an edit | crates/mu-model/tests/layout_edit.rs: a_move_of_the_focus_ends_an_edit | partial | pass | 8 |
| A late step during a new edit | crates/mu-model/tests/layout_edit.rs: a_late_step_leaves_a_new_edit | covered | pass | 8 |
| A late step | crates/mu-model/tests/layout_edit.rs: a_late_step_changes_nothing | covered | pass | 8 |
| A borrowed argument | crates/mu-cli/tests/source_rules.rs: a_borrowed_argument_is_reported | covered | pass | 8 |
| A generic call | crates/mu-cli/tests/source_rules.rs: a_type_parameter_is_reported | covered | pass | 8 |
| A stream as a result | crates/mu-cli/tests/source_rules.rs: a_stream_is_reported | covered | pass | 8 |
| A field with a type of the API | crates/mu-cli/tests/source_rules.rs: a_field_of_the_api_is_reported | covered | pass | 8 |
| The interface as it is | crates/mu-cli/tests/source_rules.rs: the_interface_of_mu_model_holds_owned_values | covered | pass | 8 |
| A line and a move of the focus | crates/mu-cli/tests/client_library.rs: a_change_is_counted | covered | pass | 8 |
| The text of a line stays out | crates/mu-cli/tests/client_library.rs: no_metric_holds_a_text | covered | pass | 8 |
| A change of the theme changes an older line | crates/mu-tui/tests/app.rs: a_change_of_the_theme_changes_an_older_notice | covered | pass | 8 |
| A change of the theme leaves the text of a game | crates/mu-tui/tests/app.rs: a_change_of_the_theme_leaves_a_game_line | covered | pass | 8 |
| A longer leader wraps an older line again | crates/mu-tui/tests/app.rs: a_longer_leader_wraps_again | covered | pass | 8 |
| A Reset after a dismiss | crates/mu-tui/tests/update.rs: a_reset_after_a_dismiss | covered | pass | 8 |
| A Reset while lines wait | crates/mu-tui/tests/update.rs: a_reset_while_lines_wait | covered | pass | 8 |
| A failed connect after a Reset | crates/mu-tui/tests/update.rs: a_failed_control_comes_back_after_a_reset | covered | pass | 8 |
| The sub-models keep the rule | crates/mu-cli/tests/source_rules.rs: sub_models_of_mu_tui_keep_their_fields_private, sub_models_of_mu_model_keep_their_fields_private | covered | pass | 8 |
| An open field is reported | crates/mu-cli/tests/source_rules.rs: an_open_field_is_reported | covered | pass | 8 |
| An open field of a tuple struct is reported | crates/mu-cli/tests/source_rules.rs: an_open_field_of_a_tuple_struct_is_reported | covered | pass | 8 |
| An open method passes | crates/mu-cli/tests/source_rules.rs: an_open_method_passes | covered | pass | 8 |
| The source of mu-tui keeps the rule | crates/mu-cli/tests/source_rules.rs: source_of_mu_tui_names_no_view | covered | pass | 8 |
| A path to the view is reported | crates/mu-cli/tests/source_rules.rs: a_path_to_the_view_is_reported | covered | pass | 8 |
| The view in a group of imports is reported | crates/mu-cli/tests/source_rules.rs: the_view_in_a_group_is_reported | covered | pass | 8 |
| A path from a parent module is reported | crates/mu-cli/tests/source_rules.rs: a_super_path_to_the_view_is_reported | covered | pass | 8 |
| Another name for the view is reported | crates/mu-cli/tests/source_rules.rs: another_name_for_the_view_is_reported | covered | pass | 8 |
| The event loop names the view | crates/mu-cli/tests/source_rules.rs: the_event_loop_names_the_view | covered | pass | 8 |
| A variable with the name of the view passes | crates/mu-cli/tests/source_rules.rs: a_variable_named_view_passes | covered | pass | 8 |
| A terminal crate in the screen rules | crates/mu-cli/tests/workspace_boundary.rs: model_to_ratatui_fails | covered | pass | 8 |
| The crates that the screen rules link | crates/mu-cli/tests/workspace_boundary.rs: mu_model_links_no_terminal | covered | pass | 8 |
| An edge to the client library | crates/mu-cli/tests/workspace_boundary.rs: tui_to_client_fails | covered | pass | 8 |
| A test that names the client library | crates/mu-cli/tests/workspace_boundary.rs: a_test_of_the_tui_names_the_client | covered | pass | 8 |
| An edge from the screen rules to the terminal client | crates/mu-cli/tests/workspace_boundary.rs: model_to_tui_fails | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked`
- exit 0: `cargo nextest run -p mu-cli --test screen_text --locked`
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-model --test lines --locked`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(prompt)'`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked`
- exit 0: `cargo nextest run -p mu-model --locked`
- exit 0: `cargo nextest run -p mu-model --test changes --locked`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(names)'`
- exit 0: `cargo nextest run -p mu-model --test load --test changes --locked`
- exit 0: `cargo nextest run -p mu-model --test commands --test changes --locked`
- exit 0: `cargo nextest run -p mu-model --test texts --test changes --locked`
- exit 0: `cargo nextest run -p mu-model --test drive --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --test resume --locked`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check && mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_change_is_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=no_metric_holds_a_text)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_borrowed_argument_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_client_rule_from_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_field_of_the_api_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_glob_of_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_grouped_use_of_a_client_rule_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_path_to_the_view_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_rename_of_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_self_rename_in_a_group_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_stream_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_super_path_to_the_view_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_type_parameter_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_variable_named_view_passes)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_of_a_tuple_struct_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_method_passes)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=another_name_for_the_view_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=source_of_mu_cli_keeps_its_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=source_of_mu_tui_names_no_view)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_model_keep_their_fields_private)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_tui_keep_their_fields_private)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_allowed_parts_of_mu_tui_pass)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_clock_from_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_event_loop_names_the_view)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_interface_of_mu_model_holds_owned_values)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_view_in_a_group_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_writer_of_a_layout_file_from_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=a_test_of_the_tui_names_the_client)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=model_to_ratatui_fails)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=model_to_tui_fails)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=mu_model_links_no_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=tui_to_client_fails)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_command_with_no_effect_gives_no_change)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_line_in_two_panes)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_move_of_the_focus_names_its_parts)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_prompt_names_its_pane)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_snapshot_and_the_later_changes_give_the_state)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_snapshot_closes_a_change)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_snapshot_holds_a_waiting_change)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_theme_names_the_configuration)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=an_expired_notice_names_the_notices)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=two_changes_have_two_numbers)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=two_lines_in_two_panes_are_four_changes)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=waiting_lines_are_one_change)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_line_goes_to_the_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_line_goes_to_the_world_of_its_editor)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_line_of_a_world_that_left_the_list_is_refused)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_line_with_no_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_shared_command_runs)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_entry_of_another_client_is_unknown)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_entry_of_the_client_comes_back)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_entry_of_the_client_takes_no_argument)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_unknown_command_is_refused)'`
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=the_matches_hold_both_tables)'`
- exit 0: `cargo nextest run -p mu-model --test drive --locked -E 'test(=a_call_returns_while_the_listener_waits)'`
- exit 0: `cargo nextest run -p mu-model --test drive --locked -E 'test(=a_listener_takes_a_snapshot)'`
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_late_step_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_late_step_leaves_a_new_edit)'`
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_move_of_the_focus_ends_an_edit)'`
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=an_edit_ends_with_a_save)'`
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=an_edit_ends_with_no_save)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_count_of_0_gives_an_empty_page)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_game_color_is_a_run)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_line_names_its_owner)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_notice_has_its_kind)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_number_past_the_end)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_page_before_line_0_is_empty)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_page_before_the_oldest_line_is_empty)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_page_holds_at_most_1000_lines)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_prompt_is_the_unfinished_line)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=an_unknown_pane_has_an_empty_page)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=fewer_lines_than_the_count)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_lines_before_a_line)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_newest_lines)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_next_line_removes_the_prompt)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_numbers_go_on_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_oldest_lines_are_gone)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_hint_about_a_line_of_the_journal_waits_for_the_end)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_load_gives_one_change_at_its_end)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_notice_during_a_load_names_a_pane_that_the_load_filled)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_refused_text_during_a_load)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_snapshot_after_the_load_counts_it)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_snapshot_counts_the_load)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=the_first_line_after_the_load)'`
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=the_notice_of_an_edit_that_a_load_ended_comes_with_its_text)'`
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_hidden_pane_keeps_its_id)'`
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_pane_that_a_reset_cleared)'`
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_world_with_lines)'`
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=an_unseen_world)'`
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=no_world)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=a_refused_text_goes_to_the_editor)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=a_second_take_gives_nothing)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=a_snapshot_names_a_returned_text)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=a_walk_gives_the_draft_back)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=a_walk_is_in_the_named_world)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=an_empty_history_gives_no_text)'`
- exit 0: `cargo nextest run -p mu-model --test texts --locked -E 'test(=two_worlds_in_one_take)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_theme_changes_an_older_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_theme_leaves_a_game_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_longer_leader_wraps_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_control_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_after_a_dismiss)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_returned_text_waits_in_an_editor_of_the_layout_of_its_world)'`

## Dropped

None.

## Lens notes

- verify: Batch 1 read the read checks of tasks 7.1, 7.2, 7.3 and 7.5. Each document makes its statement: client-layers.md gives the Apple M4 Max machine and the times of a page of 200 lines, a snapshot and a change; its Screen rules row names mu-model only; workspace.md lists mu-model in the crate table; the Screen rules node of target-state.json has the type backend, which the legend names Built.
- verify: apply.json lists all 33 tasks as done, so there is no open-task finding.
- verify: The source of mu-cli names mu_tui only at crates/mu-cli/src/client.rs:175 (mu_tui::run). The clock and the layout writer come from mu_model (client.rs:175, config_verb.rs:220, layout_verb.rs:339). The time limit wraps mu_client::within (client.rs:79), the errors are mu_client::ClientError, and the configuration fetch is PortalClient::client_config.
- verify: Each probe test asserts the exact hit list, so a TUI_PARTS that also held layout_file, system_ms or timed, or an empty TUI_PARTS, fails one of them. The probes run the scan of the test file itself, which the requirement names as its subject; source_of_mu_cli_keeps_its_rules runs that scan on the real source of mu-cli.
- verify: R-24 is gone at head: Outbox::flush names the panes that the step made (outbox.rs:99) before their lines, and a_line_in_two_panes and two_lines_in_two_panes_are_four_changes now start with no pane of west or east and assert the change of the made panes and then the line changes. Without the made set, the change of the panes would come after the lines and changed[0] would fail.
- verify: R-26 is gone at head: Outbox::flush keeps the lines and adds the gathered panes that got lines to the first change (outbox.rs:100), so a line that no event adds comes with its text after a change that names its pane. a_notice_during_a_load_names_a_pane_that_the_load_filled asserts both changes, and each_line_comes_with_its_text excepts only lines of journal events.
- verify: During a load, a client call or a non-event input whose clock passes the end of a notice gives two changes: move_clock flushes the Notices part at state.rs:207-208, and the flush of the step then names the parts of the input. D5 says parts of one step go out as one change. This breaks no requirement of this batch, and the order still gives the present state, so it is a note only.
- verify: Read checks of tasks.md are for batch 1, so this batch wrote no unstated-document finding.
- verify: No new or changed test of this batch waits on another component: the tests of mu-model in this batch drive Core and Port directly, with a thread-local clock.
- verify: The row R-26 of prior.json (a new line of a pane that the load touched came with no text) is fixed at head: Outbox::flush names the pane first and then adds the line, and a_notice_during_a_load_names_a_pane_that_the_load_filled asserts the warning line with its text.
- verify: Wait in a_change_is_counted: Memory::run uses a current-thread runtime, and drive calls telemetry::heard right after listener.changed with no await between them. So both counts exist before the test task resumes on the second change. No race.
- verify: Wait in a_call_returns_while_the_listener_waits: the test waits for a signal that the listener sends from inside changed, so the listener holds the first change when the test calls the core. No race.
- verify: The scenario 'A command that changes nothing' and the other requirements outside this batch were not graded here.
- verify: R-25 (resolved) stays fixed: a_reset_after_a_dismiss, a_reset_shows_no_alert and a_failed_control_comes_back_after_a_reset now send a first Reset, so the second Reset makes Session::reset give true, and State::on_client clears the panes of the worlds and calls replay_notices.
- verify: The theme reaches the window through the real path in the tests: Client::apply_config feeds the configuration to the port, and the change reaches Model::set_theme through config.rs, Panes::draw_with and Window::set_look.
- verify: unlisted-edge: crates/mu-tui/src/lib.rs re-exports items of the view at the crate root (pub use view::{catalog_blocks, drawn_blocks, view}). A file such as src/update.rs can call crate::drawn_blocks without the module name view, and the rule of the view reports nothing. The requirement names the module only, so this is no defect.
- verify: The tests of the private fields and of the view probe the scanner in crates/mu-cli/tests/source_rules.rs. The requirements make that scanner the subject (The test of the source rules SHALL read each file as tokens), so these tests are not graded not-our-code.
- verify: Checked against the code: D1 (ALLOWED_EDGES, ALLOWED_DEV_EDGES and the ALLOWED_CRATES list of mu-model match the table and the list of D1; nucleo-matcher is off the list of mu-tui), D3 (the rule reads src/state of mu-model and src/model of mu-tui), and I6 (mu_model_links_no_terminal exists in its Enforced file). The source rule of the three files is gone from source_rules.rs, as the REMOVED requirement says.
- verify: The source of mu-tui names mu_client and mu_proto only in the #[cfg(test)] module of crates/mu-tui/src/window.rs, which only builds with the dev-dependencies.
- verify: Verification runs 1 (workspace_boundary) and 9 (source_rules) passed. All tasks of apply.json are done. This batch reads no read check.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"verify tasks.md 7.5 a read check holds `Verify by a read of`, a path in backticks, a colon and a statement"] | resolved | resolved in round 2 from fixed 92eabf372c18a38cbec38767e820ecce0d12b6d6 | 1 |  |  | spec_check.py: verify tasks.md 7.5 a read check holds `Verify by a read of`, a path in backticks, a colon and a statement |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The screen rules of the terminal client name no terminal and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed 92eabf372c18a38cbec38767e820ecce0d12b6d6 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The screen rules of the terminal client name no terminal and proposal.md marks nothing BREAKING |
| R-3 | 2 | 6 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Each type at the edge of this layer is one that a binding can carry: no stream, no borrowed data and no generic type."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The goal's rule that each type at the edge of the layer is one a binding can carry has no requirement, so nothing checks it at verify. |
| R-4 | 2 | 6 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The change measures the cost of the copy and records it."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? should-fix 0.61 | The proposal says the change records the measured cost of the copy, but no requirement and no read check carries the record; task 7.1 verifies with a cargo run only. |
| R-5 | 2 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D15: The counts of the listener"],"`mu_model` joins the list `CRATES` of the telemetry, so its events reach the exporter."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | D15 says that mu_model in CRATES makes its events reach the exporter, but CRATES feeds only the span layer; the metrics layer takes only the target mu::metrics. |
| R-6 | 2 | 6 | should-fix | in-change | next-change | ["artifact",["design.md","D1: The crate `mu-model` and its edges"],"`ALLOWED_CRATES` gets a list for `mu-model`: `futures`, `nucleo-matcher`, `proptest`, `tokio` and `tracing`."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? blocker 0.77 | D1 lists the third-party crates of mu-model without unicode-segmentation, but rank_words, which D1 moves to mu-model, splits graphemes with it; the boundary check then fails. |
| R-7 | 2 | 6 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Scenario: A state from a snapshot and the later changes"],"any order of events of the server and commands of the client"] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The property test of I1 and I2 is written in task 3.4, before the load (3.6), the commands (4.1, 4.2), the returned texts (4.4) and the edits (4.5) exist, and no later task widens its inputs. So it proves the scenario over server events only, and never runs a second Reset or a Resumed during a load, where D6 holds changes back. |
| R-8 | 2 | 6 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The state"],"The last one feeds a tick with a later time."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The test of the expiry feeds a tick at a time later than the end of the warning, which is inside the expired range. The time of the next expiry that the state gives to `drive` and the check that hides the notice must agree at the exact end; a test at a later time passes when they differ by one millisecond, and `drive` then wakes at a time when the notice still shows. |
| R-9 | 2 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: One type for the client, and one for the driver"],"pub fn lines(&self, pane: PaneId, before: Option<u64>, count: u32) -> Page;"] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | `lines` takes any `before` and any `count` from a client, but no planned test passes a `before` at or below the oldest kept number, `before` 0, or a count of 0. A window that scrolls to its top asks for exactly such a page after the core dropped old lines; a range from `before - count` to `before` that starts past its end panics under the lock of the core. |
| R-10 | 2 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A snapshot gives the present state"],"For each pane it SHALL hold the id, the number of the oldest line and the number of the newest line."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? blocker 0.62 | The snapshot gives the newest line number of each pane, but an empty pane has none: a new pane with no line, and a pane that a Reset cleared after line 9. No task fixes or tests the two numbers there, and D9 counts the scroll bar with them, so a newest number of `end - 1` underflows at 0. |
| R-11 | 2 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The numbers of the lines go on"],"A pane gets an id that the core does not use again."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | D7 says a pane id is never used again, and the window of D9 keys its copied lines by pane and number, with each pane counting from 0. No task names where a pane id is made, and no invariant or test covers it; a reused id after a change of the layout makes a window keep the lines of the old pane. |
| R-12 | 2 | 6 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: An edit of the layout has one owner"],"A step of an edit that ended SHALL change nothing."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | `a_late_step_changes_nothing` sends the late step while no edit runs. The requirement holds only if an ended id never names a later edit; the edge is a late step of an ended edit after the client began a new edit, which no test plans. |
| R-13 | 2 | 6 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/source_rules.rs",1103] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | The rule of the private fields on the real source guards only that the joined list of files is not empty. Extended to two folders, a wrong root or prefix for `mu-model` reads no file of `src/state` and the rule passes; the probe tests that task 3.1 names scan given text and do not read the folder. |
| R-14 | 2 | 6 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"It SHALL take the clock and the writer of a layout file from `mu-model`."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? blocker 0.63 | The requirement moves both the clock and the writer of a layout file out of `mu-tui`, and one list, `TUI_PARTS`, enforces both. Task 6.2 adds a probe for `layout_file` only, so `TUI_PARTS` left as `run` and `system_ms` passes every planned test. |
| R-15 | 2 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The listener of the terminal client is a bounded queue"],"The event loop then sees a gap in the numbers and takes a new snapshot, as the contract says."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | When the full queue of D10 drops a change with lines, the next change with lines adds to the end of a window that misses the dropped lines. The snapshot holds no text, so the window must also fetch the lines past its newest copy. `a_gap_takes_a_new_snapshot` names only the snapshot, and no test drops a change with lines and checks the window. |
| R-16 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: One type for the client, and one for the driver"],"`Setup`, `Port`, `Input`, `Effect`, `layout_file` and `plan_message` are the only public names that hold a type of `mu-proto`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/614; reason: The two copies exist today, and one shared copy needs a new dependency between crates, so it is its own change. |  |  |  | layout_file and plan_message of mu-tui move to mu-model, but mu-server already holds the same two conversions. The design does not collapse them. |
| R-17 | 2 | 6 | suggestion | in-change |  | ["artifact",["design.md","D6: The load of a journal holds its changes"],"A change that comes from a command or from an answer of the server goes out at once."] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  | severity? should-fix 0.63 | D6 sends a change from an answer of the server at once during a load, so a refusal notice line goes out while the requirement says no change for a line during a load; no scenario covers it. |
| R-18 | 2 | 6 | suggestion | in-change |  | ["artifact",["design.md","D5: Each change has one number, and a snapshot closes the open change"],"If these three conditions hold, new lines join the last change of the outbox:"] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | D5 joins lines only to the last change of the outbox, so lines that go to two panes alternate and give one change per line, while the requirement asks one change per pane. |
| R-19 | 2 | 6 | suggestion | in-change |  | ["artifact",["design.md","D2: One type for the client, and one for the driver"],"pub fn matches(&self, text: String, cursor: u32) -> Option<Matches>;"] | resolved | resolved in round 6 from fixed c3697898e476d3bddc1cab096a3dad5053f495e5 | 2 |  |  | `Core::matches` takes a byte cursor from any client, and the moved code slices the text at it. A cursor inside a character or past the end panics under the lock of the core. No scenario covers it, and `## Not covered` does not list it. |
| R-20 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: New lines come with their text"],"WHEN a pane gets lines, the core SHALL give the listener one change with the pane and the new lines."] | resolved | resolved in round 6 from fixed de944ede71654187030457d2cd5eb38253e260a1 | 5 |  | severity? should-fix 0.81 | The first line of an output other than `main` gives the listener no change with that line. The line makes the pane, the new pane is marked as a part, and the flush then drops the line and names the pane. So with the GIVEN of the scenario `A line in two panes`, the listener gets one change that names both panes and holds no text. The scenario `Two lines in two panes` gives three changes and not four. Both tests first send an extra line that the scenarios do not state, so they do not show it. |
| R-21 | 5 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D9: The terminal client holds a window of copied lines"],"Otherwise the window starts again at the new lines, and a read of an older line loads the page that holds it."] | resolved | resolved in round 6 from fixed 2f7997f35aef4b0a8a86ae4db3bcb705b0418ed1 | 5 |  |  | ver-1.1: D9 says that a window restarts at the new lines whenever they do not follow its last line. The code does that only for a window that reaches the newest line. A window of older lines stays where it is, and design.md does not record that exception.; ver-4.1: D9 says that a window starts again at new lines that do not follow its last line. The code has a third case that D9 does not name: a window that shows older lines stays where it is and takes only the new end number. |
| R-22 | 5 | 6 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",831] | resolved | resolved in round 6 from fixed 51f15ce9fb4ac11a4d46ba14868d78d8459d885e | 5 |  |  | The first move of a border drag can begin an edit on a core whose focus or configuration changed after the press, and the terminal client then shows the layout of the press there. Order of events: a press on a border in the layout of `alpha/aria`; the core moves the focus to `beta/bryn`, or applies a new configuration; the loop takes the mouse event before the change. `begin_edit` starts the edit on the new layout and syncs, and `drag_left` still gives the step that it built from the old layout to `show_edit`. After a move of the focus, `follow_focus` already dropped the drag, so the release ends nothing: the layout of `alpha/aria` stays on the screen of `beta/bryn`, the edit stays open, and the next drag or arrange save stores it. After a new configuration, the drag goes on, and its release saves the old layout over the new one. |
| R-24 | 5 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"New lines come with their text"] | resolved | resolved in round 8 from fixed 46ee6e44aff8db2bd4bbb3495e68468901ee6344 | 7 |  |  | the requirement 'New lines come with their text' is PARTIAL: The sentence "WHEN a pane gets lines, the core SHALL give the listener one change with the pane and the new lines" does not hold for the first line of an output other than `main`. Input: a layout with the outputs `west` and `east` that show `pages`, and one game line in `pages`. Result: one change that names the two panes, with no line. The tests of `A line in two panes` and `Two lines in two panes` send an extra line first, so they do not test the GIVEN of the scenarios. The join of waiting lines and the close by a snapshot hold. |
| R-25 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The alert bar and the statusline notice do not come back"] | resolved | resolved in round 6 from fixed 5f377cd67ec5027a2e2b46832f8055ff8e6a8b74 | 5 |  |  | the requirement 'The alert bar and the statusline notice do not come back' is PARTIAL: The code holds. Two scenarios have no test that fails without their behavior. The tests a_reset_after_a_dismiss and a_failed_control_comes_back_after_a_reset send one Reset to a client that got no event. Session::reset gives false for that first Reset, so State::on_client clears no pane and calls no replay_notices. The line from before the Reset just stays. The first test passes with a replay that puts the notice into the alert bar again, and with a refusal that is not kept. The second test passes when on_control_error calls hint in place of notice. No other test covers these: the tests with a real replay use errors of a list and assert nothing about the alert bar. To fix it, send one Reset or one game line at the start of each of the two tests, and of a_reset_shows_no_alert, as hint_does_not_come_back_after_a_reset does. |
| R-26 | 6 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/outbox.rs",93] | resolved | resolved in round 8 from fixed 46ee6e44aff8db2bd4bbb3495e68468901ee6344 | 7 |  | severity? should-fix 0.68 | While a journal loads, a new line that is no event of the journal comes with no text if the load already touched its pane. The flush moves such a line out of the lines and only names its pane. The requirement gives each pane that gets lines a change with the new lines, and the load requirement excepts only an event of the journal. Neither the specs nor design.md state this exception. Example: a Reset to 3 events, one line of alpha/aria, then the text /nosuch. The listener gets one change that names the notices and the pane, and no change with the warning line. |
| R-27 | 8 | 8 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/layout_edit.rs",31] | fixed | c576e572678b003338f91bab8f9093b140bbbe1d | 8 |  |  | The test of the scenario 'The focus moves during an edit' checks the layout on the screen after the move, and that is the layout of beta/bryn. The Rig has no world layout, so both worlds share one layout, and the test cannot tell whether the core put the layout back under alpha/aria. Suppose State::set_focus called drop_edit after focus_on. Then the layout from before the edit would go to beta/bryn, and with a world layout for alpha/aria that world would keep the edited layout. This test would still pass. The old test a_focus_move_ends_arrange_mode_and_puts_the_layout_back in crates/mu-tui/tests/arrange.rs has the same gap, and says so in its comment. |
| R-28 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An edit of the layout has one owner"] | fixed | c576e572678b003338f91bab8f9093b140bbbe1d | 8 |  |  | the requirement 'An edit of the layout has one owner' is PARTIAL: The code holds: State::set_focus drops the edit before it moves the focus, so the layout from before the edit goes back under alpha/aria. But the scenario 'The focus moves during an edit' has no test that fails without that behavior. a_move_of_the_focus_ends_an_edit compares the layout of beta/bryn, which is on the screen after the move, with the layout from before the edit. Both worlds share one layout there, so a core that put the layout back under beta/bryn passes too (ver-1). The other four scenarios are covered. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261216-205932.155.yaml | 9e0b9ae59f9319fe85e2957e9f01f81d147ba301 | sha256:01f1f28bce3e79a31955383f79492777d8d0491e5d32accda6499df3871be815 |
| Cargo.lock | 8161a55eae7f2a330dfab775a020b5b1ed7e115f | sha256:6d973274d86c1da3165061a1f13e2736fd146ec490d28cad67072b34b2a875fc |
| architecture/model.c4 | 10db0d6cd0bbe2390107223c5578621d4c8a6ece | sha256:cbdc17ad1d2bcfc0e7191115229e9ca773958d30b602117c3f153b8be38b252a |
| architecture/target-views.c4 | 8b9c0b299755b2fef375b6e156739ad6eebf7dec | sha256:f3aff5c097570b4341af10967345c32583ad24fa6053e8c43747da5be7f902b6 |
| architecture/target.c4 | 3bc10f27d8ee92b713f67f3a95b07b8af66fc625 | sha256:9ecbaf6d9c6312a11e19f3ae5a39802bc826e365ba1459fdc99fd629f314c2bb |
| architecture/views.c4 | 6036958c83d9362ba9ac601022279f7ede631658 | sha256:18bdcecacea883a77376999af716adcdaed0e31792d0ac3babdf0e2e429a4ff2 |
| crates/mu-cli/Cargo.toml | 9b9392647004c16f2a7c765e3f85ba39d4a97aed | sha256:cefd33f576a7229b2e994189f31b15ac58e8bd42d8c5a5ce71a2e4537764ed45 |
| crates/mu-cli/src/client.rs | e0637497caa0085e2ea99b207267cfd5d132fd9b | sha256:09c540fa2ec00aefa3eaeedcb95999f9761c4b401219739ddee9a4a236a89e01 |
| crates/mu-cli/src/config_verb.rs | ad25e046d2baeb37b51412a21780db2ab14c385e | sha256:d83481ed3f04a81f56444a4d5124e314fde80096b55d0b5c313ca3c1d264a127 |
| crates/mu-cli/src/layout_verb.rs | 0ac7f947aefb58194c1e6a247d240108960ec353 | sha256:f488579ae848d6ae68281f176d578f82c220b2a103046fd28710fc1bac67779d |
| crates/mu-cli/tests/client_library.rs | 047f5ac0779adc254955064b951a32cdf1a0b58d | sha256:4142915fd58d35a39df092e27e2b85d82d5b2725f2d554d9e1bc6cf0e90c44ca |
| crates/mu-cli/tests/fixtures/base/crates/mu-model/Cargo.toml | 5dc88772208195fefb9388cf73bf24fe1ca52b4e | sha256:9bf2f5f06bdb6831d1eeff32f0c6183c286b97cda8fc93e2f69dc1e87e60654d |
| crates/mu-cli/tests/fixtures/base/crates/mu-model/src/lib.rs | e69de29bb2d1d6434b8b29ae775ad8c2e48c5391 | sha256:e8b623dc1ffdcfd9da879d2c5db96a41735a834917647bbd2eca6ef4d53324bd |
| crates/mu-cli/tests/fixtures/base/crates/mu-tui/Cargo.toml | b021533e71703f513b5fdf332887a97ae1846641 | sha256:5445eb11014050047a6cba1dacdac7e4f6a3569a87bf946be95744dc3308b1a0 |
| crates/mu-cli/tests/layout.rs | 4bfc0d6357bf7e00d03f6df00c6ca3f26a67686e | sha256:a234db56373eab6d13ad464009939791925118349d34c4fa3f7221cbe2aeb969 |
| crates/mu-cli/tests/screen_text.rs | 61803116ae300d45bf6bfc753dea9744d5977a95 | sha256:8272cf020f6a7f7d6f3c16dd0b0d86bd35c4cb17885eb06353008f19676e7de5 |
| crates/mu-cli/tests/source_rules.rs | 5bb3937fa248f9d3f01db03f36139b12db1a3874 | sha256:13aa36ea9e9e4db58f3a9ebc2e66c748a53a88d4331c8dcdfb3aef74a1489f15 |
| crates/mu-cli/tests/workspace_boundary.rs | dcfe47de59f685bca9e098575af4e50ea0005615 | sha256:e3798c31110a0569d8ad728f19241eb45f90de7060277b89fabe8579a1af042d |
| crates/mu-config/src/theme.rs | 4b2061bbc7cfbbc8b3920996fea8257cdf3ab42e | sha256:a1bf6317e0dd4393df64b2246b7e254bd4ed9cd37932b072a030a8ab315b0256 |
| crates/mu-model/Cargo.toml | e2751e0be4d2d661ce14d780c94f06fb4a23dd23 | sha256:91494697072e852738dfff3aa7532c5b6d3e19183c7157f812fd0a7bdb5bd89c |
| crates/mu-model/examples/copy_cost.rs | c810a6f05be0985603e35422af03347b802b975c | sha256:53f719e4686b0f68d2091f0cbff7d4dca44e3a263993eacc9debdc341a4d8232 |
| crates/mu-model/src/calls.rs | d25b564f98d0b51cf84f826f117a62f02b842917 | sha256:87ccf7b0a14dfd58f3bf2824be2f9f21268984c37bf338e8f0522890f528d54a |
| crates/mu-model/src/command.rs | bf673c871f2f57cbaa03f132e71ac77f7479c030 | sha256:9552658f233d98722339dfc2314e3ecfc92b35fcbab770ca8d5c8f1a8707cbfe |
| crates/mu-model/src/commands.rs | bdd670bb6849de98c008180dbe353fbfb5c48c07 | sha256:70bfed3ff661a242b661f4239eb3dccff80bb71c068cb807ff9a0e7b8b8a3657 |
| crates/mu-model/src/configure.rs | ee9eb00b18370de9ecb945a21ab7790e5cb36d4e | sha256:07b0e4fab675aa2743fc1b9d133035e1f6f54a059f44bd130e6ee8b02f5e3d0d |
| crates/mu-model/src/convert.rs | 87df011c652cfb67c5919b94cdbb2779d8338d86 | sha256:74c2368603be89dc81698c252a539cf81ec71f7b17230f0e2b5d03e47d6f35d6 |
| crates/mu-model/src/core.rs | 1c42cfafaa4e0d79a4dd8ce06ee1acdc63dece64 | sha256:993a339a238b25cfff32c439781ebbd8ec59fa4b939ac795135b4debeb1f09cf |
| crates/mu-model/src/drive.rs | 4b3eaba2d273a4958406892501912bc84332b1f6 | sha256:4d7a4aa00db4fa77a57b8c39ece729d65e82b99eaab3630c88cef26312bc612b |
| crates/mu-model/src/edge.rs | 8db77e173786029ccdb0e267d66b84eee2b8a807 | sha256:64e88f5a3bbf109a70fbe8d4e14d4ee6a5ee779284b92a99fb4f36c7cefa4438 |
| crates/mu-model/src/history.rs | a1ce78de01e4ee4937ebe727295fdccc4d740b1a | sha256:4c1b185d3f53fe130ec2471e312155d2d038d7418afc6f24a60863688268e951 |
| crates/mu-model/src/input.rs | bdabe348d91234d10014a2dc9bb8b7a008614c61 | sha256:3a92793cc4b6c09d3a223c2740d84390fa4dc9183843a0a2a67b914efa31aa49 |
| crates/mu-model/src/key.rs | de2d982f6b5e5c6d86d180021c752631242a85c3 | sha256:66db4571c72cf6c4d00aa618956510668e6bf0febd63ed91acc8abe08e9694d9 |
| crates/mu-model/src/layouts.rs | 5f607ea28b6afcca948373db4d30f804924443eb | sha256:38bfb89d6c821c1a892b22d5c6845b291c084300662cd253a532e1b58345a16a |
| crates/mu-model/src/lib.rs | 3fb48068e3c674d6b0c6ef8bd66f346ab36f568e | sha256:8a7fc616c7aa5039854c3a0359e23a80de80d7765a9e0c1f30c50969c930c54e |
| crates/mu-model/src/load.rs | a56433ad76b762bb2b06e0f9069d171e868114a7 | sha256:2b3ba7eb99e9547ca3d1ad068aaa6ea712f3a1fc23298d127b36bfbad24f05a3 |
| crates/mu-model/src/matches.rs | 9d14244dd367c28647e0b0fb2aa438525e1b3753 | sha256:4018eeced0060dad4ec10bc99437126b18b4d7c05758206eced87d209d20aed9 |
| crates/mu-model/src/names.rs | 3e514149b5808e9e0e1b4a665ba7355ba9acbd47 | sha256:4cca8d2426f43b01c988bc82a01b815095520d321a95b46691e774cb25d42daf |
| crates/mu-model/src/outbox.rs | bfdaf219fe36acd8ba8ee49cb8db3faa75c0e6a3 | sha256:3bedcc2501624b98fabe83051542c1a46807494d05abae7769c8dcb449eee15a |
| crates/mu-model/src/plan.rs | 2d172cb26af2700ed76235a3dfc4deee65c1cd83 | sha256:dec36f4af212c877e094aa9e53efa2c90f6a0032bff417e9e0ceff5be46d64fb |
| crates/mu-model/src/rank.rs | 3dc1cbf197c687878324656bf3de0ab77def930c | sha256:30319068156ba7c4807546835c1f4ec7cb9a532f0cfb8260a4171c10929a4105 |
| crates/mu-model/src/server.rs | 8b0fe5c0dfffce526fa9b20d13f063a62505eb55 | sha256:e9620f43e655f2985eacbef0de12b1afe8dca96a2a9ece10ca58ce58280a028f |
| crates/mu-model/src/state.rs | 6f2438e495b03ee3149665df62434b6c6b0a6e6a | sha256:a73c123efcc24a656ac44154785a8c935db75a57d5d5b9170ea24a58e58d45ae |
| crates/mu-model/src/state/layout_set.rs | b03fca70ee6fa19b795b2c79ffc22ae330a93cbe | sha256:563c87f35f0230548d6a1803480920180093352b18dd83ca6ebda7d34e6c0813 |
| crates/mu-model/src/state/layout_set/tests.rs | 59e57a139c25a76a19fa6c3b0b6f56bb29277d8b | sha256:177432f95db383baf4ff15b0ab43598c556e8a86d18a552578abae23dd436159 |
| crates/mu-model/src/state/lines.rs | 328ca53d857f3bf9fd6425045a330649ef446777 | sha256:57ca383529713f10eb47a9e52c79b3cc4c5b25a4f3a729a0183045a558e70f3d |
| crates/mu-model/src/state/lines/tests.rs | ee40e7980d10dab1c0da293f1ae3f9c5ff6714f1 | sha256:e7d2843fd4223379432453e27651a5bf40d5875ea0e1fb2bd69ad894d7ff7d90 |
| crates/mu-model/src/state/notices.rs | 028959b9cdbc0a6e726c5ee3d27b44014710c1f5 | sha256:b0fba1ffe200c4a06c4c7f4508800d78210c0113147a2c7b1cc272c806d2282e |
| crates/mu-model/src/state/session.rs | 696f27ea789c2677acb2dec42551725085465754 | sha256:257f4f9228c8aa6cc67b11bc9a1fd5a06d060468b9e20c082ca9e91439aac494 |
| crates/mu-model/src/state/tests.rs | 761cec964f4221bbdd7d2e5c0641533dab7b6b7e | sha256:ccc024760ce91f41cbe466e315bbe0dc489a2098bcdb8a6ce6df05c397597e7d |
| crates/mu-model/src/telemetry.rs | 5f1458905cf46d62a1efcf30e2d0cc61ef52543e | sha256:3549d4fc631b876c495408feadd66b11736726d4545c2e8705f079b5720ef76b |
| crates/mu-model/src/text.rs | db591a74419a89da1297022590aab11ad0ae913c | sha256:6f9441e0505561313506e109cc101ef968561a3646af1e2d28c880400b0755ab |
| crates/mu-model/src/texts.rs | 902789deb6b1f833f9dc7a82c106668bb72959bf | sha256:2085b24ffd88218c74e4ae3698d199cdc4af7614fcdf7502cd5493bdf1fd2d23 |
| crates/mu-model/tests/changes.proptest-regressions | c8f7d9cb86ef4d0c8cc8a3b8e96cff05b61875f8 | sha256:c053623e62895312a242b5d4f067804222f73cf03fadfbb08636ae3237e650fc |
| crates/mu-model/tests/changes.rs | 72124d4bb99bee3d44bb86b7fc43676dc1b68fc7 | sha256:bb02c2d1dacd0776651e88920c25d3eb545b4b1ff9a71d6b3d8e1e577c70d784 |
| crates/mu-model/tests/command.rs | 4dc9c63a6fef8da8b1a4fae9be5881fd53549dd9 | sha256:39540c8504a101ae24a7eaa1aa82bfc15c84c3eed8be2b1bcc76c24bb240997f |
| crates/mu-model/tests/commands.rs | 03ce47ff0af2824cc2bd6afbfdb94a11957a8ebf | sha256:5b4dbf068da3cf55739c313294b2cd31c07aeef904fc93c4d6d6701c12a8a702 |
| crates/mu-model/tests/convert.rs | 0d8d2130b2fb5e9fe43478e2a65d09de864bb14e | sha256:274d83c7efeae5db5f4a0e09d3db37f69c429d84ef1d55aaad57babd7646a12c |
| crates/mu-model/tests/data/transcript-lines.txt | 4fe9a32a9402992672159cb3897ef07f5622d326 | sha256:e103d8c57bce86552c203a1d3b3f0b2d180972df4cdb4c17af1cf6fd0516fe8a |
| crates/mu-model/tests/drive.rs | 822313bb1e7ee21bd69a0a0c0f38cf2d52c09dff | sha256:df135e4a215cded149352cafaea9823e5efc6cda5d3433db83ee2b2bf3a0499c |
| crates/mu-model/tests/history.rs | 871e19d9fbd9607e24bc583bd849d398844cb3e8 | sha256:c9c988946a5ba7992f6f079e632b52f9537705967cbc2626fecd1a3e47ba4552 |
| crates/mu-model/tests/layout_edit.rs | c9436d1f307bfe4fab1f21332616ed4d1d3178e3 | sha256:ae2b239ae4213a96f38f798df390fa22faae44b74b1d1c8b728dc901d7ec5ca0 |
| crates/mu-model/tests/lines.rs | 7cf32865bb6f8f02c0bfc2c89efebf6dae7da7bc | sha256:4e52e63ef147f565a938391061420d2384777166aa875cbbc06d691363568ffb |
| crates/mu-model/tests/load.rs | 64160003aa4a8218dcbf4616ce9aefe56f0af7d5 | sha256:6c85a12208b2b36ccdc3fb012c4cebcaf44e2237319c1e824de7488336a9e3ee |
| crates/mu-model/tests/snapshot.rs | a3d46b93d8e1962ea77015e64747c1776ac5ce06 | sha256:117206c9adf6584f49594cac0b850c506dcbf74736cf4a9e5b71ba98c7821490 |
| crates/mu-model/tests/support/mod.rs | 0690b1988cb59adecb0e2478c5d8c3938e7cf336 | sha256:997577d9c53cf8d22d7a8142483037770afb13bbcac6e628e409b298f856b8a8 |
| crates/mu-model/tests/texts.rs | 8cf8d91727825e540a7ed85f01144ae961e46390 | sha256:6004249f29ccff81df1fd6e9d19355de4f080e81e103d7d7dd7ad59a39eb7c21 |
| crates/mu-tui/Cargo.toml | d3acbb87e92cc3f645fefe5b3fc873508452a1e7 | sha256:56730b373c74f8d60a5c70f5ca59b63abe4f4adb7ae3997a27aa1f6ebdc42294 |
| crates/mu-tui/examples/image-pane.rs | b6d3b343870d945c407d88adb4f4e9cecbf3a547 | sha256:7ca0dc4bf1cc0e56b502364415b9a543f76f0cbb9a00e60639a22caf546792b8 |
| crates/mu-tui/src/arrange.rs | 2abc397016649da482a8447ec1b6ac71ce990407 | sha256:b1aef8f6ff569f4180017d371c2fe6deed147f28a91a2cfed856789f22d5dc87 |
| crates/mu-tui/src/catch_up.rs | absent | sha256:8cb278165453fdf29699c57833f2cbdb1037712b7082163f52d556de0c776e7f |
| crates/mu-tui/src/command.rs | absent | sha256:27be5c8ad1bec606638ed51cd866fe859c1f5916ea30cec8f42563fd511eb63c |
| crates/mu-tui/src/completion.rs | ea8dc8a198f8f8972c94c0338988d8209865349d | sha256:dddc59116777a62811d1e9856b58b551d942a57d0e5e4cda707cf8b5d05112e3 |
| crates/mu-tui/src/config.rs | 13b9827967ca6c22cc0291134c4dc4422892fde3 | sha256:3f587711392611233f292e585d37f851efd20b5a2fcfc935556a5e4afdd89f8a |
| crates/mu-tui/src/convert.rs | absent | sha256:157da97c3986a59dac36acca910959c9316514daa30dc2616e6ae33d7f40e3cf |
| crates/mu-tui/src/entry_view.rs | 33c0c4dc5b3e862d89b1b4f3b70c5413ae6f1f2e | sha256:afca2d76e20006603d45952e986b747e47013bd8209b0e3ae566a415b384fb06 |
| crates/mu-tui/src/geometry.rs | 099696b7fcabcaf800566f203f08351e0a0f82ca | sha256:59a5e92754d10b91b2fe3e8a3814d9ee4619f9cc207bef65a5e4d06eeb234bfd |
| crates/mu-tui/src/history.rs | absent | sha256:badfa3ea33781bc33c8c4b7d90aa57ae35cc9a97d21be04a137e04379b4122ec |
| crates/mu-tui/src/history_search.rs | bb6fe35a631084e7b0cad8ea2ded97c19e88a0e8 | sha256:5df4cd015797810d0cc37f1fb6a43f4b112c0ff30b86288e6cf44faedd3b9d63 |
| crates/mu-tui/src/kitty.rs | 4915315af9fb73e5b1a062a122b6fedcc2d18337 | sha256:0b292736dfeb619d0aa5f1f669ed0d4ac8b6909d8236c4b76a2e370351bbbc71 |
| crates/mu-tui/src/layouts.rs | absent | sha256:9951e7644491209720187b63b7f11298ab706ccf09ba30453c11c565c5ac8069 |
| crates/mu-tui/src/lib.rs | 2bef0c7396c64e70b5fdfdcab53fbd91405f5098 | sha256:e285e2293a05087d8832538897e4f1486a3db301acaa998877e75e4369f10424 |
| crates/mu-tui/src/modal.rs | a7f03488fc0178d4d944eb2daf99eb67dd112175 | sha256:95ab82c01bd768fb80a12d3c9c5735f353731fec311be1ccb26cf3cd92284466 |
| crates/mu-tui/src/model.rs | 0bc146fc55ab7ae01510d4b80df75de12d37ea54 | sha256:7cda109930fee1acfce0b41198473501703fbc3fe659d52b11eaf1de2be39936 |
| crates/mu-tui/src/model/editors.rs | cfdf41f0aadcd6892e8381ee9bc5ac497cae41d6 | sha256:0426feeb87c78187d45cfa171555719898a0571f3e8e26a536c67e99c2e18893 |
| crates/mu-tui/src/model/edits.rs | a4a1b2a181dc1758ae0fa9771a12805c76d39a94 | sha256:2e8f588ff473906690a26ba9da089e6dec423762afb8905f874298659c389f75 |
| crates/mu-tui/src/model/layout_set.rs | absent | sha256:2b785f8054b1738ddc8e316f4252e91662e62ea95ed2b2e2f05d4202612f1927 |
| crates/mu-tui/src/model/notices.rs | absent | sha256:c5cf43514bdb80b5d7a6e11eb243fafb66cc9c46a5f3f8fa5de00e256367b878 |
| crates/mu-tui/src/model/panes.rs | 969c9e19d1470750c603137e40753db2263b0a9c | sha256:39621268824cefcff1cbbf4243de46ec7c27ec9bbff7595fd81555342e762d75 |
| crates/mu-tui/src/model/session.rs | absent | sha256:3e1b7512d25734b5dc58b6e1c19b1d5303e0b964116ae4ffa2215877b8183534 |
| crates/mu-tui/src/model/tests.rs | 9acf62a39f9b9b946371f46aa6fd33179608b207 | sha256:289863e595606ffbe52c859ceae83bd4470c19315422160d6ff0ef686c048dfe |
| crates/mu-tui/src/names.rs | absent | sha256:638e210b4997424638cbbfc0e16041ca63d33d2d17f2c8ce3b6311c1ff7d4cd9 |
| crates/mu-tui/src/pane.rs | 5b54c5b5a6727168569864ef202071f395e37ad9 | sha256:3bc31571ad75367085cf8f788635219762495767f292e514f6e8b1c4187e8c4d |
| crates/mu-tui/src/registry.rs | 14e1c9136ae498fa79cd633e699760e5122622fa | sha256:f0be9a5539585f741a2e0a1a70232bb24fd1006c7bb8255988497f99fb78eee6 |
| crates/mu-tui/src/run.rs | d9dc6cfefc8b0d6b0be1e75d79a12ded1ab15f09 | sha256:b51c1eb0b04a3f56eaa7f819ae05f7d8e19a5be312c0a23725f1dd64bafc24cb |
| crates/mu-tui/src/screen.rs | 9a3a40bb56b11795a2826df6e71f47c50217311b | sha256:4bf50ae9ffcb7d91d5629c7fae058a50322eb703ab10ae0927cf999d3982fe8c |
| crates/mu-tui/src/statusline.rs | 0977b809281ab9be21fa8bb5b0d8604c62a81899 | sha256:0e7df101448b3d8461305b8b31663e6db54fdf7dd7604a6a52b7c0593cad7743 |
| crates/mu-tui/src/store.rs | absent | sha256:c3554adc99596f9c81cf889c8c515f343b0a48bc4e14afa083a26471eff52988 |
| crates/mu-tui/src/text.rs | 0947ec311bfd316ee744a7649c9c0e9a42a78d57 | sha256:b7872f62a578ca08fe62b02a9df2c9e5be2ea17a891096d82c65a3d26286c5ed |
| crates/mu-tui/src/theme.rs | 5698de0dabff051e28d2b9fedb8398ef28b249c3 | sha256:cb742a67d96f9f237c9e32f7b88931b1d2fddd2a3f6551ee1c4e0eec6d315237 |
| crates/mu-tui/src/update.rs | 8fe9de54fa7a888874199e297e2967cd084b64f6 | sha256:d263962a45232eb50bac3e9cec9c7e6b513db7aad1bdface658e98f963702e43 |
| crates/mu-tui/src/view.rs | d1a86277124b2166d6426d8eb8ed0a535f260e4f | sha256:a613f25720cd2488f5111eff42ea8cae13e88a52c0a8be253f06af2a363d0d8b |
| crates/mu-tui/src/window.rs | 9a1d6509fa913657ea1bf8fcce60358d0b7cc31c | sha256:25c85a0d6e65ebadc29d5ef82d605e5f66e4f088d3b0d9de40c3f6f2ba046a91 |
| crates/mu-tui/tests/app.rs | 22305fa62db1a26ffb03d5c159a3d91b1a543bea | sha256:a058f36b829806a488ad65fa9254940472d9deb235ae1ed2e64943c122f6943c |
| crates/mu-tui/tests/arrange.rs | 4e4a8b1b97c5900e3c0302debb596f5cc5484a71 | sha256:f92da05eb0b47231505470694fe4c9215802a49dcab9c79b94b64ec6347f1021 |
| crates/mu-tui/tests/data/transcript-lines.txt | absent | sha256:e7a60e6807b816795fade94be5d0bb7168779281cebdcbd61b708e37f3a40620 |
| crates/mu-tui/tests/editor.rs | cd88f4ec5160783d6ff3431b6baf08918154fb8b | sha256:c962c22d41c33ad48d319829c018663b5202448990613523e086e3d587c60dde |
| crates/mu-tui/tests/history.rs | absent | sha256:c936e478dd92acdca19e69abde99f9cc4976db6dab93587700502dc6b3e8e155 |
| crates/mu-tui/tests/history_search.rs | 52aae20eccd0791e6e3637d1071d51b4dd1d5aea | sha256:d71b7f5a3a04843fdb927a8a78169ccbc1bfe72a594e1e4f3e25f4370227095d |
| crates/mu-tui/tests/keymap.rs | a5ce12adb5cfb2e8c97607a4cc6a5c1b7e49be02 | sha256:59c11fd17a7a2aec34b525e293dd95a538fc53546c5f6aefeaa033b381c02572 |
| crates/mu-tui/tests/kitty.rs | 1a7eeb2bb1ccecd1927aaa946b4672e6c56a7a85 | sha256:7ca0dc4bf1cc0e56b502364415b9a543f76f0cbb9a00e60639a22caf546792b8 |
| crates/mu-tui/tests/pane.rs | 9e8520cdf950ee1ca236bbdafb4ba629805e5a94 | sha256:b31473d93adb15933cf7892d6f5686bc494c1697ca8e0b51c66673422a7cded8 |
| crates/mu-tui/tests/screen.rs | 44b246235b35247874ef70e050ce1744018f76b5 | sha256:abbb3d9fd7d92a686fa71580b084a3aedc13a4cec402960371ff42927cc39d90 |
| crates/mu-tui/tests/send.rs | 19dd88409b4a078a075b419d18ccb0545d1af813 | sha256:3fc1b5a09029c4953793e936552581af5898aa73b4fedd92329eb14a2bcc9199 |
| crates/mu-tui/tests/store.rs | absent | sha256:b89f27f22cc4545a0d0dfda9d95918b1264d0510f5375c0979ff16ff49219cf6 |
| crates/mu-tui/tests/support/client.rs | 2da9c47767f5422f71cd9116370d6a8692d5d3b8 | sha256:27e82bd2d77ed9cf47f868f41196c6d84a40595f8b532c225ad6ea9c95449fb4 |
| crates/mu-tui/tests/support/mod.rs | f858aaef6fc78dc5099bb5c67e3857fa5c016582 | sha256:3c82749526f7f37f88a6a01dcf0cae5fe95e6656500d2221a5e2af1ee1ae0b29 |
| crates/mu-tui/tests/update.rs | ff4695d18e9ad3cf40338ab758c82c106a69663d | sha256:305a03a9789bd4a2fac55790a5a84d2115485a882ce7f9ef8882ed2adbfd0e6d |
| docs/src/assets/diagrams/target-state.dark.svg | b1e9137fa8b97247553c2b799c59a4da5e0873f2 | sha256:d8223ccd3cf31d846127773879ab32809eabb8cd99aa50d30ba5b842d937fb78 |
| docs/src/assets/diagrams/target-state.json | 357042eddce854a8e345a098820f87ec983e8536 | sha256:a5ee65dc8aa95f471b04cd9d08dfd0e99c61360a03b9dcdcfb38f455b6d4c734 |
| docs/src/assets/diagrams/target-state.light.svg | f53ead48a2c6f748b6c0608e9c948d01bbbbe054 | sha256:d8223ccd3cf31d846127773879ab32809eabb8cd99aa50d30ba5b842d937fb78 |
| docs/src/content/docs/architecture/crate-layout.mdx | b925f866b1382965bb6e509c1338ce61f428401d | sha256:a51aefbe11f01fc0a7a0d8a4b5bb475b3f66cc6e2811004096cc0dd287a7a7f1 |
| docs/src/content/docs/architecture/target.mdx | a5b5cbe0900e7df858e80e8bd6deffd2126e2e15 | sha256:9868ad779e9f763fe590e723dfb203d0d36e3618185400cddc80e61dc0d5b0b4 |
| docs/src/content/docs/architecture/terminal-client.mdx | e1f82e236e7243a2ac90f48b1d4f4c5b535f163e | sha256:6e547528f1e37031e78ffb59323de317999a3112660195a1502490446c929c09 |
| docs/src/content/docs/contributing/workspace.md | 81515fb092b9fd19138d8543833f3ae379b90e57 | sha256:4c65a381d16f6583640221100b020c968112115b43d14707fdc5d001b0efd44b |
| docs/src/content/docs/decisions/client-layers.md | 9a663a334f041259039cfb63cf68189f3c41c014 | sha256:815233155150b79b66511d9d86c19f8bb022132f462679793b708018d944382c |
| docs/src/content/docs/decisions/telemetry.md | 89773cdb14d64ed884dd160c8308681604dc85c2 | sha256:328fddd9027daf1456aef74efcdddef14969381a1645132a9668230074af290d |
| docs/src/content/docs/decisions/terminal-client-architecture.md | c603c327241a3b93f7f5020eaa3f7cea2696300a | sha256:cc689abd7be6876f90dfae38f2932293d41c8f11d188b0828af36ded444a61c1 |
| openspec/changes/client-model/.openspec.yaml | 5ff7b065149c5a61837eceb16fb35df6a9223137 |  |
| openspec/changes/client-model/clarify.md | 765721280e0516c1fc8a90d805f6f77f78f429df |  |
| openspec/changes/client-model/design.md | dd2f80cf8c6cdaee78351cd8c850ee6ed8ed7edd |  |
| openspec/changes/client-model/proposal.md | 325f21fe9053d9f08598852a8260233afc708bd3 |  |
| openspec/changes/client-model/specs/client-connection/spec.md | 19a932182dd822faa76f590e0d1cc9209b15e9ba |  |
| openspec/changes/client-model/specs/client-model/spec.md | ebd53a8a8ba2a6a0d34873fa6ed1978b0ac030a9 |  |
| openspec/changes/client-model/specs/client-notices/spec.md | 0d938f44adad723e7e50c3e98048a50a42398f3b |  |
| openspec/changes/client-model/specs/developer-workflow/spec.md | 88aa479c022d261ab63608b337aa5437cc5a154c |  |
| openspec/changes/client-model/tasks.md | sha256:9a59d14ad0e37abe3bd618fe76b76b79e5bdadcefc60d98ac59716d5a3b5f9ff |  |
| openspec/config.yaml | e9b4b86ff3e212c98d7b5fc74bf4d9b9b9b95937 | sha256:ba73fde47cea4911df32588ca74debbf340e1a417f8e551085b9053219c27cee |
| openspec/review.json | absent |  |

## Plan review (2026-12-17)

Verdict approve at head 4f28d6694e75a8558fa5205b8d24e2551c4f146c.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
