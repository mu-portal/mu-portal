---
verdict: approve
phase: implementation
reviewed_at: 2027-01-01T22:30:54+00:00
head: 053e8c2c173894d4d7bdf1eb813dafe990eac810
round: 5
next_id: 27
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Escalation

Round 5 is retry 2 of 2, and these still fail:

- R-20: the requirement 'unset removes one field and keeps the rest' is PARTIAL: The sentence says: "Each comment line, each table header and each other field SHALL stay." Input with the wrong result: the settings hold `statusline.left = [`, the comment line `# first`, `"world",` and `]`, and the user runs `mu device unset laptop statusline.left`. The line `# first` goes with the list. `Not covered` of design.md excludes this only for `set`. So the question is whether the text or the code is wrong: one more word in `Not covered` is enough if the loss is wanted. Both scenarios hold and have tests, and the earlier faults in inline tables are gone. See ver-1.
- R-26: `unset` removes each comment line that stands inside a list on several lines. For `statusline.left = [`, `# first`, `"world",`, `]`, `mu device unset laptop statusline.left` cuts all lines from the key to the closing bracket, so the line `# first` goes with no message. The requirement and I3 say that each comment line stays. `Not covered` excludes a comment inside a list only for `set`, and for `unset` only a comment at the end of a removed line.

