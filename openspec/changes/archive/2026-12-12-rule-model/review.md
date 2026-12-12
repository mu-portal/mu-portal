---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-12T17:05:52+00:00
head: e27907a8046c3df26ca03e7c84231f211d63538b
round: 3
next_id: 16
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
| R-15 | verify | should-fix | in-change | For a table more than one level deep, the error does not name the table with the action. `[rules.a.b.c]` with an action gives an error at `rules.a.b`, a table that holds no action itself, and `c` is not named. The requirement says that the error names the table, and the test asserts the short path. | crates/mu-core/src/rules.rs:178 — "return match table.iter().find(\|(_, value)\| holds_action(value)) {" | Let the search return the path of the nested table that holds the action, use that path in the error, and assert `rules.a.b.c` in `an_id_with_a_dot`. |  |  | wrong-behaviour |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 494fbf61b88354d193c27e04491f9e4105f46aae | d34ee18fbbb8c0131034108c0224697c5912ecd768142de29001065b04ce87f4 | 090ea504b93e | approve-with-notes | 12 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 53e5b974a8305bd6f0d51f4882d56c3a9bff7cd8 | 58d9fb1a2936e4c42c4aa2cfb3e9148488ca6bb12b4b65158b5d935ac24257ad | 57397f643225 | changes-requested | 2 | 0 | 0 | 12 |  |
| 3 | implementation | pass | e27907a8046c3df26ca03e7c84231f211d63538b | 38a6c1fae3ca2c9961f9f27cd47089a9593f4fe8dee8a1bd1e8e657322bec6bf | 3c4b2cd37650 | approve-with-notes | 1 | 0 | 0 | 2 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:188 — "return Err(field_error(id, key, "is not a field of a rule"));"; crates/mu-core/src/rules.rs:192 — ".ok_or_else(\|\| field_error(id, "pattern", "a rule with an action must have it"))?;"; crates/mu-core/src/world/check.rs:327 — "crate::rules::Rule::compile(id, table)?;"; crates/mu-cli/tests/world_config.rs:1404 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);"; crates/mu-cli/tests/world_config.rs:1841 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:1861 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);" |  | 3 |
| A stream name comes from a template | MET | crates/mu-core/src/rules.rs:243 — "captures.expand(text, &mut expanded);"; crates/mu-core/src/rules.rs:248 — "bad.get_or_insert((lower, reason));"; crates/mu-cli/tests/world_config.rs:2374 — "assert_eq!(stdout(&output), "chat\\t[Role Play] hi\\n");"; crates/mu-cli/tests/world_config.rs:2393 — "assert_eq!(stdout(&output), "bob\\t[Role Play] Bob waves\\n");" |  | 3 |
| A capture can span several lines | MET | crates/mu-core/src/rules.rs:616 — "if ended \|\| full \|\| self.matches.is_off(&rule.id) {"; crates/mu-core/src/rules.rs:631 — "if until.is_some() && *lines > 1 && !all_bad && !self.matches.is_off(&rule.id) {"; crates/mu-cli/tests/world_config.rs:2455 — "assert_eq!(first_fields(&text), ["who", "who,chat", "who", "chat"]);"; crates/mu-cli/tests/world_config.rs:2483 — "assert_eq!(fields(&[who], &["WHO a b", "Aria"]), ["main", "main"]);" |  | 3 |
| A capture ends at its line limit | MET | crates/mu-core/src/rules.rs:613 — "let full = capture.count >= *lines;"; crates/mu-core/src/rules.rs:28 — "pub const LINES_DEFAULT: u16 = 100;"; crates/mu-cli/tests/world_config.rs:2509 — "["who,log", "who,log", "log", "main"]"; crates/mu-cli/tests/world_config.rs:2580 — "assert_eq!(first_fields(&text), ["who", "who", "main", "who"]);" |  | 3 |
| A capture ends at a disconnect | MET | crates/mu-core/src/rules.rs:699 — "self.captures.clear();"; crates/mu-core/src/session.rs:988 — "self.route.reset();"; crates/mu-core/src/session.rs:1167 — "self.route.reset();"; crates/mu-cli/tests/journal.rs:443 — "assert_eq!((who, hi), (vec!["who".to_owned()], vec!["main".to_owned()]));"; crates/mu-cli/tests/journal.rs:453 — "vec!["who".to_owned(), "log".to_owned()]," |  | 3 |
| A slow rule is off until the world connects again | MET | crates/mu-core/src/rules.rs:501 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/rules.rs:578 — "if self.matches.is_off(&rule.id) {"; crates/mu-core/src/rules.rs:1509 — "[line("slow,rest", &[ErrorKind::SlowRule]), line("rest", &[])]"; crates/mu-core/src/rules.rs:1523 — "[line("slow", &[ErrorKind::SlowRule]), line("rest", &[])]"; crates/mu-core/src/rules.rs:1563 — "assert!(text.contains("slow") && text.contains("250 ms"), "{text}");"; crates/mu-core/src/rules.rs:1657 — "assert_eq!(out, [line("slow,rest", &[])]);" |  | 3 |
| An id with a dot needs quotes | MET | crates/mu-core/src/rules.rs:182 — ""is a rule inside a rule. Put an id with a dot in quotes","; crates/mu-cli/tests/world_config.rs:1849 — "&["global.toml", "rules.chan.public"],"; crates/mu-cli/tests/world_config.rs:1853 — "match_lines(&config("\\"chan.public\\""), &["hi"])," |  | 3 |
| Each rule that matches applies | MET | crates/mu-core/src/rules.rs:577 — "for rule in rules.compiled() {"; crates/mu-core/src/rules.rs:591 — "streams: Streams::new(streams).unwrap_or_else(\|_\| Streams::main()),"; crates/mu-core/src/session.rs:1456 — "let hooked = run_game_hooks(&self.settings.hooks, &line);"; crates/mu-cli/tests/world_config.rs:2055 — ""public,chat\\t[Public] hi\\nchat\\t[Help] yo\\n""; crates/mu-cli/tests/world_config.rs:2110 — "assert_eq!(match_lines(&config, &["hi"]), "chat,main,bob\\thi\\n");" |  | 3 |
| The rules run from the character to the built-in type | MET | crates/mu-core/src/world/resolve.rs:421 — "(is_built_in(layer), Reverse(place))"; crates/mu-core/src/world/resolve.rs:463 — "rules.sort_by_key(\|(check_place, _)\| *check_place);"; Cargo.toml:168 — "toml = { version = "1.2.1", features = ["preserve_order"] }"; crates/mu-cli/tests/world_config.rs:2135 — ""aria,alpha,one,two,global\\thi\\n""; crates/mu-cli/tests/world_config.rs:2149 — "assert_eq!(match_lines(&config, &["hi"]), "zed,bob,mid\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2168 — "assert_eq!(match_lines(&config, &["hi"]), "ooc,new,chan\\thi\\n");"; crates/mu-core/src/world/resolve.rs:994 — "assert_eq!(ids, ["c", "g", "t"]);" |  | 3 |
| A rule with stop ends the check | MET | crates/mu-core/src/rules.rs:585 — "if rule.stop {"; crates/mu-core/src/rules.rs:213 — ".ok_or_else(\|\| field_error(id, "stop", "must be true or false"))"; crates/mu-cli/tests/world_config.rs:2225 — "assert_eq!(first_fields(&text), ["bob", "pages"]);"; crates/mu-cli/tests/world_config.rs:2238 — "assert_eq!(match_lines(&config, &["hi"]), "a,b\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2248 — "assert_eq!(first_fields(&text), ["main", "chat"]);"; crates/mu-cli/tests/world_config.rs:2260 — "assert_eq!(match_lines(&config, &["hi"]), "a,b\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2275 — ""main\\t[Role Play] hi\\n""; crates/mu-cli/tests/world_config.rs:2288 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.bob.stop"]);" |  | 3 |
| Several captures can run at one time | MET | crates/mu-core/src/rules.rs:541 — "captures: BTreeMap<String, Capture>,"; crates/mu-core/src/rules.rs:617 — "self.captures.remove(&rule.id);"; crates/mu-cli/tests/world_config.rs:2521 — "["log", "who,log", "who,log", "who,log", "log", "log", "main"]"; crates/mu-core/src/rules.rs:1193 — "["who", "who,log", "who,log", "who", "who", "main"]" |  | 3 |
| A stop holds for the lines of a capture | MET | crates/mu-core/src/rules.rs:619 — "return Some(names);"; crates/mu-core/src/rules.rs:585 — "if rule.stop {"; crates/mu-cli/tests/world_config.rs:2532 — "["who", "who", "who", "chat"]"; crates/mu-cli/tests/world_config.rs:2543 — "["main", "main", "main", "chat"]"; crates/mu-cli/tests/world_config.rs:2557 — "["who", "chat", "who", "main"]"; crates/mu-cli/tests/world_config.rs:2569 — "["who", "fin", "who"]" |  | 3 |
| A line has at most 8 streams | MET | crates/mu-core/src/rules.rs:654 — "if streams.len() == STREAMS_MAX {"; crates/mu-core/src/rules.rs:661 — ".report(errors, &rule.id, ErrorKind::TooManyStreams, text);"; crates/mu-cli/tests/world_config.rs:2199 — "lines.len() == 1 && lines[0].contains("rule b") && lines[0].contains("`s9`"),"; crates/mu-cli/tests/world_config.rs:2209 — "("s1,s2,s3,s4,s5,s6,s7,s8\\thi\\n", "")"; crates/mu-core/src/rules.rs:1156 — "vec![line(FULL, &[ErrorKind::TooManyStreams])]" |  | 3 |
| A layer turns a command script off or replaces it | MET | crates/mu-core/src/world/resolve.rs:480 — "&fields.disable.scripts,"; crates/mu-core/src/world/resolve.rs:497 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_input.rs:954 — "["p Bob=hi", "whisper Bob = hi"]"; crates/mu-cli/tests/world_input.rs:990 — "[r"\\\\ hi", r"\\\\ hi", "emit hi"]"; crates/mu-cli/tests/world_input.rs:1000 — "assert_eq!(lines_of(&config, &["emit hi"]), ["emit hi"]);" |  | 3 |
| A script error names its kind | MET | crates/mu-core/src/rules.rs:338 — "Self::TooManyStreams => "too-many-streams","; crates/mu-core/src/rules.rs:661 — ".report(errors, &rule.id, ErrorKind::TooManyStreams, text);"; crates/mu-core/src/session.rs:1470 — "self.script_error(error.kind.name(), &error.text, 0).await?;"; crates/mu-core/src/session.rs:850 — "mu.script.error.kind = kind,"; crates/mu-core/src/session.rs:1556 — "self.script_error("line-break", LINE_BREAK_ERROR, depth)"; crates/mu-core/src/session.rs:927 — "Note::Error { kind, text } => self.script_error(kind.name(), &text, depth).await?,"; crates/mu-cli/tests/telemetry_engine.rs:587 — "assert_eq!(memory.value("mu.script.errors", &labels), Some(1));"; crates/mu-cli/tests/telemetry_engine.rs:606 — ""too-many-streams","; crates/mu-cli/tests/telemetry_engine.rs:529 — "("mu.script.error.kind", "line-break")"; crates/mu-cli/tests/telemetry_engine.rs:571 — "assert_eq!(memory.value("mu.script.errors", &labels), Some(1), "{kind}");"; crates/mu-core/src/rules.rs:1313 — ""too-many-streams"," |  | 3 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:455 — "if rules[old].0 < check_place {"; crates/mu-core/src/world/resolve.rs:463 — "rules.sort_by_key(\|(check_place, _)\| *check_place);"; crates/mu-core/src/world/resolve.rs:497 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_config.rs:1333 — "assert_eq!(ids(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);"; crates/mu-cli/tests/world_config.rs:1382 — "assert_eq!(ids(&text, "rules"), ["hl-page", "hl-ooc"]);"; crates/mu-core/src/world/resolve.rs:1003 — "[("page".to_owned(), "global.toml".to_owned())]"; crates/mu-cli/tests/world_input.rs:444 — "assert_eq!(clean(&input(&config, &["hi"])), "hi?\\n");" |  | 3 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:283 — "rules: toml::Table,"; crates/mu-core/src/world/layer.rs:285 — "disable: Option<DisableFields>,"; crates/mu-core/src/world/check.rs:326 — ".ok_or_else(\|\| FieldError::new(format!("rules.{id}"), "must be a table"))?;"; crates/mu-cli/tests/world_config.rs:1410 — "fails_naming(&config.list(), &["games/alpha.toml", "rules: "]);"; crates/mu-cli/tests/world_config.rs:1458 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" |  | 3 |
| A built-in type holds scripts | MET | crates/mu-core/src/world/resolve.rs:484 — "for file in &fields.scripts {"; crates/mu-core/src/world/builtin.rs:94 — "layer.fields.scripts = built_in"; crates/mu-core/src/world/resolve.rs:920 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:932 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:1713 — "("mux-whisper".to_owned(), "built-in tinymux".to_owned())," |  | 3 |
| Rules and scripts have separate ids | MET | crates/mu-core/src/world/resolve.rs:315 — "let rules = accumulate_rules(chain)?;"; crates/mu-core/src/world/resolve.rs:316 — "let scripts = accumulate_scripts(chain)?;"; crates/mu-cli/tests/world_config.rs:1536 — "("hi!\\n".to_owned(), "chat\\thi\\n".to_owned())"; crates/mu-cli/tests/world_config.rs:1515 — "fails_naming(&config.list(), &["games/alpha.toml:5:"]);" |  | 3 |
| Disable names rules and scripts apart | MET | crates/mu-core/src/world/layer.rs:164 — "pub struct DisableFields {"; crates/mu-core/src/world/resolve.rs:369 — "format!("{id} names no inherited entry of this kind{reason}"),"; crates/mu-cli/tests/world_config.rs:1432 — "assert_eq!(ids(&text, "rules"), [] as [&str; 0]);"; crates/mu-cli/tests/world_config.rs:1445 — "fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);"; crates/mu-core/src/world/resolve.rs:1168 — "prop_assert_eq!(got, want);" |  | 3 |
| The global layer disables what a built-in type holds | MET | crates/mu-core/src/world/resolve.rs:118 — "check_global_disable(global, built_in)?;"; crates/mu-core/src/world/resolve.rs:443 — "if is_built_in(layer) && off.contains(id) {"; crates/mu-core/src/world/resolve.rs:485 — "if is_built_in(layer) && off.contains(&file.id) {"; crates/mu-cli/tests/world_input.rs:965 — "assert_eq!(lines_of(&no_page_script(), &["p Bob=hi"]), ["p Bob=hi"]);"; crates/mu-cli/tests/world_input.rs:971 — "assert_eq!(lines_of(&config, &["p Bob=hi"]), ["p Bob=hi!"]);"; crates/mu-core/src/world/resolve.rs:980 — "assert_eq!(rule_sources(&world.rules), []);"; crates/mu-core/src/world/resolve.rs:1032 — "(rule_sources(&worlds[0].rules), rule_sources(&alone.rules)),"; crates/mu-cli/tests/world_config.rs:1474 — "assert!(succeeds(&config.list()).contains("alpha/aria"));"; crates/mu-cli/tests/world_config.rs:1482 — "&["global.toml", "disable.scripts", "mux-pgae"],"; crates/mu-cli/tests/world_config.rs:1491 — "&["global.toml", "disable.rules", "mux-page"]," |  | 3 |
| Show lists the rules of a world in the order of the check | MET | crates/mu-cli/src/world.rs:497 — "for entry in world.rules.entries() {"; crates/mu-cli/src/world.rs:579 — "Ok(format!("\\n# {origin}\\n{body}"))"; crates/mu-cli/tests/world_config.rs:1343 — "assert_eq!(ids(&text, "rules"), ["aria", "ooc", "zed", "bob"]);"; crates/mu-cli/tests/world_config.rs:1352 — "lines.windows(2).any(\|pair\| pair == [source, rule]),"; crates/mu-cli/tests/world_config.rs:1815 — "prop_assert_eq!(printed, rules);" |  | 3 |
| A pass changes only the scripts | MET | crates/mu-server/src/store.rs:1224 — ".filter(\|world\| applied.contains_key(&world.id))"; crates/mu-server/src/store.rs:1225 — ".flat_map(\|world\| self.swap_scripts_of(world, portal, Retry::Skip))"; crates/mu-core/src/world/resolve.rs:480 — "&fields.disable.scripts,"; crates/mu-cli/tests/script_watch.rs:400 — "assert_eq!(lines, ["alpha/aria: changed, applies at the next connect"]);"; crates/mu-cli/tests/script_watch.rs:413 — "assert_eq!(ids, [ARIA]);"; crates/mu-cli/tests/script_watch.rs:431 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 3 |
| A fake world takes the rules of global.toml | MET | crates/mu-cli/src/server.rs:348 — "rules: host.global_rules().clone(),"; crates/mu-cli/src/server.rs:349 — "scripts: host.global_scripts().to_vec(),"; crates/mu-core/src/world/resolve.rs:135 — "rules: Rules::new(accumulate_rules(&global)?)?,"; crates/mu-cli/tests/journal.rs:499 — "assert_eq!(streams_of(&line), ["chat"]);"; crates/mu-cli/tests/journal.rs:511 — "assert_eq!(streams_of(&line), ["main"]);"; crates/mu-cli/tests/world_reload.rs:803 — "session.line(WORLD, "You say, \\"hi!\\"").await;"; crates/mu-cli/tests/journal.rs:310 — "(Some(1), true, false)," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rule with a stream loads | crates/mu-cli/tests/world_config.rs: a_rule_with_a_stream_loads | covered | pass | 3 |
| An unknown field | crates/mu-cli/tests/world_config.rs: a_rule_with_an_unknown_field | covered | pass | 3 |
| A rule with no action | crates/mu-cli/tests/world_config.rs: a_rule_with_no_action | covered | pass | 3 |
| An action with no pattern | crates/mu-cli/tests/world_config.rs: an_action_with_no_pattern | covered | pass | 3 |
| A field id in a rule | crates/mu-cli/tests/world_config.rs: a_field_id_in_a_rule | covered | pass | 3 |
| One stream for each channel | crates/mu-cli/tests/world_config.rs: one_stream_for_each_channel | covered | pass | 3 |
| A name from a capture that is not valid | crates/mu-cli/tests/world_config.rs: a_name_from_a_capture_that_is_not_valid | covered | pass | 3 |
| A line in two streams | crates/mu-cli/tests/world_config.rs: a_line_in_two_streams | covered | pass | 3 |
| A bad name beside a good name of the rule | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_a_good_name | covered | pass | 3 |
| A bad name beside the stream of another rule | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_another_rule | covered | pass | 3 |
| A WHO list | crates/mu-cli/tests/world_config.rs: a_who_list | covered | pass | 3 |
| A line that starts and could end | crates/mu-cli/tests/world_config.rs: a_line_that_starts_and_could_end | covered | pass | 3 |
| Another rule during a capture | crates/mu-cli/tests/world_config.rs: another_rule_during_a_capture | covered | pass | 3 |
| A bad name starts no capture | crates/mu-cli/tests/world_config.rs: a_bad_name_starts_no_capture | covered | pass | 3 |
| A bad name beside a good name starts a capture | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_a_good_name_starts_a_capture | covered | pass | 3 |
| A capture that never sees its end | crates/mu-cli/tests/world_config.rs: a_capture_that_never_sees_its_end | covered | pass | 3 |
| A capture of one line | crates/mu-cli/tests/world_config.rs: a_capture_of_one_line | covered | pass | 3 |
| The default limit | crates/mu-cli/tests/world_config.rs: the_default_limit | covered | pass | 3 |
| Two captures with their own limits | crates/mu-cli/tests/world_config.rs: two_captures_with_their_own_limits | covered | pass | 3 |
| A drop during a capture | crates/mu-cli/tests/journal.rs: a_drop_during_a_capture | covered | pass | 3 |
| A drop during two captures | crates/mu-cli/tests/journal.rs: a_drop_during_two_captures | covered | pass | 3 |
| A slow pattern | crates/mu-core/src/rules.rs: a_slow_pattern | covered | pass | 3 |
| A slow pattern with no match | crates/mu-core/src/rules.rs: a_slow_pattern_with_no_match_tries_the_next_rule | covered | pass | 3 |
| A slow match that ends at the backtrack limit | crates/mu-core/src/rules.rs: a_slow_backtrack_limit_turns_the_rule_off | covered | pass | 3 |
| A slow pattern with a bad name | crates/mu-core/src/rules.rs: a_slow_pattern_with_a_bad_name | covered | pass | 3 |
| A match of exactly 250 ms | crates/mu-core/src/rules.rs: the_slow_limit_is_above_250_ms | covered | pass | 3 |
| A connect turns the rule on again | crates/mu-core/src/rules.rs: a_connect_turns_the_rule_on_again | covered | pass | 3 |
| A slow pattern starts no capture | crates/mu-core/src/rules.rs: a_slow_pattern_starts_no_capture | covered | pass | 3 |
| A slow until ends the capture | crates/mu-core/src/rules.rs: a_slow_until_ends_the_capture | covered | pass | 3 |
| A slow rule with stop | crates/mu-core/src/rules.rs: a_slow_rule_with_stop | covered | pass | 3 |
| An id with a dot and no quotes | crates/mu-cli/tests/world_config.rs: an_id_with_a_dot | covered | pass | 3 |
| An id with a dot in quotes | crates/mu-cli/tests/world_config.rs: an_id_with_a_dot | covered | pass | 3 |
| Two rules match | crates/mu-cli/tests/world_config.rs: two_rules_match | covered | pass | 3 |
| A character rule and a global rule | crates/mu-cli/tests/world_config.rs: a_character_rule_and_a_global_rule | covered | pass | 3 |
| No match | crates/mu-cli/tests/world_config.rs: no_match | covered | pass | 3 |
| A rule that names main | crates/mu-cli/tests/world_config.rs: a_rule_that_names_main | covered | pass | 3 |
| Two rules name one stream | crates/mu-cli/tests/world_config.rs: two_rules_name_one_stream | covered | pass | 3 |
| A rule in each layer | crates/mu-cli/tests/world_config.rs: a_rule_in_each_layer | covered | pass | 3 |
| The order of a file | crates/mu-cli/tests/world_config.rs: the_order_of_a_file | covered | pass | 3 |
| A rule that replaces an inherited rule | crates/mu-cli/tests/world_config.rs: a_rule_that_replaces_an_inherited_rule | covered | pass | 3 |
| A rule of a built-in type | crates/mu-core/src/world/resolve.rs: a_rule_of_a_built_in_type_is_last | covered | pass | 3 |
| A stop of a character rule | crates/mu-cli/tests/world_config.rs: a_stop_of_a_character_rule | covered | pass | 3 |
| The rules before a stop | crates/mu-cli/tests/world_config.rs: the_rules_before_a_stop | covered | pass | 3 |
| A stop with no stream | crates/mu-cli/tests/world_config.rs: a_stop_with_no_stream | covered | pass | 3 |
| A stop of false | crates/mu-cli/tests/world_config.rs: a_stop_of_false | covered | pass | 3 |
| A stop after a bad name | crates/mu-cli/tests/world_config.rs: a_stop_after_a_bad_name | covered | pass | 3 |
| A stop that is not a boolean | crates/mu-cli/tests/world_config.rs: a_stop_that_is_not_a_boolean | covered | pass | 3 |
| Two captures that overlap | crates/mu-cli/tests/world_config.rs: two_captures_that_overlap | covered | pass | 3 |
| A capture with stop | crates/mu-cli/tests/world_config.rs: a_capture_with_stop | covered | pass | 3 |
| A capture with stop and no stream | crates/mu-cli/tests/world_config.rs: a_capture_with_stop_and_no_stream | covered | pass | 3 |
| A line that a capture does not see | crates/mu-cli/tests/world_config.rs: a_line_that_a_capture_does_not_see | covered | pass | 3 |
| An end that a capture does not see | crates/mu-cli/tests/world_config.rs: an_end_that_a_capture_does_not_see | covered | pass | 3 |
| Ten streams of two rules | crates/mu-cli/tests/world_config.rs: ten_streams_of_two_rules | covered | pass | 3 |
| Eight streams and a name twice | crates/mu-cli/tests/world_config.rs: eight_streams_and_a_name_twice | covered | pass | 3 |
| A game turns the page script off | crates/mu-cli/tests/world_input.rs: a_game_turns_the_page_script_off | covered | pass | 3 |
| A game replaces the emit script | crates/mu-cli/tests/world_input.rs: a_game_replaces_the_emit_script | covered | pass | 3 |
| A PennMUSH game replaces the emit script of TinyMUX | crates/mu-cli/tests/world_input.rs: a_pennmush_game_replaces_the_emit_script_of_tinymux | covered | pass | 3 |
| A rule error names its kind | crates/mu-cli/tests/telemetry_engine.rs: rule_error_names_its_kind | covered | pass | 3 |
| A hook that adds a line break | crates/mu-cli/tests/telemetry_engine.rs: hook_line_break_names_its_kind | covered | pass | 3 |
| Each kind of a Lua script error | crates/mu-cli/tests/telemetry_engine.rs: each_kind_of_a_lua_script_error | covered | pass | 3 |
| A line with too many streams | crates/mu-cli/tests/telemetry_engine.rs: too_many_streams_names_its_kind | covered | pass | 3 |
| Entries from each layer | crates/mu-cli/tests/world_config.rs: entries_from_each_layer | covered | pass | 3 |
| A layer disables an inherited rule | crates/mu-cli/tests/world_config.rs: layer_disables_an_inherited_rule | covered | pass | 3 |
| A layer replaces an inherited rule | crates/mu-cli/tests/world_config.rs: layer_replaces_an_inherited_rule | covered | pass | 3 |
| An entry with no id | crates/mu-cli/tests/world_config.rs: entry_with_no_id | covered | pass | 3 |
| A disable with no target | crates/mu-cli/tests/world_config.rs: disable_with_no_target | covered | pass | 3 |
| A layer disables an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_disables_an_inherited_script | covered | pass | 3 |
| A layer replaces an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_replaces_an_inherited_script | covered | pass | 3 |
| A rule of global.toml with the id of a built-in rule | crates/mu-core/src/world/resolve.rs: a_global_rule_replaces_a_built_in_rule | covered | pass | 3 |
| A game disables a rule that two layers hold | crates/mu-core/src/world/resolve.rs: a_game_disables_a_rule_of_two_layers | covered | pass | 3 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 3 |
| A keepalive command | crates/mu-cli/tests/world_config.rs: a_keepalive_command_is_an_error | covered | pass | 3 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 3 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 3 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 3 |
| An array of rules | crates/mu-cli/tests/world_config.rs: an_array_of_rules | covered | pass | 3 |
| A wrong disable table | crates/mu-cli/tests/world_config.rs: a_wrong_disable_table | covered | pass | 3 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: a_script_of_a_built_in_type | covered | pass | 3 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: a_character_disables_the_script_of_a_built_in_type | covered | pass | 3 |
| The shipped scripts of a built-in type | crates/mu-cli/tests/world_config.rs: the_shipped_scripts_of_a_built_in_type | covered | pass | 3 |
| A rule and a script with the same id | crates/mu-cli/tests/world_config.rs: a_rule_and_a_script_with_the_same_id | covered | pass | 3 |
| A rule id twice in one file | crates/mu-cli/tests/world_config.rs: id_twice_in_one_layer | covered | pass | 3 |
| A disable of the rule keeps the script | crates/mu-cli/tests/world_config.rs: a_disable_of_the_rule_keeps_the_script | covered | pass | 3 |
| An id of the other kind | crates/mu-cli/tests/world_config.rs: an_id_of_the_other_kind | covered | pass | 3 |
| A built-in script off for each world | crates/mu-cli/tests/world_input.rs: a_built_in_script_off_for_each_world | covered | pass | 3 |
| A world without the disabled script | crates/mu-cli/tests/world_config.rs: a_world_without_the_disabled_script | covered | pass | 3 |
| A script of the game with the disabled id | crates/mu-cli/tests/world_input.rs: a_game_script_with_the_disabled_id | covered | pass | 3 |
| A built-in rule off for each world | crates/mu-core/src/world/resolve.rs: the_global_layer_disables_a_built_in_rule | covered | pass | 3 |
| A rule of global.toml with the id that it disables | crates/mu-core/src/world/resolve.rs: a_global_disable_keeps_the_global_entry | covered | pass | 3 |
| A game disables the script again | crates/mu-cli/tests/world_config.rs: a_second_disable_of_a_built_in_script | covered | pass | 3 |
| An id of the other kind in global.toml | crates/mu-cli/tests/world_config.rs: a_global_disable_of_the_other_kind | covered | pass | 3 |
| An id that no built-in type holds | crates/mu-cli/tests/world_config.rs: a_global_disable_that_no_built_in_type_holds | covered | pass | 3 |
| The rules of three layers | crates/mu-cli/tests/world_config.rs: show_lists_the_rules_in_the_order_of_the_check | covered | pass | 3 |
| A changed field waits for the reload | crates/mu-cli/tests/script_watch.rs: a_changed_field_waits_for_the_reload | covered | pass | 3 |
| A new world waits for the reload | crates/mu-cli/tests/script_watch.rs: a_new_world_waits_for_the_reload | covered | pass | 3 |
| A disable of the TOML file applies with the saved script | crates/mu-cli/tests/script_watch.rs: a_disable_of_the_toml_file_applies_with_the_saved_script | covered | pass | 3 |
| A fake world with a rule | crates/mu-cli/tests/journal.rs: a_fake_world_with_a_rule | covered | pass | 3 |
| A fake world with no rules | crates/mu-cli/tests/journal.rs: a_fake_world_with_no_rules | covered | pass | 3 |
| A fake world with a script | crates/mu-cli/tests/world_reload.rs: a_fake_world_with_a_script | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/disable/) or test(/built_in/) or test(/accumulation_matches_a_model/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/resolve::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/stop/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/capture/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --test telemetry_engine --locked`
- exit 0: `openspec validate rule-model --strict`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_drop_during_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_drop_during_two_captures)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_changed_field_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_disable_of_the_toml_file_applies_with_the_saved_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_new_world_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=each_kind_of_a_lua_script_error)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=hook_line_break_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=rule_error_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=too_many_streams_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_beside_a_good_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_beside_a_good_name_starts_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_beside_another_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_starts_no_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_of_one_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_that_never_sees_its_end)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_with_stop)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_with_stop_and_no_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_rule_and_a_global_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_disable_of_the_rule_keeps_the_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_global_disable_of_the_other_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_global_disable_that_no_built_in_type_holds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_keepalive_command_is_an_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_line_in_two_streams)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_line_that_a_capture_does_not_see)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_line_that_starts_and_could_end)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_name_from_a_capture_that_is_not_valid)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_and_a_script_with_the_same_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_in_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_that_names_main)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_that_replaces_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_scripts_array_in_a_layer_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_second_disable_of_a_built_in_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_after_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_of_a_character_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_of_false)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_that_is_not_a_boolean)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_with_no_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_who_list)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_world_without_the_disabled_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_disable_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_names_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_array_of_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_end_that_a_capture_does_not_see)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_id_of_the_other_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=another_rule_during_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=disable_with_no_target)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=eight_streams_and_a_name_twice)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entries_from_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entry_with_no_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=id_twice_in_one_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_disables_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_replaces_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_match)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=one_stream_for_each_channel)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=show_lists_the_rules_in_the_order_of_the_check)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=ten_streams_of_two_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_order_of_a_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_rules_before_a_stop)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_shipped_scripts_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_captures_that_overlap)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_captures_with_their_own_limits)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_match)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_name_one_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_built_in_script_off_for_each_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_replaces_the_emit_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_script_with_the_disabled_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_turns_the_page_script_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_disables_an_inherited_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_replaces_an_inherited_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pennmush_game_replaces_the_emit_script_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_connect_turns_the_rule_on_again)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_backtrack_limit_turns_the_rule_off)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_starts_no_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_no_match_tries_the_next_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_rule_with_stop)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_until_ends_the_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_slow_limit_is_above_250_ms)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_text_of_a_slow_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_character_disables_the_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_game_disables_a_rule_of_two_layers)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_global_disable_keeps_the_global_entry)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_global_rule_replaces_a_built_in_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_rule_of_a_built_in_type_is_last)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::the_global_layer_disables_a_built_in_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_id_with_a_dot)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_repeated_id_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_fake_world_with_a_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_fake_world_with_no_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_fake_world_with_a_script)'`

## Dropped

None.

## Lens notes

- verify: unlisted-edge: an array of tables inside a rule with no action, such as `[[rules.chan.public]]` with `stream`, gives no error, because `holds_action` looks only at tables. No scenario covers it.
- verify: Task 6.1 is open. It is this review, so it is no finding. Task 6.2, which the rows R-13 and R-14 name, is done in tasks.md.
- verify: The tests named in the invariants I1 to I6 exist and assert the property. The other batches grade the requirements behind I2, I4, I5 and I6.
- verify: Task 6.1 is the one open task. Its step is this review, so it gives no finding.
- verify: Task 6.2 is ticked at head, so the defect of R-13 and R-14 is gone.
- verify: The tests of the invariants I1 to I6 exist and were read. The tests of journal.rs, telemetry_engine.rs and world_input.rs belong to the requirements of other batches and were not read here.
- verify: Task 6.1 is the one open task. Its step is this review, so it gets no finding. Task 6.2 of the rows R-13 and R-14 is ticked at head.
- verify: The built-in type evennia holds no script mux-emit, so the scenario of the emit script on evennia shows only that the game script runs. The PennMUSH scenario proves that the inherited script does not run.
- verify: Task 6.1 is open, and its only step is this review, so it gets no finding. Task 6.2 is ticked, and the run of `mise run check` exits 0, so the defect of R-13 and R-14 is gone.
- verify: The scenario on the kinds of a Lua script error rests on two sets of tests: lua.rs from the script to the note, and telemetry_engine.rs from the note to the counter. No one test runs a Lua script and reads the counter. The change does not touch this path.
- verify: Task 6.1 is the one open task. Its step is this review, so it gives no finding. Task 6.2, which R-13 and R-14 name, is marked as done at head.
- verify: The invariants I4, I5 and I6 have their enforcement and their tests at the paths that design.md names. The model of accumulation_matches_a_model computes its result apart from the resolver.
- verify: The source comment `built-in <type>` above a rule has no test through mu world show, because no shipped type holds a rule. design.md lists this under Not covered.
- verify: Task 6.1 is open. Its one step is this review, so it is no open-task finding. Task 6.2, the subject of R-13 and R-14, is ticked at head.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: An id in `disable` never removes an entry of the other kind."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No planned test gives a `disable` list of global.toml an id of the other kind, so I6 is untested on the separate path of D10. |
| R-2 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D9: Rules and scripts have separate ids, and `disable` is a table"],"holds both lists and refuses an unknown field, as `NamesFields` does"] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | The plan does not name the `table` guard for `disable`, and no planned case fails without it. A derived struct also reads an array, so `disable = []` or `disable = [["a"], ["b"]]` can load with no error. |
| R-3 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A capture can span several lines"],"A match whose names are all bad SHALL start no capture."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No planned test has a rule with `until` whose match gives one bad name and one good name, the other side of the edge `all bad`. |
| R-4 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A rule is the table `rules.<id>`"],"The files of one directory have unique names, so a script id cannot repeat there."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.76 | D2 removes check_ids because file names are unique, but the scripts of a built-in type come from a constant list with no files, and check_ids is the one check that refuses a repeated id there. |
| R-5 | 1 | 2 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"If a file has two bad fields, the error names the first one in the file."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.75 | The proposal says that the error names the first bad field of the file. That holds only for a wrong type or an unknown field: the value checks run in a fixed order, today and after preserve_order. |
| R-6 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A rule is the table `rules.<id>`"],"because a layer error never quotes the file"] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | D2 gives as its reason that a layer error never quotes the file. At head, an error outside the table login keeps the serde message, which can quote a value, and a refused stream name is quoted too. |
| R-7 | 1 | 2 | suggestion | in-change |  | ["artifact",["tasks.md","2. The table of a rule"],"Change `show_output_parses_back` to unique ids, and compare the order of the ids too."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.83 | I5 claims the same order, but task 2.1 asks only for unique ids. Ids from a `btree_map` or `btree_set`, as the generators use today, come in alphabetical order, so the test passes even if the output or the parse sorts them. |
| R-8 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: Each line has 1 to 8 streams, with no name twice."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.72 | I1 names only `each_line_holds_the_model`, and the task does not say that its generator passes 8 different names. With small sets of streams the model never reaches the upper edge of I1. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/world-config/spec.md","Requirement: The global layer disables what a built-in type holds"],"An entry with that id in another layer SHALL still run."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.75 | No scenario and no line of `Not covered` says what happens when global.toml disables a built-in id and the global layer itself holds an entry with that id. The spec says only `another layer`. |
| R-10 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"The result of that match SHALL stand for its line."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No scenario and no planned test has a slow match of a rule with `stop = true`, for `pattern` or for `until`. The rule goes off on that line, and its `stop` must still hold for it. |
| R-11 | 1 | 2 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"If `global.toml` turns a built-in script off, and a game also names it in `disable`, the game has an error."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.73 | The proposal states an error when a game disables a built-in id that global.toml already disabled. No scenario, no planned test and no line of `Not covered` holds this input. |
| R-12 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D3: The resolver sorts the rules by the order of the check"],"The group is 0 for a character, a plugin, a game and a user type"] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.80 | D3 gives a plugin layer a place in the order of the check, but the spec, the model of task 4.1 and `Not covered` leave the plugin out. |
| R-13 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. The whole change"],"6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 3 from fixed 7903b995bd8df300519f44e8a011f1406c5d22d3 | 2 |  |  | ver-1.1: Task 6.2 is not done: "Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." It is not this review and not the archive, so the exception for open tasks does not hold for it.; ver-3.1: Task 6.2 is not done. It is neither this review nor the archive, so the exception for an open task does not cover it. The operation guidance of apply.json puts it after this review passes. |
| R-14 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. The whole change"],"- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 3 from fixed 7903b995bd8df300519f44e8a011f1406c5d22d3 | 2 |  |  | ver-2.1: Task 6.2 is not done: the suite review of the branch has no record of a run, and it is neither this review nor the archive.; ver-4.1: Task 6.2 is not done: the suite review of the branch has not run. Its step is not this review, so the exception for an open task does not hold. The operation guidance of apply.json puts it after this review passes.; ver-5.1: Task 6.2 is not done. Its step is the suite review of the branch, which is neither this review nor the archive. The project guidance puts it after this review passes, so its order is right and only the work is open.; ver-6.1: Task 6.2 is not done: the suite review of the branch has not run. The operation guidance in apply.json puts it after this review passes, so its place in the order explains the open box. |
| R-15 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/rules.rs",178] | fixed | 7d521423713b2693131358b9b90671cc9c4afbb7 | 3 |  |  | For a table more than one level deep, the error does not name the table with the action. `[rules.a.b.c]` with an action gives an error at `rules.a.b`, a table that holds no action itself, and `c` is not named. The requirement says that the error names the table, and the test asserts the short path. |

## Reviewed files

| path | content |
|---|---|
| Cargo.toml | d661d3f413872912ec209a0ced5aa159fa66b1e0 |
| crates/mu-cli/src/world.rs | 2b27747d5fdfeae2450817d48e095c53feef87ad |
| crates/mu-cli/tests/journal.rs | ec1160b92dc41c9af2690646086c3265d2678714 |
| crates/mu-cli/tests/script_watch.rs | 1b9040ab20a0ddd2e70c24aa822a070da744a9d6 |
| crates/mu-cli/tests/support/mod.rs | f24c66d827dea89d638af5e93de70e7bf1cfda12 |
| crates/mu-cli/tests/telemetry_engine.rs | 07e7f3632afb4c516e64a0830edd9432e8672d6b |
| crates/mu-cli/tests/world_config.rs | c403a20d5bbcc48f52b4355361bd85479bb6a3c3 |
| crates/mu-cli/tests/world_input.rs | 4375f2e33eb10b1695e344b09e526bdbaa735385 |
| crates/mu-core/src/player_names.rs | 7a3adde662546865a6b744bab168204f0688773f |
| crates/mu-core/src/rules.rs | af10a9db65dc82a8611fac8441f46f4ba5b39ea2 |
| crates/mu-core/src/session.rs | c4f97206869622113e75dbe94232c8c4869d1248 |
| crates/mu-core/src/world/check.rs | 0edf7833d4b5a4ffa34bffc2be0a0c117dfd20dc |
| crates/mu-core/src/world/layer.rs | 20d3d9538010514fb92352a4b0c556120bc2155b |
| crates/mu-core/src/world/mod.rs | dce5c0d9c344c3667990023aa9b57416ae14df13 |
| crates/mu-core/src/world/resolve.rs | 26677cfc0c691f9fa0e1ebbcce0d2079a91e5ffd |
| crates/mu-core/tests/scripts.rs | 2937ce4320e3f685f0f9084110dc9cdfcbed302a |
| crates/mu-core/tests/support/mod.rs | e0289afed09caf3d86e1723f38f7a71a91c34b6c |
| docs/src/content/docs/decisions/lua-scripting.md | 2b27e5be16f178ba1357f847dd99ab3d9c69131e |
| docs/src/content/docs/decisions/telemetry.md | d47a96de9a1f512f9bea439e29e75dd0b536017b |
| docs/src/content/docs/decisions/world-type-profiles.md | 028937c4fc88ad234d318226a05779995ecc2197 |
| docs/src/content/docs/guides/configuration.md | 701348290527f9b7e7fdf445b702284c56a0c219 |
| docs/src/content/docs/guides/layouts.md | 49525966032b3331bae580b2cc2caf560aa24609 |
| openspec/changes/rule-model/.openspec.yaml | 186c2cd1a256efb03e6815c96ea03b9dce2354a0 |
| openspec/changes/rule-model/clarify.md | 5e45f144e482d5e9f999e0708e3f9257770b9822 |
| openspec/changes/rule-model/design.md | 58904d4760d13820c97743726a60a9dc9f93bc3a |
| openspec/changes/rule-model/proposal.md | c8f1dec43d4cbc005c843497acc722120c31aae2 |
| openspec/changes/rule-model/specs/line-rules/spec.md | dcf4ae15d11830e01b6e146e03feee2287054ddc |
| openspec/changes/rule-model/specs/mux-commands/spec.md | 6d8ff4b39df5b224eead3fa216df364edc3b96ab |
| openspec/changes/rule-model/specs/telemetry/spec.md | 78b6899a5cef8c5e85eabf2a2c80dd4b4f0336c6 |
| openspec/changes/rule-model/specs/world-config/spec.md | 49bc675699f511528f683ff32ab502f038639f51 |
| openspec/changes/rule-model/specs/world-sessions/spec.md | b9c4d9aeb148585c4527c761b52ae3473cfa9238 |
| openspec/changes/rule-model/tasks.md | sha256:cd0380f46b26a206c5c3c4b1a0c774ed40cf257ca0a05d4a77abfbd62f5d3600 |
| openspec/review.json | absent |

## Plan review (2026-12-12)

Verdict approve-with-notes at head 494fbf61b88354d193c27e04491f9e4105f46aae.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | No planned test gives a `disable` list of global.toml an id of the other kind, so I6 is untested on the separate path of D10. | design.md > Invariants — "I6: An id in `disable` never removes an entry of the other kind." | In task 3.3 add two cases. In world_config.rs, `disable.rules = ["mux-page"]` in global.toml must fail and name `global.toml`, `disable.rules` and `mux-page`. In resolve.rs, a built-in type with a rule and a script of one id, and a global `disable.rules` with that id, must keep the script. Run `accumulation_matches_a_model` in the verify command of 3.3 too: its filter leaves that test out, and D10 changes how the Global layers of its model disable. |  |  | false-test |
| R-2 | plan-edges | should-fix | in-change | The plan does not name the `table` guard for `disable`, and no planned case fails without it. A derived struct also reads an array, so `disable = []` or `disable = [["a"], ["b"]]` can load with no error. | design.md > D9: Rules and scripts have separate ids, and `disable` is a table — "holds both lists and refuses an unknown field, as `NamesFields` does" | Say in D9 and in task 3.1 that the field `disable` of `LayerFile` uses `deserialize_with = "table"`. Add `disable = []` and `disable = [["a"], ["b"]]` to `a_wrong_disable_table` in task 3.2. The case `disable = ["page"]` fails with or without the guard, so it does not prove it. |  |  | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | No planned test has a rule with `until` whose match gives one bad name and one good name, the other side of the edge `all bad`. | specs/line-rules/spec.md > Requirement: A capture can span several lines — "A match whose names are all bad SHALL start no capture." | In task 5.5 add `a_bad_name_beside_a_good_name_starts_a_capture` to world_config.rs: the rule `who` with `pattern = '^WHO (.+)$'`, `until = '^End'` and `stream = ["who-$1", "who"]`, and the lines `WHO a b`, `Aria`, `End` and `x`, give `who`, `who`, `who` and `main`. A walk that opens no capture after any bad name then fails. |  |  | false-test |
| R-4 | plan-approach | suggestion | in-change | D2 removes check_ids because file names are unique, but the scripts of a built-in type come from a constant list with no files, and check_ids is the one check that refuses a repeated id there. | design.md > D2: A rule is the table `rules.<id>` — "The files of one directory have unique names, so a script id cannot repeat there." | Keep the repeated-id check for the scripts of a layer, or say in D2 that a built-in type loses it and correct the doc comment of built_in_layers. |  | severity? should-fix 0.76 |  |
| R-5 | plan-approach | suggestion | in-change | The proposal says that the error names the first bad field of the file. That holds only for a wrong type or an unknown field: the value checks run in a fixed order, today and after preserve_order. | proposal.md > Choices the owner will notice — "If a file has two bad fields, the error names the first one in the file." | Limit the sentence to two fields of a wrong type, as D1 does. |  | severity? should-fix 0.75 |  |
| R-6 | plan-approach | suggestion | in-change | D2 gives as its reason that a layer error never quotes the file. At head, an error outside the table login keeps the serde message, which can quote a value, and a refused stream name is quoted too. | design.md > D2: A rule is the table `rules.<id>` — "because a layer error never quotes the file" | State the rule for this one error alone: it names rules.<id> and quotes no value, because the value can be a misplaced secret. |  |  |  |
| R-7 | plan-edges | suggestion | in-change | I5 claims the same order, but task 2.1 asks only for unique ids. Ids from a `btree_map` or `btree_set`, as the generators use today, come in alphabetical order, so the test passes even if the output or the parse sorts them. | tasks.md > 2. The table of a rule — "Change `show_output_parses_back` to unique ids, and compare the order of the ids too." | In task 2.1 say that the rules of `show_output_parses_back` come in any order, for example with `prop_shuffle` of proptest, as task 4.1 says for its model. Example file: crates/mu-cli/tests/world_config.rs. |  | severity? should-fix 0.83 |  |
| R-8 | plan-edges | suggestion | in-change | I1 names only `each_line_holds_the_model`, and the task does not say that its generator passes 8 different names. With small sets of streams the model never reaches the upper edge of I1. | design.md > Invariants — "I1: Each line has 1 to 8 streams, with no name twice." | In task 5.2 say that the proptest model in crates/mu-core/src/rules.rs draws the streams from at least 12 names, with up to 8 for each rule, and that it must fail when the limit of the line is removed. |  | severity? should-fix 0.72 |  |
| R-9 | plan-edges | suggestion | in-change | No scenario and no line of `Not covered` says what happens when global.toml disables a built-in id and the global layer itself holds an entry with that id. The spec says only `another layer`. | specs/world-config/spec.md > Requirement: The global layer disables what a built-in type holds — "An entry with that id in another layer SHALL still run." | Add a case to the unit test of task 3.3: `disable.rules = ["page"]` and the rule `page` in one global layer, and a built-in `page`. The world and the `GlobalLayer` of the fake worlds both hold the rule of global.toml. Say `An entry with that id in global.toml or in another layer`. |  | severity? should-fix 0.75 |  |
| R-10 | plan-edges | suggestion | in-change | No scenario and no planned test has a slow match of a rule with `stop = true`, for `pattern` or for `until`. The rule goes off on that line, and its `stop` must still hold for it. | specs/line-rules/spec.md > Requirement: A slow rule is off until the world connects again — "The result of that match SHALL stand for its line." | Add the unit test `a_slow_rule_with_stop` to task 5.1: the rule `slow` with `stop = true` and then the rule `all`, with a slow match on `a1`. The lines `a1` and `a2` give `slow` and `rest`. Do the same for a slow `until`. |  |  |  |
| R-11 | plan-edges | suggestion | in-change | The proposal states an error when a game disables a built-in id that global.toml already disabled. No scenario, no planned test and no line of `Not covered` holds this input. | proposal.md > Choices the owner will notice — "If `global.toml` turns a built-in script off, and a game also names it in `disable`, the game has an error." | Add a case to task 3.3 in world_config.rs: `disable.scripts = ["mux-page"]` in global.toml and in the game `alpha` on `evennia`. Stderr names `games/alpha.toml`, `disable.scripts` and `mux-page`. |  | severity? should-fix 0.73 |  |
| R-12 | plan-edges | suggestion | in-change | D3 gives a plugin layer a place in the order of the check, but the spec, the model of task 4.1 and `Not covered` leave the plugin out. | design.md > D3: The resolver sorts the rules by the order of the check — "The group is 0 for a character, a plugin, a game and a user type" | Add zero to one plugin layer to the model of task 4.1, or name the plugin layer in `Not covered` with the reason that no source gives one. |  | severity? should-fix 0.80 |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
