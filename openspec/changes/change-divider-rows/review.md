---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-26T19:00:10+00:00
head: a9a05fcd4d4e7da6e72647647ab7452f3228e47e
round: 4
next_id: 18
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
| R-14 | verify | blocker | in-change | the requirement 'A line names a reconnect above it' is PARTIAL: Each scenario holds and has a test. The code breaks this sentence on one input: 'The reconnect SHALL hold the time of the last connect, whether that day is not the day of the line, and the time away.' Input: connect at 17:00, a line at 20:00, the clock of the server goes back one hour, a line at 19:29, a crash with no event, connect at 19:35. The time away is 6 minutes, and the code gives 2 h 35 min, because the silence from 17:00 to 20:00 still counts. ver-1 has the fix. | review > requirement — "A line names a reconnect above it" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-16 | verify | blocker | in-change | After the clock of the server goes back, an old silence counts as the time away. `lost` tests only that the silence ended at most 20 seconds before the connect, and a silence that ended after the connect gives a negative number, which passes. `heard` also keeps the silence when the time goes back. Input: connect at 17:00, a line at 20:00, the clock goes back one hour, a line at 19:29, a crash with no event, connect at 19:35. The world was away for 6 minutes, and the reconnect says 2 h 35 min. With the connect at 19:30, a loss of 1 minute gives a reconnect of 2 h 30 min. | crates/mu-model/src/state/dividers.rs:83 — ".filter(\|silence\| at - silence.to <= LOGIN_MAX_MS)" | In `heard`, drop the silence when `at` is before `last`. In `lost`, use the silence only if `at - silence.to` is from 0 to LOGIN_MAX_MS. Add a test in crates/mu-model/tests/dividers.rs with the events of the claim that expects 6 minutes, and one with a connect at 19:00 directly after the line of 20:00 that expects no reconnect. |  |  | wrong-behaviour |
| R-17 | verify | blocker | in-change | I3 names `crates/mu-tui/src/time_divider.rs` as the place that keeps a time divider in one row and inside the text area for any width. That file gives a text wider than the area when no words fit. The limit is in `draw_text` of `crates/mu-tui/src/pane.rs`, which stops at the width, and `rows_of` there gives the one row. The behavior holds and its test passes, but the design names the wrong file. | design.md > Invariants — "I3: A time divider takes one row and draws no cell outside the text area, for any width. Enforced: `crates/mu-tui/src/ti" | In the Invariants of design.md, write `crates/mu-tui/src/pane.rs` as the `Enforced:` path of I3. The code and the test need no change. |  | severity? should-fix 0.70 | wrong-behaviour |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 70c47ac1214001dae3dba0bbc7c5f3b55ff9a34a | 229093c88031090f3d92b6417d342c7b83cba90be20ad29421bbfeb599f0afe6 | 2e29ef67a59a | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | a8ee9485a7d9e1b56f27099ca796bdbc5050da4c | 0c4b09f09ed59cfd3813dfbbefe9af38f58cdbdd8d8a144f4a3fd25ede34de4e | 6d2303f2bdc6 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 81925640d3887b22ad20c4f484e0d9dfba0290df | cfd26d2228a80325377814b2bc4589c86114a4c3dd7816e7d86ec53f3bcb249f | 6d2303f2bdc6 | changes-requested | 3 | 0 | 2 | 9 |  |
| 4 | implementation | pass | a9a05fcd4d4e7da6e72647647ab7452f3228e47e | f4d13754fed4f3d796cd045a05f186f8108cced35eda50872304c876e1bf091c | 069eb98bcfaf | changes-requested | 2 | 0 | 1 | 4 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table time-dividers turns each kind of time divider off | MET | crates/mu-config/src/layer.rs:385 — "date: self.date.unwrap_or(default.date),"; crates/mu-server/src/store.rs:895 — "time_dividers: merged.time_dividers.unwrap_or_default().kinds(),"; crates/mu-tui/src/time_divider.rs:35 — ".filter(\|_\| kinds.date)"; crates/mu-tui/src/time_divider.rs:39 — ".filter(\|_\| kinds.reconnect)"; crates/mu-tui/src/config.rs:100 — "self.draw_panes();"; crates/mu-cli/tests/config_store.rs:1189 — ""time-dividers.date = true # default","; crates/mu-cli/tests/config_store.rs:1206 — ""time-dividers.reconnect = false # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1221 — "bad_time_dividers("date = \\"no\\"", "date").await;"; crates/mu-cli/tests/config_store.rs:1226 — "bad_time_dividers("colour = \\"red\\"", "colour").await;"; crates/mu-tui/tests/app.rs:10430 — "assert_eq!(shown, [&both[..], &reconnect[..], &both[..]]);"; crates/mu-tui/tests/app.rs:10445 — "(time_dividers(&mut app), lines(&mut app))," |  | 4 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:113 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:143 — "pub time_dividers: Option<TimeDividersTable>,"; crates/mu-core/src/world/parse.rs:56 — "ConfigError::field(place, path, "is not a valid field or value")"; crates/mu-cli/tests/config_store.rs:1072 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1078 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1232 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1248 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1592 — ""layout = \\"bare\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1605 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1611 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1706 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 4 |
| A line names a new date above it | MET | crates/mu-model/src/state/dividers.rs:192 — ".filter(\|last\| *last != date)"; crates/mu-model/src/state/dividers.rs:159 — "date: self.zone.to_datetime(time).date(),"; crates/mu-cli/src/client.rs:179 — "zone: zone.clone(),"; crates/mu-model/tests/dividers.rs:147 — "assert_eq!(in_main(&rig), [new_day("new", next)]);"; crates/mu-model/tests/dividers.rs:165 — "assert_eq!(in_main(&rig), [new_day("three", next)]);"; crates/mu-model/tests/dividers.rs:179 — "assert_eq!(found.collect::<Vec<_>>(), [Some(day)]);" |  | 4 |
| A line names a reconnect above it | PARTIAL | crates/mu-model/src/state/dividers.rs:83 — ".filter(\|silence\| at - silence.to <= LOGIN_MAX_MS)"; crates/mu-model/src/state/dividers.rs:203 — ".filter(\|away_ms\| *away_ms >= AWAY_MIN_MS)"; crates/mu-model/tests/dividers.rs:313 — "assert_eq!(in_main(&rig), [want]);"; crates/mu-model/tests/dividers.rs:368 — "assert_eq!(in_pages(&rig), [want]);" | Each scenario holds and has a test. The code breaks this sentence on one input: 'The reconnect SHALL hold the time of the last connect, whether that day is not the day of the line, and the time away.' Input: connect at 17:00, a line at 20:00, the clock of the server goes back one hour, a line at 19:29, a crash with no event, connect at 19:35. The time away is 6 minutes, and the code gives 2 h 35 min, because the silence from 17:00 to 20:00 still counts. ver-1 has the fix. | 4 |
| Each pane finds its own boundaries | MET | crates/mu-model/src/state/lines.rs:418 — "let divider = stamp.and_then(\|stamp\| pane.boundaries.take(stamp));"; crates/mu-model/src/state/lines.rs:469 — "pane.boundaries = Boundaries::default();"; crates/mu-model/src/server.rs:89 — "self.links.clear();"; crates/mu-model/tests/dividers.rs:420 — "assert_eq!(in_pages(&rig), [new_day("page", second)]);"; crates/mu-model/tests/dividers.rs:445 — "assert_eq!(found, want);"; crates/mu-model/tests/dividers.rs:490 — "assert_eq!(in_main(&rig), first);" |  | 4 |
| A boundary is a part of its line | MET | crates/mu-model/src/state/lines.rs:260 — "divider: self.dividers.get(&number).copied(),"; crates/mu-model/src/configure.rs:201 — "kinds.map_or(self.configuration.dividers, \|kinds\| TimeDividers {"; crates/mu-model/tests/dividers.rs:521 — "assert_eq!(found, [(0, None), (1, Some(divider)), (2, None)]);"; crates/mu-model/tests/dividers.rs:541 — "assert_eq!(found, [new_day("new", next)]);"; crates/mu-model/tests/dividers.rs:572 — "assert_eq!(found, [TimeDividers::default(), DATE_OFF, DATE_OFF]);"; crates/mu-model/tests/dividers.rs:636 — "prop_assert_eq!(read, told);" |  | 4 |
| The time divider has a style | MET | crates/mu-config/src/theme.rs:199 — "Self::TimeDivider => "time-divider","; crates/mu-config/src/theme.rs:580 — "(Part::TimeDivider, style("#7f848e", false, false)),"; crates/mu-config/src/theme.rs:242 — "Self::NoticeInfo \| Self::NoticeWarning \| Self::NoticeError \| Self::System"; crates/mu-tui/src/pane.rs:880 — "let style = state.window.look().part(Part::TimeDivider);"; crates/mu-tui/src/pane.rs:885 — "draw_text(&text, \|_\| style, at, width, profile, buf);"; crates/mu-cli/tests/config_store.rs:1890 — "let line = "theme.time-divider.fg = \\"#7f848e\\" # default";"; crates/mu-cli/tests/config_store.rs:1898 — ""theme.time-divider.leader","; crates/mu-tui/tests/app.rs:10525 — "assert_eq!((bar, looks(1)), ("▎", green));"; crates/mu-tui/tests/app.rs:10527 — "assert!(plain(0) && plain(2));" |  | 4 |
| A time divider stands above a line with a boundary | MET | crates/mu-tui/src/pane.rs:592 — "divider.into_iter().chain(rows).collect()"; crates/mu-tui/src/pane.rs:379 — "Drawn::Divider => Some(Status::Source),"; crates/mu-tui/src/time_divider.rs:73 — "row.push_str(&RULE.repeat(room - 1));"; crates/mu-tui/tests/pane.rs:1266 — "["1", "── Sat 26 Dec ────────────────", "2"]"; crates/mu-tui/tests/app.rs:10525 — "assert_eq!((bar, looks(1)), ("▎", green));"; crates/mu-tui/tests/app.rs:10325 — "assert_eq!(rows[2], "── reconnected 09:41, away 3 h ─", "{rows:#?}");"; crates/mu-tui/tests/app.rs:10335 — "rows[2], "── Sat 26 Dec · reconnected 09:41, away 13 h ─","; crates/mu-tui/tests/app.rs:10360 — "("99", "── Sat 26 Dec ─")" |  | 4 |
| The words of a time divider | MET | crates/mu-tui/src/time_divider.rs:89 — "let format = if day.other_year {"; crates/mu-tui/src/time_divider.rs:99 — "let format = if reconnect.other_day {"; crates/mu-tui/src/time_divider.rs:112 — "match (away.as_hours(), away.as_mins()) {"; crates/mu-tui/tests/time_divider.rs:96 — "assert_eq!(row(divider), "── Fri 1 Jan 2027 ─");"; crates/mu-tui/tests/time_divider.rs:116 — "let words = ["5 min", "59 min", "1 h", "23 h", "1 d", "3 d"];"; crates/mu-tui/tests/time_divider.rs:136 — ""── Sat 26 Dec · reconnected 25 Dec 20:14, away 3 h ─"" |  | 4 |
| A reconnect names its world in a pane of many worlds | MET | crates/mu-tui/src/time_divider.rs:105 — "let world = owner.map(\|owner\| format!("{} ", clean(owner)));"; crates/mu-tui/src/window.rs:137 — ".and_then(\|divider\| TimeDivider::new(&divider, owner, self.dividers, &self.zone));"; crates/mu-tui/tests/time_divider.rs:148 — ""── alpha/aria reconnected 09:41, away 13 h ────""; crates/mu-tui/tests/app.rs:10385 — "row.starts_with("── alpha/aria reconnected 09:41")," |  | 4 |
| A narrow pane shortens a time divider | MET | crates/mu-tui/src/time_divider.rs:66 — "if profile.width_of(&row) <= width {"; crates/mu-tui/src/pane.rs:979 — "if cells + grapheme_cells > usize::from(width) {"; crates/mu-tui/tests/time_divider.rs:172 — "let rows = [44, 43, 33, 32, 12].map(\|width\| drawn(both(), width).remove(0));"; crates/mu-tui/tests/time_divider.rs:191 — "assert_eq!(drawn(divider, 10), ["── reconne", "x"]);" |  | 4 |
| A time divider scrolls as a row and counts as no line | MET | crates/mu-tui/src/pane.rs:671 — "Some(LineRow::Divider) => (0, true),"; crates/mu-tui/src/pane.rs:285 — "if anchor.at.line < first {"; crates/mu-tui/src/pane.rs:773 — "LineRow::Divider => anchor.on_divider,"; crates/mu-tui/src/pane.rs:1070 — "let mut bar_state = ScrollbarState::new(state.window.len()).position(top);"; crates/mu-tui/tests/pane.rs:1300 — "[DATE_ROW, "3", "4"].map(str::to_owned).to_vec(),"; crates/mu-tui/tests/pane.rs:1320 — "["── Sat 26 Dec", "5", "6", "7"]"; crates/mu-tui/tests/app.rs:10490 — "assert_eq!(top_row(&mut app), "── Sat 26 Dec");"; crates/mu-tui/tests/pane.rs:1338 — "assert_eq!(rows(&render(&mut pane, 20, 3)), [DATE_ROW, "4", "5"]);"; crates/mu-tui/tests/pane.rs:1359 — "vec!["2".to_owned(), DATE_ROW.to_owned(), "3".to_owned()]"; crates/mu-tui/tests/pane.rs:1375 — "assert_eq!(thumb, [4]);"; crates/mu-tui/tests/app.rs:10481 — "assert_eq!(top_row(&mut app), "22");" |  | 4 |
| A time divider holds no text to select | MET | crates/mu-tui/src/pane.rs:709 — "let Drawn::Text { line, row } = drawn.drawn else {"; crates/mu-tui/src/update.rs:1036 — "None => state.clear_selection(),"; crates/mu-tui/src/update.rs:1061 — "&& let Some(position) = state.position(column, row)"; crates/mu-tui/tests/pane.rs:1383 — "assert_eq!(places, 0);"; crates/mu-tui/tests/app.rs:10550 — "(3, vec![], 0)"; crates/mu-tui/tests/app.rs:10565 — "(2, vec![Effect::ClipboardWrite("one\\ntwo".to_owned())])" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The defaults of the time dividers | crates/mu-cli/tests/config_store.rs: the_defaults_of_the_time_dividers | covered | pass | 4 |
| One kind off for one device | crates/mu-cli/tests/config_store.rs: one_kind_off_for_one_device | covered | pass | 4 |
| A value that is no boolean | crates/mu-cli/tests/config_store.rs: a_value_that_is_no_boolean | covered | pass | 4 |
| An unknown field of time dividers | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_time_dividers | covered | pass | 4 |
| The date goes off on the screen | crates/mu-tui/tests/app.rs: the_date_goes_off_on_the_screen | covered | pass | 4 |
| Both kinds off | crates/mu-tui/tests/app.rs: both_kinds_off | covered | pass | 4 |
| A server table | crates/mu-cli/tests/config_store.rs: a_server_table | covered | pass | 4 |
| An unknown field | crates/mu-cli/tests/config_store.rs: an_unknown_field | covered | pass | 4 |
| Not TOML | crates/mu-cli/tests/config_store.rs: not_toml | covered | pass | 4 |
| A file that cannot be read | crates/mu-cli/tests/config_store.rs: a_file_that_cannot_be_read | covered | pass | 4 |
| The three new fields | crates/mu-cli/tests/config_store.rs: the_three_new_fields | covered | pass | 4 |
| A layout table | crates/mu-cli/tests/config_store.rs: a_layout_table | covered | pass | 4 |
| An unknown field of tabs | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_tabs | covered | pass | 4 |
| A world layouts table | crates/mu-cli/tests/config_store.rs: a_world_layouts_table | covered | pass | 4 |
| A line of the next day | crates/mu-model/tests/dividers.rs: a_line_of_the_next_day | covered | pass | 4 |
| Two lines of one day | crates/mu-model/tests/dividers.rs: two_lines_of_one_day | covered | pass | 4 |
| The time zone of the client decides | crates/mu-model/tests/dividers.rs: the_time_zone_of_the_client_decides | covered | pass | 4 |
| A new year | crates/mu-model/tests/dividers.rs: a_new_year | covered | pass | 4 |
| A time that no calendar holds | crates/mu-model/tests/dividers.rs: a_time_that_no_calendar_holds | covered | pass | 4 |
| A night away | crates/mu-model/tests/dividers.rs: a_night_away | covered | pass | 4 |
| A stream with no line of the system | crates/mu-model/tests/dividers.rs: a_stream_with_no_line_of_the_system | covered | pass | 4 |
| Less than 5 minutes | crates/mu-model/tests/dividers.rs: less_than_5_minutes | covered | pass | 4 |
| Exactly 5 minutes | crates/mu-model/tests/dividers.rs: exactly_5_minutes | covered | pass | 4 |
| Two short losses between two lines | crates/mu-model/tests/dividers.rs: two_short_losses_between_two_lines | covered | pass | 4 |
| Two short losses with a line between them | crates/mu-model/tests/dividers.rs: two_short_losses_with_a_line_between_them | covered | pass | 4 |
| A failed attempt | crates/mu-model/tests/dividers.rs: a_failed_attempt | covered | pass | 4 |
| The first connect of a world | crates/mu-model/tests/dividers.rs: the_first_connect_of_a_world | covered | pass | 4 |
| A connect with no loss in the journal | crates/mu-model/tests/dividers.rs: a_connect_with_no_loss_in_the_journal | covered | pass | 4 |
| A welcome text before the connect | crates/mu-model/tests/dividers.rs: a_welcome_text_before_the_connect | covered | pass | 4 |
| A typed command after a loss with no event | crates/mu-model/tests/dividers.rs: a_typed_command_after_a_loss_with_no_event | covered | pass | 4 |
| A journal that starts in a connection | crates/mu-model/tests/dividers.rs: a_journal_that_starts_in_a_connection | covered | pass | 4 |
| A clock that goes back | crates/mu-model/tests/dividers.rs: a_clock_that_goes_back | covered | pass | 4 |
| A pane of two worlds | crates/mu-model/tests/dividers.rs: a_pane_of_two_worlds | covered | pass | 4 |
| A line on a later day than the connect | crates/mu-model/tests/dividers.rs: a_line_on_a_later_day_than_the_connect | covered | pass | 4 |
| Two outputs with different streams | crates/mu-model/tests/dividers.rs: two_outputs_with_different_streams | covered | pass | 4 |
| A tab of a player | crates/mu-model/tests/dividers.rs: a_tab_of_a_player | covered | pass | 4 |
| A notice between two lines | crates/mu-model/tests/dividers.rs: a_notice_between_two_lines | covered | pass | 4 |
| A prompt of the next day | crates/mu-model/tests/dividers.rs: a_prompt_of_the_next_day | covered | pass | 4 |
| The journal loads again | crates/mu-model/tests/dividers.rs: the_journal_loads_again | covered | pass | 4 |
| Pages of one line | crates/mu-model/tests/dividers.rs: pages_of_one_line | covered | pass | 4 |
| A change holds the boundary | crates/mu-model/tests/dividers.rs: a_change_holds_the_boundary | covered | pass | 4 |
| A server that sends no settings | crates/mu-model/tests/dividers.rs: a_server_that_sends_no_settings | covered | pass | 4 |
| The settings are off | crates/mu-model/tests/dividers.rs: the_settings_are_off | covered | pass | 4 |
| The default of the time divider | crates/mu-cli/tests/config_store.rs: the_default_of_the_time_divider | covered | pass | 4 |
| A layer styles the time divider | crates/mu-tui/tests/app.rs: a_layer_styles_the_time_divider | covered | pass | 4 |
| A leader on the time divider | crates/mu-cli/tests/config_store.rs: a_leader_on_the_time_divider | covered | pass | 4 |
| A new date | crates/mu-tui/tests/pane.rs: a_new_date; crates/mu-tui/tests/app.rs: a_layer_styles_the_time_divider | covered | pass | 4 |
| A reconnect | crates/mu-tui/tests/app.rs: a_reconnect | covered | pass | 4 |
| Both boundaries | crates/mu-tui/tests/app.rs: both_boundaries | covered | pass | 4 |
| A line far back | crates/mu-tui/tests/app.rs: a_line_far_back | covered | pass | 4 |
| A new year in the row | crates/mu-tui/tests/time_divider.rs: a_new_year_in_the_row | covered | pass | 4 |
| The units of the time away | crates/mu-tui/tests/time_divider.rs: the_units_of_the_time_away | covered | pass | 4 |
| A reconnect on another day | crates/mu-tui/tests/time_divider.rs: a_reconnect_on_another_day | covered | pass | 4 |
| A row that names its world | crates/mu-tui/tests/time_divider.rs: a_row_that_names_its_world; crates/mu-tui/tests/app.rs: an_output_of_all_the_worlds_names_the_world_of_a_reconnect | covered | pass | 4 |
| Each step of a narrow pane | crates/mu-tui/tests/time_divider.rs: each_step_of_a_narrow_pane | covered | pass | 4 |
| A reconnect alone in a narrow pane | crates/mu-tui/tests/time_divider.rs: a_reconnect_alone_in_a_narrow_pane | covered | pass | 4 |
| Scroll by one row onto a time divider | crates/mu-tui/tests/pane.rs: scroll_by_one_row_onto_a_time_divider | covered | pass | 4 |
| A resize with a time divider at the top | crates/mu-tui/tests/pane.rs: a_resize_with_a_time_divider_at_the_top | covered | pass | 4 |
| New lines with a time divider at the top | crates/mu-tui/tests/app.rs: new_lines_of_the_game_with_a_time_divider_at_the_top | covered | pass | 4 |
| The oldest line has a time divider | crates/mu-tui/tests/pane.rs: the_oldest_line_has_a_time_divider | covered | pass | 4 |
| A time divider that takes the last free row | crates/mu-tui/tests/pane.rs: a_time_divider_that_takes_the_last_free_row | covered | pass | 4 |
| The scroll bar counts lines | crates/mu-tui/tests/pane.rs: the_scroll_bar_counts_lines | covered | pass | 4 |
| The setting goes off with a time divider at the top | crates/mu-tui/tests/app.rs: the_setting_goes_off_with_a_time_divider_at_the_top | covered | pass | 4 |
| A click on a time divider | crates/mu-tui/tests/app.rs: a_click_on_a_time_divider; crates/mu-tui/tests/pane.rs: a_click_on_a_time_divider | covered | pass | 4 |
| A drag across a time divider | crates/mu-tui/tests/app.rs: a_drag_across_a_time_divider | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked && cargo nextest run -p mu-cli --test config_store --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --test source_rules --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check && mise run docs:check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_the_time_dividers)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=one_kind_off_for_one_device)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_value_that_is_no_boolean)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_time_dividers)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_date_goes_off_on_the_screen)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=both_kinds_off)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_line_of_the_next_day)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=two_lines_of_one_day)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=the_time_zone_of_the_client_decides)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_new_year)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_time_that_no_calendar_holds)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_night_away)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_stream_with_no_line_of_the_system)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=less_than_5_minutes)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=exactly_5_minutes)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=two_short_losses_between_two_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=two_short_losses_with_a_line_between_them)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_failed_attempt)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=the_first_connect_of_a_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_connect_with_no_loss_in_the_journal)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_typed_command_after_a_loss_with_no_event)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_journal_that_starts_in_a_connection)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_clock_that_goes_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_pane_of_two_worlds)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_line_on_a_later_day_than_the_connect)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=two_outputs_with_different_streams)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_tab_of_a_player)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_notice_between_two_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_prompt_of_the_next_day)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=the_journal_loads_again)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=pages_of_one_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_change_holds_the_boundary)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_server_that_sends_no_settings)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=the_settings_are_off)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_of_the_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layer_styles_the_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_on_the_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_new_date)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reconnect)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=both_boundaries)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_line_far_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked -E 'test(=a_new_year_in_the_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked -E 'test(=the_units_of_the_time_away)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked -E 'test(=a_reconnect_on_another_day)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked -E 'test(=a_row_that_names_its_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked -E 'test(=each_step_of_a_narrow_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test time_divider --locked -E 'test(=a_reconnect_alone_in_a_narrow_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=scroll_by_one_row_onto_a_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_resize_with_a_time_divider_at_the_top)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=new_lines_with_a_time_divider_at_the_top)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_oldest_line_has_a_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_time_divider_that_takes_the_last_free_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_scroll_bar_counts_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_setting_goes_off_with_a_time_divider_at_the_top)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_click_on_a_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_across_a_time_divider)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_welcome_text_before_the_connect)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_silence_long_before_a_connect)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test dividers --locked -E 'test(=a_journal_that_starts_with_a_loss_loads_again)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_lines_of_the_game_with_a_time_divider_at_the_top)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_of_all_the_worlds_names_the_world_of_a_reconnect)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The four read checks of the tasks 4.1, 4.2 and 4.3 hold: guides/client.md, guides/layouts.md, contributing/tui-style.md and glossary.md each make their statement.
- verify: This batch read the code and the tests of its two requirements, with the decisions D5 and D7 as far as they concern the table. The other batches grade the other requirements and their decisions.
- verify: The defect of R-1 and R-14 is gone: the typed text, the echo, the script error and the welcome text no longer move the start of the loss, and tests cover them. ver-1 is another defect, in the rule of the silence that the fix of R-14 added.
- verify: The limit of 20 seconds agrees with the server: the login waits for 10 seconds at most (crates/mu-core/src/connection.rs:48) and its write for 10 seconds (crates/mu-core/src/session.rs:434).
- verify: The tests of crates/mu-model/tests/dividers.rs drive the core with direct calls, so they rely on no wait.
- verify: A search over review.md of the change returned only a count of matches. No text of that file was read or used.
- verify: The style test draws a time divider with a date only. draw_divider takes one style for the whole row and does not look at the kind of the boundary, so the same path styles a reconnect.
- verify: This batch read the code of D6 and D7 that styles the row, and the tests of its one requirement. The other batches grade the core, the settings, the scroll, the words and the mouse, and batch 1 reads the read checks.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge them.
- verify: R-13 and R-15 are fixed at head: the thumb test accepts row 4 alone, and a test through the whole client sends lines of the game to a pane whose top row is a time divider.
- verify: The source of the pinned scroll bar widget was not on disk where this batch looked. The rows 4 and 5 of the thumb rest on its known rounding and on the passing run.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A line names a reconnect above it"],"the world was away for 5 minutes or more in all since the last line of that world in that pane, the line SHALL carry a reconnect"] | resolved | resolved in round 4 from fixed 0c5bb78c922daa6ab0003b7aef60eee4ca34ef5f | 3 |  | scope? in-change 0.72; severity? should-fix 0.74 | After a crash of the server, the last event of a world can be one that the server recorded with no connection, such as the typed text `/connect`, a script error of the start or `settings changed, applied`. D4 then counts the loss from that event, so a world that was away for hours gets a loss of seconds and no reconnect row. Not covered lists only the failed first attempt. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The losses of a world are a sum"],"A clock that went back gives a loss of 0."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | D4 says that a loss with a negative length counts as 0, and no scenario or task passes a connect whose time is before its disconnect. A negative length would lower the sum of the world and hide a later real loss. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The losses of a world are a sum"],"A line of the game in the state unknown means up, because the journal can start in the middle of a connection."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | D4 takes a line of the game in the unknown state as a sign that the world is up, and no scenario or task tests it. The memory journal drops its oldest events, so a client can load a journal that starts in the middle of a connection. Without the rule, the first loss gives no reconnect. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The settings are in the configuration, and the client leaves a part out"],"A reply without it keeps the last values, as for `seen`."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | No task tests a configuration reply without `time_dividers`, the null case of D5. With plain boolean fields, as in `SeenRules`, a read of the absent message as its default turns both kinds off with an older server. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The program gives the time zone one time"],"`Setup` gets `zone: jiff::tz::TimeZone`, and `Setup::new` sets UTC."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | No planned test fails if `mu client` never gives its time zone to the core. `Setup::new` sets UTC, the scenario of the time zone sets the zone in the core alone, and the test of the built client in task 3.4 names no zone, so its row also shows in UTC. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The boundary is a field of the line"],"The row of the oldest line that is left stays, because the boundary was true when the line came."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  | severity? suggestion 0.70 | No task tests the boundaries of a line store that goes over its capacity. The design keeps the boundary of the oldest line that is left and drops those of the dropped lines. The test of I1 runs through the interface, where a pane keeps 100,000 lines, so its cases do not reach the drop. |
| R-7 | 1 | 4 | blocker | in-change | false-test | ["artifact",["specs/output-pane/spec.md","Requirement: A time divider scrolls as a row and counts as no line"],"A time divider that is the top row SHALL stay the top row after a resize and after new lines."] | resolved | resolved in round 4 from fixed 0c5bb78c922daa6ab0003b7aef60eee4ca34ef5f | 3 |  |  | The spec says that a time divider at the top stays there after new lines, and only the resize has a scenario. `keep_live` sets the anchor again after each new line, so a flag that goes with a new anchor is lost there, and the pane moves by one row. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Not covered"],"The oldest line of a pane after the core dropped the lines above it. Its row stays, with no line above."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | No task tests a scroll to the top when the oldest line carries a boundary, which the design allows after the core drops the lines above it. `to_top` gives a line and byte 0, and D6 reads that position without the flag as the first text row, so the time divider stays hidden above the top. |
| R-9 | 1 | 3 | should-fix | deviates-design | drift | ["artifact",["design.md","D2: The boundary is a field of the line"],"`Reconnect { world: Option<String>, connected_ms: i64, other_day: bool, away_ms: i64 }`. The world is there only in a shared pane, as `Line::owner` is."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | `Reconnect.world` stores a second copy of `Line::owner`. In a shared pane both hold the world id of the same line, and both are absent elsewhere. |
| R-10 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D3: The program gives the time zone one time"],"`mu client` reads the zone of the system one time and gives it to the core and to `mu_tui::run`, which has read it alone until now."] | refuted | The owner agreed: an accessor on the core puts a type of jiff into the interface that a generated binding for the Mac app cannot carry. mu client reads the zone one time and gives it to both, and the test of task 3.4 fails if one of them does not get it. |  |  | scope? in-change 0.87 | The time zone is held twice, in the new `Setup::zone` and in the terminal `Model::zone`, set apart, although `run` already receives the core. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"For any lines, width, height and scroll, each time divider on the screen is directly above the first row of its line or is the last row of the screen, and no cell of it has a position."] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | I2 looks only at the time dividers that are on the screen, so a pane that draws none also passes. A scroll back by some rows and forward by the same count is a round trip over an unbounded domain, and only one scenario with one row checks it. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/client-model/spec.md","Scenario: A time that no calendar holds"],"a line comes whose time is the highest number of the format, and then another line of 2026-12-26"] | resolved | resolved in round 3 from fixed ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  | severity? should-fix 0.69 | A connect whose time no calendar holds has no stated result. The scenario of such a time covers only a new date, and a reconnect also needs a clock time, a day to compare and a difference of two times, which can overflow. |
| R-13 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/pane.rs",1375] | resolved | resolved in round 4 from fixed 0c5bb78c922daa6ab0003b7aef60eee4ca34ef5f | 3 |  |  | `the_scroll_bar_counts_lines` accepts the thumb in row 4 or row 5. With the count of lines (49 of 100) the thumb is in row 4. With a count of rows that includes the time dividers (98 of 199) it is in row 5. So the test also passes when each time divider counts for the scroll bar, which is the behavior that it must refuse. |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line names a reconnect above it"] | fixed | 4becd208efcf997373ce8b5b5e9a61b4236048b3 | 4 |  |  | the requirement 'A line names a reconnect above it' is PARTIAL: The code breaks this part of the sentence: 'the world was away for 5 minutes or more in all since the last line of that world in that pane, the line SHALL carry a reconnect'. Input: the last line came at 20:00, the server crashed with no disconnect event, the game sent its welcome text at 21:59:59, and the event `connected` came at 22:00. The world was away for 2 hours, but the core counts 1 second, and neither the welcome text nor `connected` carries a reconnect. ver-1 has the cause and the fix. Each other input that the scenarios name holds and has a test. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A time divider scrolls as a row and counts as no line"] | resolved | resolved in round 4 from fixed 0c5bb78c922daa6ab0003b7aef60eee4ca34ef5f | 3 |  |  | the requirement 'A time divider scrolls as a row and counts as no line' is PARTIAL: The code holds, and the tests of two scenarios do not prove it. "New lines with a time divider at the top" uses `push`, which skips `keep_live`, the code that must keep the flag when the game sends lines. "The scroll bar counts lines" accepts rows 4 and 5, and a bar that counts the time dividers puts its thumb in row 5. |
| R-16 | 4 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/dividers.rs",83] | fixed | 4becd208efcf997373ce8b5b5e9a61b4236048b3 | 4 |  |  | After the clock of the server goes back, an old silence counts as the time away. `lost` tests only that the silence ended at most 20 seconds before the connect, and a silence that ended after the connect gives a negative number, which passes. `heard` also keeps the silence when the time goes back. Input: connect at 17:00, a line at 20:00, the clock goes back one hour, a line at 19:29, a crash with no event, connect at 19:35. The world was away for 6 minutes, and the reconnect says 2 h 35 min. With the connect at 19:30, a loss of 1 minute gives a reconnect of 2 h 30 min. |
| R-17 | 4 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: A time divider takes one row and draws no cell outside the text area, for any width. Enforced: `crates/mu-tui/src/time_divider.rs`."] | fixed | 4becd208efcf997373ce8b5b5e9a61b4236048b3 | 4 |  | severity? should-fix 0.70 | I3 names `crates/mu-tui/src/time_divider.rs` as the place that keeps a time divider in one row and inside the text area for any width. That file gives a text wider than the area when no words fit. The limit is in `draw_text` of `crates/mu-tui/src/pane.rs`, which stops at the width, and `rows_of` there gives the one row. The behavior holds and its test passes, but the design names the wrong file. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261226-133507.256.yaml | 21a36222d46f4893a70626c09b489ba26ea18b7d | sha256:5bfcae1cb38f2e09460ee51979a65b7ff707dc2eb3faa357be422809657a2a00 |
| .changes/unreleased/Added-20261226-133507.288.yaml | 0a2e441152f9d62f3460b0650dff733e78a02acf | sha256:c4e757971b58c2013f523d545d1640136aca09556485aa4a2023dc3dfec1672e |
| Cargo.lock | 3bccb61d9f016d3c1773e3a7a87811acae9c2c8b | sha256:ee8b824e44002d69bd20b1115258144be603bc03a323b3ce1c001b9922cf852f |
| crates/mu-cli/src/client.rs | d53642a2a2cde4b9d5bc843e0bd4561683574683 | sha256:63a584c79af5367df900432740e8b02a760ec8148cf91fd960370567a10a30c7 |
| crates/mu-cli/src/config_verb.rs | af7c73467e4cf1392722ee8eabe67a0b2a5e3fbb | sha256:85589275562d314598fd49df4299dc9650ba76c485f5c216fe5d69a89d0c8e5c |
| crates/mu-cli/tests/client.rs | f61b7f9aab8f76a51a700205fb55c582fdfbd169 | sha256:aec1c764898fbed7ba9f3a408d4185c46b487eeb2fd82915928a144a4ec4b4f6 |
| crates/mu-cli/tests/config_store.rs | e1d88d77e01afaf0f508abdcd943e5e3c5000ecf | sha256:1304d9163745a4c52c02f41c1932880b8405ac58d48d3239a72a66632ba1a965 |
| crates/mu-cli/tests/journal_migration.rs | 82903e21860d115a230816cb6963fd32d89bbbc7 | sha256:88ca52651eabd2a48d2e7ff0cb1818daf6c88bd2a4789c96d6704338ee6c031f |
| crates/mu-cli/tests/support/mod.rs | e7e6f03dcead85c16c6e6b752af0315a9d0858e4 | sha256:3bc49b2f00916926c0ee7e1c022ef8bceb6008ebab946cfdde49e1c55b7bf72b |
| crates/mu-cli/tests/support/old_journal.rs | 1ef27305db64579fc9a3200195c3c702b4a757ae | sha256:baad6bc9479c9f492e8aeb545e90b9abb8345d19e3edb562edc742f7e871be00 |
| crates/mu-cli/tests/workspace_boundary.rs | ea863e375f3b3ee3488b8eb81db0ba92020d18dd | sha256:a3417687daf1f588343a5d6f834a26ea4e16a9217c10770f30dca67b3e701260 |
| crates/mu-config/src/layer.rs | 5c7167db7c842417f4e596d657ecf27d12ae4fc6 | sha256:a93cf47a621d3f1c8adbd82b42f976c65ea455c9789e8a69769efd19ef77ea0c |
| crates/mu-config/src/lib.rs | cfe666b9c2f27b2fe5821ea14b14dda531f4018c | sha256:d25b47a1e837b75a28dc467d1f87183618d17858c5fdbffaea9dad6c7586d606 |
| crates/mu-config/src/theme.rs | 4ebb124bedb695d9a5984503721be007b86b4d0c | sha256:a2c772c39182a8ed2abcbcb1a67a071a57fe0971c6701b0b0033525ef011553d |
| crates/mu-config/tests/theme.rs | 55721bebf1d0a1d2025a464dfac8eb22f44d196a | sha256:c4f317a01662b0019159ef2e16111591d8f65e3dd1fc57a4aea856d9c7c29f76 |
| crates/mu-model/Cargo.toml | 9e7dddf4da77ee6e0d95dabd8d7b445e64ad17da | sha256:1ccc5bd6ba9d1b7474e47b7a56680886ba8acff4683f6150e4a9d28eac845a22 |
| crates/mu-model/src/configure.rs | 152d52b31af70e5095c15e82e0ea2c159aa0e4ff | sha256:50dacb4a0381c6390c4652628eb69903c023bb0aea74e39857d00a8ba00413a1 |
| crates/mu-model/src/drive.rs | 38e08baf9ed029fdffaea66246273f3f4059f1b7 | sha256:c6b97fe6d1ab0b76c327968660675db5972f15c5999bf85b5da21b7b5c70c693 |
| crates/mu-model/src/edge.rs | 944ea9fb92b85be218b14216e11707217eec9bdf | sha256:46d984dfb89dc3912cc43dcfc6a468a903d02ed33316f927f3e69f638d2bc6c2 |
| crates/mu-model/src/lib.rs | fb3df0d19a34b385622f84a1fc574bc222b59368 | sha256:458fc95d007cc8204a8430d481b4af7c25f8f7bb4ab5db277ddc2d18a373f8fe |
| crates/mu-model/src/server.rs | a4ecc27584b56473dd977cc3f7c9d9637ed112b9 | sha256:690a0befaf38076e1b4d1af17b007f695ecbaf568a185baff4c42685499e2c0a |
| crates/mu-model/src/state.rs | bc6c968ce5d7fe50acd062cab3059a2a219ac8c3 | sha256:2cccdd8b4274e633e7d8e3df975f79bd107172493d63994225a80928d26d06a4 |
| crates/mu-model/src/state/dividers.rs | e417184e78c6941f9a02f288b709a16b2341eba1 | sha256:03beeb8b37f7383d0f8d7c68d3e33159efb1737edd4e89753350f2fd3053bdcb |
| crates/mu-model/src/state/lines.rs | eb7c10ee16effc6892b3e7d22b319c2c080d70fc | sha256:610a8bd79859f913b6d548f97446fa69b731fe27ba23df39ff781e01cd556f60 |
| crates/mu-model/src/state/lines/tests.rs | 81ac9d683323c96908074bd0a6bbba37e4dc951e | sha256:622ed8cfc68e6e1950ba987cc8116ac1e7a579c538ea7a57856dc7dc1f5946f2 |
| crates/mu-model/src/state/tests.rs | a6b1a886df117fc6635e97c30f7cfc41ba61d01b | sha256:20f384261e34fe2f8d13735dfef6a4ca6ec479a13a66e49e45cca8181c928355 |
| crates/mu-model/tests/dividers.rs | 35f58643928b1a9efec9317f374ad9e432df15c3 | sha256:acfe2d35124d7d969cd3567529aa2444ce5f57db2bf6ceb095d996003399415b |
| crates/mu-proto/proto/mu/v1/portal.proto | 9046d1f324bf1eaf396563a50b1b5e547d4bc560 | sha256:725a0aac4b1f983aa72be5e97de63e74e100d4949e237376dcdf5562f3234008 |
| crates/mu-server/src/service.rs | 5f5474d8b1495e60ac3318da6621dc146d1c4cd1 | sha256:7291a53a46a196da8a6424b76777c45867cef4c2c1a10c70dc0f110386ab1f9b |
| crates/mu-server/src/store.rs | 9c8787ddb27ddddf20a917c52c95891c3786365a | sha256:882b04cbd37d37ba57cee229f13fb3db84f645379e835f1aed820cb03a11f44f |
| crates/mu-tui/examples/image-pane.rs | 5a07fd84e58e600fc5aa17d89dbef99c9542d6b5 | sha256:c9043059e0dc719a7fc91edb21e5251f9bf06babe6f8777d8fd8adadf45b4e3a |
| crates/mu-tui/src/config.rs | d9bbffaf426c58cfb005f999b4389ae1a18cb3c6 | sha256:e9721266381cbd9658f659d903706acb5cdfe20dad7934e49bc08f48908ddbbf |
| crates/mu-tui/src/entry_view.rs | e3d1ad483dd13bf939b4fd8a67811f372caca7a8 | sha256:6504b11e6bcd1cba938ea491d430147bc559c16a1c86fa2a3b401f30ddbe1d7b |
| crates/mu-tui/src/lib.rs | b8d696b75a24a5e901dbada95ce27e0f5fe655a0 | sha256:59bcfb8c0cb770d1cc9b829bfc856c0fe7cb4a8aa6276cdccfd3561bd2757488 |
| crates/mu-tui/src/model.rs | 4f064fb64b9bc1678dd04ae53b4aaf6fbb3d0d69 | sha256:2b2567d80b9a969adc451f9643668912511b4b9d02782ddd2cfaf434f4ff4528 |
| crates/mu-tui/src/model/panes.rs | 9f2d13a132c302f186bbfaaf69e2e531adb63329 | sha256:fd101868243cf34b56adff653f822ad791ce13850d14141615ba6639d1288500 |
| crates/mu-tui/src/pane.rs | 0425c1231e53beef6d97f4ef657c792d1c265b38 | sha256:f292f4a68c3ef7a673f7c55da4dd33428dec0ad7fa2ccb8fc04a68fce2ee4cec |
| crates/mu-tui/src/run.rs | 810527848d0188293dc30416f6422ef20c0d6c28 | sha256:feeba4de565837b9f083a8f0b9cd713150cfdebbde5316658fe954c96b57aa12 |
| crates/mu-tui/src/time_divider.rs | 017892261d2ac859d76882dfe25ff3e5df34a11f | sha256:fefad13b6b459494f253618e4d3c71ef1155171dd4b163a497e73735eb8352a7 |
| crates/mu-tui/src/window.rs | 41789e9f538715b565229da51977ba67c9bc921c | sha256:58b40eeb931f3b57fb4212230b5d85fd5f11a791fd101416bd6f760ebdb0124b |
| crates/mu-tui/tests/app.rs | 8706e0ab8df22d182448e6e81e021080ccd4ea77 | sha256:3a432d60400cc742bf6dfe35f00e3664afbccfac0175af0c38728ca3415d28f3 |
| crates/mu-tui/tests/pane.rs | 9d9db52fba0779158256d0ebce738dd2d6dfa0a1 | sha256:3849e2d6d5dfb2962ab506ee1851c99bbd1a85a5093ae09712a85b539c051a34 |
| crates/mu-tui/tests/snapshots/pane__the_look_of_a_pane_with_both_boundaries.snap | 96e2f967118d8ff60683f29a0cf3638090923156 | sha256:1fe9000e1de610c6258a523398f4f333f05521618add35d46c001251f84c7862 |
| crates/mu-tui/tests/time_divider.rs | 79ca08c2c9b55a50859029a7e2ab25d4416a9d33 | sha256:e44c5a6929c78ca0f283ae40d8aa038121ee6645286c2efaf14927a4f6aa329b |
| docs/src/content/docs/contributing/tui-style.md | 62c00defbf6bd95648ef916876e1068b0dbe3d66 | sha256:ad1638912f5d75fd0290ba0bc322333245225aca948224138251c9aa6da74fe7 |
| docs/src/content/docs/glossary.md | f477fa6d4fdc458d247c388ac7996e90f344fcb7 | sha256:b620669545ddf2c12fc39bd0d432d1352cdd105231acc2eea991b8d4f5f3a265 |
| docs/src/content/docs/guides/client.md | 6e33b009e057159416f209f83f38811205cdd739 | sha256:e74172936dd531413a4b9110bc72d31497116e709d0ecc7feeba935f0b606124 |
| docs/src/content/docs/guides/layouts.md | 3a832eab9b979453f85aef2bf380b7f71f8e1492 | sha256:ac1d51bf1d1f696bab8471749cd65e8b86b53b43b186a9d9dad82d6471b7f89b |
| openspec/changes/change-divider-rows/.openspec.yaml | 3f9b797b4406230cbd62dfe2ee8456556aedfc88 |  |
| openspec/changes/change-divider-rows/clarify.md | bd53e962168aa7e2c990911053bc07deb1ff43f5 |  |
| openspec/changes/change-divider-rows/design.md | 3b74ece502cb62975dbd80f10be694602f89742b |  |
| openspec/changes/change-divider-rows/explore.md | 5b2f8659f014d982c863660e03f5f181646ba3e1 |  |
| openspec/changes/change-divider-rows/proposal.md | 5b0163f220ed28ddc240b9bac6c28ec091104ca2 |  |
| openspec/changes/change-divider-rows/specs/client-config/spec.md | e259ab0f6e398ec650bf308b3b5df93fdcc67859 |  |
| openspec/changes/change-divider-rows/specs/client-model/spec.md | c0db73836638c4696aa97b6b27af340765dcf477 |  |
| openspec/changes/change-divider-rows/specs/client-theme/spec.md | c9503c79ffff0659905325c861fa76b831b1afcb |  |
| openspec/changes/change-divider-rows/specs/output-pane/spec.md | 0197ae5c88c9d5bb3b6971bc9ff2f9c463745da9 |  |
| openspec/changes/change-divider-rows/tasks.md | sha256:3acc79682bf4e5c1d136b29bf2076fa64468622634c56e379aab0ff2c6bf0c5d |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-26)

Verdict approve at head a8ee9485a7d9e1b56f27099ca796bdbc5050da4c.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