For each one, decide whether the spec, the code or the test is wrong. Change the delta spec, which starts a new pass, or fix the code or the test and run a pass with --full --reason.

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-20 | verify | blocker | in-change | the requirement 'unset removes one field and keeps the rest' is PARTIAL: The sentence says: "Each comment line, each table header and each other field SHALL stay." Input with the wrong result: the settings hold `statusline.left = [`, the comment line `# first`, `"world",` and `]`, and the user runs `mu device unset laptop statusline.left`. The line `# first` goes with the list. `Not covered` of design.md excludes this only for `set`. So the question is whether the text or the code is wrong: one more word in `Not covered` is enough if the loss is wanted. Both scenarios hold and have tests, and the earlier faults in inline tables are gone. See ver-1. | review > requirement — "unset removes one field and keeps the rest" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-26 | verify | blocker | in-change | `unset` removes each comment line that stands inside a list on several lines. For `statusline.left = [`, `# first`, `"world",`, `]`, `mu device unset laptop statusline.left` cuts all lines from the key to the closing bracket, so the line `# first` goes with no message. The requirement and I3 say that each comment line stays. `Not covered` excludes a comment inside a list only for `set`, and for `unset` only a comment at the end of a removed line. | crates/mu-server/src/write.rs:531 — "Some(replaced(text, start..end, ""))" | If the loss is wanted, as it is for `set`, add `unset` to that line of `Not covered` in design.md. Else keep the comment lines of the removed list in its place in edit_field and in without_inline, and add a case to a_removal_leaves_the_lines_around_the_entry. |  | severity? should-fix 0.79 | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-20 | blocker | accepted | Sean accepted it: a comment inside a list belongs to the old value and goes with it, as for set. The archive pull request corrects the requirement and the part Not covered of the design. |  |
| R-26 | blocker | accepted | Sean accepted it: a comment inside a list belongs to the old value and goes with it, as for set. The archive pull request corrects the requirement and the part Not covered of the design. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 61854436bcda66a7709383fb750cd256a572ac6c | d494c5e62698cbf5cf96a839a4307b4f4faf4b319477cff362e3e5a329ce6d1e | 705dc7a0cb00 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | df3b276e27775811e08d40f0810e9851a4134f9e | 26c499436649b6fbf5f88e09bd0ef295f23d0d9af891a3c13324e0659aaa3b99 | 67e671b68be7 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 77273b6e0166bb4a55a8c976a7f02fdc521ee16e | f7a2052df1ad18c01e8d2af8e88a1b07b0bc1fb3037fbd3e257a8f4aac01cfcf | 67e671b68be7 | changes-requested | 4 | 0 | 0 | 16 |  |
| 4 | implementation | retry | 233323a7c88627907e357fb3a7c221329a15587c | f7a2052df1ad18c01e8d2af8e88a1b07b0bc1fb3037fbd3e257a8f4aac01cfcf | 67e671b68be7 | changes-requested | 2 | 0 | 2 | 2 |  |
| 5 | implementation | retry | 053e8c2c173894d4d7bdf1eb813dafe990eac810 | 91fb482d54ec09b4e0abbb304f1ab94f59e12b392faaf7a78e7f8d94919a37d2 | 67e671b68be7 | changes-requested | 1 | 0 | 1 | 3 | escalated: the operator picks spec, code or test |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The calls about the devices and the surfaces need the scope owner | MET | crates/mu-server/src/access/policy.cedar:31 — "Action::"mu.v1.DeviceService","; crates/mu-server/src/access/policy.cedar:37 — "Action::"mu.v1.SurfaceService/SetSurfaceField","; crates/mu-server/src/access.rs:244 — "Answer::Refused => ConnectError::permission_denied(self.reason(caller, &action)),"; crates/mu-server/src/access/tests.rs:159 — "assert_eq!(served, named);"; crates/mu-server/src/access/tests.rs:202 — "assert!(answer.is_ok(), "{path}");"; crates/mu-server/src/access/tests.rs:216 — "(ErrorCode::PermissionDenied, Some(expected.as_str()))," |  | 3 |
| The server sends each key in effect | MET | crates/mu-config/src/layer.rs:710 — "keys: Some(KeyTables::defaults().to_keys()),"; crates/mu-server/src/store.rs:924 — "let shadowed_keys = drop_clashes(&mut keys, &places, &mut sources);"; crates/mu-cli/tests/config_store.rs:460 — "table_of(&text, "keys").contains(&panes)"; crates/mu-cli/tests/config_store.rs:473 — "assert_eq!(lines, ["\\"alt+right\\" = \\"none\\" # clients/global.toml"]);"; crates/mu-server/tests/store.rs:251 — "assert_eq!(binding(&config, "ctrl+g"), None);" |  | 3 |
| An arrange keymap with no key to leave the mode is refused | MET | crates/mu-config/src/layer.rs:996 — "KeyContext::Arrange if !LEAVES.iter().any(is_bound) => Some(format!("; crates/mu-server/src/store.rs:925 — "keep_ways_out(&mut keys, &mut sources, &mut notices);"; crates/mu-model/src/configure.rs:65 — "self.notice(Level::Warning, text);"; crates/mu-cli/tests/client.rs:6779 — "wait_notice(&client, LEAVE_ENTRIES).await;"; crates/mu-cli/tests/config_store.rs:513 — "output.status.success() && table_of(&text, "keys.arrange").contains(&line)," |  | 3 |
| A confirm keymap with no answer is refused | MET | crates/mu-config/src/layer.rs:1000 — "KeyContext::Confirm if !ANSWERS.iter().all(is_bound) => Some(format!("; crates/mu-server/src/store.rs:641 — "*keys.of_mut(context) = defaults;"; crates/mu-model/src/configure.rs:65 — "self.notice(Level::Warning, text);"; crates/mu-server/tests/store.rs:270 — "assert_eq!(keys, ["enter", "esc", "space"]);"; crates/mu-config/tests/keys.rs:465 — "assert_eq!(why_no_way_out(confirm, &[("space", "none")]), None);"; crates/mu-cli/tests/config_store.rs:585 — "output.status.success() && table_of(&text, "keys.confirm").contains(&line)," |  | 3 |
| The settings verbs take a name and the path of a field | MET | crates/mu-config/src/field.rs:58 — "if let Some(plain) = FIELD_PATHS.iter().find(\|each\| **each == path) {"; crates/mu-cli/src/field_verb.rs:69 — "self.path.field()?;"; crates/mu-cli/tests/settings_fields.rs:84 — "assert_eq!(table(&server).await, expected);"; crates/mu-cli/tests/settings_fields.rs:105 — "assert_eq!(settings(&server, "device", "laptop").await, None);" |  | 3 |
| get prints the value in effect | MET | crates/mu-cli/src/field_verb.rs:162 — "field_in(&reply, &field).ok_or_else(\|\| format!("{path}: no value is in effect"))?;"; crates/mu-config/src/layer.rs:710 — "keys: Some(KeyTables::defaults().to_keys()),"; crates/mu-cli/tests/settings_fields.rs:153 — "assert_eq!(text, "world-next\\n");"; crates/mu-cli/tests/settings_fields.rs:176 — "assert_eq!(stdout(&output), "default\\n");" |  | 3 |
| get says that a field has no value | MET | crates/mu-cli/src/field_verb.rs:162 — "field_in(&reply, &field).ok_or_else(\|\| format!("{path}: no value is in effect"))?;"; crates/mu-cli/tests/settings_fields.rs:196 — "refused(&server, "get", &["keys.ctrl+alt+y"], "keys.ctrl+alt+y").await;"; crates/mu-cli/tests/settings_fields.rs:203 — "refused(&server, "get", &["world-layouts.alpha/aria"], "gone").await;" |  | 3 |
| get prints the source with --json | MET | crates/mu-cli/src/field_verb.rs:164 — "return json_text(&json!({ "field": path, "value": value, "source": source }));"; crates/mu-cli/tests/settings_fields.rs:216 — "assert_eq!(object, expected);" |  | 3 |
| get takes the OS and the kind of the client | MET | crates/mu-cli/src/config_verb.rs:71 — "let os = self.os.as_deref().map_or(Ok(Os::current()), Os::parse);"; crates/mu-cli/src/config_verb.rs:56 — "#[arg(long, default_value = "tui")]"; crates/mu-cli/tests/settings_fields.rs:229 — "assert_eq!(got, value, "{os}");" |  | 3 |
| set writes one field and keeps the rest | MET | crates/mu-server/src/write.rs:515 — "Some(replaced(text, place, &new.to_string()))"; crates/mu-server/src/store.rs:2267 — "let (reloaded, _) = self.reload_locked(WorldNotices::Keep).await;"; crates/mu-cli/tests/settings_fields.rs:242 — "Some("# my laptop\\necho = \\"hide\\" # loud enough\\ngame-blink = true\\n")"; crates/mu-cli/tests/settings_fields.rs:266 — "client.wait_no_echo().await;" |  | 3 |
| A value is a text with no quotes | MET | crates/mu-config/src/field.rs:140 — "pub fn value(&self, text: &str) -> Result<Value, FieldError> {"; crates/mu-cli/tests/settings_fields.rs:289 — "shown.lines().any(\|each\| each.starts_with(&start))," |  | 3 |
| The settings verbs find a key by its meaning | MET | crates/mu-config/src/field.rs:128 — "Self::Key(_, sequence) => KeySequence::parse(key).is_ok_and(\|each\| each == *sequence),"; crates/mu-server/src/write.rs:285 — "let found = entries.iter().find(\|(key, _)\| field.has_key(key));"; crates/mu-cli/tests/settings_fields.rs:309 — "Some("[keys]\\n\\"alt+period\\" = \\"world-prev\\"\\n")"; crates/mu-cli/tests/settings_fields.rs:312 — "assert_eq!(got, "world-prev\\n");" |  | 3 |
| The settings verbs write only good settings | MET | crates/mu-server/src/store.rs:2140 — "refuse_bad(&old)?;"; crates/mu-server/src/store.rs:2145 — "refuse_bad(new)?;"; crates/mu-server/src/store.rs:2230 — "None => layout_now(root, part, name).map(\|_\| ()),"; crates/mu-server/src/store/device.rs:448 — "need_layout(root, part, name)?;"; crates/mu-server/tests/store.rs:3437 — "assert_eq!(text(), bad);"; crates/mu-server/tests/store.rs:3470 — "assert!(!dir.path().join(LAPTOP_FILE).exists());"; crates/mu-cli/tests/settings_fields.rs:321 — "assert_eq!(table(&server).await, json!({ "echo": "hide" }));"; crates/mu-cli/tests/settings_fields.rs:330 — "assert_eq!(settings(&server, "device", "laptop").await, None);"; crates/mu-cli/tests/settings_fields.rs:338 — "assert_eq!(table(&server).await, json!({ "echo": "loud" }));" |  | 5 |
| set names each surface that keeps its own value | MET | crates/mu-server/src/store/device.rs:455 — "of.surfaces_that(root, \|text\| write::has_field(text, &field).unwrap_or(false))?;"; crates/mu-cli/src/field_verb.rs:126 — "text.push_str(&kept_lines(&kept_by, path));"; crates/mu-cli/tests/settings_fields.rs:348 — "assert_eq!(said, "laptop: saved\\nchat keeps its own echo\\n");" |  | 3 |
| unset removes one field and keeps the rest | PARTIAL | crates/mu-server/src/write.rs:531 — "Some(replaced(text, start..end, ""))"; crates/mu-server/src/write.rs:657 — ".filter(\|(at, _)\| !entry.contains(at) && Some(*at) != comma)"; crates/mu-server/src/write.rs:823 — "assert_eq!(comments(&left), comments(&text), "{text}{left}");"; crates/mu-cli/tests/settings_fields.rs:367 — "Some("# quiet\\ngame-blink = true\\n")"; crates/mu-cli/tests/settings_fields.rs:378 — "Some("# my keys\\n[keys]\\n# next world\\n")" | The sentence says: "Each comment line, each table header and each other field SHALL stay." Input with the wrong result: the settings hold `statusline.left = [`, the comment line `# first`, `"world",` and `]`, and the user runs `mu device unset laptop statusline.left`. The line `# first` goes with the list. `Not covered` of design.md excludes this only for `set`. So the question is whether the text or the code is wrong: one more word in `Not covered` is enough if the loss is wanted. Both scenarios hold and have tests, and the earlier faults in inline tables are gone. See ver-1. | 5 |
| A change of nothing is no error | MET | crates/mu-server/src/store/device.rs:456 — "if let Some(text) = &edited.new {"; crates/mu-server/src/write.rs:511 — "if found.item.as_value().is_some_and(\|old\| is_same(old, new)) {"; crates/mu-cli/tests/settings_fields.rs:386 — "assert_eq!(set, "laptop: not changed\\n");"; crates/mu-server/tests/store.rs:3504 — "assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), old);" |  | 3 |
| Two changes at the same time both stay | MET | crates/mu-server/src/store/device.rs:453 — "let edited = with_field(root, part, &of, &field, value.as_ref())?;"; crates/mu-server/src/store.rs:2259 — "let _one = self.reload.lock().await;"; crates/mu-server/src/store.rs:2139 — "let bytes = write::read_whole(&root.join(path), path).map_err(WriteError::Failed)?;"; crates/mu-server/tests/store.rs:3483 — "assert_eq!(lines, ["echo = \\"hide\\"", "game-blink = true"]);"; crates/mu-cli/tests/settings_fields.rs:408 — "assert_eq!(table(&server).await, expected);" |  | 3 |
| The settings verbs need the scope owner | MET | crates/mu-server/src/access/policy.cedar:31 — "Action::"mu.v1.DeviceService","; crates/mu-server/src/access/policy.cedar:37 — "Action::"mu.v1.SurfaceService/SetSurfaceField","; crates/mu-cli/src/device_verb.rs:248 — "let devices = Box::pin(answered(server, client.list_devices())).await?;"; crates/mu-cli/src/surface_verb.rs:237 — "let listed = Box::pin(answered(server, client.list_surfaces())).await?;"; crates/mu-server/src/access/tests.rs:216 — "(ErrorCode::PermissionDenied, Some(expected.as_str())),"; crates/mu-cli/tests/settings_fields.rs:418 — "fails_naming(&laptop.mu(args).await, &["scope owner"]);"; crates/mu-cli/tests/settings_fields.rs:430 — "assert_eq!(stdout(&output), "desk: saved\\n");"; crates/mu-cli/tests/settings_fields.rs:432 — "assert_eq!(got, "hide\\n");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A paired device with the scope owner | [{"file":"crates/mu-server/src/access/tests.rs","test":"access::tests::an_owner_device_makes_each_call_about_the_devices"},{"file":"crates/mu-server/src/access/tests.rs","test":"access::tests::each_call_is_in_one_table"}] | covered | pass | 3 |
| A device with a lower scope | [{"file":"crates/mu-server/src/access/tests.rs","test":"access::tests::a_lower_scope_makes_no_call_about_the_devices"}] | covered | pass | 3 |
| The default keys show | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_default_keys_show"}] | covered | pass | 3 |
| A layer binds a default key | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layer_binds_a_default_key"}] | covered | pass | 3 |
| A default key that clashes | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_default_key_that_clashes_is_left_out"},{"file":"crates/mu-server/tests/store.rs","test":"each_default_key_is_in_the_reply"}] | covered | pass | 3 |
| No key leaves the mode | [{"file":"crates/mu-cli/tests/client.rs","test":"no_key_leaves_the_mode"}] | covered | pass | 3 |
| One key is enough | [{"file":"crates/mu-cli/tests/client.rs","test":"one_key_is_enough"}] | covered | pass | 3 |
| A wheel step is enough | [{"file":"crates/mu-cli/tests/client.rs","test":"a_wheel_step_is_enough"}] | covered | pass | 3 |
| The layer stays good | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_layer_stays_good"}] | covered | pass | 3 |
| A new configuration with a good keymap | [{"file":"crates/mu-cli/tests/client.rs","test":"a_new_configuration_with_a_good_keymap"}] | covered | pass | 3 |
| No key cancels | [{"file":"crates/mu-config/tests/keys.rs","test":"a_confirm_table_needs_a_key_for_each_answer"},{"file":"crates/mu-server/tests/store.rs","test":"a_table_with_no_way_out_gives_its_default_keys"},{"file":"crates/mu-tui/tests/question.rs","test":"another_key_does_nothing"},{"file":"crates/mu-tui/tests/question.rs","test":"esc_stays"},{"file":"crates/mu-cli/tests/client.rs","test":"no_key_leaves_the_mode"}] | covered | pass | 3 |
| No key confirms | [{"file":"crates/mu-config/tests/keys.rs","test":"a_confirm_table_needs_a_key_for_each_answer"},{"file":"crates/mu-server/tests/store.rs","test":"a_table_with_no_way_out_gives_its_default_keys"},{"file":"crates/mu-tui/tests/question.rs","test":"enter_and_space_leave"}] | covered | pass | 3 |
| One key for each answer is enough | [{"file":"crates/mu-config/tests/keys.rs","test":"a_confirm_table_needs_a_key_for_each_answer"},{"file":"crates/mu-tui/tests/question.rs","test":"space_bound_to_none_does_nothing"}] | covered | pass | 3 |
| The layer stays good | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layer_with_no_key_that_cancels_stays_good"}] | covered | pass | 3 |
| A field of each table | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_writes_a_field_of_each_table"}] | covered | pass | 3 |
| A surface of another device | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_writes_the_settings_of_a_surface_of_another_device"}] | covered | pass | 3 |
| An unknown field | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"an_unknown_field_is_refused"}] | covered | pass | 3 |
| A table is no field | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"a_table_is_no_field"}] | covered | pass | 3 |
| An unknown name | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"an_unknown_device_is_named"}] | covered | pass | 3 |
| A value of another layer | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_prints_a_value_of_another_layer"}] | covered | pass | 3 |
| The value of the device and the value of the surface | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_prints_the_value_of_the_device_and_of_the_surface"}] | covered | pass | 3 |
| A default and a list | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_prints_a_default_and_a_list"}] | covered | pass | 3 |
| A default key | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_prints_a_default_key"}] | covered | pass | 3 |
| A layout that does not exist | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_prints_the_layout_in_use"}] | covered | pass | 3 |
| Bad settings | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_names_a_layer_that_is_not_used"}] | covered | pass | 3 |
| A key with no binding | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_of_a_key_with_no_binding_fails"}] | covered | pass | 3 |
| A world entry with a layout that does not exist | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_of_an_unused_world_entry_fails"}] | covered | pass | 3 |
| The source of a value | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_prints_the_source_as_json"}] | covered | pass | 3 |
| Another OS | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"get_takes_the_os"}] | covered | pass | 3 |
| Comments | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_keeps_the_comments"}] | covered | pass | 3 |
| A client that runs | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_changes_a_client_that_runs"}] | covered | pass | 3 |
| Each kind of value | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_takes_each_kind_of_value"}] | covered | pass | 3 |
| The other spelling | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_finds_a_key_with_another_spelling"}] | covered | pass | 3 |
| A surface with its own value | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_names_a_surface_with_its_own_value"}] | covered | pass | 3 |
| The same change two times | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"a_change_of_nothing_is_no_error"},{"file":"crates/mu-server/tests/store.rs","test":"a_change_of_nothing_writes_nothing"}] | covered | pass | 3 |
| No settings | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"unset_with_no_settings_makes_none"},{"file":"crates/mu-server/tests/store.rs","test":"a_change_of_nothing_writes_nothing"}] | covered | pass | 3 |
| Two fields from two programs | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"two_programs_set_two_fields"},{"file":"crates/mu-server/tests/store.rs","test":"two_fields_at_the_same_time_both_stay"}] | covered | pass | 3 |
| A device with the scope play | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"a_device_with_the_scope_play_is_refused"},{"file":"crates/mu-server/src/access/tests.rs","test":"a_lower_scope_makes_no_call_about_the_devices"}] | covered | pass | 3 |
| A device with the scope owner | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"a_device_with_the_scope_owner_sets_a_field"},{"file":"crates/mu-server/src/access/tests.rs","test":"an_owner_device_makes_each_call_about_the_devices"}] | covered | pass | 3 |
| A bad value | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_refuses_a_bad_value"},{"file":"crates/mu-server/tests/store.rs","test":"a_refused_field_writes_nothing"}] | covered | pass | 5 |
| An unknown layout | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_refuses_an_unknown_layout"},{"file":"crates/mu-server/tests/store.rs","test":"a_field_names_a_layout_that_exists_now"}] | covered | pass | 5 |
| Settings that are already bad | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"set_and_unset_leave_bad_settings"},{"file":"crates/mu-server/tests/store.rs","test":"a_field_change_checks_the_settings_as_they_are_now"}] | covered | pass | 5 |
| The shared value applies again | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"unset_gives_the_shared_value_back"}] | covered | pass | 5 |
| The last field of a table | [{"file":"crates/mu-cli/tests/settings_fields.rs","test":"unset_keeps_the_header_of_a_table"}] | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run --locked -p mu-config --lib -E 'test(/field::/)'` (round 5)
- exit 0: `cargo nextest run --locked -p mu-server -p mu-cli -E 'test(/write::/) | binary(layout) | binary(store)'` (round 5)
- exit 0: `cargo nextest run --locked -p mu-server --test store` (round 5)
- exit 0: `cargo nextest run --locked -p mu-server -E 'test(/access::/) | binary(devices)'` (round 5)
- exit 0: `cargo nextest run --locked -p mu-config -p mu-tui -p mu-server` (round 5)
- exit 0: `cargo nextest run --locked -p mu-config -p mu-tui -p mu-server -p mu-cli -E 'binary(keys) | binary(question) | binary(arrange) | binary(store) | binary(config_store) | binary(client)'` (round 5)
- exit 0: `cargo nextest run --locked -p mu-cli --test settings_fields` (round 5)
- exit 0: `cargo nextest run --locked -p mu-cli --test settings_fields --test cli` (round 5)
- exit 0: `cargo run --locked -q -p mu-cli -- device --help` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:change-note` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=access::tests::an_owner_device_makes_each_call_about_the_devices)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=access::tests::each_call_is_in_one_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=access::tests::a_lower_scope_makes_no_call_about_the_devices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_keys_show)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layer_binds_a_default_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_default_key_that_clashes_is_left_out)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=each_default_key_is_in_the_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_key_leaves_the_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_key_is_enough)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_wheel_step_is_enough)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_layer_stays_good)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_configuration_with_a_good_keymap)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_confirm_table_needs_a_key_for_each_answer)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_table_with_no_way_out_gives_its_default_keys)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=another_key_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=esc_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=enter_and_space_leave)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=space_bound_to_none_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layer_with_no_key_that_cancels_stays_good)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_writes_a_field_of_each_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_writes_the_settings_of_a_surface_of_another_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=an_unknown_field_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=a_table_is_no_field)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=an_unknown_device_is_named)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_prints_a_value_of_another_layer)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_prints_the_value_of_the_device_and_of_the_surface)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_prints_a_default_and_a_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_prints_a_default_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_prints_the_layout_in_use)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_names_a_layer_that_is_not_used)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_of_a_key_with_no_binding_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_of_an_unused_world_entry_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_prints_the_source_as_json)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=get_takes_the_os)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_keeps_the_comments)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_changes_a_client_that_runs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_takes_each_kind_of_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_finds_a_key_with_another_spelling)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_refuses_a_bad_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_refuses_an_unknown_layout)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_and_unset_leave_bad_settings)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=set_names_a_surface_with_its_own_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=unset_gives_the_shared_value_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=unset_keeps_the_header_of_a_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=a_change_of_nothing_is_no_error)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_change_of_nothing_writes_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=unset_with_no_settings_makes_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=two_programs_set_two_fields)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=two_fields_at_the_same_time_both_stay)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=a_device_with_the_scope_play_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test settings_fields --locked -E 'test(=a_device_with_the_scope_owner_sets_a_field)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_field_writes_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_field_change_checks_the_settings_as_they_are_now)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_field_names_a_layout_that_exists_now)'` (round 5)

## Dropped

None.

## Lens notes

- verify: R-19 and its cause are gone: with_field checks the text that it read in the queue of the writes, and a_field_change_checks_the_settings_as_they_are_now asserts both directions.
- verify: R-22 is gone: need_layout reads the layout file as it is now, for set_field and for use_layout. a_field_names_a_layout_that_exists_now deletes the file with no reload and asserts the refusal.
- verify: R-21 and the input of R-20 are gone: without_inline cuts only the entry and one comma out of the text. The tests in write.rs cover plain and dotted keys, three places of the comma, LF and CRLF.
- verify: The requirement of R-20 stays below MET for another input, which ver-1 names. Both of its scenarios hold and have tests.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/settings-fields/spec.md","Requirement: get prints the value in effect"],"It SHALL be the value of the last layer that sets the field, or else the default."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | severity? should-fix 0.66 | pap-1: No decision makes get print a default key. GetClientConfig carries only the bindings that a layer sets, and the client adds the default keys itself. So with no layer binding, `mu device get laptop keys.alt+right` exits with status 1, although the client runs world-next on that key.; ped-1: For a layer value that the server does not apply, get breaks its own requirement. With layout = "gone" in the settings, the reply holds the layout default with the source default. A world-layouts entry of a missing layout, and a key that clashes with a key of a later layer, are not in the reply. So get prints another value than the last layer sets, or says that no layer sets one. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: One editor of the text keeps the comments"],"A removed entry leaves the comment lines above it, as `remove_line` does, and the header of its table."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | pap-2: `remove_line` does not keep the comment lines in place for the first plain field of a file. It puts them in the suffix of the root table, and toml_edit writes that suffix after every table. So unset of a first field `echo` moves the comment above it to the end of the file, below the last table.; ped-2: D4 keeps the comment above a removed entry as remove_line does, but that function does not work for a field at the top level. With no plain value before the entry, it puts the comment into the suffix of the table. For the root table, toml_edit prints that suffix after the last table of the file. So unset of a first field moves its comment to the end of the file, and joins it with a comment that already stands there. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: One editor of the text keeps the comments"],"In an inline table, no comment can stand above an entry."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | pap-3: D4 says that no comment can stand above an entry of an inline table. The pinned toml_edit follows TOML 1.1 and reads line ends and comments there. An editor built on D4 drops such a comment when unset removes the entry below it.; ped-3: D4 says that no comment can stand above an entry of an inline table. The pinned toml_edit reads TOML 1.1, where an inline table can have line ends and comments. The comment is in the decor of the key, so the removal of the entry drops it, and I3 does not hold. |
| R-4 | 1 | 3 | should-fix | deviates-design | next-change | ["artifact",["proposal.md","Modified Capabilities"],"None."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | scope? in-change 0.91; severity? blocker 0.68 | The proposal says that no capability changes, but a requirement of the spec api-access lists each call of DeviceService and SurfaceService that needs the scope owner. The two new calls are in no row of that table, so after the archive the spec does not match the server or the call table of the access tests. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: An edit keeps each comment of the file."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | I3 says that an edit keeps each comment, but nothing keeps the comment at the end of a line that unset removes, such as echo = "hide" # quiet. D4 and the requirement keep only the comment lines, and Not covered does not list this loss. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The server"],"Verify with `cargo nextest run --locked -p mu-server -p mu-cli -E 'test(/write::/) \| binary(layout)'`."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | The command of task 2.1 does not run the tests that hold the contract of edit_field. The property test a_device_write_keeps_each_other_line is in the test binary store of mu-server. It asserts that a removal also removes a table that it empties, which D4 reverses. The command selects only write:: and the binary layout, so task 2.1 passes with that test red, and the task does not name the test. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/settings-fields/spec.md","Requirement: A change of nothing is no error"],"or do not hold the field of `unset`, THEN the verb SHALL write nothing, print `<name>: not changed` and exit with status 0."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | No scenario and no task tests unset for a device or a surface with no settings file. The requirement says that the verb writes nothing. The one scenario for it starts with a file, and its second unset meets an empty file that exists. An implementation that writes an empty file passes each planned test. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: No write leaves settings of a device or of a surface that is gone."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | I4 covers a device and a surface that is gone, and its one test covers only a revoked device. No task tests set_field for a removed surface whose device still exists, which has its own id, path and error. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`set_field` follows `save_settings` in `crates/mu-server/src/store/device.rs`, and takes `surfaces_that` from the same file."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | severity? suggestion 0.76 | set_field plans its own read, refuse-bad-layer, edit and check-layer sequence, which with_choice already does for UseLayout and layout edits. The Reuse row names save_settings, which edits nothing, and does not name with_choice. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The verbs"],"already read the plain fields, and the new code adds the three kinds of tables."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | D5 has get add its own reads of world-layouts, theme and bindings, but render already reads all three, so the KeyContext-to-reply-list map and the source paths get a second copy. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The verbs"],"`<name>: saved`, `<name>: not changed` and the lines `<surface> keeps its own <field>` go to stdout."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | field_verb.rs writes the lines `<name>: saved` and `<name>: not changed` again; edit_settings in editor.rs already holds both, and the design names no shared function. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The verbs"],"and the lines `<surface> keeps its own <field>` go to stdout."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | The line `<surface> keeps its own <field>` repeats kept_lines of mu layout use, with its control-character filter, and the design does not name kept_lines. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Context"],"`UseLayout` is its only user."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | severity? should-fix 0.69 | UseLayout is not the only user of edit_field. SaveLayout and EditLayout reach it through with_choice, and a property test in crates/mu-server/tests/store.rs calls it and asserts that an emptied table goes. The verify command of task 2.1 does not run that test file. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: Access and telemetry"],"They need no new metric, because the metrics of the calls count them by their name."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | D6 says that the metrics of the calls count the new calls by their name. The server has no such metric: its calls give a span with the method, and the one metric with a method is the client count of calls with no answer. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/settings-fields/spec.md","Requirement: get prints the value in effect"],"`get` SHALL print it in the form that `set` takes."] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | get prints a value in the form that set takes, so Field::text and Field::value are a round trip over each good value. I2 tests it only for the default of each path of FIELD_PATHS, and leaves out theme colors, a leader of digits and each label. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","2. The server"],"a file with CRLF line ends and a file with no last line end"] | resolved | resolved in round 3 from fixed 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | A change of one field in a file with CRLF line ends gives each line an LF line end, because toml_edit drops each CR when it writes. Task 2.1 plans a test of such a file and does not say which result is right. |
| R-17 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/store.rs",2134] | resolved | resolved in round 4 from fixed d2b2085427f0f028b70919fa5ccb2b876cfd5210 | 3 |  |  | The check of the settings before the change reads the state of the last reload, and not the text that the change edits. If a person changed the file by hand to `echo = "loud"` and ran no reload, `mu device set laptop echo hide` finds no bad layer, edits the bad text, and writes it with the answer saved. The requirement says that settings that are bad before the change are refused. The reverse also fails: after a hand repair with no reload, a good `set` is refused with the old notice. |
| R-18 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/write.rs",635] | resolved | resolved in round 4 from fixed d2b2085427f0f028b70919fa5ccb2b876cfd5210 | 3 |  | severity? should-fix 0.65 | `unset` loses a comment line for a dotted key in an inline table on several lines. For `keys = {`, `f1 = "none",`, `# two`, `modal.f2 = "none",`, `}`, the removal of keys.modal.f2 puts `# two` into the trailing text of the dotted table `modal`. toml_edit writes the values of a dotted inline table and never its trailing text, so the comment goes. If modal.f2 is the only entry and has a comma behind it, the table prints as `{,}`, which is no TOML, and the verb fails. |
| R-19 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The settings verbs write only good settings"] | resolved | resolved in round 5 from fixed 18c05b34ab1b0c9fc7feb1f5973bef0aa34879ed | 4 |  |  | the requirement 'The settings verbs write only good settings' is PARTIAL: The sentence says: "IF the value is bad for the field, the settings are a bad client layer before or after the change, [...] THEN the server SHALL write nothing." Input with the wrong result: the server runs with good settings, a person changes the file by hand to `echo = "loud"` and runs no reload, and then runs `mu device set laptop echo hide`. The check before the change looks at the state of the last reload, so the server writes the file and prints saved. The three scenarios hold and have tests, because their server read the bad file before the verb. See ver-1. |
| R-20 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"unset removes one field and keeps the rest"] | accepted | ticket: none; reason: Sean accepted it: a comment inside a list belongs to the old value and goes with it, as for set. The archive pull request corrects the requirement and the part Not covered of the design. | 4 | operator override |  | the requirement 'unset removes one field and keeps the rest' is PARTIAL: The sentence says: "Each comment line, each table header and each other field SHALL stay." Input with the wrong result: an inline table `keys` on several lines that holds `f1 = "none",`, the comment line `# two` and `modal.f2 = "none",`. `mu device unset laptop keys.modal.f2` also removes the line `# two`. Both scenarios hold and have tests. The fault is only for a dotted key in an inline table. See ver-2. |
| R-21 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/write.rs",652] | resolved | resolved in round 5 from fixed 18c05b34ab1b0c9fc7feb1f5973bef0aa34879ed | 4 |  | severity? should-fix 0.77 | `unset` loses a comment line below the last entry of an inline table that has no comma behind that entry. For `keys = {`, `f1 = "none",`, `f2 = "none"`, `# end`, `}`, toml_edit holds `# end` in the suffix of the value of f2. without_inline keeps only the prefix of the removed key and drops the value with its suffix, so the removal of keys.f2 also removes the line `# end`. A comment line between an entry and a comma on a later line goes in the same way. |
| R-22 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/store/device.rs",449] | resolved | resolved in round 5 from fixed 18c05b34ab1b0c9fc7feb1f5973bef0aa34879ed | 4 |  | severity? should-fix 0.62 | The check that a layout exists reads the layouts of the last reload, and not the files as they are now. If a person deletes `clients/layouts/mine.toml` and runs no reload, `mu device set laptop layout mine` finds the old layout, writes `layout = "mine"` and prints saved. The same holds for a value of [world-layouts]. The requirement says that the server writes nothing for a layout that does not exist. The fix of R-17 corrected this fault only for the settings file. |
| R-26 | 5 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/write.rs",531] | accepted | ticket: none; reason: Sean accepted it: a comment inside a list belongs to the old value and goes with it, as for set. The archive pull request corrects the requirement and the part Not covered of the design. |  | operator override | severity? should-fix 0.79 | `unset` removes each comment line that stands inside a list on several lines. For `statusline.left = [`, `# first`, `"world",`, `]`, `mu device unset laptop statusline.left` cuts all lines from the key to the closing bracket, so the line `# first` goes with no message. The requirement and I3 say that each comment line stays. `Not covered` excludes a comment inside a list only for `set`, and for `unset` only a comment at the end of a removed line. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20270101-162517.553.yaml | 59eb47222597b2489cb48934235d756d7425d088 | sha256:7b27b472ea3e0074522bf00adf571c9eb3a6a87952daf60db81c8aa9b48f1e88 |
| .changes/unreleased/Changed-20270101-162517.563.yaml | 8cc24bc66096463634fdae4a5bc7653bca1999e0 | sha256:4853343b5f3466e2a784ae14bf9bc6901b79cbf71615cc5371aecf7cd224a264 |
| Cargo.lock | 515802acfb9b67c57150dba885228f65e36e3c50 | sha256:b5c173921ab84d3a887812cf23335406a60498bf694f0950cea7eb196b367d0c |
| crates/mu-cli/src/config_verb.rs | 4b8d1f463d5f7d6b76e3ed58beb0f67156d292c2 | sha256:0b371d06943a9ed83a70c9f2a0692e1eb70f3ffeba5423f9257799395d9fe85c |
| crates/mu-cli/src/device_verb.rs | 5c7fca85eed26e583674da8986fc3a304515313e | sha256:dbba9eeab3e05cda8fb3347e43c509cc4c3e6e4220d4df51a1c50aaa0f4dc8f2 |
| crates/mu-cli/src/editor.rs | 44d459544ccbcc3d9875199acf01cab392b174d5 | sha256:54707ac6d42ba098ba69759e408b285b484d0d0dec02256c401f8264a5777035 |
| crates/mu-cli/src/field_verb.rs | b06180f9f192af33274cc77caa37439f3c123b92 | sha256:53b4cf82adc36e7ccce34aa56b84b2c5e756caea1bc83dbeb18e73f40b75a6a5 |
| crates/mu-cli/src/layout_verb.rs | 00be2da611ab6caf4b646249c3717d53af83fd87 | sha256:04a3bf376846a892db8b33ce2a73ef9105d3177f004ad76bf9aabe036038bc4d |
| crates/mu-cli/src/lib.rs | 60588e7e31c79218ceb40566bc228a51e9c2ce5f | sha256:ce0b5f630edc85dda32c8c8351bba547bb447edc422b3d9acf9b5674b7904fa8 |
| crates/mu-cli/src/surface_verb.rs | eea42bd56ab73e1cceb2506fa5d6f9a273f9dd5e | sha256:975c2599edafd3796a9aebc16f3f235c39b8b1d6ce3bb50b62687619535e0a4f |
| crates/mu-cli/tests/config_store.rs | 59bfe0898cfbba43c9f49efb6db8b388283c7259 | sha256:61224539a37af52de79ea551e45d95090a854fea78fd69b596e2eaa1e945f5d2 |
| crates/mu-cli/tests/settings_fields.rs | 035887c6a26350266cdb2b9dc738a8b096b0b317 | sha256:19d3717f51d998c7902c05104e6c60d80e3014323e13995d4b899d29bf0442c3 |
| crates/mu-cli/tests/workspace_boundary.rs | 9b492fd814c86f161f19c396cb0e70b26dc0a8bc | sha256:46c614be76f71bf0116a541205e017dc2a3eb22d34c3b2d5915d24790a63dbc9 |
| crates/mu-client/src/client.rs | c205daeda1bc28a2ddd97dc0e63ee084b20dd8b3 | sha256:b299419a7c156f839c8897e71532aad7d69509c40f94fc4f07a8329f0af638fd |
| crates/mu-client/src/surface.rs | 61fa81f99ba3b8f1d86ca5ccfd91890ad8231fb6 | sha256:bc45fd78a33ad1b9b408e152e55f7318ef671386a6b31b629871f183708aa9b4 |
| crates/mu-config/src/entries.rs | c6e83c3cbda8ba4cca218a897272398843f1604c | sha256:6ab26cca81eb9c46d19e2b3b9077c2b1290de4c51c3f1c112034bceea8fb372b |
| crates/mu-config/src/field.rs | a458fdf190b1d629721e150526f1b315821b28ce | sha256:bd3a3be1520fce04d7654bc038c8736058f1595f6f6eb8b80359856f2d8fd23f |
| crates/mu-config/src/layer.rs | 3e9ce77fc654ddd7cdf31d284e1492b51a0fb442 | sha256:c25b0d554d3876b8ee849ffae87da95501945af2d08f3f7fc8f56935e44992ad |
| crates/mu-config/src/lib.rs | f93846ab2b64b6c6858d33c7c687c5d9ab2e2ab5 | sha256:c1ee23e348488cb85613abe150b916f02de62d622e2bd0e633cdd24232a0d0cf |
| crates/mu-config/tests/keys.rs | af8828966a2751c38b0927a18bfc19957e8e208f | sha256:7162e99f470f5c99ec3bfaa2c05447af995474987d90edff8025b64ac30b0368 |
| crates/mu-config/tests/layer.rs | 3ff68baf361113e6c201a83bf7fdcade60e55785 | sha256:d639d2126a8f0bd937abfad1c85f064ec7282d479ac5c9dc321d6594f006b097 |
| crates/mu-proto/proto/mu/v1/portal.proto | 3092b07c88d8b7af5125fb0dd727086332a4f92b | sha256:7eaf1619c170bdee4e164619f966c1c566b3013139c313412f3fd0af79696d68 |
| crates/mu-proto/src/lib.rs | 2911336a440436235aadf580f6859d4ed62028eb | sha256:e7762b440b41da3b0086e744e801818fff79a4d73909072354ab78d86a349813 |
| crates/mu-server/Cargo.toml | 9981a5ffd87bce9a8cf8fe51cd6036b8258457c7 | sha256:b0b2f33f514fbe756328a0f66365cfd6a4f3d48d160dbbb08d673bacabde34c9 |
| crates/mu-server/src/access/policy.cedar | df771fda0cb0499ddae60a749e49b2eebb22c22b | sha256:c342eba15e79813c54fdf2814f4ba4d780a97dbe5b2f8d0273188fb5765a7c56 |
| crates/mu-server/src/access/schema.cedarschema | d4a1ef47f6c03ebba8bc0eef8157b9bbd4c8e939 | sha256:3619eb487289cd8b433db50ea99aa48fbdae9e6150e65fb514e0f45abc0c5b12 |
| crates/mu-server/src/access/tests.rs | d4c8dde8f9e91cf3e989b833b214be61f2e62c05 | sha256:b97b859fdc0b2b595bfb7321d55876c5bd592cd007d1a60f17dff3b64ccdc058 |
| crates/mu-server/src/devices/api.rs | 21c3e03bbe0c9f7b180c9e11224ed55b4a7c10e7 | sha256:9b1a6958ed759be2624d4f88c7155bb7f74f34ab0ec580a86a03ad4ca9e64a98 |
| crates/mu-server/src/devices/surface_api.rs | 5e6343e4ede766b779e089ec865032063e65f7f7 | sha256:860ec8f000557f4433606256c39fdd5db5211041ca9b4491948b71c84d914258 |
| crates/mu-server/src/store.rs | 08d07654d868ada4e66815a6bb01775771d453e5 | sha256:128d035ec3f0d3869346a312e327d5f2f9644849a6e5b305dd0be5c47411510e |
| crates/mu-server/src/store/device.rs | aefed477bb61f952491aa8086087a8e4e4410a0c | sha256:cfe4230122aa1f0dbed064ce2396727dbdb16aaa4b05eda66abb6757508d640f |
| crates/mu-server/src/write.rs | c2da53f1b6faff26a05b9f2ac38859b513124571 | sha256:630635ed2de509f6d166bf6288efcd4e46bc2232887bcaf2c2ae99b2cd410d21 |
| crates/mu-server/tests/devices.rs | add537f239059a1d539f4eb278e3aa9bfe697485 | sha256:11e7ea86e81d5d369285102611577559467f27c465139d6878395420880a2824 |
| crates/mu-server/tests/store.rs | 75124527f65cd662ab5034275f5f53bb677581c3 | sha256:191585357f1ab8966cd4deeaf6d83efe66bf6e02f87344ea6cc84cd13adfe91d |
| crates/mu-tui/src/config.rs | c1a178c87ddc706084d9a64f069750cd2771cb05 | sha256:459205e004f51f24f2342a1d1e4225b0d66c1dfaa5aa0275aba59b6ac1c32ac3 |
| crates/mu-tui/src/question.rs | 6d0d544b101bf0e6ee7ab94c08386f4c54e23180 | sha256:2e9ea23704157cb2020fb3dad810e1cf81ea681af6030019f0bff448b90051a8 |
| crates/mu-tui/tests/keymap.rs | 80637544c25e7e4d66466fda78fdf6a2cb9b7436 | sha256:fa373d7a55bca6092c8f221853eddd3d2db2615ced1de55f52dee714fe1f17a2 |
| crates/mu-tui/tests/question.rs | 5035b62823fd8ffa2a1898312d2c06e4adb72ea2 | sha256:ec21605b242718f35e85cb2673307e3999e1cf9fe2d47a257bce26bd641779c0 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 1a68bc1fc336f02ed8f4ba1f11b1e770847fadce | sha256:921def27714bb426ead1b5f230d658c0cbac4d07e0c170ebedf450b91d41beb5 |
| docs/src/content/docs/decisions/api-access.md | 29ad922b70c438b714625ee058de73d718e1ca0a | sha256:7f1ae3f90b1ad96220efe0fafc64826bf81fbfdbbbe1f70b6e4108fe83f6f38d |
| docs/src/content/docs/decisions/command-names.md | e886ae02fa6d866840c03a29fa064e5f49f98640 | sha256:4263db87ac66ea6bccd7717e2d40ba57b6bd08817c47e6ca96d502d9267eb830 |
| docs/src/content/docs/decisions/configuration-ownership.md | f8f996790f789848c0fa1ab3671f6f71e6e7ba7b | sha256:af853ba6aba6c47ea52cf9050c9a9bb8ef99c9fef7d466c6a90835b09be9e987 |
| docs/src/content/docs/glossary.md | 66c8f74827a15332b96df7bdc650171b0c378d74 | sha256:f84a11dd9a5aec216055b3bba88fe3d4346ef8b78842be5af0ab036f7a62a52f |
| docs/src/content/docs/guides/client.md | 425312810740980bc7f2f5c348e92015d6e3a324 | sha256:2f10b78a821f44613c666249fdc9a1bc6604ae1eaac572fc37bca50231b388ab |
| docs/src/content/docs/guides/devices.md | 8c4d1de7a82c4b9d5aa2b49940c690ca1d7cd3db | sha256:9e5dec77eb68453b7bbf994ba7cb59e8c4e01fcd9dcae9182d994018e8f35e4c |
| docs/src/content/docs/guides/layouts.md | 413b565f4417aa952b982d30f4728a100c2b470d | sha256:e690e8f89b5685396ec3658a8248f456f5ddc6f2c4a8e25e7b538c1dbe293738 |
| openspec/changes/device-fields/.openspec.yaml | ec8edf51f6074b3fb19150b45b5b71374fc9b54a |  |
| openspec/changes/device-fields/clarify.md | 5966c7f634196c4b32536e60a69e41d0905a2c74 |  |
| openspec/changes/device-fields/design.md | 0f315503f5c9fdfb96475adce2ed07a590d1708c |  |
| openspec/changes/device-fields/explore.md | 542d173c3d4c1a53870f205e12a4fbc866d2809f |  |
| openspec/changes/device-fields/proposal.md | 8f90c7c05ba83e1c6f108f40ef37c946dc1c0223 |  |
| openspec/changes/device-fields/specs/api-access/spec.md | f570c2e52a9630e9408007f353b1480b6e0cc48d |  |
| openspec/changes/device-fields/specs/client-config/spec.md | ae3b5c1675c2593a07eaef2f935048d1407ac90e |  |
| openspec/changes/device-fields/specs/settings-fields/spec.md | fac44411218000760143e5b4e0fa578bc37a3eb3 |  |
| openspec/changes/device-fields/tasks.md | sha256:c7a9913543cc4c85f467097523f5555ee977e16df3d229f2929e928d474994ee |  |
| openspec/review.json | absent |  |

## Plan review (2027-01-01)

Verdict approve at head df3b276e27775811e08d40f0810e9851a4134f9e.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
