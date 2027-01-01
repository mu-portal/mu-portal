---
verdict: changes-requested
phase: implementation
reviewed_at: 2027-01-01T14:19:27+00:00
head: a516df023791d472cb6e7e048892154dd4e63704
round: 4
next_id: 19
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
| R-17 | verify | blocker | in-change | The test `match_notify_two_rules` still passes when the walk does not join the ways of two rules. The rules run in the order of the file, and the last rule `hi` alone has `notice` and `desktop`, which is the whole expected value. With `ways = applied.ways` in place of `ways = ways.or(applied.ways)`, the way of the rule `me` is lost and the result is still `notice,desktop`. No other test has two rules with `notify` that apply to one line. | crates/mu-cli/tests/world_config.rs:4969 — "+ &rule("hi", "pattern = '^Hi'\\nnotify = [\\"desktop\\", \\"notice\\"]");" | Give each rule a way that the other one does not have. For example, let `me` have `notify = "bell"` and `hi` have `notify = ["desktop", "notice"]`, and expect `notice,bell,desktop`. Change the scenario `Two rules with ways` of specs/line-rules/spec.md in the same way. |  | severity? should-fix 0.67 | false-test |
| R-18 | verify | blocker | in-change | the requirement 'A line has the ways of each rule that applies' is PARTIAL: The code holds for the whole requirement. The scenario `Two rules with ways` has no test that fails without its behavior: the rule `hi` alone gives `notice,desktop`, so `match_notify_two_rules` passes when the walk keeps only the ways of the last rule. See ver-1. The other two scenarios have a good test. | review > requirement — "A line has the ways of each rule that applies" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table notify turns each way off | MET | crates/mu-config/src/layer.rs:390 — "pub struct NotifyTable {"; crates/mu-config/src/layer.rs:407 — "notice: self.notice.unwrap_or(Ways::ALL.notice),"; crates/mu-server/src/store.rs:936 — "notify: merged.notify.unwrap_or_default().ways(),"; crates/mu-model/src/configure.rs:223 — "sent.map_or(self.configuration.notify, \|sent\| Ways {"; crates/mu-model/src/state.rs:409 — ".take_due(self.now, self.configuration.notify, name_of);"; crates/mu-cli/tests/config_store.rs:1281 — "assert!(has_line(&output, line), "{line}: {}", stdout(&output));"; crates/mu-cli/tests/config_store.rs:1293 — "&of_host("notify.bell = true"),"; crates/mu-cli/tests/config_store.rs:1304 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", name]);"; crates/mu-model/tests/notifications.rs:278 — "assert_eq!(at(&rig, 2000), []);" |  | 4 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:117 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:143 — "pub notify: Option<NotifyTable>,"; crates/mu-server/src/store.rs:573 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-cli/tests/config_store.rs:1118 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1124 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1320 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1336 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1859 — ""layout = \\"bare\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1872 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1878 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1970 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 4 |
| A line stays in the output where it arrived | MET | crates/mu-model/src/state.rs:1139 — "fn route_notice("; crates/mu-model/src/state.rs:965 — "let owner = Owner::of(self.focused());"; crates/mu-model/src/state.rs:429 — "let keys = route_notice(&self.layouts, &self.session, &owner, Outputs::Naming);"; crates/mu-model/src/texts.rs:363 — "self.keep_notice("; crates/mu-model/src/server.rs:206 — "self.replay_notices();"; crates/mu-tui/tests/app.rs:4736 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/app.rs:4750 — "assert!(!has_a_notice_row(&mut app, "notices"));"; crates/mu-tui/tests/update.rs:1790 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:4777 — "assert!(!has_a_notice_row(&mut app, "main"));"; crates/mu-tui/tests/app.rs:3653 — "rows.iter().all(\|row\| !row.contains("nowhere/nobody")),"; crates/mu-tui/tests/app.rs:3634 — "assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);"; crates/mu-model/tests/notifications.rs:477 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 4 |
| An info notice shows in the statusline | MET | crates/mu-model/src/state/notices.rs:16 — "const STATUS_NOTICE_MS: i64 = 5_000;"; crates/mu-model/src/state/notices.rs:175 — "self.status = Some(shown);"; crates/mu-tui/src/statusline.rs:37 — ".map(\|shown\| model.led(Level::Info, &shown.text));"; crates/mu-model/src/state.rs:1008 — "let keys = route_notice(&self.layouts, &self.session, owner, Outputs::Showing);"; crates/mu-model/src/state.rs:1153 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-tui/tests/app.rs:5168 — "status.starts_with(support::INFO) && status.contains("plan"),"; crates/mu-tui/tests/app.rs:5215 — "(before.contains("plan"), bottom_row(&mut app)),"; crates/mu-config/tests/theme.rs:205 — "(Part::NoticeInfo, led(rgb(0x61, 0xaf, 0xef), false, "💬")),"; crates/mu-model/tests/notifications.rs:486 — "assert_eq!(rig.notices(ARIA, Level::Info), none());" |  | 4 |
| The alert bar and the statusline notice belong to a world | MET | crates/mu-model/src/state/notices.rs:57 — "self.lasts_at(now) && (self.owner == Owner::Client \|\| self.owner.world() == focused)"; crates/mu-model/src/state.rs:426 — ".place(&Owner::Client, Level::Info, &text, self.now);"; crates/mu-model/src/state.rs:428 — "let owner = Owner::World(notification.world);"; crates/mu-tui/tests/app.rs:5479 — "(None, Some(support::warning("down")))"; crates/mu-tui/tests/app.rs:5481 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/app.rs:5508 — "reversed && row.starts_with(support::WARNING) && row.contains("no current world"),"; crates/mu-model/tests/notifications.rs:455 — "assert_eq!(status(&rig), want);"; crates/mu-model/tests/notifications.rs:477 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 4 |
| mu config show prints the defaults of a table that the server does not send | MET | crates/mu-cli/src/config_verb.rs:185 — "let (notify, ways) = (reply.notify.as_option(), Ways::ALL);"; crates/mu-cli/src/config_verb.rs:203 — "notify.map_or(ways.notice, \|sent\| sent.notice),"; crates/mu-cli/src/config_verb.rs:246 — ".map_or("default", String::as_str)"; crates/mu-config/src/layer.rs:617 — ""notify.notice","; crates/mu-cli/src/config_verb.rs:342 — "let text = render(&proto::GetClientConfigResponse::default());"; crates/mu-cli/src/config_verb.rs:346 — ""notify.notice = true # default\\n","; crates/mu-cli/src/config_verb.rs:354 — "assert!(text.contains(line), "{line}: {text}");" |  | 4 |
| The sub-models of the terminal client keep their fields private | MET | crates/mu-model/src/state/notify.rs:62 — "worlds: HashMap<WorldId, OfWorld>,"; crates/mu-cli/tests/source_rules.rs:324 — "if rules.private_fields && name == "struct" {"; crates/mu-cli/tests/source_rules.rs:1108 — "assert_eq!(found, sub_models.iter().copied().collect(), "{folder}");"; crates/mu-cli/tests/source_rules.rs:1118 — "assert_eq!(open_fields_of("mu-tui", "src/model/", &sub_models), []);"; crates/mu-cli/tests/source_rules.rs:1142 — "assert_eq!(open_fields_of("mu-model", "src/state/", &sub_models), []);"; crates/mu-cli/tests/source_rules.rs:1153 — "[field_hit(file, "focus")]"; crates/mu-cli/tests/source_rules.rs:1162 — "[field_hit(file, "PaneId")]" |  | 4 |
| Only a new line has ways | MET | crates/mu-core/src/session.rs:2286 — "(streams, ways) = (route.streams, route.ways);"; crates/mu-core/src/journal.rs:802 — "ways: Ways::NONE,"; crates/mu-core/src/journal/file.rs:625 — "ways: mu_config::Ways::NONE,"; crates/mu-server/src/convert.rs:182 — "ways: event.ways.iter().map(\|each\| way(each).into()).collect(),"; crates/mu-cli/tests/line_notify.rs:101 — "assert_eq!(live.ways, [Way::WAY_BELL, Way::WAY_DESKTOP]);"; crates/mu-cli/tests/line_notify.rs:102 — "assert_eq!(later_read(&session).await.ways, [] as [Way; 0]);"; crates/mu-cli/tests/line_notify.rs:121 — "assert_eq!(again.ways, [] as [Way; 0]);"; crates/mu-cli/tests/line_notify.rs:151 — "assert_eq!(places(&screen.output(), b"\\x07").len(), 1);" |  | 4 |
| A line waits two seconds before it notifies | MET | crates/mu-model/src/state/notify.rs:53 — "let waited = self.lines.first()?.came.saturating_add(WAIT_MS);"; crates/mu-model/src/state/notify.rs:144 — "lines.retain(\|line\| !line.seen && !line.ways.and(on).is_empty());"; crates/mu-model/src/state.rs:622 — "notify.look(only, \|world, streams, _\| shows(world, Kind::Line, streams));"; crates/mu-model/src/server.rs:262 — "self.look_at_positions();"; crates/mu-model/tests/notifications.rs:123 — "assert_eq!(bodies(&rig, 2000), ["Hi"]);"; crates/mu-model/tests/notifications.rs:135 — "assert_eq!(bodies(&rig, 62_000), none());"; crates/mu-model/tests/notifications.rs:191 — "assert_eq!(bodies(&rig, 2000), want, "{seq}");"; crates/mu-model/tests/notifications.rs:428 — "assert_eq!(bodies(&rig, 5000), ["Hi"]);" |  | 4 |
| A world notifies one time in ten seconds | MET | crates/mu-model/src/state/notify.rs:54 — "let after = self.last.map(\|last\| last.saturating_add(BETWEEN_MS));"; crates/mu-model/src/state/notify.rs:143 — "let mut lines: Vec<Waiting> = world.lines.extract_if(.., ended).collect();"; crates/mu-model/tests/notifications.rs:220 — "let want = [(2000, "L1".to_owned()), (12_000, "L5 (+3 more)".to_owned())];"; crates/mu-model/tests/notifications.rs:259 — "assert_eq!(at(&rig, 12_000), [want]);"; crates/mu-model/src/state/notify.rs:419 — "prop_assert_eq!(found, modeled(&mut lines, &mut last, now));" |  | 4 |
| A way that is off does not count | MET | crates/mu-model/src/state/notify.rs:144 — "lines.retain(\|line\| !line.seen && !line.ways.and(on).is_empty());"; crates/mu-model/src/state.rs:409 — ".take_due(self.now, self.configuration.notify, name_of);"; crates/mu-model/tests/notifications.rs:267 — "assert_eq!(at(&rig, 2000), [told(ARIA, "L2", 0, NOTICE)]);" |  | 4 |
| A waiting line follows its world | MET | crates/mu-model/src/server.rs:625 — "self.notify.forget(world);"; crates/mu-model/src/server.rs:108 — "self.notify.keep_up_to(0);"; crates/mu-model/src/state.rs:406 — "let name_of = \|world\| self.session.name_of(world).unwrap_or_default().to_owned();"; crates/mu-model/tests/notifications.rs:287 — "assert_eq!(bodies(&rig, 2000), none());"; crates/mu-model/tests/notifications.rs:316 — "assert_eq!(at(&rig, 2000), [want]);"; crates/mu-model/tests/notifications.rs:326 — "assert_eq!(bodies(&rig, 2000), ["Hi"]);"; crates/mu-model/tests/notifications.rs:351 — "assert_eq!(bodies(&rig, 2000), none());" |  | 4 |
| The text of a notification is safe and short | MET | crates/mu-model/src/state/notify.rs:241 — "walk(line, &SCREEN, &mut plain);"; crates/mu-model/src/state/notify.rs:249 — "let mut cut = visible(&text[..end.map_or(text.len(), \|(at, _)\| at)]);"; crates/mu-model/src/state/notify.rs:271 — "assert_eq!(text_of("\\x1b[31mHi\\x1b[0m\\x07 Aria\\u{85}"), "Hi Aria");"; crates/mu-model/src/state/notify.rs:282 — "assert_eq!(text_of(&"é".repeat(201)), format!("{}…", "é".repeat(199)));"; crates/mu-model/src/state/notify.rs:287 — "assert_eq!(text_of("Hi\\u{202e} Aria"), "Hi Aria");" |  | 4 |
| The way notice shows in the statusline | MET | crates/mu-model/src/state.rs:424 — "let text = format!("{}: {body}", notification.name);"; crates/mu-model/src/state.rs:426 — ".place(&Owner::Client, Level::Info, &text, self.now);"; crates/mu-model/tests/notifications.rs:451 — "let want = Some(notice(Level::Info, "alpha/aria: Bob pages: hi"));"; crates/mu-model/tests/notifications.rs:457 — "assert_eq!(status(&rig), None);" |  | 4 |
| The line of the notice goes to an output for the notices | MET | crates/mu-config/src/layout/table.rs:174 — "Some(show) => show.to_texts().iter().any(\|text\| text == name.as_str()),"; crates/mu-model/src/state.rs:1153 — "Outputs::Naming => layout.table(block).names(block, &notices[0]),"; crates/mu-model/tests/notifications.rs:477 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);"; crates/mu-model/tests/notifications.rs:486 — "assert_eq!(rig.notices(ARIA, Level::Info), none());"; crates/mu-model/tests/notifications.rs:508 — "assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);" |  | 4 |
| The way bell rings the terminal | MET | crates/mu-tui/src/notify.rs:33 — "let bell = if notification.ways.has(Way::Bell) {"; crates/mu-tui/src/run.rs:378 — "out.write_all(&bytes)?;"; crates/mu-tui/tests/notify.rs:140 — "assert_eq!(written(&mut client, 2000), [b"\\x07"]);" |  | 4 |
| The client asks the terminal for OSC 99 | MET | crates/mu-tui/src/probe.rs:72 — "out.push_str(notify::QUERY);"; crates/mu-tui/src/probe.rs:537 — "Answer::Osc99 if !outcome.complete => outcome.desktop = Desktop::Osc99,"; crates/mu-tui/src/model/late_replies.rs:173 — "Some(c) if (keys > 0 \|\| c == '9') && keys < OSC_KEYS => {"; crates/mu-tui/tests/probe.rs:490 — "assert!(queries.ends_with(b"\\x1b]99;i=mu:p=?;\\x1b\\\\\\x1b[c"));"; crates/mu-tui/tests/update.rs:271 — "assert_eq!(model.input(), "x", "{cut} {end:?}");"; crates/mu-cli/tests/line_notify.rs:75 — "assert_eq!(places(&output, OSC_9), [] as [usize; 0]);"; crates/mu-cli/tests/line_notify.rs:83 — "assert_eq!(places(&output, OSC_99), query);" |  | 4 |
| The way desktop writes one notification | MET | crates/mu-tui/src/notify.rs:41 — "let (name, body) = (safe(&notification.name), safe(&notification.body()));"; crates/mu-tui/src/notify.rs:48 — "let text = text.trim_start_matches(\|c: char\| !c.is_ascii_alphabetic());"; crates/mu-tui/src/model.rs:835 — "self.notified += u64::from(notification.ways.has(Way::Desktop));"; crates/mu-tui/tests/notify.rs:69 — "[b"\\x1b]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\\x1b\\\\\\"; crates/mu-tui/tests/notify.rs:80 — "[b"\\x1b]9;alpha/aria: 4;1;50\\x1b\\\\"]"; crates/mu-tui/tests/notify.rs:117 — "assert_eq!(written(&mut client, 2000), [want]);" |  | 4 |
| The client core gives each notification one time | MET | crates/mu-model/src/core.rs:333 — "self.act(\|state\| std::mem::take(&mut state.notifications))"; crates/mu-model/src/edge.rs:1066 — "pub struct Notification {"; crates/mu-model/tests/notifications.rs:202 — "assert_eq!(first, [told(ARIA, "Hi Aria", 0, &[Way::Desktop])]);"; crates/mu-model/tests/notifications.rs:203 — "assert_eq!(rig.core.take_notifications(), []);" |  | 4 |
| The field notify is a list of ways | MET | crates/mu-core/src/rules.rs:187 — "fn ways(name: &str, value: &toml::Value) -> Result<Ways, FieldError> {"; crates/mu-core/src/rules.rs:190 — "if texts.is_empty() {"; crates/mu-cli/tests/world_config.rs:4953 — ""bell\\tHi Aria\\n""; crates/mu-cli/tests/world_config.rs:4963 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);"; crates/mu-cli/tests/world_config.rs:4917 — "&["games/alpha.toml", "rules.chan.notify", part]," |  | 4 |
| A line has the ways of each rule that applies | PARTIAL | crates/mu-core/src/rules.rs:692 — "ways = ways.or(applied.ways);"; crates/mu-cli/tests/world_config.rs:4970 — "assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);"; crates/mu-cli/tests/world_config.rs:4979 — "["notice", "bell"]"; crates/mu-cli/tests/world_config.rs:4986 — "assert_eq!(match_lines(&config, &["Hi Aria"]), "main\\tHi Aria\\n");" | The code holds for the whole requirement. The scenario `Two rules with ways` has no test that fails without its behavior: the rule `hi` alone gives `notice,desktop`, so `match_notify_two_rules` passes when the walk keeps only the ways of the last rule. See ver-1. The other two scenarios have a good test. | 4 |
| A capture has ways only on its first line | MET | crates/mu-core/src/rules.rs:733 — "ways: Ways::NONE,"; crates/mu-core/src/rules.rs:761 — "ways: rule.ways,"; crates/mu-cli/tests/world_config.rs:4997 — "["bell", "", ""]"; crates/mu-core/src/rules.rs:1707 — "assert_eq!(later.ways, Ways::NONE);" |  | 4 |
| `mu world match --notify` shows the ways of each line | MET | crates/mu-cli/src/world.rs:275 — "Ok(world) if *notify => run_match(&world, \|route\| route.ways.to_string()),"; crates/mu-cli/src/world.rs:79 — "#[arg(long, conflicts_with_all = ["names", "pages", "styles"])]"; crates/mu-cli/tests/world_config.rs:5009 — ""notice,bell,desktop\\tHi Aria\\n\\tHi Bob\\n""; crates/mu-cli/tests/world_config.rs:5019 — "assert_eq!(succeeds(&output), format!("\\t{line}\\n"));"; crates/mu-cli/tests/world_config.rs:5033 — "assert_eq!(output.status.code(), Some(2), "{error}");" |  | 4 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:47 — "const ACTIONS: &[&str] = &["stream", "stop", "style", "ic", "notify"];"; crates/mu-core/src/rules.rs:267 — "if let Some(key) = table.keys().find(\|key\| !FIELDS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:272 — ".ok_or_else(\|\| field_error(name, "pattern", "a rule with an action must have it"))?;"; crates/mu-cli/tests/world_config.rs:4927 — "table["rules"]["me"]["notify"].as_str(),"; crates/mu-cli/tests/world_config.rs:2416 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2456 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The defaults of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_defaults_of_notify"}] | covered | pass | 4 |
| One way off for one device | [{"file":"crates/mu-cli/tests/config_store.rs","test":"one_way_off_for_one_device"}] | covered | pass | 4 |
| A bad value of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_bad_value_of_notify"}] | covered | pass | 4 |
| An unknown field of notify | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_notify"}] | covered | pass | 4 |
| A reload turns a way off | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_reload_turns_a_way_off"}] | covered | pass | 4 |
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 4 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 4 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 4 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 4 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 4 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 4 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 4 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 4 |
| A refused line goes to the notices | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_goes_to_the_notices_block"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_goes_to_the_notices"}] | covered | pass | 4 |
| A refused line of a world that lost the focus | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_of_another_world_waits_in_its_notices"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"}] | covered | pass | 4 |
| A refused line after a Reset | [{"file":"crates/mu-tui/tests/update.rs","test":"a_refused_line_notice_comes_back_after_a_reset"}] | covered | pass | 4 |
| A line with no world goes to the notices | [{"file":"crates/mu-tui/tests/app.rs","test":"enter_with_no_world_goes_to_the_notices_block"},{"file":"crates/mu-cli/tests/client.rs","test":"a_line_with_no_world_goes_to_the_notices"}] | covered | pass | 4 |
| A notice shows under the world in focus only | [{"file":"crates/mu-tui/tests/app.rs","test":"a_notice_shows_under_the_world_in_focus_only"},{"file":"crates/mu-cli/tests/client.rs","test":"a_notice_shows_under_the_world_in_focus_only"}] | covered | pass | 4 |
| An output that comes later starts with new lines | [{"file":"crates/mu-tui/tests/app.rs","test":"an_output_that_comes_later_starts_with_new_lines"},{"file":"crates/mu-cli/tests/client.rs","test":"an_output_that_comes_later_starts_with_new_lines"}] | covered | pass | 4 |
| A rewritten plan | [{"file":"crates/mu-tui/tests/app.rs","test":"a_rewritten_plan"},{"file":"crates/mu-config/tests/theme.rs","test":"the_built_in_values"}] | covered | pass | 4 |
| The notice goes after 5 seconds | [{"file":"crates/mu-tui/tests/app.rs","test":"the_notice_goes_after_5_seconds"}] | covered | pass | 4 |
| A refused line of a world that lost the focus | [{"file":"crates/mu-tui/tests/app.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"},{"file":"crates/mu-cli/tests/client.rs","test":"a_refused_line_of_a_world_that_lost_the_focus"}] | covered | pass | 4 |
| A notice of no world | [{"file":"crates/mu-tui/tests/app.rs","test":"a_notice_of_no_world"}] | covered | pass | 4 |
| An older server that sends neither table | [{"file":"crates/mu-cli/src/config_verb.rs","test":"config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults"}] | covered | pass | 4 |
| The sub-models keep the rule | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"sub_models_of_mu_tui_keep_their_fields_private"},{"file":"crates/mu-cli/tests/source_rules.rs","test":"sub_models_of_mu_model_keep_their_fields_private"}] | covered | pass | 4 |
| An open field is reported | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"an_open_field_is_reported"}] | covered | pass | 4 |
| An open field of a tuple struct is reported | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"an_open_field_of_a_tuple_struct_is_reported"}] | covered | pass | 4 |
| An open method passes | [{"file":"crates/mu-cli/tests/source_rules.rs","test":"an_open_method_passes"}] | covered | pass | 4 |
| A new line and a later read | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_new_line_and_a_later_read"}] | covered | pass | 4 |
| A rule that comes after the line | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_rule_that_comes_after_the_line"}] | covered | pass | 4 |
| A line during a lost connection | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_line_during_a_lost_connection"}] | covered | pass | 4 |
| Nobody sees the line | [{"file":"crates/mu-model/tests/notifications.rs","test":"nobody_sees_the_line"}] | covered | pass | 4 |
| The player looks at the pane | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_player_looks_at_the_pane"}] | covered | pass | 4 |
| The player comes back in time | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_player_comes_back_in_time"}] | covered | pass | 4 |
| Another client shows the line | [{"file":"crates/mu-model/tests/notifications.rs","test":"another_client_shows_the_line"}] | covered | pass | 4 |
| A line during a load | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_line_during_a_load"}] | covered | pass | 4 |
| Five lines in a short time | [{"file":"crates/mu-model/tests/notifications.rs","test":"five_lines_in_a_short_time"}] | covered | pass | 4 |
| A line that is too young | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_line_that_is_too_young"}] | covered | pass | 4 |
| Two worlds | [{"file":"crates/mu-model/tests/notifications.rs","test":"two_worlds"}] | covered | pass | 4 |
| The ways of several lines | [{"file":"crates/mu-model/tests/notifications.rs","test":"the_ways_of_several_lines"}] | covered | pass | 4 |
| Only the bell is off | [{"file":"crates/mu-model/tests/notifications.rs","test":"only_the_bell_is_off"}] | covered | pass | 4 |
| A world goes | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_world_goes"}] | covered | pass | 4 |
| A world gets another name | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_world_gets_another_name"}] | covered | pass | 4 |
| A change of the rules during the wait | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_change_of_the_rules_during_the_wait"}] | covered | pass | 4 |
| Colors and control characters | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::colors_and_control_characters"}] | covered | pass | 4 |
| The longest text | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::the_longest_text"}] | covered | pass | 4 |
| A hidden character | [{"file":"crates/mu-model/src/state/notify.rs","test":"state::notify::tests::a_hidden_character"}] | covered | pass | 4 |
| A notice of another world | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_notice_of_another_world"},{"file":"crates/mu-tui/tests/app.rs","test":"the_notice_goes_after_5_seconds"}] | covered | pass | 4 |
| A layout with an output for the notices | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_layout_with_an_output_for_the_notices"}] | covered | pass | 4 |
| A layout with no output for the notices | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_layout_with_no_output_for_the_notices"}] | covered | pass | 4 |
| An output that shows each stream | [{"file":"crates/mu-model/tests/notifications.rs","test":"an_output_that_shows_each_stream"}] | covered | pass | 4 |
| One bell for several lines | [{"file":"crates/mu-tui/tests/notify.rs","test":"one_bell_for_several_lines"}] | covered | pass | 4 |
| A terminal with OSC 99 | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_terminal_with_osc_99"},{"file":"crates/mu-tui/tests/probe.rs","test":"an_osc_99_answer"}] | covered | pass | 4 |
| A terminal with no answer | [{"file":"crates/mu-cli/tests/line_notify.rs","test":"a_terminal_with_no_osc_99"},{"file":"crates/mu-tui/tests/probe.rs","test":"no_osc_99_answer"}] | covered | pass | 4 |
| The sequence OSC 99 | [{"file":"crates/mu-tui/tests/notify.rs","test":"the_sequence_osc_99"},{"file":"crates/mu-tui/tests/notify.rs","test":"a_second_id"}] | covered | pass | 4 |
| The sequence OSC 9 | [{"file":"crates/mu-tui/tests/notify.rs","test":"the_sequence_osc_9"}] | covered | pass | 4 |
| A client takes a notification | [{"file":"crates/mu-model/tests/notifications.rs","test":"a_client_takes_a_notification"}] | covered | pass | 4 |
| One word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_one_word"}] | covered | pass | 4 |
| A list with a word two times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_a_word_two_times"}] | covered | pass | 4 |
| An unknown word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_unknown_way"}] | covered | pass | 4 |
| An empty list of ways | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_empty_list_of_ways"}] | covered | pass | 4 |
| A value that is no word | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_way_that_is_no_word"}] | covered | pass | 4 |
| Two rules with ways | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_two_rules"}] | partial | pass | 4 |
| A rule after a stop | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_notify_after_a_stop"}] | covered | pass | 4 |
| A rule with only notify changes no stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_notify_changes_no_stream"}] | covered | pass | 4 |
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

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/the_ways_join/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/only_notify_loads|an_unknown_way|list_of_ways|way_that_is_no_word/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::tests/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/match_notify|only_notify/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/keeps_no_way/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(/later_read|after_the_line|lost_connection/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(/of_notify|one_way_off/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/config_verb/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/notify::tests/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/short_time|too_young|two_worlds|several_lines|counts_one_time/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/bell_is_off|way_off/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test probe --test update --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/the_person_read/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(/older_than_a_change/)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(/a_bad_name/)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(/osc_answer/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_notify)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=one_way_off_for_one_device)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_value_of_notify)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_notify)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_reload_turns_a_way_off)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_goes_to_the_notices)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world_goes_to_the_notices_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rewritten_plan)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test theme --locked -E 'test(=the_built_in_values)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_notice_goes_after_5_seconds)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_of_no_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_new_line_and_a_later_read)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_rule_that_comes_after_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_line_during_a_lost_connection)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=nobody_sees_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_player_looks_at_the_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_player_comes_back_in_time)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=another_client_shows_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_line_during_a_load)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=five_lines_in_a_short_time)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_line_that_is_too_young)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=two_worlds)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=the_ways_of_several_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=only_the_bell_is_off)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_world_goes)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_world_gets_another_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_change_of_the_rules_during_the_wait)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::colors_and_control_characters)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::the_longest_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(=state::notify::tests::a_hidden_character)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_notice_of_another_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_layout_with_an_output_for_the_notices)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_layout_with_no_output_for_the_notices)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=an_output_that_shows_each_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=one_bell_for_several_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_terminal_with_osc_99)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=an_osc_99_answer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test line_notify --locked -E 'test(=a_terminal_with_no_osc_99)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=no_osc_99_answer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=the_sequence_osc_99)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=a_second_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test notify --locked -E 'test(=the_sequence_osc_9)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test notifications --locked -E 'test(=a_client_takes_a_notification)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_one_word)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_word_two_times)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --locked -E 'test(=ways::tests::the_ways_join_and_print_in_order)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unknown_way)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_list_of_ways)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_way_that_is_no_word)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_two_rules)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_after_a_stop)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_notify_changes_no_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_capture)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=rules::tests::a_capture_of_notify_goes_on_over_a_reload)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_in_order)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_a_slow_pattern)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_notify_with_another_flag)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_ic_loads)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_notify_loads)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_tui_keep_their_fields_private)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_model_keep_their_fields_private)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_is_reported)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_of_a_tuple_struct_is_reported)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_method_passes)'` (round 4)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks 1.5, 5.1, 6.1, 6.2, 6.3 and 8.7 holds: the named document makes the statement at head.
- verify: The defect of R-15 and R-16 is gone: end_load of crates/mu-model/src/server.rs looks at the read positions before it asks for the due notifications, and a_line_moves_to_a_stream_that_the_person_read tests it.
- verify: This batch checked the decisions D1, D4, D5 and D10 against the code. It did not check D2, D3, D6 to D9, D11, D13 and D14 in full, because the requirements that map to them are in the other batches.
- verify: Scope of this batch: the requirement 'A line stays in the output where it arrived', its decision D7, the code of the notices and their routing in mu-model and mu-config, and the tests of both. The other batches hold the requirements of the other decisions, and batch 1 holds the read checks.
- verify: The sentence 'Each notice, except one of line-notifications, SHALL be a line of the stream `notices` for the current world' names one exception, but some older notices also go to the world that they are about: a stream with no output (crates/mu-model/src/server.rs:383), a style rule that went off (crates/mu-model/src/state.rs:377) and a paced send that ended (crates/mu-model/src/texts.rs:293). The change does not touch these call sites, and the client-layout requirement for a stream with no output asks for a line of `notices` of that world. So the grade does not count this.
- verify: The batch read the code of D7 in the client core and the tests of crates/mu-model/tests/notifications.rs in full. The other decisions, the read checks and the other new tests belong to the other batches.
- verify: The covering test calls render with an empty reply and starts no older server. The verb prints the result of render unchanged (config_verb.rs:97), so the test fails when a default is removed or wrong.
- verify: The lists of the test hold 6 files of crates/mu-tui/src/model and 17 files of crates/mu-model/src/state. They equal the files of the two folders at head, without the files of unit tests.
- verify: Batch 5 read no read check of tasks.md, because batch 1 reads them. The rows R-15 and R-16 of prior.json belong to a requirement of another batch.
- verify: The defect of R-15 and R-16 is gone: the end of a load looks at the read positions again (crates/mu-model/src/server.rs:262), and a_line_moves_to_a_stream_that_the_person_read fails without that look.
- verify: The waits of crates/mu-cli/tests/line_notify.rs hold: the greeting on the screen proves the open live stream of the client, and the typed x after the focus report proves that the client read the loss of the focus.
- verify: The code of D1, D2 and D11 follows the decisions of design.md, and I2 has its enforcement and its test at the named path.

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
| R-17 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_config.rs",4969] | fixed | 9714f724ede41c37ada76a72ff4762bcd21555a5 | 4 |  | severity? should-fix 0.67 | The test `match_notify_two_rules` still passes when the walk does not join the ways of two rules. The rules run in the order of the file, and the last rule `hi` alone has `notice` and `desktop`, which is the whole expected value. With `ways = applied.ways` in place of `ways = ways.or(applied.ways)`, the way of the rule `me` is lost and the result is still `notice,desktop`. No other test has two rules with `notify` that apply to one line. |
| R-18 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line has the ways of each rule that applies"] | fixed | 9714f724ede41c37ada76a72ff4762bcd21555a5 | 4 |  |  | the requirement 'A line has the ways of each rule that applies' is PARTIAL: The code holds for the whole requirement. The scenario `Two rules with ways` has no test that fails without its behavior: the rule `hi` alone gives `notice,desktop`, so `match_notify_two_rules` passes when the walk keeps only the ways of the last rule. See ver-1. The other two scenarios have a good test. |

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
| crates/mu-model/src/state.rs | c7e8e56bdc9d7dc3b5554953fbf82c023ea45a64 | sha256:54d81e4056f578fe6b2cc2c8bcec806b6bf050d35064b8b76f8ebef5b7f6d85c |
| crates/mu-model/src/state/notices.rs | ddedb27b6ebe032535c1a372933362b4c29664b3 | sha256:f43bdc27d036bd7cfc60d5c6b7fcfa6327f48737a6ba1530fafb7d2c2fb9f219 |
| crates/mu-model/src/state/notify.rs | d9a19a08e96b18462043d9c3ad90cf14f15283b4 | sha256:bca3dcb0996595357ea94ce0fc97949d49900f35889dc8e137c30dec36224be5 |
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
| crates/mu-tui/src/model/late_replies.rs | 995f8d111fdbc68e7a3b1e2a51faa4c83cd3adfc | sha256:c948ea5c8ac5b3c0a2bc9be9046e4e58db57eeca8cc377749708e58d2cf36a3e |
| crates/mu-tui/src/notify.rs | 083336b517f668ac655a6a352ffc728834bb63b2 | sha256:f75f1833be7c01b6f19f6fcf4e0fba59ae367442104678a86b3f47e1816e5a71 |
| crates/mu-tui/src/probe.rs | 3c1aac8e64438afa0419a3e70b1271ca664d65b5 | sha256:8004fb3c30f987a6c4a425009fa3d51a3699ff6e257e75ae4aac05455ccd0b1e |
| crates/mu-tui/src/run.rs | 5f591d4c3953ae6ad4bfc1b6d586b47947ab4aa6 | sha256:19c59c183fad3fe6175f55e8f2fe4452bae8edf6aa2b0ab340f946fd5c0f781d |
| crates/mu-tui/src/update.rs | 677db03053be0d70b439cc08240855911ebfd54b | sha256:8fb86aaae1dd24ca55c1926e13bd557de297ad953aa04cfd464dae332476c5bd |
| crates/mu-tui/tests/notify.rs | 26e1e123139a8b1073107d139f8dbcec542a1b50 | sha256:64285c5f222f94eab6584f0697c2987a01947ec165b00663e84a6d8e8292f11b |
| crates/mu-tui/tests/probe.rs | 115d04118230fff6add9c3d22fb9e9d58d73a4a9 | sha256:18611bbb91a725f8efd7b471f283255c6869e3d68b30fc0fd16bd480295a18d2 |
| crates/mu-tui/tests/support/client.rs | e20cd5d5cf0783205393829372ea9aa8643ae1ac | sha256:639c9df6236fe2facac97ce85f6f6557dbe9723d2b47a6474c5bfe7f3110d55a |
| crates/mu-tui/tests/update.rs | 8269ce1c0688ce9da06ffb2aac2d17acba8805a3 | sha256:21284d31a03339335c48d3b4eef710867209691e2249ed3562ac9383c3c7e706 |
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
