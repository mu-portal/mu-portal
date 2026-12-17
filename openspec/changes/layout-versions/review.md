---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-17T20:53:09+00:00
head: bf1af362a9cae860b96135bb031c763d60d7af8b
round: 3
next_id: 15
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
| R-14 | verify | blocker | in-change | The test `a_refused_save_keeps_the_old_layout_file` now passes `None` as the base while `mine.toml` exists. If the check of the device layer goes away or moves behind the write, the version compare in `put_layout` refuses the save with `Exists`. The file then stays and the bare `expect_err` still passes, so the test no longer proves that a bad device layer keeps an existing layout file. | crates/mu-server/tests/store.rs:779 — "None," | Give the save the version of the existing file as its base, for example the one that `with_mine` reads from a refused save, so that only the device layer can refuse it. Also assert that the error contains `clients/devices/laptop.toml`. |  | severity? should-fix 0.73 | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 3e5145b6383c354267b2a0f6c87869545d8f1ba9 | 4978b82f16726d54adac001645a08eff946b12bec8993112393cad62a522051f | 749af78439ee | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 2e18958fe521b2ef8862be077d1f02f1cd1dd1992c2a1de5530ff993bea514c5 | 749af78439ee | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | bf1af362a9cae860b96135bb031c763d60d7af8b | c71869d34308135d5103db1ddc540d595a7ba8aacb0ffb343f35436ebbf7ddfc | 749af78439ee | changes-requested | 1 | 0 | 0 | 13 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| No configuration applies while a save runs | MET | crates/mu-model/src/state/layout_writes.rs:158 — "self.out.is_some() \|\| !self.waiting.is_empty() \|\| self.old"; crates/mu-model/src/state/layout_writes.rs:128 — "self.old = self.asked > 0;"; crates/mu-model/src/server.rs:399 — "if stale && !self.writes.holds() {"; crates/mu-model/src/server.rs:411 — "if self.writes.must_ask() {"; crates/mu-model/src/server.rs:419 — "if self.writes.answered() {"; crates/mu-model/src/configure.rs:29 — "if !owed && self.configuration.revision == reply.revision {"; crates/mu-model/tests/layout_writes.rs:290 — "assert_eq!((asked(&rig), lines(&rig)), (vec![], both.clone()));"; crates/mu-model/tests/layout_writes.rs:304 — "configure(&rig, config("2", "mine", MINE, "v1"));"; crates/mu-model/tests/layout_writes.rs:322 — "(asked(&rig), rig.notices(ARIA, Level::Error)),"; crates/mu-model/tests/layout_writes.rs:338 — "assert_eq!(asked(&rig), []);"; crates/mu-model/tests/layout_writes.rs:354 — "assert_eq!(lines(&rig), MINE);"; crates/mu-model/tests/layout_writes.rs:395 — "assert_eq!(lines(&rig), newer);"; crates/mu-model/tests/changes.rs:868 — "prop_assert_eq!(after.configuration, before.configuration);" |  | 3 |
| Each layout has a version | MET | crates/mu-server/src/store.rs:187 — "Self(digest(bytes))"; crates/mu-server/src/store.rs:521 — "Some((layout.file(), Some(LayoutVersion::of(bytes))))"; crates/mu-server/src/service.rs:275 — "layout_version: version_text(config.layout_version.as_ref()),"; crates/mu-server/src/service.rs:1060 — "version: edited.version.as_str().to_owned(),"; crates/mu-cli/tests/layout.rs:1455 — "assert!(!before.is_empty() && before == after, "{before} {after}");"; crates/mu-cli/tests/layout.rs:1488 — "(config.layout_version.as_str(), entries),"; crates/mu-cli/tests/layout.rs:1522 — "assert_eq!(edited.version, after);" |  | 3 |
| A save names the version that it started from | MET | crates/mu-server/src/store.rs:1622 — "let found = layout_bytes(root, name)?.map(\|bytes\| LayoutVersion::of(&bytes));"; crates/mu-server/src/store.rs:1625 — "(Some(base), Some(found)) if *base != found => Some(ConflictKind::Changed(found)),"; crates/mu-server/src/service.rs:511 — "version: version_text(conflict.existing()),"; crates/mu-client/src/client.rs:560 — "conflict = answer.as_ref().err().and_then(SaveError::conflict);"; crates/mu-server/tests/store.rs:1145 — "assert_eq!(conflict(refused), ConflictKind::Changed(newer));"; crates/mu-server/tests/store.rs:1169 — "assert_eq!(conflict(refused), ConflictKind::Exists(version));"; crates/mu-cli/tests/layout.rs:1535 — "assert_eq!(saved.as_str(), version_of(&server, "mine").await);" |  | 3 |
| An edit starts from the file | MET | crates/mu-server/src/store.rs:1737 — "let bytes = layout_bytes(root, &file)?.ok_or_else(\|\| unknown_layout(name))?;"; crates/mu-server/src/store.rs:1908 — "None => layout_now(root, &name).map(\|(layout, found)\| (layout, Some(found)))?,"; crates/mu-cli/tests/layout.rs:1612 — "[&edited[..], &[side]].concat()"; crates/mu-cli/tests/layout.rs:1623 — "output.status.code() == Some(1) && stderr(&output).contains(FILE)," |  | 3 |
| An edit replaces another layout only on request | MET | crates/mu-server/src/store.rs:1941 — "SaveTarget::New(_) => None,"; crates/mu-server/src/store.rs:1938 — "SaveTarget::New(new) if replace => {"; crates/mu-cli/src/layout_verb.rs:226 — "replace: bool,"; crates/mu-cli/src/layout_verb.rs:410 — "message: format!("{message}. Use --replace to replace it"),"; crates/mu-cli/tests/layout.rs:1693 — "error.contains("a layout named laptop exists. Use --replace to replace it"),"; crates/mu-cli/tests/layout.rs:1708 — "["output", "editor below main", "statusline below editor"]" |  | 3 |
| SaveLayout writes a layout file | MET | crates/mu-server/src/store.rs:1834 — "let version = put_layout(root, &name, &layout, base.as_ref())?;"; crates/mu-server/src/store.rs:1638 — "write::write_whole(&root.join(&path), &path, &text).map_err(WriteError::Failed)?;"; crates/mu-server/src/store.rs:1780 — "let (reloaded, _) = self.reload_locked(WorldNotices::Keep).await;"; crates/mu-cli/tests/layout.rs:608 — "place_of(dir.path(), "mine"),"; crates/mu-cli/tests/layout.rs:1147 — "for line in ["quiet = [\\"sent\\"]", "[outputs.main]", "omit = [\\"pages\\"]"] {" |  | 3 |
| EditLayout refuses what it cannot save | MET | crates/mu-server/src/store.rs:1922 — "if built_in && device.is_none() {"; crates/mu-server/src/store.rs:1911 — "let changed = layout.apply(change).map_err(\|error\| refused(&error))?;"; crates/mu-cli/tests/layout.rs:913 — "["output", "editor below main", "statusline below editor",]"; crates/mu-cli/tests/layout.rs:970 — "assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);" |  | 3 |
| A change of an older layout is not saved | MET | crates/mu-model/src/server.rs:351 — "the layout {name} changed on the server first, so this change is not saved"; crates/mu-server/src/store.rs:1625 — "(Some(base), Some(found)) if *base != found => Some(ConflictKind::Changed(found)),"; crates/mu-cli/tests/client.rs:2654 — "assert_eq!(place_of(config.path(), "mine"), hand);"; crates/mu-model/tests/layout_writes.rs:406 — "assert_eq!(warnings(&rig), [CHANGED_FIRST]);" |  | 3 |
| A new layout with a taken name waits for a confirmation | MET | crates/mu-model/src/server.rs:362 — "a layout named {name} exists. Do the same again to replace it, or use /layout save <name>"; crates/mu-server/src/store.rs:1624 — "(None, Some(found)) => Some(ConflictKind::Exists(found)),"; crates/mu-cli/tests/client.rs:2711 — "assert_eq!(place_of(config.path(), "laptop"), BARE);"; crates/mu-model/tests/layout_writes.rs:508 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);" |  | 3 |
| The same save again replaces the layout | MET | crates/mu-model/src/state/layout_writes.rs:99 — ".filter(\|last\| last.name == name && last.layout == layout && last.then == then);"; crates/mu-model/src/state/layout_writes.rs:117 — "self.refused = None;"; crates/mu-model/tests/layout_writes.rs:529 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v9")]);"; crates/mu-cli/tests/client.rs:2728 — "assert_eq!(place_of(config.path(), "laptop"), other);" |  | 3 |
| A choice that fails changes nothing on the screen | MET | crates/mu-model/src/server.rs:331 — ") => self.notice(Level::Warning, &not_taken(&reason)),"; crates/mu-model/src/server.rs:334 — "self.ask_after_writes();"; crates/mu-model/tests/layout_writes.rs:462 — "assert_eq!(asked(&rig), [save("mine", &changed, "v1")]);"; crates/mu-model/tests/changes.rs:882 — "prop_assert!(!owes \|\| run.holds(), "no call after the last write");" |  | 3 |
| The saves of one client go in their order | MET | crates/mu-model/src/state/layout_writes.rs:127 — "self.out = Some(self.waiting.pop_front()?);"; crates/mu-model/src/layouts.rs:66 — "Start::Shown => self.layouts.version_of(save.name()).cloned(),"; crates/mu-model/tests/layout_writes.rs:165 — "assert_eq!(asked(&rig), [save("mine", &both, "v2")]);"; crates/mu-model/tests/layout_writes.rs:433 — "assert_eq!(asked(&rig), [choice("bare")]);"; crates/mu-model/tests/changes.rs:846 — "prop_assert!(out + writes.len() <= 1, "{out} is out, and then {writes:?}");" |  | 3 |
| Each finished change saves the layout | MET | crates/mu-model/src/layouts.rs:151 — "Ok(changed) if &changed.layout == self.layout() => {}"; crates/mu-model/src/layouts.rs:136 — "Ok(SaveTarget::New(target)) => self.save_as(&target, layout),"; crates/mu-tui/tests/update.rs:1277 — "r#"quiet = ["sent"]"#,"; crates/mu-cli/tests/client.rs:2496 — "assert!(!config.path().join("clients/devices/laptop.toml").exists());"; crates/mu-tui/tests/app.rs:4240 — "assert_eq!(run_command(&mut app, "/place tabs above main"), []);" |  | 3 |
| A failed save puts the layout of the server back | MET | crates/mu-model/src/server.rs:374 — "self.layouts.restore();"; crates/mu-model/src/state/layout_set.rs:204 — "served.replace(name, layout);"; crates/mu-model/tests/layout_writes.rs:447 — "assert_eq!(lines(&rig), ["output", "editor below main"]);"; crates/mu-tui/tests/update.rs:1349 — "assert_eq!(effects, [Effect::FetchConfig]);" |  | 3 |
| The layout commands choose and name a layout | MET | crates/mu-model/src/layouts.rs:351 — "self.choose_layout(Some(name.to_owned()), Choice::Default);"; crates/mu-model/src/layouts.rs:379 — "self.save_as(&name, layout);"; crates/mu-cli/tests/client.rs:2843 — "place_of(config.path(), "evening"),"; crates/mu-cli/tests/client.rs:2863 — "assert!(!config.path().join("clients/layouts/default.toml").exists());"; crates/mu-tui/tests/update.rs:1451 — "assert_eq!(next(&mut model), [use_of("default")]);" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The configuration of the first of two changes | crates/mu-model/tests/layout_writes.rs: a_configuration_waits_for_the_second_save | covered | pass | 3 |
| A configuration from before a save | crates/mu-model/tests/layout_writes.rs: a_configuration_from_before_a_save_does_not_apply | covered | pass | 3 |
| A configuration that fails while a save runs | crates/mu-model/tests/layout_writes.rs: a_failed_configuration_while_a_save_runs_gives_no_notice | covered | pass | 3 |
| Another device took the change back | crates/mu-model/tests/layout_writes.rs: a_change_that_came_back_leaves_the_screen | covered | pass | 3 |
| The wait for a new try ends while a save runs | crates/mu-model/tests/layout_writes.rs: the_end_of_a_wait_while_a_save_runs_starts_no_call | covered | pass | 3 |
| No save runs | crates/mu-model/tests/layout_writes.rs: a_configuration_with_no_save_applies_at_once | covered | pass | 3 |
| The version stays across a restart | crates/mu-cli/tests/layout.rs: the_version_stays_across_a_restart | covered | pass | 3 |
| A changed file has another version | crates/mu-cli/tests/layout.rs: a_comment_gives_another_version | covered | pass | 3 |
| Each reply gives the same version | crates/mu-cli/tests/layout.rs: each_reply_gives_the_same_version | covered | pass | 3 |
| A built-in layout | crates/mu-cli/tests/layout.rs: a_built_in_layout_has_no_version | covered | pass | 3 |
| An edit gives the new version | crates/mu-cli/tests/layout.rs: an_edit_gives_the_new_version | covered | pass | 3 |
| Two saves in a row | crates/mu-server/tests/store.rs: a_save_with_the_last_version_lands | covered | pass | 3 |
| A save from an older version | crates/mu-server/tests/store.rs: a_save_from_an_older_version_is_refused | covered | pass | 3 |
| A save over a hand edit | crates/mu-server/tests/store.rs: a_save_over_a_hand_edit_is_refused | covered | pass | 3 |
| A new layout with a taken name | crates/mu-server/tests/store.rs: a_save_with_no_version_replaces_nothing | covered | pass | 3 |
| A taken name of a bad layout file | crates/mu-server/tests/store.rs: a_bad_file_has_a_version_too | covered | pass | 3 |
| A save of a layout that is gone | crates/mu-server/tests/store.rs: a_save_of_a_gone_layout_is_refused | covered | pass | 3 |
| A refused save leaves the device file | crates/mu-server/tests/store.rs: a_refused_version_leaves_the_device_file | covered | pass | 3 |
| Two saves at the same time | crates/mu-server/tests/store.rs: two_saves_at_the_same_time | covered | pass | 3 |
| A path that is no file | crates/mu-server/tests/store.rs: a_save_to_a_fifo_is_refused | covered | pass | 3 |
| An edit keeps a hand edit | crates/mu-cli/tests/layout.rs: an_edit_keeps_a_hand_edit | covered | pass | 3 |
| An edit of a file that became bad | crates/mu-cli/tests/layout.rs: an_edit_of_a_file_that_became_bad | covered | pass | 3 |
| An edit of a file that is gone | crates/mu-cli/tests/layout.rs: an_edit_of_a_file_that_is_gone | covered | pass | 3 |
| An edit of a new file | crates/mu-cli/tests/layout.rs: an_edit_of_a_new_file | covered | pass | 3 |
| The name is taken | crates/mu-cli/tests/layout.rs: an_edit_does_not_replace_another_layout | covered | pass | 3 |
| A replace on request | crates/mu-cli/tests/layout.rs: an_edit_replaces_a_layout_on_request | covered | pass | 3 |
| The flag with a free name | crates/mu-cli/tests/layout.rs: the_replace_flag_with_a_free_name | covered | pass | 3 |
| The flag with a player layout | crates/mu-cli/tests/layout.rs: the_replace_flag_with_a_player_layout | covered | pass | 3 |
| A save writes the file | crates/mu-cli/tests/layout.rs: a_save_writes_the_file | covered | pass | 3 |
| A save of a bad layout | crates/mu-cli/tests/layout.rs: a_save_of_a_bad_layout | covered | pass | 3 |
| A save with a built-in name | crates/mu-cli/tests/layout.rs: a_save_with_a_built_in_name | covered | pass | 3 |
| A save with a bad name | crates/mu-cli/tests/layout.rs: a_save_with_a_bad_name | covered | pass | 3 |
| A save with the name of two dots | crates/mu-cli/tests/layout.rs: a_save_with_the_name_of_two_dots | covered | pass | 3 |
| A save writes the tables | crates/mu-cli/tests/layout.rs: a_save_writes_the_tables | covered | pass | 3 |
| An edit of a built-in layout | crates/mu-cli/tests/layout.rs: an_edit_of_a_built_in_layout | covered | pass | 3 |
| A bad edit | crates/mu-cli/tests/layout.rs: a_bad_edit | covered | pass | 3 |
| A hand edit came first | crates/mu-cli/tests/client.rs: a_hand_edit_wins_over_a_change | covered | pass | 3 |
| The change again | crates/mu-cli/tests/client.rs: a_hand_edit_wins_over_a_change | covered | pass | 3 |
| The layout is gone | crates/mu-cli/tests/client.rs: a_gone_layout_is_not_written_again | covered | pass | 3 |
| A change of a built-in layout | crates/mu-cli/tests/client.rs: a_taken_name_is_replaced_by_the_same_change | covered | pass | 3 |
| A save under a taken name | crates/mu-cli/tests/client.rs: a_save_under_a_taken_name | covered | pass | 3 |
| A save under the name on the screen | crates/mu-model/tests/layout_writes.rs: a_save_under_the_name_on_the_screen_asks_nothing | covered | pass | 3 |
| The end of arrange mode | crates/mu-model/tests/layout_writes.rs: a_taken_name_ends_arrange_mode_with_a_warning | covered | pass | 3 |
| The same change again | crates/mu-cli/tests/client.rs: a_taken_name_is_replaced_by_the_same_change | covered | pass | 3 |
| The same name with another content | crates/mu-model/tests/layout_writes.rs: another_content_asks_again | covered | pass | 3 |
| A choice in between | crates/mu-model/tests/layout_writes.rs: a_choice_in_between_asks_again | covered | pass | 3 |
| The layout changed after the warning | crates/mu-cli/tests/client.rs: a_layout_that_changed_after_the_warning_stays | covered | pass | 3 |
| A refused choice with a save behind it | crates/mu-model/tests/layout_writes.rs: a_refused_choice_keeps_the_screen_and_the_saves | covered | pass | 3 |
| Two quick changes | crates/mu-model/tests/layout_writes.rs: two_quick_changes_go_one_after_the_other | covered | pass | 3 |
| Two quick changes of a built-in layout | crates/mu-model/tests/layout_writes.rs: two_quick_changes_of_a_built_in_layout | covered | pass | 3 |
| A choice after a change | crates/mu-model/tests/layout_writes.rs: a_choice_goes_after_a_change | covered | pass | 3 |
| A refusal with a save and a choice behind it | crates/mu-model/tests/layout_writes.rs: a_refusal_drops_the_saves_and_sends_the_choices | covered | pass | 3 |
| A change in another world | crates/mu-model/tests/layout_writes.rs: a_change_in_another_world_keeps_the_first_one | covered | pass | 3 |
| A command that changes nothing | crates/mu-tui/tests/app.rs: a_command_that_changes_nothing | covered | pass | 3 |
| A drag back to its start | crates/mu-tui/tests/app.rs: a_drag_back_to_its_start | covered | pass | 3 |
| A save from a built-in layout | crates/mu-cli/tests/client.rs: a_save_from_a_built_in_layout | covered | pass | 3 |
| A save to a player layout | crates/mu-cli/tests/client.rs: a_save_to_a_player_layout | covered | pass | 3 |
| A second client gets the change | crates/mu-cli/tests/client.rs: a_second_client_gets_the_change | covered | pass | 3 |
| The server refuses | crates/mu-cli/tests/client.rs: the_server_refuses | covered | pass | 3 |
| The last good layout comes back | crates/mu-tui/tests/update.rs: the_last_good_layout_comes_back | covered | pass | 3 |
| A change after a failed save | crates/mu-tui/tests/update.rs: a_change_after_a_failed_save_sets_the_choice_again | covered | pass | 3 |
| A refusal after a save that the server took | crates/mu-model/tests/layout_writes.rs: a_refusal_keeps_the_save_that_the_server_took | covered | pass | 3 |
| Use a built-in layout | crates/mu-cli/tests/client.rs: use_a_built_in_layout | covered | pass | 3 |
| Save under a name | crates/mu-cli/tests/client.rs: save_under_a_name | covered | pass | 3 |
| A save over a built-in name | crates/mu-cli/tests/client.rs: a_save_over_a_built_in_name | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo build --workspace --locked`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(version)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(new_version)'`
- exit 0: `cargo nextest run -p mu-client -p mu-cli --locked -E 'package(mu-client) + binary(workspace_boundary) + binary(layout)'`
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked`
- exit 0: `cargo nextest run -p mu-model --test changes --locked`
- exit 0: `cargo nextest run -p mu-server -p mu-cli --locked -E 'package(mu-server) + binary(layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `mise run lint:changes`
- exit 0: `mise run docs:check`
- exit 0: `mise run check && mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_gone_layout_is_not_written_again)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_hand_edit_wins_over_a_change)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_that_changed_after_the_warning_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_over_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_to_a_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_under_a_taken_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_client_gets_the_change)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_taken_name_is_replaced_by_the_same_change)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=save_under_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_server_refuses)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=use_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_edit)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_built_in_layout_has_no_version)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_comment_gives_another_version)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_of_a_bad_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_the_name_of_two_dots)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_writes_the_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_writes_the_tables)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_does_not_replace_another_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_gives_the_new_version)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_keeps_a_hand_edit)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_file_that_became_bad)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_file_that_is_gone)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_new_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_replaces_a_layout_on_request)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=each_reply_gives_the_same_version)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_replace_flag_with_a_free_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_replace_flag_with_a_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_version_stays_across_a_restart)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_change_in_another_world_keeps_the_first_one)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_change_that_came_back_leaves_the_screen)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_goes_after_a_change)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_in_between_asks_again)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_configuration_from_before_a_save_does_not_apply)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_configuration_waits_for_the_second_save)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_configuration_with_no_save_applies_at_once)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_failed_configuration_while_a_save_runs_gives_no_notice)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_refusal_drops_the_saves_and_sends_the_choices)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_refusal_keeps_the_save_that_the_server_took)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_refused_choice_keeps_the_screen_and_the_saves)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_save_under_the_name_on_the_screen_asks_nothing)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_taken_name_ends_arrange_mode_with_a_warning)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=another_content_asks_again)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=the_end_of_a_wait_while_a_save_runs_starts_no_call)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=two_quick_changes_go_one_after_the_other)'`
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=two_quick_changes_of_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_bad_file_has_a_version_too)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_version_leaves_the_device_file)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_from_an_older_version_is_refused)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_of_a_gone_layout_is_refused)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_over_a_hand_edit_is_refused)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_to_a_fifo_is_refused)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_with_no_version_replaces_nothing)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_with_the_last_version_lands)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=two_saves_at_the_same_time)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_that_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_back_to_its_start)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_change_after_a_failed_save_sets_the_choice_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_last_good_layout_comes_back)'`

