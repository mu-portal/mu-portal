---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2027-01-01T15:50:30+00:00
head: 4d4530cf024c166708a8b9a249224394dd1519b6
round: 6
next_id: 21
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
| R-20 | verify | should-fix | in-change | While `LateReplies` holds a start that can become an answer about OSC 99, the key Alt+`_` goes back as a key and does not start a late graphics answer. Input: the player presses Alt+`]` as the probe ends, so the probe leaves ESC `]` open, and the terminal then answers the queries late. Alt+`_` of its graphics answer does not match `9`, the state goes to `Waiting`, and the text `Gi=31;OK` of the answer goes into the editor. A held CSI start does not have this fault, because `take_cut` gives the key to `take` again. | crates/mu-tui/src/model/late_replies.rs:178 — "(Late::Waiting, no_answer(']', &ANSWER_START[..keys], key))" | In the branch that gives the text back, let Alt+`_` start `Late::Graphics`, and give back only Alt+`]` and the held text. Add a test in `crates/mu-tui/tests/update.rs` that cuts at ESC `]`, feeds ESC `_Gi=31;OK` ESC `\\` and the answer to DA1, and expects an empty editor. |  |  | wrong-behaviour |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e3a7ae1368fa7a89d9091043dd75e380b1f42a3a | c7f7e2cf8aed3b80ef58727ddca022cb55a1667026caca76117561e207475139 | 1d726330d2c6 | approve-with-notes | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | 7575130a801e52c416aed55ef9f3ab8a890dcbe4 | d914ea3853120b47fb0c2ba56861089fd4ae4498f0fc1d88c76074e0f757df25 | 3647d6007b08 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 5385d774ab7a22c17a0132c435483a680447476c | 3251e2bf45b135863970356a3d5db01926a1cd352b597e2ff3779ad3eeaf83dc | 3647d6007b08 | changes-requested | 2 | 0 | 0 | 14 |  |
| 4 | implementation | pass | a516df023791d472cb6e7e048892154dd4e63704 | 16834189695c93004b82cca3ea56d39e693557c60cfb1a96b602cb44bcb29dd2 | 2ec3475963b6 | changes-requested | 2 | 0 | 0 | 2 |  |
| 5 | implementation | retry | cb43c05738cb4107afac661de946fcf4b1eecb9f | 16834189695c93004b82cca3ea56d39e693557c60cfb1a96b602cb44bcb29dd2 | 2ec3475963b6 | approve | 0 | 0 | 0 | 2 |  |
| 6 | implementation | narrow | 4d4530cf024c166708a8b9a249224394dd1519b6 | 16834189695c93004b82cca3ea56d39e693557c60cfb1a96b602cb44bcb29dd2 | 2ec3475963b6 | approve-with-notes | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table notify turns each way off | MET | crates/mu-config/src/layer.rs:389 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:408 — "bell: self.bell.unwrap_or(Ways::ALL.bell),"; crates/mu-server/src/store.rs:936 — "notify: merged.notify.unwrap_or_default().ways(),"; crates/mu-model/src/configure.rs:223 — "sent.map_or(self.configuration.notify, \|sent\| Ways {"; crates/mu-model/src/state.rs:412 — ".take_due(self.now, self.configuration.notify, name_of);"; crates/mu-model/src/state/notify.rs:144 — "lines.retain(\|line\| !line.seen && !line.ways.and(on).is_empty());"; crates/mu-cli/tests/config_store.rs:1278 — ""notify.bell = true # default","; crates/mu-cli/tests/config_store.rs:1294 — "&of_host("notify.desktop = false"),"; crates/mu-cli/tests/config_store.rs:1309 — "bad_notify("bell = \\"loud\\"", "bell").await;"; crates/mu-cli/tests/config_store.rs:1314 — "bad_notify("phone = true", "phone").await;"; crates/mu-model/tests/notifications.rs:278 — "assert_eq!(at(&rig, 2000), []);" |  | 6 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:117 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:143 — "pub notify: Option<NotifyTable>,"; crates/mu-server/src/store.rs:573 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-cli/tests/config_store.rs:1118 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1124 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1320 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1336 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1859 — ""layout = \\"bare\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1872 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1878 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1970 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 4 |
| A line stays in the output where it arrived | MET | crates/mu-model/src/server.rs:344 — "let (keys, missing) = self.route(Some(id), streams.names());"; crates/mu-model/src/state.rs:969 — "self.keep_notice(owner, level, text);"; crates/mu-model/src/state.rs:1156 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-model/src/texts.rs:364 — "Owner::World(world),"; crates/mu-model/src/server.rs:206 — "self.replay_notices();"; crates/mu-tui/tests/app.rs:4736 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/app.rs:4750 — "assert!(!has_a_notice_row(&mut app, "notices"));"; crates/mu-tui/tests/update.rs:1811 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:4777 — "assert!(!has_a_notice_row(&mut app, "main"));"; crates/mu-tui/tests/app.rs:3653 — "rows.iter().all(\|row\| !row.contains("nowhere/nobody")),"; crates/mu-tui/tests/app.rs:3634 — "assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);"; crates/mu-model/tests/notifications.rs:478 — "assert_eq!(rig.notices(ARIA, Level::Info), none());" |  | 6 |
| An info notice shows in the statusline | MET | crates/mu-model/src/state/notices.rs:175 — "self.status = Some(shown);"; crates/mu-model/src/state/notices.rs:52 — "self.lasts.is_none_or(\|lasts\| now - self.since < lasts)"; crates/mu-tui/src/statusline.rs:37 — ".map(\|shown\| model.led(Level::Info, &shown.text));"; crates/mu-model/src/state.rs:1156 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-tui/tests/app.rs:5168 — "status.starts_with(support::INFO) && status.contains("plan"),"; crates/mu-tui/tests/app.rs:5215 — "(before.contains("plan"), bottom_row(&mut app)),"; crates/mu-model/tests/notifications.rs:486 — "assert_eq!(rig.notices(ARIA, Level::Info), none());" |  | 6 |
| The alert bar and the statusline notice belong to a world | MET | crates/mu-model/src/state/notices.rs:57 — "self.lasts_at(now) && (self.owner == Owner::Client \|\| self.owner.world() == focused)"; crates/mu-model/src/state.rs:429 — ".place(&Owner::Client, Level::Info, &text, self.now);"; crates/mu-model/src/state.rs:431 — "let owner = Owner::World(notification.world);"; crates/mu-tui/tests/app.rs:5479 — "(None, Some(support::warning("down")))"; crates/mu-tui/tests/app.rs:5508 — "reversed && row.starts_with(support::WARNING) && row.contains("no current world"),"; crates/mu-model/tests/notifications.rs:455 — "assert_eq!(status(&rig), want);" |  | 6 |
| mu config show prints the defaults of a table that the server does not send | MET | crates/mu-cli/src/config_verb.rs:185 — "let (notify, ways) = (reply.notify.as_option(), Ways::ALL);"; crates/mu-cli/src/config_verb.rs:203 — "notify.map_or(ways.notice, \|sent\| sent.notice),"; crates/mu-cli/src/config_verb.rs:246 — ".map_or("default", String::as_str)"; crates/mu-config/src/layer.rs:617 — ""notify.notice","; crates/mu-cli/src/config_verb.rs:342 — "let text = render(&proto::GetClientConfigResponse::default());"; crates/mu-cli/src/config_verb.rs:346 — ""notify.notice = true # default\\n","; crates/mu-cli/src/config_verb.rs:354 — "assert!(text.contains(line), "{line}: {text}");" |  | 4 |
| The sub-models of the terminal client keep their fields private | MET | crates/mu-model/src/state/notify.rs:62 — "worlds: HashMap<WorldId, OfWorld>,"; crates/mu-tui/src/model/late_replies.rs:22 — "late: Late,"; crates/mu-cli/tests/source_rules.rs:289 — "let tokens = TokenStream::from_str(text)"; crates/mu-cli/tests/source_rules.rs:1108 — "assert_eq!(found, sub_models.iter().copied().collect(), "{folder}");"; crates/mu-cli/tests/source_rules.rs:1118 — "assert_eq!(open_fields_of("mu-tui", "src/model/", &sub_models), []);"; crates/mu-cli/tests/source_rules.rs:1142 — "assert_eq!(open_fields_of("mu-model", "src/state/", &sub_models), []);"; crates/mu-cli/tests/source_rules.rs:1153 — "[field_hit(file, "focus")]"; crates/mu-cli/tests/source_rules.rs:1162 — "[field_hit(file, "PaneId")]" |  | 6 |
| Only a new line has ways | MET | crates/mu-core/src/session.rs:2286 — "(streams, ways) = (route.streams, route.ways);"; crates/mu-core/src/journal.rs:802 — "ways: Ways::NONE,"; crates/mu-core/src/journal/file.rs:625 — "ways: mu_config::Ways::NONE,"; crates/mu-server/src/convert.rs:182 — "ways: event.ways.iter().map(\|each\| way(each).into()).collect(),"; crates/mu-cli/tests/line_notify.rs:101 — "assert_eq!(live.ways, [Way::WAY_BELL, Way::WAY_DESKTOP]);"; crates/mu-cli/tests/line_notify.rs:102 — "assert_eq!(later_read(&session).await.ways, [] as [Way; 0]);"; crates/mu-cli/tests/line_notify.rs:121 — "assert_eq!(again.ways, [] as [Way; 0]);"; crates/mu-cli/tests/line_notify.rs:151 — "assert_eq!(places(&screen.output(), b"\\x07").len(), 1);" |  | 4 |
| A line waits two seconds before it notifies | MET | crates/mu-model/src/state/notify.rs:53 — "let waited = self.lines.first()?.came.saturating_add(WAIT_MS);"; crates/mu-model/src/state.rs:406 — "if self.load.is_some() {"; crates/mu-model/src/server.rs:262 — "self.look_at_positions();"; crates/mu-model/tests/notifications.rs:122 — "assert_eq!(bodies(&rig, 1999), none());"; crates/mu-model/tests/notifications.rs:428 — "assert_eq!(bodies(&rig, 5000), ["Hi"]);" |  | 6 |
| A world notifies one time in ten seconds | MET | crates/mu-model/src/state/notify.rs:54 — "let after = self.last.map(\|last\| last.saturating_add(BETWEEN_MS));"; crates/mu-model/src/state/notify.rs:147 — ".fold(Ways::NONE, \|ways, line\| ways.or(line.ways.and(on)));"; crates/mu-model/tests/notifications.rs:220 — "let want = [(2000, "L1".to_owned()), (12_000, "L5 (+3 more)".to_owned())];"; crates/mu-model/src/state/notify.rs:419 — "prop_assert_eq!(found, modeled(&mut lines, &mut last, now));" |  | 6 |
| A way that is off does not count | MET | crates/mu-model/src/state/notify.rs:144 — "lines.retain(\|line\| !line.seen && !line.ways.and(on).is_empty());"; crates/mu-model/tests/notifications.rs:267 — "assert_eq!(at(&rig, 2000), [told(ARIA, "L2", 0, NOTICE)]);" |  | 6 |
| A waiting line follows its world | MET | crates/mu-model/src/server.rs:625 — "self.notify.forget(world);"; crates/mu-model/src/server.rs:108 — "self.notify.keep_up_to(0);"; crates/mu-model/src/state.rs:409 — "let name_of = \|world\| self.session.name_of(world).unwrap_or_default().to_owned();"; crates/mu-model/tests/notifications.rs:287 — "assert_eq!(bodies(&rig, 2000), none());"; crates/mu-model/tests/notifications.rs:316 — "assert_eq!(at(&rig, 2000), [want]);"; crates/mu-model/tests/notifications.rs:326 — "assert_eq!(bodies(&rig, 2000), ["Hi"]);" |  | 6 |
| The text of a notification is safe and short | MET | crates/mu-model/src/state/notify.rs:241 — "walk(line, &SCREEN, &mut plain);"; crates/mu-model/src/state/notify.rs:249 — "let mut cut = visible(&text[..end.map_or(text.len(), \|(at, _)\| at)]);"; crates/mu-model/src/edge.rs:1087 — "format!("{} (+{} more)", self.text, self.more)"; crates/mu-model/src/state/notify.rs:271 — "assert_eq!(text_of("\\x1b[31mHi\\x1b[0m\\x07 Aria\\u{85}"), "Hi Aria");"; crates/mu-model/src/state/notify.rs:282 — "assert_eq!(text_of(&"é".repeat(201)), format!("{}…", "é".repeat(199)));" |  | 6 |
| The way notice shows in the statusline | MET | crates/mu-model/src/state.rs:429 — ".place(&Owner::Client, Level::Info, &text, self.now);"; crates/mu-model/src/state/notices.rs:16 — "const STATUS_NOTICE_MS: i64 = 5_000;"; crates/mu-model/tests/notifications.rs:455 — "assert_eq!(status(&rig), want);"; crates/mu-model/tests/notifications.rs:457 — "assert_eq!(status(&rig), None);" |  | 6 |
| The line of the notice goes to an output for the notices | MET | crates/mu-model/src/state.rs:1156 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-config/src/layout/table.rs:174 — "Some(show) => show.to_texts().iter().any(\|text\| text == name.as_str()),"; crates/mu-model/tests/notifications.rs:477 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);"; crates/mu-model/tests/notifications.rs:486 — "assert_eq!(rig.notices(ARIA, Level::Info), none());"; crates/mu-model/tests/notifications.rs:508 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 6 |
| The way bell rings the terminal | MET | crates/mu-tui/src/notify.rs:42 — "let bell = if notification.ways.has(Way::Bell) {"; crates/mu-tui/src/run.rs:378 — "out.write_all(&bytes)?;"; crates/mu-tui/tests/notify.rs:140 — "assert_eq!(written(&mut client, 2000), [b"\\x07"]);" |  | 6 |
| The client asks the terminal for OSC 99 | MET | crates/mu-tui/src/probe.rs:72 — "out.push_str(notify::QUERY);"; crates/mu-tui/src/probe.rs:537 — "Answer::Osc99 if !outcome.complete => outcome.desktop = Desktop::Osc99,"; crates/mu-tui/src/model/late_replies.rs:174 — "if text(key) == Some(char::from(ANSWER_START[keys])) {"; crates/mu-tui/tests/update.rs:271 — "assert_eq!(model.input(), "x", "{cut} {end:?}");"; crates/mu-tui/tests/probe.rs:467 — "assert_eq!(outcome_of(&late).desktop, Desktop::Osc9);"; crates/mu-cli/tests/line_notify.rs:83 — "assert_eq!(places(&output, OSC_99), query);" |  | 6 |
| The way desktop writes one notification | MET | crates/mu-tui/src/notify.rs:50 — "let (name, body) = (safe(&notification.name), safe(&notification.body()));"; crates/mu-tui/src/notify.rs:57 — "let text = text.trim_start_matches(\|c: char\| !c.is_ascii_alphabetic());"; crates/mu-tui/src/model.rs:835 — "self.notified += u64::from(notification.ways.has(Way::Desktop));"; crates/mu-tui/tests/notify.rs:69 — "[b"\\x1b]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\\x1b\\\\\\"; crates/mu-tui/tests/notify.rs:80 — "[b"\\x1b]9;alpha/aria: 4;1;50\\x1b\\\\"]" |  | 6 |
| The client core gives each notification one time | MET | crates/mu-model/src/core.rs:333 — "self.act(\|state\| std::mem::take(&mut state.notifications))"; crates/mu-model/src/edge.rs:1066 — "pub struct Notification {"; crates/mu-model/tests/notifications.rs:202 — "assert_eq!(first, [told(ARIA, "Hi Aria", 0, &[Way::Desktop])]);"; crates/mu-model/tests/notifications.rs:203 — "assert_eq!(rig.core.take_notifications(), []);" |  | 4 |
| The field notify is a list of ways | MET | crates/mu-core/src/rules.rs:187 — "fn ways(name: &str, value: &toml::Value) -> Result<Ways, FieldError> {"; crates/mu-core/src/rules.rs:190 — "if texts.is_empty() {"; crates/mu-cli/tests/world_config.rs:4953 — ""bell\\tHi Aria\\n""; crates/mu-cli/tests/world_config.rs:4963 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);"; crates/mu-cli/tests/world_config.rs:4917 — "&["games/alpha.toml", "rules.chan.notify", part]," |  | 4 |
| A line has the ways of each rule that applies | MET | crates/mu-core/src/rules.rs:692 — "ways = ways.or(applied.ways);"; crates/mu-core/src/rules.rs:693 — "if rule.stop {"; crates/mu-core/src/rules.rs:699 — "streams: Streams::new(streams).unwrap_or_else(\|_\| Streams::main()),"; crates/mu-cli/tests/world_config.rs:4970 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);"; crates/mu-cli/tests/world_config.rs:4977 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,bell,desktop"]);"; crates/mu-cli/tests/world_config.rs:4986 — "["notice", "bell"]"; crates/mu-cli/tests/world_config.rs:4993 — "assert_eq!(match_lines(&config, &["Hi Aria"]), "main\\tHi Aria\\n");" |  | 5 |
| A capture has ways only on its first line | MET | crates/mu-core/src/rules.rs:733 — "ways: Ways::NONE,"; crates/mu-core/src/rules.rs:761 — "ways: rule.ways,"; crates/mu-cli/tests/world_config.rs:4997 — "["bell", "", ""]"; crates/mu-core/src/rules.rs:1707 — "assert_eq!(later.ways, Ways::NONE);" |  | 4 |
| `mu world match --notify` shows the ways of each line | MET | crates/mu-cli/src/world.rs:275 — "Ok(world) if *notify => run_match(&world, \|route\| route.ways.to_string()),"; crates/mu-cli/src/world.rs:79 — "#[arg(long, conflicts_with_all = ["names", "pages", "styles"])]"; crates/mu-cli/tests/world_config.rs:5009 — ""notice,bell,desktop\\tHi Aria\\n\\tHi Bob\\n""; crates/mu-cli/tests/world_config.rs:5019 — "assert_eq!(succeeds(&output), format!("\\t{line}\\n"));"; crates/mu-cli/tests/world_config.rs:5033 — "assert_eq!(output.status.code(), Some(2), "{error}");" |  | 4 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:47 — "const ACTIONS: &[&str] = &["stream", "stop", "style", "ic", "notify"];"; crates/mu-core/src/rules.rs:267 — "if let Some(key) = table.keys().find(\|key\| !FIELDS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:272 — ".ok_or_else(\|\| field_error(name, "pattern", "a rule with an action must have it"))?;"; crates/mu-cli/tests/world_config.rs:4927 — "table["rules"]["me"]["notify"].as_str(),"; crates/mu-cli/tests/world_config.rs:2416 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2456 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 4 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 4 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 4 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 4 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 4 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 4 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 4 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 4 |
| An older server that sends neither table | [{"file":"crates/mu-cli/src/config_verb.rs","test":"config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults"}] | covered | pass | 4 |
| A new line and a later read | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_new_line_and_a_later_read"}] | covered | pass | 4 |
| A rule that comes after the line | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_rule_that_comes_after_the_line"}] | covered | pass | 4 |
| A line during a lost connection | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_line_during_a_lost_connection"}] | covered | pass | 4 |
| A client takes a notification | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_client_takes_a_notification"}] | covered | pass | 4 |
| One word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_one_word"}] | covered | pass | 4 |
| A list with a word two times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_word_two_times"}] | covered | pass | 4 |
| An unknown word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_unknown_way"}] | covered | pass | 4 |
| An empty list of ways | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_empty_list_of_ways"}] | covered | pass | 4 |
| A value that is no word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_way_that_is_no_word"}] | covered | pass | 4 |
| A list of three lines | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_capture"}] | covered | pass | 4 |
| A line with ways and a line with none | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_in_order"}] | covered | pass | 4 |
| A pattern of notify that backtracks too much | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_slow_pattern"}] | covered | pass | 4 |
| Notify with another flag | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_with_another_flag"}] | covered | pass | 4 |
| A rule with a stream loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_a_stream_loads"}] | covered | pass | 4 |
| An unknown field | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_an_unknown_field"}] | covered | pass | 4 |
| A rule with no action | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_no_action"}] | covered | pass | 4 |
| An action with no pattern | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_action_with_no_pattern"}] | covered | pass | 4 |
| A field id in a rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_field_id_in_a_rule"}] | covered | pass | 4 |
| A rule with only ic loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_ic_loads"}] | covered | pass | 4 |
| A rule with only notify loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_notify_loads"}] | covered | pass | 4 |
| Two rules with ways | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_two_rules"},{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_two_rules_with_different_ways"}] | covered | pass | 5 |
| A rule after a stop | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_after_a_stop"}] | covered | pass | 5 |
| A rule with only notify changes no stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_notify_changes_no_stream"}] | covered | pass | 5 |
| The defaults of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_defaults_of_notify"}] | covered | pass | 6 |
| One way off for one device | [{"file":"crates/mu-cli/tests/config_store.rs","test":"one_way_off_for_one_device"}] | covered | pass | 6 |
| A bad value of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_bad_value_of_notify"}] | covered | pass | 6 |
| An unknown field of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_notify"}] | covered | pass | 6 |
| A reload turns a way off | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_reload_turns_a_way_off"}] | covered | pass | 6 |
| A refused line goes to the notices | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_goes_to_the_notices_block"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_goes_to_the_notices"}] | covered | pass | 6 |
| A refused line of a world that lost the focus | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_of_another_world_waits_in_its_notices"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"}] | covered | pass | 6 |
| A refused line after a Reset | [{"file":"crates/mu-tui/tests/update.rs","test":"a_refused_line_notice_comes_back_after_a_reset"}] | covered | pass | 6 |
| A line with no world goes to the notices | [{"file":"crates/mu-tui/tests/app.rs","test":"enter_with_no_world_goes_to_the_notices_block"},{"file":"crates/mu-cli/tests/client.rs","test":"a_line_with_no_world_goes_to_the_notices"}] | covered | pass | 6 |
| A notice shows under the world in focus only | [{"file":"crates/mu-tui/tests/app.rs","test":"a_notice_shows_under_the_world_in_focus_only"},{"file":"crates/mu-cli/tests/client.rs","test":"a_notice_shows_under_the_world_in_focus_only"}] | covered | pass | 6 |
| An output that comes later starts with new lines | [{"file":"crates/mu-tui/tests/app.rs","test":"an_output_that_comes_later_starts_with_new_lines"},{"file":"crates/mu-cli/tests/client.rs","test":"an_output_that_comes_later_starts_with_new_lines"}] | covered | pass | 6 |
| A rewritten plan | [{"file":"crates/mu-tui/tests/app.rs","test":"a_rewritten_plan"},{"file":"crates/mu-config/tests/theme.rs","test":"the_built_in_values"}] | covered | pass | 6 |
| The notice goes after 5 seconds | [{"file":"crates/mu-tui/tests/app.rs","test":"the_notice_goes_after_5_seconds"}] | covered | pass | 6 |
| A refused line of a world that lost the focus | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"}] | covered | pass | 6 |
| A notice of no world | [{"file":"crates/mu-tui/tests/app.rs","test":"a_notice_of_no_world"}] | covered | pass | 6 |
| The sub-models keep the rule | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"sub_models_of_mu_tui_keep_their_fields_private"},{"file":"crates/mu-cli/tests/source_rules.rs","test":"sub_models_of_mu_model_keep_their_fields_private"}] | covered | pass | 6 |
| An open field is reported | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"an_open_field_is_reported"}] | covered | pass | 6 |
| An open field of a tuple struct is reported | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"an_open_field_of_a_tuple_struct_is_reported"}] | covered | pass | 6 |
| An open method passes | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"an_open_method_passes"}] | covered | pass | 6 |
| Nobody sees the line | [{"file":"crates/mu-model/tests/notifications.rs","test":"nobody_sees_the_line"}] | covered | pass | 6 |
| The player looks at the pane | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_player_looks_at_the_pane"}] | covered | pass | 6 |
| The player comes back in time | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_player_comes_back_in_time"}] | covered | pass | 6 |
| Another client shows the line | [{"file":"crates/mu-model/tests/notifications.rs","test":"another_client_shows_the_line"}] | covered | pass | 6 |
| A line during a load | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_line_during_a_load"}] | covered | pass | 6 |
| Five lines in a short time | [{"file":"crates/mu-model/tests/notifications.rs","test":"five_lines_in_a_short_time"}] | covered | pass | 6 |
| A line that is too young | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_line_that_is_too_young"}] | covered | pass | 6 |
| Two worlds | [{"file":"crates/mu-model/tests/notifications.rs","test":"two_worlds"}] | covered | pass | 6 |
| The ways of several lines | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_ways_of_several_lines"}] | covered | pass | 6 |
| Only the bell is off | [{"file":"crates/mu-model/tests/notifications.rs","test":"only_the_bell_is_off"}] | covered | pass | 6 |
| A world goes | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_world_goes"}] | covered | pass | 6 |
| A world gets another name | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_world_gets_another_name"}] | covered | pass | 6 |
| A change of the rules during the wait | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_change_of_the_rules_during_the_wait"}] | covered | pass | 6 |
| Colors and control characters | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::colors_and_control_characters"}] | covered | pass | 6 |
| The longest text | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::the_longest_text"}] | covered | pass | 6 |
| A hidden character | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::a_hidden_character"}] | covered | pass | 6 |
| A notice of another world | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_notice_of_another_world"}] | covered | pass | 6 |
| A layout with an output for the notices | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_layout_with_an_output_for_the_notices"}] | covered | pass | 6 |
| A layout with no output for the notices | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_layout_with_no_output_for_the_notices"}] | covered | pass | 6 |
| An output that shows each stream | [{"file":"crates/mu-model/tests/notifications.rs","test":"an_output_that_shows_each_stream"}] | covered | pass | 6 |
| One bell for several lines | [{"file":"crates/mu-tui/tests/notify.rs","test":"one_bell_for_several_lines"}] | covered | pass | 6 |
| A terminal with OSC 99 | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_terminal_with_osc_99"},{"file":"crates/mu-tui/tests/probe.rs","test":"an_osc_99_answer"}] | covered | pass | 6 |
| A terminal with no answer | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_terminal_with_no_osc_99"},{"file":"crates/mu-tui/tests/probe.rs","test":"no_osc_99_answer"}] | covered | pass | 6 |
| The sequence OSC 99 | [{"file":"crates/mu-tui/tests/notify.rs","test":"the_sequence_osc_99"},{"file":"crates/mu-tui/tests/notify.rs","test":"a_second_id"}] | covered | pass | 6 |
| The sequence OSC 9 | [{"file":"crates/mu-tui/tests/notify.rs","test":"the_sequence_osc_9"}] | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `mise run check` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/the_ways_join/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/only_notify_loads|an_unknown_way|list_of_ways|way_that_is_no_word/)'` (round 6)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::tests/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/match_notify|only_notify/)'` (round 6)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/keeps_no_way/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(/later_read|after_the_line|lost_connection/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(/of_notify|one_way_off/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/config_verb/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/notify::tests/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/short_time|too_young|two_worlds|several_lines|counts_one_time/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/bell_is_off|way_off/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test probe --test update --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/the_person_read/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/older_than_a_change/)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(/a_bad_name/)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(/osc_answer/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_notify)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=one_way_off_for_one_device)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_value_of_notify)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_notify)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_reload_turns_a_way_off)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_goes_to_the_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world_goes_to_the_notices_block)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rewritten_plan)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test theme --locked -E 'test(=the_built_in_values)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_notice_goes_after_5_seconds)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_of_no_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_tui_keep_their_fields_private)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_model_keep_their_fields_private)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_is_reported)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_of_a_tuple_struct_is_reported)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_method_passes)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_new_line_and_a_later_read)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_rule_that_comes_after_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_line_during_a_lost_connection)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=nobody_sees_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_player_looks_at_the_pane)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_player_comes_back_in_time)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=another_client_shows_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_line_during_a_load)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=five_lines_in_a_short_time)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_line_that_is_too_young)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=two_worlds)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_ways_of_several_lines)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=only_the_bell_is_off)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_world_goes)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_world_gets_another_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_change_of_the_rules_during_the_wait)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::colors_and_control_characters)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::the_longest_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::a_hidden_character)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_notice_of_another_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_layout_with_an_output_for_the_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_layout_with_no_output_for_the_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=an_output_that_shows_each_stream)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=one_bell_for_several_lines)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_terminal_with_osc_99)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=an_osc_99_answer)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_terminal_with_no_osc_99)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=no_osc_99_answer)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=the_sequence_osc_99)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=a_second_id)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=the_sequence_osc_9)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_client_takes_a_notification)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_one_word)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_word_two_times)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unknown_way)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_list_of_ways)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_way_that_is_no_word)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_capture)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_in_order)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_slow_pattern)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_with_another_flag)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_ic_loads)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_notify_loads)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_two_rules)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_two_rules_with_different_ways)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_after_a_stop)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_notify_changes_no_stream)'` (round 6)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks.md holds at head: guides/configuration.md, guides/client.md, glossary.md, decisions/path-of-a-line.mdx, decisions/client-notices.md, decisions/character-width.md, architecture/target.mdx and explore.md.
- verify: unlisted-edge: the player presses Alt+] and types a text that can start the answer about OSC 99, such as 9, at the end of a probe with no DA1, and the late DA1 comes before the next key. LateReplies::end in crates/mu-tui/src/model/late_replies.rs then drops these keys. No requirement covers this input.
- verify: LateReplies gives the keys back when a text after Alt+] does not go on as the start of the answer about OSC 99. D9 of design.md and the page character-width.md do not name this. It contradicts neither, so it is no drift.
- verify: The test one_way_off_for_one_device runs mu config show as the host device laptop, and the scenario names --device tablet. The layer and the source that it checks are those of a device file in both cases.
- verify: State::move_clock now corrects the times of the queue only when the clock goes back. Each time of the queue comes from State::now, so no time can be after the clock without such a step, and a_clock_that_goes_back covers it.
- verify: The requirement says that each notice is a line for the current world. The warning about a style rule (state.rs, warn_of_rule) and the hint of a stream with no output (server.rs, on_event) go to the world that they are about. The change did not add this behavior, the sentence of the live spec has the same words, and the live requirement about a stream with no output states it for the hint. So it lowers no grade.
- verify: The new guard of move_clock in state.rs moves the times of the queue only for a clock that goes back. Each time of the queue comes from the clock of its step, so no time is after the clock in the other case. The test a_clock_that_goes_back covers the case of the guard.
- verify: The change of move_clock holds: each time of the queue is the clock at its moment, so only a clock that goes back can leave a time in the future. a_clock_that_goes_back covers it.
- verify: The changes to the answer about OSC 99 in late_replies.rs, notify.rs of mu-tui, probe.rs and update.rs touch no requirement of this batch. Batch 5 grades their requirement, so this batch does not judge them.
- verify: The change of `move_clock` keeps the behavior: the arrival of a line and the time of the last notification are each taken from the clock of the state, so only a clock that goes back can leave one of them in the future. `a_clock_that_goes_back` tests both.
- verify: A late answer whose first ESC ends one read of the event reader does not reach the editor as text, because `Cargo.toml` pins a fork of termina that waits after an ESC that ends a read.
- verify: `a_notice_of_another_world` asserts the notice of the snapshot of the core, which the segment `notice` draws. It does not draw the row itself.
- verify: unlisted-edge: the player presses Escape as the probe of a silent terminal ends, and then types `]`. The client takes both as the start of an answer about OSC 99, and the next other key gives them back as Alt+`]`, so the typed `]` does not reach the editor.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A rule with `notify` runs in the walk that finds the streams"],"So a capture that is open at a reload stays open, and its later lines do not notify."] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | pap-1: D2 says the pass keeps an open capture of a notify rule over a reload. A reload with the same fingerprint runs no pass: it calls RuleState::follow, which keeps only captures of rules in routing(). D2 leaves a rule with only notify out of the fingerprint, so its open capture is lost at a change of a color or of notify, and a later line of the capture that matches the pattern notifies again.; ped-1: D2 lets the pass keep an open capture at a reload, but no pass runs when the fingerprint is the same. RuleState::follow then drops the capture of a rule that has only notify, so a later line of it that matches `pattern` gets ways. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The text comes from the text of the game, and not from a row of a pane"],"a sink of its own, which takes a tab as a space and drops each other control character"] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D6 lets a sink of walk drop each control character, but walk maps each character through a ControlMap before the sink gets it. The map writes a control character as U+FFFD unless its keep list names it, so the sink cannot tell a BEL from a U+FFFD that the game sent. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/line-notifications/spec.md","Scenario: A line during a lost connection"],"the pane of `main` shows `Hi Aria`, and the client rings no bell"] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | Task 2.2 is the only task for the lost connection scenario. It lands before the client can ring a bell (tasks 4.2 and 5.3) and waits for no time, so its "rings no bell" holds also with the defect. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The waiting lines are a part of the client core"],"A seen line stays seen."] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | No planned test has a line that is seen during the wait and not visible at its end. Each seen scenario keeps the pane visible up to the end, so a core that asks only at the due time, or that loses the mark at a Reset, passes them all. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The waiting lines are a part of the client core"],"When a replay gives the event again with other streams, the waiting line takes them."] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D4 gives a waiting line the new streams of its replay, and no planned test checks it. With the old streams, a line that moved into a visible pane gives no unseen mark and still notifies, which breaks I3. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/line-notifications/spec.md","Scenario: Another client shows the line"],"the server tells it that the player read the stream `main` of `alpha/aria` up to the event 10"] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | The only test of the read position uses the position equal to the event. No test has a position that must not hide the line: one below the event, or a higher one of another journal. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: One function decides when a world notifies"],"an older copy of the same journal drops the lines after its end"] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D5 drops the waiting lines past the end of an older copy of the same journal. The planned test another_journal_drops_the_lines names only another journal, so this limit has no test. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The probe learns one more kind of answer"],"which starts with ESC `]` and ends with ESC `\\\\` or BEL"] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D9 takes an answer that ends with BEL, and no planned test names that end. The late path then must end on the key Ctrl+G and not on Alt+`\\`, and a miss swallows the keys of the player up to the answer to DA1. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The text comes from the text of the game, and not from a row of a pane"],"which takes a tab as a space and drops each other control character"] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D6 reuses ansi::walk so that a sink drops control characters, but walk applies its ControlMap first, and a control character with no keep entry reaches the sink as U+FFFD. The sink cannot drop it as D6 says, so the text can keep U+FFFD where the scenario 'Colors and control characters' expects 'Hi Aria'. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The action follows `stream` in `crates/mu-core/src/rules.rs`."] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | notify takes a word or a list of words, as stream does, and the design only says that the action follows stream. No shared reader is named, so the string-or-list parse of templates() gets a second copy. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says which terminals document which sequence, and tells the user of tmux to add `bell`."] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | The mitigation for a terminal that shows nothing rests on two statements of the guide that no task asks for: which terminals document which sequence, and the advice to add bell in tmux. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-config/src/ansi.rs",41] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  | scope? beyond-scope 0.70; severity? should-fix 0.75 | `walk` gives its sink U+FFFD for a control character, so the sink of D6 cannot tell it from a U+FFFD that the line holds. A line with a real U+FFFD can then lose a character that the pane shows. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/probe.rs",266] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  | scope? beyond-scope 0.85; severity? should-fix 0.72 | An OSC sequence longer than PENDING_MAX has no rule. The framer today drops the rest of each long sequence that is no APC as a CSI, up to the first final byte, so the rest of an OSC would be input. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: One function decides when a world notifies"],"If a world leaves the list, its waiting lines go, and so does its time."] | resolved | resolved in round 3 from fixed 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  | severity? should-fix 0.66 | A world that leaves the list and comes back within 10 seconds loses the time of its last notification, so it can notify again before the limit of I4. Neither a scenario nor Not covered names this. |
| R-15 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/server.rs",391] | resolved | resolved in round 4 from fixed 29d5f4101d1393a0d361d6e3a700ebd89c8197fb | 3 |  | severity? should-fix 0.71 | A waiting line that a replay moves to other streams is not checked against the read positions that the core already holds. Example: event 10 of `alpha/aria` waits in `main` with the way `bell`, the position of the person for `chat` is already 11, and a change of the rules makes the replay give event 10 in `chat`. The position covers the event, so the unseen mark goes, but the client still rings at the end of the wait. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line waits two seconds before it notifies"] | resolved | resolved in round 4 from fixed 29d5f4101d1393a0d361d6e3a700ebd89c8197fb | 3 |  |  | the requirement 'A line waits two seconds before it notifies' is PARTIAL: Each scenario holds and has a test. The sentence "IF the line counts as seen at the end of the wait, THEN the client SHALL NOT notify about it" breaks on one input: event 10 waits in `main` with the way `bell`, the core holds the read position 11 of `chat`, and a change of the rules makes the replay give event 10 in `chat`. The position then covers the line, and the client still rings at the time 2000, because `move_line` takes the new streams with no look at the positions. See ver-1. |
| R-17 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_config.rs",4969] | resolved | resolved in round 5 from fixed 9714f724ede41c37ada76a72ff4762bcd21555a5 | 4 |  | severity? should-fix 0.67 | The test `match_notify_two_rules` still passes when the walk does not join the ways of two rules. The rules run in the order of the file, and the last rule `hi` alone has `notice` and `desktop`, which is the whole expected value. With `ways = applied.ways` in place of `ways = ways.or(applied.ways)`, the way of the rule `me` is lost and the result is still `notice,desktop`. No other test has two rules with `notify` that apply to one line. |
| R-18 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line has the ways of each rule that applies"] | resolved | resolved in round 5 from fixed 9714f724ede41c37ada76a72ff4762bcd21555a5 | 4 |  |  | the requirement 'A line has the ways of each rule that applies' is PARTIAL: The code holds for the whole requirement. The scenario `Two rules with ways` has no test that fails without its behavior: the rule `hi` alone gives `notice,desktop`, so `match_notify_two_rules` passes when the walk keeps only the ways of the last rule. See ver-1. The other two scenarios have a good test. |
| R-20 | 6 | 6 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/model/late_replies.rs",178] | fixed | 54aeb3fd4e6fa96d0aee23121ed3447a2d89f0fc | 6 |  |  | While `LateReplies` holds a start that can become an answer about OSC 99, the key Alt+`_` goes back as a key and does not start a late graphics answer. Input: the player presses Alt+`]` as the probe ends, so the probe leaves ESC `]` open, and the terminal then answers the queries late. Alt+`_` of its graphics answer does not match `9`, the state goes to `Waiting`, and the text `Gi=31;OK` of the answer goes into the editor. A held CSI start does not have this fault, because `take_cut` gives the key to `take` again. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20270101-004340.749.yaml | e4e16260c901d0cfdf2962c83dbc8073109363b3 | sha256:d7aeb0ecd1df884c6977e4118d20ce134497d912d5f85b26454961e013c0cbe3 |
| architecture/target-views.c4 | 2b80c2388b351b2eec9a5225d4ab568665130c7d | sha256:bf6d49b355310e9f2c85e87498baccb8026150a292eefdf880b2c2295c213f94 |
| architecture/target.c4 | e9fdf4412c9fd0879610c502914daea56ac4f4c5 | sha256:b3531373084038748138b46aa8e26c4ebbdf8ca8e0a9fdf3208d4e4467c9a869 |
| crates/mu-cli/src/config_verb.rs | 642e786093755fd3962607fda6aa17656d8a3582 | sha256:192dc4ec82f8bb5b22f2776a4c29d913aeba7523077ef4614b14af792a8ceea9 |
| crates/mu-cli/src/world.rs | 0cc66fb39b74472af7f021835bfdffd5c0f35cf3 | sha256:9917d2950aace622389d725819c38de3dd2e09f775242d7f69435eb30d95e16d |
| crates/mu-cli/tests/config_store.rs | af7189927b6403ec51afcfd9679cc565d7ca408a | sha256:039a9b4d6fd3e52ce8a9d74891e09c9314ae0ca8d1dd8aa41052e1e6c71b8978 |
| crates/mu-cli/tests/journal.rs | ea1590d09d6a6d6f6f417f69b84b96d7897dec5e | sha256:2960d690784d5a8d829e9f6de2db930d83a7cf01f74869de7f28fa1747beff77 |
| crates/mu-cli/tests/journal_backup.rs | a24b62264cd1b5809d4ea9cdb8353888b923a8ac | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-cli/tests/line_notify.rs | 4338f11a09f19b1f06ff6953adc2a42e50528951 | sha256:8ea6f346609d5bfe7933eed875d53ed416d92a97616b046972287b5d09d45cd4 |
| crates/mu-cli/tests/older_streams.rs | c16eee4b7e6509b0ea02943bd7e3fbefdd5c82c7 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-cli/tests/search.rs | a001725cc476476c427cfe01235cd7659816190c | sha256:3b41dbc6780190d7744081235548fb0492169a0298321e00650a3deed48ed898 |
| crates/mu-cli/tests/source_rules.rs | 1e67b98fc1d0f57c8af5c4e1ec662885321ede66 | sha256:0043c6aec941c9bd92469a39fe4b3c4fedde7f0bbb06b866ec8d45ace99d0f12 |
| crates/mu-cli/tests/support/process.rs | 6e8c187cd5deb31046099a79ccda14585beed160 | sha256:0f3a175808bba6485e3e673db1d4bcb707b7246ef3a2bc71e7480d3b8ed07386 |
| crates/mu-cli/tests/telemetry_engine.rs | 07965300beffb6a8f299b53804ee9d548c9d0c7e | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-cli/tests/world_config.rs | 8c95fdad61188020036f715ed9757819a4209212 | sha256:449e9fdca5468c2b02a67d90ee242de1cdc3fead7322d29ecbe78d6a37ae886d |
| crates/mu-config/src/ansi.rs | 064c10120b6ffe828737ebc364d6a13372a8b76a | sha256:88aa66aa683218d9462fc54bb01993957f4d1177e77e5dec0f51917aea3e37c3 |
| crates/mu-config/src/layer.rs | 64d3f4706789b36dbf4b0cd34b2d3a56f5526230 | sha256:3c3d92ffd9da6f361b92475e0c6c210daceb5b2d264c95f9deae58111a13b3d5 |
| crates/mu-config/src/layout/table.rs | 700ee5250bf994683b81e19e7b0d6255c1055fe4 | sha256:6c8c9bd9d9a303fad2f2f45bff67513cbca24cc3745758837e5c6543f1e0a41c |
| crates/mu-config/src/lib.rs | 21264ea6e6c7f3165fc8f3c304e8d623a1c1096d | sha256:408a124625dfc4d7e78491854442c5531a638948e7ba1bac7a8f109bbf23d845 |
| crates/mu-config/src/ways.rs | 43e0a62c22fa3aaa138e3eaffcbe70492bce698e | sha256:6e5ce499022ee13c988679691daf0635082e0d72dbfa51c622d634c8fbd36b49 |
| crates/mu-core/examples/ic_search_cost.rs | c79f512edcf7e97ae9bddf329b57eadbeac2192c | sha256:3b41dbc6780190d7744081235548fb0492169a0298321e00650a3deed48ed898 |
| crates/mu-core/src/event.rs | 9bc3d7490fa4056a8e12ff19753fd23fcd550b7a | sha256:7abbb23f975c096780aa6dd39cb9bea843e81c05e0627e48c0ed4b2720529be4 |
| crates/mu-core/src/journal.rs | 3916785e55911f348d31f39a1902d8b1e7c35527 | sha256:255cd6486218e858775e135464ff4935d943bf0c7358dbb2926c7e881f2003e5 |
| crates/mu-core/src/journal/contract.rs | 8eb4fbb764ebae00e7bc8ce1155527df4e722e9f | sha256:ee91ce579046cbd7aa739c1fb6c9a1cbf945dc93df632087c23ab769c1d3e3f5 |
| crates/mu-core/src/journal/file.rs | 1baba3fc0cc0b4c91bee4665a86c313000014763 | sha256:a124ac490df306d1c272699ce0e4fc03e8f77cb65a01ce03c3f9c907f3b16276 |
| crates/mu-core/src/journal/migrate.rs | e6fc9f38efaf3cd6f9184a9cccf563c4263d1b25 | sha256:6575c6bde26163af0093b6ce1947a332bf3a5dc81306c6ec84cdd49bdfa5064b |
| crates/mu-core/src/judge.rs | 7d851051d1d15fa38f481ff89e790f9ba39c2792 | sha256:f4d18cf0b35b66a9c6b242d830d4f5dfe3d9849ce03a09621ba5a994da3dca4c |
| crates/mu-core/src/player_names.rs | 3865dcaf2c6808f8574978458dc0185e762b6303 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-core/src/rules.rs | db04c100ff626b62e5fbfaa9591b5776f9d30fa0 | sha256:43b91988d6653e82c2dd7257bdf98879069203eb51981495afcf1bfa30449924 |
| crates/mu-core/src/session.rs | b5e47f115b6bec0f8509180df9f9e59dd32eb628 | sha256:f86878b550ddbdcb8f9d0b96eba20fdc5ea9417142b307dc3c9a48a5726dfeeb |
| crates/mu-core/tests/connection.rs | 1178b02bfdb564232d85225acc6546cfba83f318 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-core/tests/portal.rs | aacf9a81b2b5762127efd6b2ad8f24c73d593ca9 | sha256:4e37794dd03331501ffce087e3e8aeeb5df3bddee1f53f0f11091f2dc415436c |
| crates/mu-core/tests/restore_hold.rs | b77f93811d83c5aea187d9c9cbe0e9559eb4f3eb | sha256:3b41dbc6780190d7744081235548fb0492169a0298321e00650a3deed48ed898 |
| crates/mu-model/proptest-regressions/state/notify.txt | 3b6ec72a5df7399f43b6f7d6847b39916167b34a | sha256:d2c1833fe45f58239b4cf5e5750ffa63d43605d5336a847d99f01d0dee02fee5 |
| crates/mu-model/src/configure.rs | 16d3c61ae3c6a1117ce40957162cb4b37bc21f78 | sha256:3789cae4998b66b4d0c62d4d905a81ccad87c224ba61d4d16f5f85d37433a224 |
| crates/mu-model/src/core.rs | a62242213b1225687ec9f4b9674578f7a944ec45 | sha256:1e3e0841bc16ac26a21c07803be113e23b17d53465dad25bc5e451e07e86543a |
| crates/mu-model/src/drive.rs | 258c2ff0ec476a91bd7805e4e83bf70fc942a39b | sha256:44e0a8b632df369ce3b94aa7093c20ca791efcbe20816780c9092f313b642e24 |
| crates/mu-model/src/edge.rs | b179e2a91653242e70b032085e8a49c728389953 | sha256:397695f3b941e203daef0cb4273f5a3dfedb6d6eb0507a805a11aeb68f02ad94 |
| crates/mu-model/src/input.rs | eec6c7135ec72d2e46db1fa1d3e42124f0400f67 | sha256:8712324da5b17716c49d9409efb501535476c5cfd2bc3998e491ee85b8d92641 |
| crates/mu-model/src/lib.rs | 0af3638867fc597969e38fda934aeed126346170 | sha256:ded70323b467ad09195b31bd64d457ef16f9d6087451fb9ba94a9cdbd5198209 |
| crates/mu-model/src/server.rs | f633d0c0e8b616c198d3e3d2f37e1ab4501c790a | sha256:6eb926d02ad8434a035b4c967eadfcd825d01e3afccbe01282d32800a5f3a4c3 |
| crates/mu-model/src/state.rs | 00117c90af4e1a530d64fced567272620a4caa36 | sha256:194e5f792db85424a608d549d4eb323388bb01722f1a09121ccc0a84dbcea92b |
| crates/mu-model/src/state/notices.rs | ddedb27b6ebe032535c1a372933362b4c29664b3 | sha256:f43bdc27d036bd7cfc60d5c6b7fcfa6327f48737a6ba1530fafb7d2c2fb9f219 |
| crates/mu-model/src/state/notify.rs | bce37846290796465d5da280900324286138ba30 | sha256:ad78e138dc43a28f7e8b04ef36dd21aa0987b22403dbe99d736c4dfd1e276ee9 |
| crates/mu-model/src/state/sight.rs | 043be637a12f26e7779274266b8f5929e551edc2 | sha256:e4a14641f45ce87b7f4fa5f6dedcedf017e31db0de90345800075bad14e192f0 |
| crates/mu-model/tests/changes.rs | d0aed88a45ee88701b03788cd9beaf3d4cefc5a2 | sha256:c964d4b9a7e315339727df3df539cc0b53cacca9937b39e11efbb1a6b6835ad9 |
| crates/mu-model/tests/notifications.rs | dadd03753f902d0d26cca668e74dd9d35d9bc44f | sha256:170faa7f2566a4cbaefbe32dac71eb952edec72c57ddea7e6800b507be0f65ff |
| crates/mu-proto/proto/mu/v1/portal.proto | 230f7c86e9b5ae8517dcccf2a4e78f3546f5adf6 | sha256:5a922e893dffbe0da0bee0091bc0fad7597c0fed819bba906e076305a86da650 |
| crates/mu-server/src/backup.rs | 0e4f4d1c19e821a173ba6c26151fa0bf0c054eca | sha256:cc9a287ddc1d06670aa987e594e90228e218440fab7fc2270e772a0f78731452 |
| crates/mu-server/src/convert.rs | 66674365c4c5941c722f755aaeaee8eab29badd2 | sha256:0c7153478ffa8ebe5e51f1b46be49c1dd98b844df937d43b59ea51ac9a2aea9e |
| crates/mu-server/src/presence/tests.rs | 72f274bd3a4bfdef05b80719265bc882ebf5645f | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-server/src/service.rs | 444d45f526df0c04b95c09e5cf88c9891147b792 | sha256:eab4fd8c33ef23cee54142727accf9aaf81e92b17b5b0529cb433f82f120f2ef |
| crates/mu-server/src/store.rs | 6b77f03b974b0ee177e0773ebba1da293ff79aaa | sha256:930f0e2e1dac1bc2f2d9091b3e78e858d3caa96b2e68ab632b74f08253b47868 |
| crates/mu-server/src/test_api.rs | 0468de02ad23bc4e73191e08139e26c9d0c40b9c | sha256:3b41dbc6780190d7744081235548fb0492169a0298321e00650a3deed48ed898 |
| crates/mu-server/tests/devices.rs | d996e88aa37f3ff40d337c972025259422dcfca3 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-server/tests/presence.rs | e0cf9e5387b1137babc8021486aeff3d1057a700 | sha256:67ca95040b971f27f83b2a11b75e78e81fb0ed179e4bb4b6b640db14b29f4110 |
| crates/mu-server/tests/store.rs | 8ed11a18e7dba4ca3bcc8f18a24e4b1ea3749a28 | sha256:3b41dbc6780190d7744081235548fb0492169a0298321e00650a3deed48ed898 |
| crates/mu-server/tests/support/mod.rs | 40611b292a27527e59c67d7e283baea4bc74da0a | sha256:a786fb3088c548ee5c78c4eb28bcac445054ec7db7837b65c47f7bfe23520257 |
| crates/mu-tui/src/lib.rs | 8ee09b0f0b2b53baca286c117381285b8b239e5b | sha256:9fc2735a9f4d069b796811a960a0d6c751a55607a88f3fd3d6511b68549c434c |
| crates/mu-tui/src/model.rs | 257eeefed2c32710e59d9f0b4bb4c2ae4b5d4d4f | sha256:63003e04990739c3a5c35e37985fc201123ca78e5956716ea21098ecb2a7b586 |
| crates/mu-tui/src/model/late_replies.rs | 2fa418c32cc8fdce77e2b08e3212e85ca022c510 | sha256:bab4783e339416536d231c93ba3d098a2c26e72312ef8c92ec8fe609c865cde8 |
| crates/mu-tui/src/notify.rs | 5ca71cae317301f7f2a58bdc435c18ec539cdd25 | sha256:d830531fcee3b9a56d0b2ebdbc8defc6987ecca9d51b32708694f7d55a4045b7 |
| crates/mu-tui/src/probe.rs | 22a85a070ef17590cf283436cfe195a19d0c1721 | sha256:1f3c0a0547055e4687afa97def969ff611e55054439c853ace12585e0e9012a8 |
| crates/mu-tui/src/run.rs | 5f591d4c3953ae6ad4bfc1b6d586b47947ab4aa6 | sha256:19c59c183fad3fe6175f55e8f2fe4452bae8edf6aa2b0ab340f946fd5c0f781d |
| crates/mu-tui/src/update.rs | 677db03053be0d70b439cc08240855911ebfd54b | sha256:8fb86aaae1dd24ca55c1926e13bd557de297ad953aa04cfd464dae332476c5bd |
| crates/mu-tui/tests/notify.rs | 26e1e123139a8b1073107d139f8dbcec542a1b50 | sha256:64285c5f222f94eab6584f0697c2987a01947ec165b00663e84a6d8e8292f11b |
| crates/mu-tui/tests/probe.rs | 115d04118230fff6add9c3d22fb9e9d58d73a4a9 | sha256:18611bbb91a725f8efd7b471f283255c6869e3d68b30fc0fd16bd480295a18d2 |
| crates/mu-tui/tests/support/client.rs | e20cd5d5cf0783205393829372ea9aa8643ae1ac | sha256:639c9df6236fe2facac97ce85f6f6557dbe9723d2b47a6474c5bfe7f3110d55a |
| crates/mu-tui/tests/update.rs | 098938aa31b0fe86464f9246e8c849275004393f | sha256:5bd4504b2e1c5995a22c56db828235c0c4d91cf2f3fe9c8ab0409ec103b19d10 |
| docs/src/content/docs/architecture/target.mdx | f6808978c007f2b247c6cacdc07b45f99a18e790 | sha256:17cc6667fcebc8603b8cf4c676733bcd95a17eb95cfe3e619eaad6f8ec8a62d9 |
| docs/src/content/docs/decisions/character-width.md | 92db9b895b732ec7d175936d5322ec05c9d9fffe | sha256:1dc01e7f701b6d6d7b211b50c47c2e3f4fb6eeddf5286d51f364a9f49b2732d6 |
| docs/src/content/docs/decisions/client-notices.md | 125c5f376bedfdcd5b9d60d02fbd2c8746990605 | sha256:2134df18078911437f01489c3ee96e695f894e87ab78e4bc8d7cd5abbe1f59c7 |
| docs/src/content/docs/decisions/path-of-a-line.mdx | 413f3b6bb5db99cca2f561b82d398ae294ae5cdc | sha256:3693be08ae12130e7c0d4f2adf5bb90c8aa4c1ae2e612d0ec7266cf97b4d9709 |
| docs/src/content/docs/glossary.md | b9e0016385adf01d26abe210754280191a07cddc | sha256:794a03f25f996bc8cd3585c2dd10cc13a390d697e90ccec990ea983541214598 |
| docs/src/content/docs/guides/client.md | f049881ceda34414ced2d81f4a64b54a9612d7a3 | sha256:a56a10bb5b40b9e87581b33fb9305e667b1970c03f12dcd2218f4d53a2c413f0 |
| docs/src/content/docs/guides/configuration.md | 29df8ef302b003adc0b33564e70daef5573d1869 | sha256:78af3e1fc2ef9fb51bca0117b356d60f83d0e8e4c5f2be40ca31be1db42cf877 |
| openspec/changes/line-notify/.openspec.yaml | ae3090f23fc540ca6724cb63749995d14dd89d22 |  |
| openspec/changes/line-notify/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/line-notify/design.md | f6fb9208ae75f5f4a70bfc6465a04e7aa87fcf5e |  |
| openspec/changes/line-notify/explore.md | a56efd38b83954bc1d854f02636e46d178a3d0d8 |  |
| openspec/changes/line-notify/proposal.md | a7f75f670214abe8b810ad2f8dd8fa072e34b796 |  |
| openspec/changes/line-notify/specs/client-config/spec.md | 1e15f86edf83280d50ec8609a300d36f1c6b6b5c |  |
| openspec/changes/line-notify/specs/client-layout/spec.md | d925ea4592266183227b1f02f281da57a6f99ca1 |  |
| openspec/changes/line-notify/specs/client-notices/spec.md | bae335c83ec9168e3e7df14ed0d70ed1f4bd1096 |  |
| openspec/changes/line-notify/specs/config-store/spec.md | 83fcbe0d78d993741f67b8a6ef6dc37c8fb14242 |  |
| openspec/changes/line-notify/specs/developer-workflow/spec.md | d569ba329e4d9204ce0d588b0ed1a453f31daa00 |  |
| openspec/changes/line-notify/specs/line-notifications/spec.md | 36adff10a9b4ae57ae87d92d5b6305a411d6c2ee |  |
| openspec/changes/line-notify/specs/line-rules/spec.md | 51d516626f186936cada60726f8c36887b701a93 |  |
| openspec/changes/line-notify/tasks.md | sha256:001597a62ab4a1ddfdd6e5c079071382cf6aee8508a1b2cc8e6737f9c155ee20 |  |
| openspec/review.json | absent |  |

## Plan review (2027-01-01)

Verdict approve at head 7575130a801e52c416aed55ef9f3ab8a890dcbe4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
