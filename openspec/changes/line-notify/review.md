---
verdict: changes-requested
phase: implementation
reviewed_at: 2027-01-01T06:01:15+00:00
head: 5385d774ab7a22c17a0132c435483a680447476c
round: 3
next_id: 17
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
| R-15 | verify | blocker | in-change | A waiting line that a replay moves to other streams is not checked against the read positions that the core already holds. Example: event 10 of `alpha/aria` waits in `main` with the way `bell`, the position of the person for `chat` is already 11, and a change of the rules makes the replay give event 10 in `chat`. The position covers the event, so the unseen mark goes, but the client still rings at the end of the wait. | crates/mu-model/src/server.rs:391 — "if self.notify.move_line(id, event.seq, streams) \|\| event.ways.is_empty() {" | Compute `has_read` for the new streams before the early return of `wait_to_notify`, and let `move_line` set `seen` when it is true (never clear it). Or run the look by read position in `end_load` before `notify_due`. Add a test to `crates/mu-model/tests/notifications.rs`: a line with a way waits in `main`, a position of `chat` at or above its number comes, `streams_changed` and the replay give the line in `chat`, and no notification comes at 2000. |  | severity? should-fix 0.71 | wrong-behaviour |
| R-16 | verify | blocker | in-change | the requirement 'A line waits two seconds before it notifies' is PARTIAL: Each scenario holds and has a test. The sentence "IF the line counts as seen at the end of the wait, THEN the client SHALL NOT notify about it" breaks on one input: event 10 waits in `main` with the way `bell`, the core holds the read position 11 of `chat`, and a change of the rules makes the replay give event 10 in `chat`. The position then covers the line, and the client still rings at the time 2000, because `move_line` takes the new streams with no look at the positions. See ver-1. | review > requirement — "A line waits two seconds before it notifies" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table notify turns each way off | MET | crates/mu-config/src/layer.rs:407 — "notice: self.notice.unwrap_or(Ways::ALL.notice),"; crates/mu-config/src/layer.rs:389 — "#[serde(deny_unknown_fields)]"; crates/mu-server/src/store.rs:936 — "notify: merged.notify.unwrap_or_default().ways(),"; crates/mu-model/src/configure.rs:223 — "sent.map_or(self.configuration.notify, \|sent\| Ways {"; crates/mu-model/src/state.rs:409 — ".take_due(self.now, self.configuration.notify, name_of);"; crates/mu-cli/tests/config_store.rs:1281 — "assert!(has_line(&output, line), "{line}: {}", stdout(&output));"; crates/mu-cli/tests/config_store.rs:1293 — "&of_host("notify.bell = true"),"; crates/mu-cli/tests/config_store.rs:1309 — "bad_notify("bell = \\"loud\\"", "bell").await;"; crates/mu-cli/tests/config_store.rs:1314 — "bad_notify("phone = true", "phone").await;"; crates/mu-model/tests/notifications.rs:261 — "assert_eq!(at(&rig, 2000), []);" |  | 3 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:117 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:143 — "pub notify: Option<NotifyTable>,"; crates/mu-cli/tests/config_store.rs:1118 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1124 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1320 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1336 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1861 — ""statusline.left = [\\"world\\"] # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1872 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1878 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1970 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 3 |
| A line stays in the output where it arrived | MET | crates/mu-model/src/state.rs:1008 — "let keys = route_notice(&self.layouts, &self.session, owner, Outputs::Showing);"; crates/mu-model/src/state.rs:965 — "let owner = Owner::of(self.focused());"; crates/mu-model/src/state.rs:429 — "let keys = route_notice(&self.layouts, &self.session, &owner, Outputs::Naming);"; crates/mu-model/src/server.rs:337 — "let (keys, missing) = self.route(Some(id), streams.names());"; crates/mu-model/src/server.rs:206 — "self.replay_notices();"; crates/mu-model/src/texts.rs:364 — "Owner::World(world),"; crates/mu-tui/tests/app.rs:4736 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/app.rs:4750 — "assert!(!has_a_notice_row(&mut app, "notices"));"; crates/mu-tui/tests/update.rs:1782 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:4777 — "assert!(!has_a_notice_row(&mut app, "main"));"; crates/mu-tui/tests/app.rs:3653 — "rows.iter().all(\|row\| !row.contains("nowhere/nobody")),"; crates/mu-tui/tests/app.rs:3634 — "assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);"; crates/mu-model/tests/notifications.rs:445 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 3 |
| An info notice shows in the statusline | MET | crates/mu-model/src/state/notices.rs:163 — "Level::Info => Some(STATUS_NOTICE_MS),"; crates/mu-model/src/state/notices.rs:175 — "self.status = Some(shown);"; crates/mu-model/src/state.rs:1153 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-tui/src/statusline.rs:37 — ".map(\|shown\| model.led(Level::Info, &shown.text));"; crates/mu-tui/tests/app.rs:5168 — "status.starts_with(support::INFO) && status.contains("plan"),"; crates/mu-tui/tests/app.rs:5215 — "(before.contains("plan"), bottom_row(&mut app)),"; crates/mu-model/tests/notifications.rs:454 — "assert_eq!(rig.notices(ARIA, Level::Info), none());" |  | 3 |
| The alert bar and the statusline notice belong to a world | MET | crates/mu-model/src/state/notices.rs:57 — "self.lasts_at(now) && (self.owner == Owner::Client \|\| self.owner.world() == focused)"; crates/mu-model/src/state.rs:426 — ".place(&Owner::Client, Level::Info, &text, self.now);"; crates/mu-model/src/state.rs:428 — "let owner = Owner::World(notification.world);"; crates/mu-tui/tests/app.rs:5479 — "(None, Some(support::warning("down")))"; crates/mu-tui/tests/app.rs:5508 — "reversed && row.starts_with(support::WARNING) && row.contains("no current world"),"; crates/mu-model/tests/notifications.rs:423 — "assert_eq!(status(&rig), want);"; crates/mu-model/tests/notifications.rs:445 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 3 |
| mu config show prints the defaults of a table that the server does not send | MET | crates/mu-cli/src/config_verb.rs:185 — "let (notify, ways) = (reply.notify.as_option(), Ways::ALL);"; crates/mu-cli/src/config_verb.rs:203 — "notify.map_or(ways.notice, \|sent\| sent.notice),"; crates/mu-cli/src/config_verb.rs:246 — ".map_or("default", String::as_str)"; crates/mu-config/src/layer.rs:617 — ""notify.notice","; crates/mu-cli/src/config_verb.rs:342 — "let text = render(&proto::GetClientConfigResponse::default());"; crates/mu-cli/src/config_verb.rs:346 — ""notify.notice = true # default\\n","; crates/mu-cli/src/config_verb.rs:354 — "assert!(text.contains(line), "{line}: {text}");" |  | 3 |
| Only a new line has ways | MET | crates/mu-core/src/session.rs:2286 — "(streams, ways) = (route.streams, route.ways);"; crates/mu-core/src/journal.rs:802 — "ways: Ways::NONE,"; crates/mu-core/src/journal/file.rs:625 — "ways: mu_config::Ways::NONE,"; crates/mu-server/src/convert.rs:182 — "ways: event.ways.iter().map(\|each\| way(each).into()).collect(),"; crates/mu-core/src/journal/contract.rs:1764 — "assert_eq!(read.ways, Ways::NONE);"; crates/mu-cli/tests/line_notify.rs:101 — "assert_eq!(live.ways, [Way::WAY_BELL, Way::WAY_DESKTOP]);"; crates/mu-cli/tests/line_notify.rs:151 — "assert_eq!(places(&screen.output(), b"\\x07").len(), 1);" |  | 3 |
| A line waits two seconds before it notifies | PARTIAL | crates/mu-model/src/state/notify.rs:53 — "let waited = self.lines.first()?.came.saturating_add(WAIT_MS);"; crates/mu-model/src/server.rs:391 — "if self.notify.move_line(id, event.seq, streams) \|\| event.ways.is_empty() {"; crates/mu-model/tests/notifications.rs:117 — "assert_eq!(bodies(&rig, 1999), none());" | Each scenario holds and has a test. The sentence "IF the line counts as seen at the end of the wait, THEN the client SHALL NOT notify about it" breaks on one input: event 10 waits in `main` with the way `bell`, the core holds the read position 11 of `chat`, and a change of the rules makes the replay give event 10 in `chat`. The position then covers the line, and the client still rings at the time 2000, because `move_line` takes the new streams with no look at the positions. See ver-1. | 3 |
| A world notifies one time in ten seconds | MET | crates/mu-model/src/state/notify.rs:55 — "Some(after.map_or(waited, \|after\| after.max(waited)))"; crates/mu-model/src/state/notify.rs:143 — "let mut lines: Vec<Waiting> = world.lines.extract_if(.., ended).collect();"; crates/mu-model/tests/notifications.rs:203 — "let want = [(2000, "L1".to_owned()), (12_000, "L5 (+3 more)".to_owned())];"; crates/mu-model/src/state/notify.rs:403 — "prop_assert_eq!(found, modeled(&mut lines, &mut last, now));" |  | 3 |
| A way that is off does not count | MET | crates/mu-model/src/state/notify.rs:144 — "lines.retain(\|line\| !line.seen && !line.ways.and(on).is_empty());"; crates/mu-model/tests/notifications.rs:250 — "assert_eq!(at(&rig, 2000), [told(ARIA, "L2", 0, NOTICE)]);" |  | 3 |
| A waiting line follows its world | MET | crates/mu-model/src/server.rs:616 — "self.notify.forget(world);"; crates/mu-model/src/server.rs:108 — "self.notify.keep_up_to(0);"; crates/mu-model/src/state.rs:406 — "let name_of = \|world\| self.session.name_of(world).unwrap_or_default().to_owned();"; crates/mu-model/tests/notifications.rs:270 — "assert_eq!(bodies(&rig, 2000), none());"; crates/mu-model/tests/notifications.rs:284 — "assert_eq!(at(&rig, 2000), [want]);"; crates/mu-model/tests/notifications.rs:294 — "assert_eq!(bodies(&rig, 2000), ["Hi"]);" |  | 3 |
| The text of a notification is safe and short | MET | crates/mu-model/src/state/notify.rs:241 — "walk(line, &SCREEN, &mut plain);"; crates/mu-model/src/state/notify.rs:249 — "if text.chars().count() > TEXT_MAX {"; crates/mu-model/src/edge.rs:1087 — "format!("{} (+{} more)", self.text, self.more)"; crates/mu-model/src/state/notify.rs:265 — "assert_eq!(text_of("\\x1b[31mHi\\x1b[0m\\x07 Aria\\u{85}"), "Hi Aria");"; crates/mu-model/src/state/notify.rs:276 — "assert_eq!(text_of(&"é".repeat(201)), format!("{}…", "é".repeat(199)));" |  | 3 |
| The way notice shows in the statusline | MET | crates/mu-model/src/state.rs:426 — ".place(&Owner::Client, Level::Info, &text, self.now);"; crates/mu-model/src/state/notices.rs:175 — "self.status = Some(shown);"; crates/mu-model/tests/notifications.rs:423 — "assert_eq!(status(&rig), want);"; crates/mu-model/tests/notifications.rs:425 — "assert_eq!(status(&rig), None);" |  | 3 |
| The line of the notice goes to an output for the notices | MET | crates/mu-model/src/state.rs:1153 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-config/src/layout/table.rs:174 — "Some(show) => show.to_texts().iter().any(\|text\| text == name.as_str()),"; crates/mu-model/src/state.rs:840 — "let keys = route_notice(layouts, session, owner, kept.outputs());"; crates/mu-model/tests/notifications.rs:445 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);"; crates/mu-model/tests/notifications.rs:454 — "assert_eq!(rig.notices(ARIA, Level::Info), none());"; crates/mu-model/tests/notifications.rs:476 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 3 |
| The way bell rings the terminal | MET | crates/mu-tui/src/notify.rs:33 — "let bell = if notification.ways.has(Way::Bell) {"; crates/mu-tui/src/run.rs:378 — "out.write_all(&bytes)?;"; crates/mu-tui/tests/notify.rs:123 — "assert_eq!(written(&mut client, 2000), [b"\\x07"]);" |  | 3 |
| The client asks the terminal for OSC 99 | MET | crates/mu-tui/src/probe.rs:71 — "out.push_str(notify::QUERY);"; crates/mu-tui/src/probe.rs:535 — "Answer::Osc99 if !outcome.complete => outcome.desktop = Desktop::Osc99,"; crates/mu-tui/src/model/late_replies.rs:166 — "Late::Osc { started: true } if alt('\\\\') \|\| bell => (Late::Waiting, Taken::Part),"; crates/mu-tui/tests/probe.rs:459 — "assert_eq!(outcome_of(&bytes).desktop, Desktop::Osc99);"; crates/mu-tui/tests/update.rs:271 — "assert_eq!(model.input(), "x", "{cut} {end:?}");"; crates/mu-cli/tests/line_notify.rs:83 — "assert_eq!(places(&output, OSC_99), query);" |  | 3 |
| The way desktop writes one notification | MET | crates/mu-tui/src/notify.rs:52 — "format!("{bell}\\x1b]9;{text}\\x1b\\\\")"; crates/mu-tui/src/notify.rs:55 — "let (title, body) = (STANDARD.encode(name), STANDARD.encode(body));"; crates/mu-tui/src/model.rs:835 — "self.notified += u64::from(notification.ways.has(Way::Desktop));"; crates/mu-tui/tests/notify.rs:69 — "[b"\\x1b]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\\x1b\\\\\\"; crates/mu-tui/tests/notify.rs:80 — "[b"\\x1b]9;alpha/aria: 4;1;50\\x1b\\\\"]" |  | 3 |
| The client core gives each notification one time | MET | crates/mu-model/src/core.rs:333 — "self.act(\|state\| std::mem::take(&mut state.notifications))"; crates/mu-model/tests/notifications.rs:185 — "assert_eq!(first, [told(ARIA, "Hi Aria", 0, &[Way::Desktop])]);"; crates/mu-model/tests/notifications.rs:186 — "assert_eq!(rig.core.take_notifications(), []);" |  | 3 |
| The field notify is a list of ways | MET | crates/mu-core/src/rules.rs:187 — "fn ways(name: &str, value: &toml::Value) -> Result<Ways, FieldError> {"; crates/mu-core/src/rules.rs:190 — "if texts.is_empty() {"; crates/mu-core/src/rules.rs:197 — "Way::from_word(text).ok_or_else(\|\| {"; crates/mu-cli/tests/world_config.rs:4953 — ""bell\\tHi Aria\\n""; crates/mu-cli/tests/world_config.rs:4963 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);"; crates/mu-cli/tests/world_config.rs:4917 — "&["games/alpha.toml", "rules.chan.notify", part]," |  | 3 |
| A line has the ways of each rule that applies | MET | crates/mu-core/src/rules.rs:692 — "ways = ways.or(applied.ways);"; crates/mu-core/src/rules.rs:693 — "if rule.stop {"; crates/mu-cli/tests/world_config.rs:4970 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);"; crates/mu-cli/tests/world_config.rs:4979 — "["notice", "bell"]"; crates/mu-cli/tests/world_config.rs:4986 — "assert_eq!(match_lines(&config, &["Hi Aria"]), "main\\tHi Aria\\n");" |  | 3 |
| A capture has ways only on its first line | MET | crates/mu-core/src/rules.rs:733 — "ways: Ways::NONE,"; crates/mu-core/src/rules.rs:761 — "ways: rule.ways,"; crates/mu-cli/tests/world_config.rs:4997 — "["bell", "", ""]"; crates/mu-core/src/rules.rs:1707 — "assert_eq!(later.ways, Ways::NONE);" |  | 3 |
| `mu world match --notify` shows the ways of each line | MET | crates/mu-cli/src/world.rs:79 — "#[arg(long, conflicts_with_all = ["names", "pages", "styles"])]"; crates/mu-cli/src/world.rs:275 — "Ok(world) if *notify => run_match(&world, \|route\| route.ways.to_string()),"; crates/mu-cli/src/world.rs:625 — "crate::warn("world", error);"; crates/mu-cli/tests/world_config.rs:5009 — ""notice,bell,desktop\\tHi Aria\\n\\tHi Bob\\n""; crates/mu-cli/tests/world_config.rs:5019 — "assert_eq!(succeeds(&output), format!("\\t{line}\\n"));"; crates/mu-cli/tests/world_config.rs:5033 — "assert_eq!(output.status.code(), Some(2), "{error}");" |  | 3 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:47 — "const ACTIONS: &[&str] = &["stream", "stop", "style", "ic", "notify"];"; crates/mu-core/src/rules.rs:267 — "if let Some(key) = table.keys().find(\|key\| !FIELDS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:272 — ".ok_or_else(\|\| field_error(name, "pattern", "a rule with an action must have it"))?;"; crates/mu-cli/tests/world_config.rs:4927 — "table["rules"]["me"]["notify"].as_str(),"; crates/mu-cli/tests/world_config.rs:2416 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2456 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);"; crates/mu-cli/tests/world_config.rs:1900 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);"; crates/mu-cli/tests/world_config.rs:2378 — "assert_eq!(names(&text, "rules"), ["chan"]);"; crates/mu-cli/tests/world_config.rs:2389 — "assert_eq!(table["rules"]["sep"]["ic"].as_bool(), Some(false), "{text}");"; crates/mu-cli/tests/world_config.rs:2669 — ""main\\tBob pages: hi\\n"" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The defaults of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_defaults_of_notify"}] | covered | pass | 3 |
| One way off for one device | [{"file":"crates/mu-cli/tests/config_store.rs","test":"one_way_off_for_one_device"}] | covered | pass | 3 |
| A bad value of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_bad_value_of_notify"}] | covered | pass | 3 |
| An unknown field of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_notify"}] | covered | pass | 3 |
| A reload turns a way off | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_reload_turns_a_way_off"}] | covered | pass | 3 |
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 3 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 3 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 3 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 3 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 3 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 3 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 3 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 3 |
| A refused line goes to the notices | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_goes_to_the_notices_block"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_goes_to_the_notices"}] | covered | pass | 3 |
| A refused line of a world that lost the focus | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_of_another_world_waits_in_its_notices"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"}] | covered | pass | 3 |
| A refused line after a Reset | [{"file":"crates/mu-tui/tests/update.rs","test":"a_refused_line_notice_comes_back_after_a_reset"}] | covered | pass | 3 |
| A line with no world goes to the notices | [{"file":"crates/mu-tui/tests/app.rs","test":"enter_with_no_world_goes_to_the_notices_block"},{"file":"crates/mu-cli/tests/client.rs","test":"a_line_with_no_world_goes_to_the_notices"}] | covered | pass | 3 |
| A notice shows under the world in focus only | [{"file":"crates/mu-tui/tests/app.rs","test":"a_notice_shows_under_the_world_in_focus_only"},{"file":"crates/mu-cli/tests/client.rs","test":"a_notice_shows_under_the_world_in_focus_only"}] | covered | pass | 3 |
| An output that comes later starts with new lines | [{"file":"crates/mu-tui/tests/app.rs","test":"an_output_that_comes_later_starts_with_new_lines"},{"file":"crates/mu-cli/tests/client.rs","test":"an_output_that_comes_later_starts_with_new_lines"}] | covered | pass | 3 |
| A rewritten plan | [{"file":"crates/mu-tui/tests/app.rs","test":"a_rewritten_plan"},{"file":"crates/mu-config/tests/theme.rs","test":"the_built_in_values"}] | covered | pass | 3 |
| The notice goes after 5 seconds | [{"file":"crates/mu-tui/tests/app.rs","test":"the_notice_goes_after_5_seconds"}] | covered | pass | 3 |
| A refused line of a world that lost the focus | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"}] | covered | pass | 3 |
| A notice of no world | [{"file":"crates/mu-tui/tests/app.rs","test":"a_notice_of_no_world"}] | covered | pass | 3 |
| An older server that sends neither table | [{"file":"crates/mu-cli/src/config_verb.rs","test":"config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults"}] | covered | pass | 3 |
| A new line and a later read | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_new_line_and_a_later_read"}] | covered | pass | 3 |
| A rule that comes after the line | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_rule_that_comes_after_the_line"}] | covered | pass | 3 |
| A line during a lost connection | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_line_during_a_lost_connection"}] | covered | pass | 3 |
| Nobody sees the line | [{"file":"crates/mu-model/tests/notifications.rs","test":"nobody_sees_the_line"}] | covered | pass | 3 |
| The player looks at the pane | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_player_looks_at_the_pane"}] | covered | pass | 3 |
| The player comes back in time | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_player_comes_back_in_time"}] | covered | pass | 3 |
| Another client shows the line | [{"file":"crates/mu-model/tests/notifications.rs","test":"another_client_shows_the_line"}] | covered | pass | 3 |
| A line during a load | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_line_during_a_load"}] | covered | pass | 3 |
| Five lines in a short time | [{"file":"crates/mu-model/tests/notifications.rs","test":"five_lines_in_a_short_time"}] | covered | pass | 3 |
| A line that is too young | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_line_that_is_too_young"}] | covered | pass | 3 |
| Two worlds | [{"file":"crates/mu-model/tests/notifications.rs","test":"two_worlds"}] | covered | pass | 3 |
| The ways of several lines | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_ways_of_several_lines"}] | covered | pass | 3 |
| Only the bell is off | [{"file":"crates/mu-model/tests/notifications.rs","test":"only_the_bell_is_off"}] | covered | pass | 3 |
| A world goes | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_world_goes"}] | covered | pass | 3 |
| A world gets another name | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_world_gets_another_name"}] | covered | pass | 3 |
| A change of the rules during the wait | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_change_of_the_rules_during_the_wait"}] | covered | pass | 3 |
| Colors and control characters | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::colors_and_control_characters"}] | covered | pass | 3 |
| The longest text | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::the_longest_text"}] | covered | pass | 3 |
| A hidden character | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::a_hidden_character"}] | covered | pass | 3 |
| A notice of another world | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_notice_of_another_world"}] | covered | pass | 3 |
| A layout with an output for the notices | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_layout_with_an_output_for_the_notices"}] | covered | pass | 3 |
| A layout with no output for the notices | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_layout_with_no_output_for_the_notices"}] | covered | pass | 3 |
| An output that shows each stream | [{"file":"crates/mu-model/tests/notifications.rs","test":"an_output_that_shows_each_stream"}] | covered | pass | 3 |
| One bell for several lines | [{"file":"crates/mu-tui/tests/notify.rs","test":"one_bell_for_several_lines"}] | covered | pass | 3 |
| A terminal with OSC 99 | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_terminal_with_osc_99"},{"file":"crates/mu-tui/tests/probe.rs","test":"an_osc_99_answer"}] | covered | pass | 3 |
| A terminal with no answer | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_terminal_with_no_osc_99"},{"file":"crates/mu-tui/tests/probe.rs","test":"no_osc_99_answer"}] | covered | pass | 3 |
| The sequence OSC 99 | [{"file":"crates/mu-tui/tests/notify.rs","test":"the_sequence_osc_99"},{"file":"crates/mu-tui/tests/notify.rs","test":"a_second_id"}] | covered | pass | 3 |
| The sequence OSC 9 | [{"file":"crates/mu-tui/tests/notify.rs","test":"the_sequence_osc_9"}] | covered | pass | 3 |
| A client takes a notification | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_client_takes_a_notification"}] | covered | pass | 3 |
| One word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_one_word"}] | covered | pass | 3 |
| A list with a word two times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_word_two_times"},{"file":"crates/mu-config/src/ways.rs","test":"the_ways_join_and_print_in_order"}] | covered | pass | 3 |
| An unknown word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_unknown_way"}] | covered | pass | 3 |
| An empty list of ways | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_empty_list_of_ways"}] | covered | pass | 3 |
| A value that is no word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_way_that_is_no_word"}] | covered | pass | 3 |
| Two rules with ways | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_two_rules"}] | covered | pass | 3 |
| A rule after a stop | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_after_a_stop"}] | covered | pass | 3 |
| A rule with only notify changes no stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_notify_changes_no_stream"}] | covered | pass | 3 |
| A list of three lines | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_capture"},{"file":"crates/mu-core/src/rules.rs","test":"a_capture_of_notify_goes_on_over_a_reload"}] | covered | pass | 3 |
| A line with ways and a line with none | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_in_order"}] | covered | pass | 3 |
| A pattern of notify that backtracks too much | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_slow_pattern"}] | covered | pass | 3 |
| Notify with another flag | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_with_another_flag"}] | covered | pass | 3 |
| A rule with a stream loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_a_stream_loads"}] | covered | pass | 3 |
| An unknown field | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_an_unknown_field"}] | covered | pass | 3 |
| A rule with no action | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_no_action"}] | covered | pass | 3 |
| An action with no pattern | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_action_with_no_pattern"}] | covered | pass | 3 |
| A field id in a rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_field_id_in_a_rule"}] | covered | pass | 3 |
| A rule with only ic loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_ic_loads"}] | covered | pass | 3 |
| A rule with only notify loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_notify_loads"}] | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/the_ways_join/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/only_notify_loads|an_unknown_way|list_of_ways|way_that_is_no_word/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::tests/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/match_notify|only_notify/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/keeps_no_way/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(/later_read|after_the_line|lost_connection/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(/of_notify|one_way_off/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/config_verb/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/notify::tests/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/short_time|too_young|two_worlds|several_lines|counts_one_time/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/bell_is_off|way_off/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test probe --test update --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_notify)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=one_way_off_for_one_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_value_of_notify)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_notify)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_reload_turns_a_way_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_goes_to_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world_goes_to_the_notices_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rewritten_plan)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test theme --locked -E 'test(=the_built_in_values)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_notice_goes_after_5_seconds)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_of_no_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_new_line_and_a_later_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_rule_that_comes_after_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_line_during_a_lost_connection)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=nobody_sees_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_player_looks_at_the_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_player_comes_back_in_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=another_client_shows_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_line_during_a_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=five_lines_in_a_short_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_line_that_is_too_young)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=two_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_ways_of_several_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=only_the_bell_is_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_world_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_world_gets_another_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_change_of_the_rules_during_the_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::colors_and_control_characters)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::the_longest_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::a_hidden_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_notice_of_another_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_layout_with_an_output_for_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_layout_with_no_output_for_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=an_output_that_shows_each_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=one_bell_for_several_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_terminal_with_osc_99)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=an_osc_99_answer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_terminal_with_no_osc_99)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=no_osc_99_answer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=the_sequence_osc_99)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=a_second_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=the_sequence_osc_9)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_client_takes_a_notification)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_one_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_word_two_times)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked -E 'test(=ways::tests::the_ways_join_and_print_in_order)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unknown_way)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_list_of_ways)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_way_that_is_no_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_two_rules)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_after_a_stop)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_notify_changes_no_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=rules::tests::a_capture_of_notify_goes_on_over_a_reload)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_in_order)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_slow_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_with_another_flag)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_ic_loads)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_notify_loads)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 1.5, 5.1, 6.1, 6.2 and 6.3 hold: each of the six documents makes its statement at head.
- verify: apply.json lists all 24 tasks as done, and tasks.md has no Post-merge group.
- verify: This batch checked the code against D1, D10 and D14. The other decisions belong to requirements of the other batches, and this batch read their code only in part.
- verify: The delta changes one sentence of this requirement: it exempts the notices of line-notifications. The code gives such a line to the world that sent it, through Outputs::Naming in crates/mu-model/src/state.rs, and a_layout_with_an_output_for_the_notices proves it while another world is the current one.
- verify: The warning of a stream with no output and the warning of a style rule belong to their own world and not to the current one. This behavior is older than the change. The main spec of client-layout states it for the first one in a requirement of its own, so it lowers no grade.
- verify: The tests of the six scenarios in crates/mu-tui/tests/app.rs and crates/mu-cli/tests/client.rs ran only in run 19, mise run check, whose task test runs cargo nextest over the workspace.
- verify: This batch read the code of D7 and the parts of D4 and D5 in crates/mu-model. The other decisions belong to the requirements of the other batches.
- verify: The tests of crates/mu-tui/tests/app.rs and crates/mu-config/tests/theme.rs ran in run 19, whose task test runs the whole workspace with no failure.
- verify: The part `## Not covered` of design.md says that the kept lines of the notices have no limit in number. The code keeps the newest 100000 lines of the notifications of a world (crates/mu-model/src/state/notices.rs, keep_notification). That is as many as a pane holds, so no player sees a difference. The sentence of the design is out of date.
- verify: The first sentence of the requirement about the world of a notice names the current world for each warning. A refused line belongs to the world of the line, as the scenario of the requirement says. The main spec has the same wording, and this change does not touch it.
- verify: `## Not covered` of design.md says that the kept lines of the notices have no limit in number. The code at crates/mu-model/src/state/notices.rs:205 keeps only the newest CAPACITY lines of a world, so the sentence is out of date.
- verify: The test a_terminal_with_osc_99 needs the pseudo terminal to answer within the 500 milliseconds of the probe. A host that stalls the answering thread for longer gives OSC 9 and a failed test. The limit is a requirement and the older probe tests share it, so no wait can close this.
- verify: unlisted-edge: a line that holds the character U+10EEEE, the kitty image placeholder, loses it in a notification, while a pane shows U+FFFD for it.
- verify: The defect ver-1 also applies to a waiting line whose world moves to another id during a replay, because move_world checks no read position either. The look in `end_load` covers both.
- verify: The tests of the unchanged scenarios of 'A rule is a match part and actions' ran in line 19 of verification-runs.txt, mise run check, whose task test runs cargo nextest over the workspace.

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
| R-15 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/server.rs",391] | fixed | 29d5f4101d1393a0d361d6e3a700ebd89c8197fb | 3 |  | severity? should-fix 0.71 | A waiting line that a replay moves to other streams is not checked against the read positions that the core already holds. Example: event 10 of `alpha/aria` waits in `main` with the way `bell`, the position of the person for `chat` is already 11, and a change of the rules makes the replay give event 10 in `chat`. The position covers the event, so the unseen mark goes, but the client still rings at the end of the wait. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line waits two seconds before it notifies"] | fixed | 29d5f4101d1393a0d361d6e3a700ebd89c8197fb | 3 |  |  | the requirement 'A line waits two seconds before it notifies' is PARTIAL: Each scenario holds and has a test. The sentence "IF the line counts as seen at the end of the wait, THEN the client SHALL NOT notify about it" breaks on one input: event 10 waits in `main` with the way `bell`, the core holds the read position 11 of `chat`, and a change of the rules makes the replay give event 10 in `chat`. The position then covers the line, and the client still rings at the time 2000, because `move_line` takes the new streams with no look at the positions. See ver-1. |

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
| crates/mu-cli/tests/source_rules.rs | 1893950a0a30161d9500f086edee9e7851b3a1a0 | sha256:8a6c2e843aed5330dda905d222ac21b9392181b6681fd5963689ec94dcecdc7b |
| crates/mu-cli/tests/support/process.rs | 944106032c32a307ee11b20055dd71cf29ee72d3 | sha256:f84817274bfd3634aeb8f50c8100924d7c8beab5175078a6285b0298df55cabb |
| crates/mu-cli/tests/telemetry_engine.rs | 07965300beffb6a8f299b53804ee9d548c9d0c7e | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-cli/tests/world_config.rs | 1f4190926e4012b3430bc6f85abf0685faf7b0ed | sha256:584debf730c3a5ff863e6a78c5fd809c35c8b8f8e9f628eff19e0c9557d4a0fb |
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
| crates/mu-core/src/judge.rs | 917d6871212ec99518ec42bf5b9c0110c273ceb3 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-core/src/player_names.rs | 3865dcaf2c6808f8574978458dc0185e762b6303 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-core/src/rules.rs | db04c100ff626b62e5fbfaa9591b5776f9d30fa0 | sha256:43b91988d6653e82c2dd7257bdf98879069203eb51981495afcf1bfa30449924 |
| crates/mu-core/src/session.rs | b5e47f115b6bec0f8509180df9f9e59dd32eb628 | sha256:f86878b550ddbdcb8f9d0b96eba20fdc5ea9417142b307dc3c9a48a5726dfeeb |
| crates/mu-core/tests/connection.rs | 1178b02bfdb564232d85225acc6546cfba83f318 | sha256:24cb78e19f3af7da9465f3e578cd72fa4b58fa9416bedaa35ea30b2b9247c0cc |
| crates/mu-core/tests/portal.rs | aacf9a81b2b5762127efd6b2ad8f24c73d593ca9 | sha256:4e37794dd03331501ffce087e3e8aeeb5df3bddee1f53f0f11091f2dc415436c |
| crates/mu-core/tests/restore_hold.rs | b77f93811d83c5aea187d9c9cbe0e9559eb4f3eb | sha256:3b41dbc6780190d7744081235548fb0492169a0298321e00650a3deed48ed898 |
| crates/mu-model/src/configure.rs | 16d3c61ae3c6a1117ce40957162cb4b37bc21f78 | sha256:3789cae4998b66b4d0c62d4d905a81ccad87c224ba61d4d16f5f85d37433a224 |
| crates/mu-model/src/core.rs | a62242213b1225687ec9f4b9674578f7a944ec45 | sha256:1e3e0841bc16ac26a21c07803be113e23b17d53465dad25bc5e451e07e86543a |
| crates/mu-model/src/edge.rs | b179e2a91653242e70b032085e8a49c728389953 | sha256:397695f3b941e203daef0cb4273f5a3dfedb6d6eb0507a805a11aeb68f02ad94 |
| crates/mu-model/src/lib.rs | 0af3638867fc597969e38fda934aeed126346170 | sha256:ded70323b467ad09195b31bd64d457ef16f9d6087451fb9ba94a9cdbd5198209 |
| crates/mu-model/src/server.rs | 7a098f6f775bc01388c574a949e3f91e0de83a4b | sha256:e7f0d925503ac1d75e5a1e8cca291fbf4159575cb4067d25ddb03e58ccfdfcc5 |
| crates/mu-model/src/state.rs | c7e8e56bdc9d7dc3b5554953fbf82c023ea45a64 | sha256:54d81e4056f578fe6b2cc2c8bcec806b6bf050d35064b8b76f8ebef5b7f6d85c |
| crates/mu-model/src/state/notices.rs | ddedb27b6ebe032535c1a372933362b4c29664b3 | sha256:f43bdc27d036bd7cfc60d5c6b7fcfa6327f48737a6ba1530fafb7d2c2fb9f219 |
| crates/mu-model/src/state/notify.rs | b32a6dd27d9a7a7d3d6160091ed89d3e6c5f8f3f | sha256:a8eb0d26732d3ff8d1632d6da24683fa1500f6f244c892a317ec904e65449e6b |
| crates/mu-model/src/state/sight.rs | 043be637a12f26e7779274266b8f5929e551edc2 | sha256:e4a14641f45ce87b7f4fa5f6dedcedf017e31db0de90345800075bad14e192f0 |
| crates/mu-model/tests/changes.rs | d0aed88a45ee88701b03788cd9beaf3d4cefc5a2 | sha256:c964d4b9a7e315339727df3df539cc0b53cacca9937b39e11efbb1a6b6835ad9 |
| crates/mu-model/tests/notifications.rs | 87b37d51ee97cd6ccced5fe8442396add3f81aa2 | sha256:45b4f05b3381c826f922d95ac619005a17b50382115bb7b475c5379d8401a8ef |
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
| crates/mu-tui/src/model/late_replies.rs | 5d03b012384a05ba54cd8e95b2badced7156a7d6 | sha256:37934304b3ca0700f1cf63768e36a47c69b3135f8b511ab6d84dd2925990c7bc |
| crates/mu-tui/src/notify.rs | 9759155e8122598317b8ab8cfd230a1a3a209082 | sha256:9ecd6c4baf3ad67997638097faaccc7aceeace7da947b0fb9d113bc9cd9cf96b |
| crates/mu-tui/src/probe.rs | 035cb212c423f48b20f3018e8dfe2c1f5043128b | sha256:6544c6367712f0817720a67ffae2403b80791c13e75329b74890471795710647 |
| crates/mu-tui/src/run.rs | 5f591d4c3953ae6ad4bfc1b6d586b47947ab4aa6 | sha256:19c59c183fad3fe6175f55e8f2fe4452bae8edf6aa2b0ab340f946fd5c0f781d |
| crates/mu-tui/src/update.rs | 21e0adabcbe811b12f5811eef94b56b4fe373c84 | sha256:ee796bc7f60f6b4a849e294a121422909df46315dc888b8c265a5e8f4a7cccb9 |
| crates/mu-tui/tests/notify.rs | 310812a061632f6cd1c5ba390c8d21f1c914f831 | sha256:31c0e7701f374a60ca347b5117d66468ed11cf7f31bf0d3a92503c5ed453e333 |
| crates/mu-tui/tests/probe.rs | 115d04118230fff6add9c3d22fb9e9d58d73a4a9 | sha256:18611bbb91a725f8efd7b471f283255c6869e3d68b30fc0fd16bd480295a18d2 |
| crates/mu-tui/tests/support/client.rs | 785dbae6941d2674f00cb2f6dfa67d31f4608ec7 | sha256:1fe539a1d456c75e1c264425eac12bef52f5bda0d161163327962c86c95ba9b0 |
| crates/mu-tui/tests/update.rs | 8b34d47c1a2fd91baa69f918ae6d6f17e43617d9 | sha256:403f2f443bd4190b300b8efef363edcf830ba0e8e6ad96d4ad6771df994ed7bd |
| docs/src/content/docs/architecture/target.mdx | f6808978c007f2b247c6cacdc07b45f99a18e790 | sha256:17cc6667fcebc8603b8cf4c676733bcd95a17eb95cfe3e619eaad6f8ec8a62d9 |
| docs/src/content/docs/decisions/path-of-a-line.mdx | 413f3b6bb5db99cca2f561b82d398ae294ae5cdc | sha256:3693be08ae12130e7c0d4f2adf5bb90c8aa4c1ae2e612d0ec7266cf97b4d9709 |
| docs/src/content/docs/glossary.md | b9e0016385adf01d26abe210754280191a07cddc | sha256:794a03f25f996bc8cd3585c2dd10cc13a390d697e90ccec990ea983541214598 |
| docs/src/content/docs/guides/client.md | 04d5a2d037ad0bf88c8ca199430267a5a210500e | sha256:3a1f937f1893730c9a6943a7874e3a011b9ef899680560e3580f442a3895e9c7 |
| docs/src/content/docs/guides/configuration.md | 29df8ef302b003adc0b33564e70daef5573d1869 | sha256:78af3e1fc2ef9fb51bca0117b356d60f83d0e8e4c5f2be40ca31be1db42cf877 |
| openspec/changes/line-notify/.openspec.yaml | ae3090f23fc540ca6724cb63749995d14dd89d22 |  |
| openspec/changes/line-notify/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/line-notify/design.md | 8e998bee851b224118561dba7ebdcaf1b1ca2bcd |  |
| openspec/changes/line-notify/explore.md | a56efd38b83954bc1d854f02636e46d178a3d0d8 |  |
| openspec/changes/line-notify/proposal.md | 108239ad88f290af67d58e400122d8c606a7056f |  |
| openspec/changes/line-notify/specs/client-config/spec.md | 1e15f86edf83280d50ec8609a300d36f1c6b6b5c |  |
| openspec/changes/line-notify/specs/client-layout/spec.md | d925ea4592266183227b1f02f281da57a6f99ca1 |  |
| openspec/changes/line-notify/specs/client-notices/spec.md | bae335c83ec9168e3e7df14ed0d70ed1f4bd1096 |  |
| openspec/changes/line-notify/specs/config-store/spec.md | 83fcbe0d78d993741f67b8a6ef6dc37c8fb14242 |  |
| openspec/changes/line-notify/specs/line-notifications/spec.md | 117e1c2dd72076bdfd2ec4e0f318ae4f72522840 |  |
| openspec/changes/line-notify/specs/line-rules/spec.md | 51d516626f186936cada60726f8c36887b701a93 |  |
| openspec/changes/line-notify/tasks.md | sha256:b7fd00428f070c46d681a8ca58446efc724ae72018656a719a5a26567376db99 |  |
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