## Dropped

None.

## Lens notes

- verify: Batch 1 graded only its named requirement. It read D9 and D10 and the parts of D3, D6, D7 and D8 that the hold of the configuration touches. The grades of the other requirements belong to the other batches.
- verify: The read checks of tasks 5.1, 5.2 and 5.3 hold: each of the four pages makes the statement that its check names, and no page names an issue.
- verify: After a save, a reply whose store hash the watch did not give yet is dropped, and the hash that follows starts a new call. This is the older rule of ConfigFollow::fetched, the test a_new_hash_after_a_save_asks_again pins it, and the server sends a hash after each change of the store, so the configuration still applies.
- verify: The tests of this requirement feed the core directly and wait for nothing, so none of them has a race.
- verify: This batch read the code of D1 to D5 and the tests of mu-server, mu-client and crates/mu-cli/tests/layout.rs. The code of D6 to D9 in mu-model, and the changed tests of mu-model and mu-tui, belong to the requirements of the other batches and were not read here.
- verify: ver-1 lowers no grade: no scenario of the delta specs rests on that test alone, and a_refused_save_writes_no_layout_file still proves the check of the device layer for a new file.
- verify: unlisted-edge: the user changes default, runs /layout use while that save still runs, and then the save is refused for a taken name. The choice was made before the warning, so it does not end the confirmation, and the same change again replaces the layout at the version of the warning. The spec speaks of a choice between the warning and the next save, so no requirement breaks.
- verify: The helper wait_warning of crates/mu-cli/tests/client.rs counts the row of the alert bar, which ends 10 seconds after a warning (ALERT_WARNING_MS). In a_hand_edit_wins_over_a_change the new configuration must also show within that time, so the real limit there is 10 seconds and not the 20 of BOUND. Only a very slow host reaches it.
- verify: This batch did not check the read checks of tasks.md or the requirements of config-store and client-model. The other batches grade them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A new layout with a taken name waits for a confirmation"],"IF a save makes a new layout, and a layout with that name exists on the server, THEN the server SHALL keep that layout and the choice of the device."] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.61 | D6 picks the base by the name on the screen when the save goes out. A change of a built-in layout has put the new name on the screen by then, so the save takes a known version of that name and replaces the taken layout with no question. Example: the device laptop shows the layout laptop, the user runs /layout use default and then /pane hide tabs. D6 never removes the known version of laptop. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A change of a built-in layout"],"the screen shows the tabs, and a warning that contains `a layout named laptop exists`"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The table of D7 picks the warning of a conflict by the name on the screen, but at the result the screen already has the new name, or another world has the focus. A refused change of default then matches the first row and says that laptop changed on the server. D8 starts only after the second row, so no confirmation is possible. No decision keeps the fact that the save made a new name. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The core sends one write at a time"],"The base of a save is chosen when the save goes out, and not when the user makes the change"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | D6 picks the base by the name on the screen when the save goes out, and no test moves the focus to a world with another layout while a save waits. Two quick changes of `mine` in alpha/aria, then a focus move to beta/bryn with the layout `chat`: at the send `mine` is not the name on the screen, so the rule gives no version, and the client's own second change is refused as a taken name. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The core sends one write at a time"],"A save under the name of the layout on the screen takes the known version of that name."] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | scope? deviates-design 0.68 | No test saves under a taken name whose version the client already knows. `save_as` puts the new name on the screen before the save goes out, so the rule of D6 finds the known version of `evening` from an entry of another world or from an earlier configuration. The save then replaces `evening` with no confirmation. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The core sends one write at a time"],"A layout that the core refuses as bad sets none, so a version and its content stay together."] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | D6 states that a configuration with a layout that the core refuses as bad sets no known version, and no task tests it. After such a reply for `mine`, the screen keeps the old content. If the core took the new version, the next save would replace the newer file from the old content, and the server would accept it. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The core sends one write at a time"],"and the answer to a save sets it"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | No test makes a change between a refusal and the next configuration. The refusal carries the version of the file that exists, and D6 says that the answer to a save sets the known version. If the core takes the version of the conflict, the change again replaces the hand edit with the old content, and each planned test still passes, because the running-client test waits for the new rows first. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/config-store/spec.md","Scenario: Each reply gives the same version"],"the layout of the screen, the layout of the entry and the row `mine` of the list have the same version"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The scenarios of the version are about the replies of `GetClientConfig`, `ListLayouts` and `EditLayout`, and tasks 1.2 and 1.3 test only `crates/mu-server/tests/store.rs`. That file reads `ClientConfig` and `Store`, and not the messages. The service fills the messages with `..Default::default()`, so a version that `named_layout` or the reply of an edit leaves out compiles and passes. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: The layout changed after the warning"],"the same change a third time replaces it"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The last step of the scenario, that the same change a third time replaces the layout, has no planned assertion. Task 4.1 names an extra repeat only for its first test, and the two tests of this scenario are named for the refusal alone. A core that keeps the first version instead of the newer one asks for good and passes them. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: No configuration applies while a write is out"],"It applies the next one also with the revision of the last one, and until then each store hash starts a call."] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.72 | After a save that another device took back, the store hash is the applied one again. If the one call after the hold then fails, ConfigFollow::failed asks for no new try, so the old change stays on the screen until some later store hash. Neither a scenario nor Not covered names this. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: The core sends one write at a time"],"so a version and its content stay together"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The base of a save is always the version of the content that the change started from. Findings 1 to 4 are four inputs of this one rule over an unbounded order of inputs, and I3 and I4 check only the order and the hold. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: The server compares directly before the write"],"none for a missing file, the bytes for a regular file, and the errors of today for a link to nothing and for a link to something else"] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.63 | A layout file that exists and that the server cannot read, such as one with mode 000, is in no scenario and not in `Not covered`. D3 lists a missing file, a regular file and two kinds of link. If the failed read gives none, a save with no version replaces the file, against I1. The rename needs no right to read the file. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: No configuration applies while a write is out"],"After a save that the server took, the core owes the screen one configuration."] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.78 | The one call for the configuration after a save can fail while the newest store hash is the applied one, as after another device took the change back. `ConfigFollow::failed` then asks for no wait, so the core never asks again and the screen keeps a layout that the server does not hold. No scenario and no line of `Not covered` names it. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-server/src/store.rs",1549] | resolved | resolved in round 3 from fixed 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.65 | A save of a new layout can write the layout file and then fail on the device file. The same change again then finds the layout `laptop` that the client itself wrote, and the warning asks to replace a layout that the user never made. `mu layout` ends with `--replace` in the same case. No artifact names it. |
| R-14 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-server/tests/store.rs",779] | fixed | 25ac47822f602dbfe45e1b06af34a9c54576e303 | 3 |  | severity? should-fix 0.73 | The test `a_refused_save_keeps_the_old_layout_file` now passes `None` as the base while `mine.toml` exists. If the check of the device layer goes away or moves behind the write, the version compare in `put_layout` refuses the save with `Exists`. The file then stays and the bare `expect_err` still passes, so the test no longer proves that a bad device layer keeps an existing layout file. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261217-154206.598.yaml | 4184618cff660476ba7c065b9caf1ad568522df0 | sha256:226188c950dc45c9e7c22830261bc91c74f253715cf6635d3dca247462e18ab4 |
| .changes/unreleased/Fixed-20261217-154206.572.yaml | 5c40f555bfdcbd583e357cd87c139e99f64d656f | sha256:416c4d087c6ba8afe472b5fd6f047eb88ab8ee8ea574bbaf386d3191891ce372 |
| Cargo.lock | b78691873b597b4a2043c031e17f51bbefa571e4 | sha256:3b0be1884b5abecb070ec0ecf15ae1d68afdfffd1eb9ec24651bec275c9dc346 |
| architecture/views.c4 | 85e97a923765a616139902b3fd332718adbf101b | sha256:129f96a28f3867bd67b624fba5bd4267cfeb9c248b49bcaf2d7c3d0a65fb59ca |
| crates/mu-cli/src/layout_verb.rs | c1d3e1e5ffddee7157f115033ebb19dd3e398254 | sha256:f8b615f18f5ec0cda81139d20b2219b2b345cbfb54483c3dd622aa6e1217733c |
| crates/mu-cli/tests/client.rs | bbc7d2ea6a810e2e14d71e2eef3b94436da34791 | sha256:dd8decd63e61de29d329947368dd8f03110373ca1dd9cfd49b303d2286731f32 |
| crates/mu-cli/tests/client_library.rs | 0c61f6a6bc69887b9e666dc03100743c88bb9058 | sha256:0791e20ddcdea2177a1727caabd99672038bd8b1a3b285b03d83f50934d32a5d |
| crates/mu-cli/tests/layout.rs | c727826abca9855963b9c136db8594da274ceb4a | sha256:4e1923ecdabc3bd25b569f84e5f211cfb4c32530c055a35d6f679c96d4e6eaf9 |
| crates/mu-cli/tests/workspace_boundary.rs | 6d7220ab268ce4032653d99b2341b82743e9707f | sha256:e2b7bbdf5fe77427bddb7e71515b78ddc3719e589afe29e2e7d5c729f6dee46c |
| crates/mu-client/Cargo.toml | 5bba01a1ce096ea88b84a9a59fa5c365feff7fa1 | sha256:f070337022758b416311b32bfe6ebd4f7a32c9ec3b5321648e917a66050a85ed |
| crates/mu-client/src/client.rs | 634ee4b17a5b1bd134235e14541fad8e3c10dbb4 | sha256:d408bbb27779d5337a0ecbfbb1d6e76d288af4018a735a1c22bc937b35a1a691 |
| crates/mu-client/src/config.rs | 4c542e5a7b2b5fdfd2002adae6dc59a325778346 | sha256:f9aad3be95cd54bb8d928c31546dad9ce1da1eea893d84fa2e9aee3f6c69e36a |
| crates/mu-client/src/error.rs | f8f4d8e6be7716a0a30ca36896a42d7a86b3485e | sha256:1fa9ddb53131a9f065a66cb7b8a1a2d9515b8e0eb93e23f4351965de4f473cdb |
| crates/mu-client/src/lib.rs | 30416704e8025fc3f029f2f72997232110a548b0 | sha256:68af4b914f7a01070014313968ad6129e7fc68596df1d609f176f170f1b8a219 |
| crates/mu-model/src/calls.rs | 34a722c26d4f4b029fcc3c0f7d9f3cdfe934870b | sha256:1ffbaaa71a349c37f40ae2b7fe0d77520704762e5dfd30c0a0451c0b4b1bcf4d |
| crates/mu-model/src/configure.rs | 6043bb4ef830a000244d24607287951aa4d6f204 | sha256:5f769ab32eb4633b325aee6fa34970613f5e577235027be83d13779686049c92 |
| crates/mu-model/src/input.rs | f214218abf72d377e2fc56a8a9fb63e49c1dcfb9 | sha256:3cc6d0383657977641d11fbe92796feac73a19daee4bfa1c7a4567da86c32d31 |
| crates/mu-model/src/layouts.rs | f356852ad577125ffdfa64cbe5a20024f32cd2a0 | sha256:d47832c11b88c111a92b44d5084110ff2151f6003be4f500c0670d0c3b51cea5 |
| crates/mu-model/src/lib.rs | 9557173a3bab8cac2ac4f9a009660542b7130e1a | sha256:50e4e6a3bd83c277309ca8153a04df641aafb8de05e30d4f2048746ae1a6ccd1 |
| crates/mu-model/src/server.rs | 47ef916cecae5980ad8c16d613bbf754b813c423 | sha256:61a30aca68604125eab1093710faa0b4a78cf9b3d02fefb9c51ac5fd29ba2081 |
| crates/mu-model/src/state.rs | 47588c1a42c373841e962dd1b29227a2c2881b8e | sha256:c2ecac64fa30dec0bc55e864a9e2b529d3565a3abc241d2abae3c252cd3c4cde |
| crates/mu-model/src/state/layout_set.rs | aa925970a6ec5fbde80c5c6daee3906456d25691 | sha256:588869ea5808bef27189f1ec03f4c8a773f8dbf9f18f185aa040215cffff990d |
| crates/mu-model/src/state/layout_writes.rs | d05d88abbdb872e94c4089382f29d9650d1fb01d | sha256:3a7e544a2dda9713d330ca8d9ac1f3139be1055df0c865f189556ceb7096dd46 |
| crates/mu-model/tests/changes.rs | cb53830ba8c2b55889455e693c70902af2e227d3 | sha256:d419c8312251bc4bff5fbcb7546c679c61ab59b95db0d2d1fd5a5950c92b145c |
| crates/mu-model/tests/layout_edit.rs | 3c38510dd70f53865ede41824945024be197bf69 | sha256:75957bc1bb76d645a8ecd6e07e9b2686b007c1a95a9d6310d69c9b81fb5a08fd |
| crates/mu-model/tests/layout_writes.rs | 16bed2e6078124e585bb9e8053589380a2582ef0 | sha256:d5b907f112ed1e3a0a609b17c338cd97bb6d026e787e2e1caf6b864b19d22419 |
| crates/mu-model/tests/support/mod.rs | 617f5f4d6a4193c114393e4e4bc36c250fcb8329 | sha256:16032ab565b2082e440743f3d33274fd2c65e26deac15dd57271fe325759ed5c |
| crates/mu-model/tests/support/store.rs | 545dccbb98f97a555761de9142fee5dac0a57e74 | sha256:d348bd4b7a59ac24aa0ce8b0ef8037560cb06b7922a098906b06301832393aca |
| crates/mu-proto/proto/mu/v1/portal.proto | 72deb00246544d973dc30af2fe820331b221ef1e | sha256:96e1375838d92eb99cd66cee15d3fa5e2c23c376b043c7521388be5ed4578cf3 |
| crates/mu-server/src/lib.rs | 4cc598fe4fdcb92c7a132748bf0ace4cbebb1392 | sha256:ba9fe0de058fa8cf42fdf05a445160a422b7bffeb9b94027e35c47ea0d498284 |
| crates/mu-server/src/service.rs | 32f537c269325d5d0bc24c5550a9227f85b0c68c | sha256:85e43b14ad63afe953e67b103b7c71654d87c8d5f8be63412f82c869732989c5 |
| crates/mu-server/src/store.rs | bce7223a55241d1d545e4615c7ab9084e3de623e | sha256:bd40afae3696016e6dcf01fcb3d41c450b8e540e2687e293b9748263b8b7a318 |
| crates/mu-server/src/store/worlds.rs | 725341cb02ef9586892dd83c471f3ec844344727 | sha256:1186da8bb85a7b41c9bca2067464205cf5771fd7541e6f25428b3fcf4c48f4b0 |
| crates/mu-server/src/write.rs | 094c2d78898dd3df5a228a1d8b99b9435d11fa6a | sha256:78a9e75376fa9eaeeecd3fa343df370b01629815b2ec393813dbebc96d46830d |
| crates/mu-server/tests/store.rs | a2273d0a8ba0a789104cf74fc04fcd9e0ce3e231 | sha256:928cbdad7d6d01954bf8c65b089f2e1a5392032ca3593afc1c2d8d10ec613ba5 |
| crates/mu-tui/tests/arrange.rs | 3eb9acd213b53410302ee4de358489d66931d2bc | sha256:62688f9da5bbc16facd95f9642fad7ac997c68ef3321449b09a9df971d88e93c |
| crates/mu-tui/tests/support/client.rs | 0ed922b4761ce2204b32ab901aa7b4d61e58f898 | sha256:65ff4b7600c4e09e2abcbb3913c7723cdddabc83c912c9ef306211ab4e99f4f9 |
| crates/mu-tui/tests/support/mod.rs | 679134fa12c14e52f520423e7f7a289857320b25 | sha256:213d7b819cbf3e189b074a535b64d973e1d8d93ad808b9ae7b192dfb832bdc20 |
| crates/mu-tui/tests/update.rs | 2860635bca552bc59177fe4c5f353ecd7607c13c | sha256:3764b6b4f8797e4d389fcbaf39d49641c9239ab39f11ec81b56a15d1abff1b2b |
| docs/src/content/docs/architecture/server-and-clients.mdx | b30a5abc5dbdd469f0e9f22e6a8928c98e8a83a4 | sha256:55e321e092b7f198f17223e3762e5c0b948ebba38e881035c5c93b11a79154a8 |
| docs/src/content/docs/decisions/client-layers.md | 8f1b9a36b3f0abc1a17467f95fe748a12157b768 | sha256:04fad37b68acb83d9505ef435a18198b0809eef0e2528f6f128405e0c267ba68 |
| docs/src/content/docs/decisions/configuration-ownership.md | f00f2e6503b3200b7212bcb3e0e372b6acc8e785 | sha256:8d1f6d84f1ea49e6584949f6e43ef432ba8aeb911190732f87c4d48e19635116 |
| docs/src/content/docs/guides/layouts.md | 208e9c479e8e734159a5b5986109a332c1e663dd | sha256:708799afe68c5bbcba23fdeeef8c21f795e06f241cda50b4632ceaa25e9f11d4 |
| openspec/changes/layout-versions/.openspec.yaml | 3ab7c0e11b97a06350604dab77e926e832d61b22 |  |
| openspec/changes/layout-versions/clarify.md | ffc711161176e903441d0f433a7a5ae916e6e4d7 |  |
| openspec/changes/layout-versions/design.md | 3a8ff3e66bef2ee4bd4b1ade2d9f189b3945b174 |  |
| openspec/changes/layout-versions/proposal.md | 6e782356aa342d8957e75b39459e0bdce3f9bb38 |  |
| openspec/changes/layout-versions/specs/client-model/spec.md | 37bd8a06077cc755cf6b9298af882e1099b28bb3 |  |
| openspec/changes/layout-versions/specs/config-store/spec.md | ae495926ec40fd1d3f172269f6bd04439cafbe2e |  |
| openspec/changes/layout-versions/specs/layout-editing/spec.md | d3d64dc983d233f426b47752835a7818f4307a88 |  |
| openspec/changes/layout-versions/tasks.md | sha256:47ff9047ea0317783f9be97e83b4a5f8a2c162391ff463f0072af16c69736fa8 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-17)

Verdict approve at head 67ad0f548f3d0541f97a5ade1aea1b6f788e5572.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
