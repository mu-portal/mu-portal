---
verdict: approve
phase: implementation
reviewed_at: 2026-12-31T15:37:29+00:00
head: 475ec3f0bc90f02173d4bd1cbf6724c41b06f9ed
round: 3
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 26ac34a408f85fa8f12ad28fcfa54e17c9da665c | 86a9f5df5e78cdfc075bfcb57e021731283d839b48a8def1c2062657680f1a1f | 2f17d96fd860 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | fec40d396b386eea4dad8643be64ab1e0520b2706aa17ef9cca312b8e47dd279 | 3b17f87abe7b | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 475ec3f0bc90f02173d4bd1cbf6724c41b06f9ed | 98d64ba339030a1e2fe11ced64695cfaa3932e242c92798e8085809017cfe9e0 | 3b17f87abe7b | approve | 0 | 0 | 0 | 18 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:116 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:153 — "pub editor_counts: Option<EditorCountsTable>,"; crates/mu-server/src/store.rs:540 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-core/src/world/parse.rs:56 — "ConfigError::field(place, path, "is not a valid field or value")"; crates/mu-cli/tests/config_store.rs:1151 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1157 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:2904 — ""editor-counts.show = [\\"lines\\"] # clients/devices/laptop.toml","; crates/mu-config/tests/layer.rs:241 — "assert!(toml::from_str::<ClientLayer>(text).is_err(), "{text}");" |  | 3 |
| The editor counts have a style | MET | crates/mu-tui/src/view.rs:104 — "model.added(Part::EditorCount)"; crates/mu-config/src/theme.rs:210 — "Self::EditorCount => "editor-count","; crates/mu-tui/tests/editor_counts.rs:470 — "assert!(readout.iter().all(\|cell\| cell.style() == line.style()));"; crates/mu-tui/tests/editor_counts.rs:474 — "assert!(readout.iter().all(\|cell\| cell.fg == Color::Green));"; crates/mu-config/tests/theme.rs:145 — "[Part::EditorCount, Part::EditorCountOver]" |  | 3 |
| The counts above the limit have a style | MET | crates/mu-tui/src/view.rs:102 — "warning.patch(model.added(Part::EditorCountOver))"; crates/mu-config/src/theme.rs:211 — "Self::EditorCountOver => "editor-count-over","; crates/mu-tui/tests/editor_counts.rs:517 — "cell.fg == Color::Rgb(229, 192, 123) && !cell.modifier.contains(Modifier::UNDERLINED)"; crates/mu-tui/tests/editor_counts.rs:526 — ".all(\|cell\| cell.fg == Color::Magenta && cell.modifier.contains(Modifier::BOLD))"; crates/mu-config/tests/theme.rs:145 — "[Part::EditorCount, Part::EditorCountOver]" |  | 3 |
| An editor shows the counts of its text | MET | crates/mu-tui/src/view.rs:90 — "if counts.is_empty() {"; crates/mu-tui/src/editor_counts.rs:82 — "let text = format!(" {} ", words.join(BETWEEN));"; crates/mu-tui/tests/editor_counts.rs:326 — "assert!(row(&mut app, 23).ends_with(&format!("{FULL}─")));"; crates/mu-tui/tests/editor_counts.rs:336 — "assert_eq!(row(&mut app, 23), plain(80));" |  | 3 |
| The readout sits on a divider line | MET | crates/mu-tui/src/view.rs:128 — "if holds(below) {"; crates/mu-tui/src/view.rs:131 — "let above = area.y.checked_sub(1).filter(\|row\| holds(*row))?;"; crates/mu-tui/tests/editor_counts.rs:345 — "found.ends_with(" 3 chars · 1 word · 1 line · <1% of 1 MiB ─"),"; crates/mu-tui/tests/editor_counts.rs:355 — "assert!(found.contains("one") && !found.contains("chars"), "{found}");"; crates/mu-tui/tests/editor_counts.rs:371 — "found.ends_with(" 9 chars · 2 words · 1 line · <1% of 1 MiB ─")," |  | 3 |
| A shared line belongs to the upper editor | MET | crates/mu-tui/src/view.rs:133 — "other.y + other.height == above"; crates/mu-tui/tests/editor_counts.rs:396 — "assert!(!all.contains("9 chars"), "{all}");"; crates/mu-tui/tests/editor_counts.rs:397 — "assert_eq!(row(&mut lower, 23), plain(80));" |  | 3 |
| Each count has one meaning | MET | crates/mu-tui/src/editor_counts.rs:43 — "words: text.split_whitespace().count(),"; crates/mu-tui/src/editor_counts.rs:103 — "CountLabels::Words => format!("{count} {}", if count == 1 { one } else { many }),"; crates/mu-tui/tests/editor_counts.rs:154 — "(row(&mut two, 23), "13 chars · 3 words · 2 lines ·"),"; crates/mu-tui/tests/editor_counts.rs:168 — "assert!(found.contains(" 1 char · 1 word · 1 line · "), "{found}");" |  | 3 |
| The limit count is a percent of the draft limit | MET | crates/mu-tui/src/editor_counts.rs:111 — "let percent = match self.bytes.saturating_mul(100) / DRAFT_MAX {"; crates/mu-tui/tests/editor_counts.rs:179 — "("a".repeat(LIMIT - 1), "· 99% of 1 MiB ")," |  | 3 |
| A text above the limit shows that it is not saved | MET | crates/mu-tui/src/editor_counts.rs:67 — "if over && !parts.contains(&CountPart::Limit) {"; crates/mu-model/src/state/drafts.rs:369 — "bytes > DRAFT_MAX"; crates/mu-tui/tests/editor_counts.rs:196 — "over.contains(" 1048577 chars · 1 word · 1 line · over 1 MiB, not saved "),"; crates/mu-tui/tests/editor_counts.rs:209 — "found.ends_with(" 1048577 · over 1 MiB, not saved ─"),"; crates/mu-tui/tests/editor_counts.rs:270 — "for text in ["hello world".to_owned(), "a".repeat(LIMIT + 1)] {" |  | 3 |
| A narrow editor shortens the readout | MET | crates/mu-tui/src/editor_counts.rs:76 — "let mut left_out = [CountPart::Lines, CountPart::Words, last].into_iter();"; crates/mu-tui/src/editor_counts.rs:83 — "if profile.width_of(&text) < columns {"; crates/mu-tui/tests/editor_counts.rs:256 — "assert_eq!(found, wanted, "{columns} columns");" |  | 3 |
| Arrange mode hides the readout | MET | crates/mu-tui/src/view.rs:211 — "if !model.arranges() {"; crates/mu-tui/tests/editor_counts.rs:406 — "assert!(app.arranges() && !on.contains("chars"), "{on}");"; crates/mu-tui/tests/editor_counts.rs:410 — "assert!(off.contains(" 3 chars "), "{off}");" |  | 3 |
| The field show picks the counts | MET | crates/mu-config/src/label.rs:245 — "pub const ALL: [Self; 4] = [Self::Chars, Self::Words, Self::Lines, Self::Limit];"; crates/mu-tui/src/editor_counts.rs:66 — "let mut parts = settings.show.clone();"; crates/mu-cli/tests/config_store.rs:2882 — ""editor-counts.show = [\\"chars\\", \\"words\\", \\"lines\\", \\"limit\\"] # default","; crates/mu-tui/tests/editor_counts.rs:265 — "assert_eq!(found, format!("{} 2 words · 11 chars ─", plain(59)));"; crates/mu-tui/tests/editor_counts.rs:424 — "assert_eq!(row(&mut app, 23), format!("{} 3 chars ─", plain(70)));" |  | 3 |
| The field labels sets the words of the counts | MET | crates/mu-tui/src/editor_counts.rs:104 — "CountLabels::Letters => format!("{count}{letter}"),"; crates/mu-tui/src/editor_counts.rs:117 — "CountLabels::Letters \| CountLabels::Bare => percent,"; crates/mu-tui/tests/editor_counts.rs:281 — "("letters", " 11c · 2w · 1l · <1% ─"),"; crates/mu-tui/tests/editor_counts.rs:282 — "("none", " 11 · 2 · 1 · <1% ─")," |  | 3 |
| A layer sets each field of the counts | MET | crates/mu-config/src/layer.rs:583 — ""editor-counts.show","; crates/mu-server/src/store.rs:904 — "editor_counts: merged"; crates/mu-cli/tests/config_store.rs:2904 — ""editor-counts.show = [\\"lines\\"] # clients/devices/laptop.toml","; crates/mu-cli/tests/config_store.rs:2905 — ""editor-counts.labels = \\"letters\\" # clients/global.toml"," |  | 3 |
| A bad table of counts makes its layer bad | MET | crates/mu-config/src/layer.rs:619 — "if let Some(counts) = &layer.editor_counts {"; crates/mu-server/src/store.rs:549 — "return bad(&format!("{path}: {error}"));"; crates/mu-core/src/world/parse.rs:56 — "ConfigError::field(place, path, "is not a valid field or value")"; crates/mu-cli/tests/config_store.rs:2847 — "&["clients/global.toml", "editor-counts.show", "bytes"],"; crates/mu-cli/tests/config_store.rs:2859 — "&["clients/global.toml", "editor-counts.show", "chars"],"; crates/mu-cli/tests/config_store.rs:2871 — "&["clients/global.toml", "editor-counts.labels", "short"]," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 3 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 3 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 3 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 3 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 3 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 3 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 3 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 3 |
| The color of the line | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_readout_has_the_line_style"}] | covered | pass | 3 |
| A layer styles the readout | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_readout_has_the_line_style"}] | covered | pass | 3 |
| The warning color | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_warning_has_the_warning_style"}] | covered | pass | 3 |
| A layer styles the warning | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_warning_has_the_warning_style"}] | covered | pass | 3 |
| The default readout | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"default_readout"}] | covered | pass | 3 |
| An empty editor | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"an_empty_editor_has_none"}] | covered | pass | 3 |
| No line below | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"no_line_below_takes_the_line_above"}] | covered | pass | 3 |
| No line at all | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"no_line_shows_none"}] | covered | pass | 3 |
| Two editors side by side | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"two_editors_side_by_side"}] | covered | pass | 3 |
| Two stacked editors | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_shared_line_is_the_upper_editors"}] | covered | pass | 3 |
| The upper editor is empty | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_shared_line_is_the_upper_editors"}] | covered | pass | 3 |
| A character of two bytes | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 3 |
| Two lines | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 3 |
| A wrapped line is one line | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 3 |
| A tab | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 3 |
| Only spaces | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 3 |
| Just below 1 percent | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 3 |
| Bytes and not characters | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 3 |
| One byte below the limit | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 3 |
| The largest text | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 3 |
| One byte too many | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_text_over_the_limit_is_not_saved"}] | covered | pass | 3 |
| The limit count is off | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_count_off_still_warns"}] | covered | pass | 3 |
| Back below the limit | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_text_over_the_limit_is_not_saved"}] | covered | pass | 3 |
| 40 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 3 |
| An editor of 30 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 3 |
| An editor of 20 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 3 |
| No form fits | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 3 |
| Above the limit in 30 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 3 |
| Enter and leave arrange mode | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"arrange_mode_hides_the_readout"}] | covered | pass | 3 |
| The defaults with their source | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_device_sets_the_count_list"}] | covered | pass | 3 |
| Two counts in another order | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_list_sets_the_order"}] | covered | pass | 3 |
| Off | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"an_empty_list_shows_nothing"}] | covered | pass | 3 |
| A change while the client runs | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_new_configuration_applies"},{"file":"crates/mu-cli/tests/client.rs","test":"a_reload_changes_the_layout"}] | covered | pass | 3 |
| Letters | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"letters_and_no_labels"}] | covered | pass | 3 |
| No labels | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"letters_and_no_labels"}] | covered | pass | 3 |
| A device sets the list | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_device_sets_the_count_list"}] | covered | pass | 3 |
| An unknown count | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_count"}] | covered | pass | 3 |
| A count twice | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_count_twice"}] | covered | pass | 3 |
| An unknown label form | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_label_form"}] | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --test layer --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config --test theme --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli -p mu-model -p mu-server --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_changes_the_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_count_twice)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_sets_the_count_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_count)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_label_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_narrow_editor_shortens_the_readout)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_new_configuration_applies)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_shared_line_is_the_upper_editors)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_text_over_the_limit_is_not_saved)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=an_empty_editor_has_none)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=an_empty_list_shows_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=arrange_mode_hides_the_readout)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=default_readout)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=each_count_has_its_meaning)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=letters_and_no_labels)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=no_line_below_takes_the_line_above)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=no_line_shows_none)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_limit_count_off_still_warns)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_limit_is_a_percent_of_bytes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_list_sets_the_order)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_readout_has_the_line_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_warning_has_the_warning_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=two_editors_side_by_side)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 3.1 and 3.2 hold: guides/client.md (The counts of an editor, The theme) and glossary.md (editor counts) make their statements.
- verify: No test asserts the notice that D2 asks for when a reply holds a bad list. a_server_that_sends_no_editor_counts in crates/mu-model/tests/dividers.rs asserts only that the last list stays. No requirement states the notice, and the code in crates/mu-model/src/configure.rs gives it.
- verify: The wrong type in [editor-counts] is tested at the parse alone, in crates/mu-config/tests/layer.rs. The notice with the file and the field comes from the shared parse_toml path, which a_value_that_is_no_boolean and a_bad_game_blink_value prove on the built binary.
- verify: The doc comment of check_fields in crates/mu-config/src/layer.rs has a line that breaks early after `[editor-counts]`, each`.
- verify: The rule that the two parts have no leader holds through Part::has_leader, which does not list them. No test names the two parts for it, and no scenario asks for one.
- verify: The style tests give the theme through the configuration reply, not through a file clients/global.toml. The path from a layer file to the reply is the code that every theme part shares.
- verify: This batch did not read the changed snapshots, crates/mu-cli/tests/client.rs or the tests of the configuration verb in crates/mu-cli/tests/config_store.rs. They prove requirements of the other batches.
- verify: unlisted-edge: counts_row looks only at the first column of the editor. The solver leaves out a divider when one row is left, so on a very short screen with many one-row parts a column divider of the next part could be read as the line below. No concrete layout was built that shows it.
- verify: a_wrong_type_or_field_is_bad asserts only that the parse fails. No test reads the notice of a show that is not a list or of an unknown field of [editor-counts]. The shared parse of the layers names the file and the field, and tests of other tables read that notice.
- verify: editor_counts_defaults compares the default list with CountPart::ALL, from which the default is made, so it cannot see a changed order. a_device_sets_the_count_list compares the default list with literal text.
- verify: a_narrow_editor_shortens_the_readout asks for editors of 1 to 9 columns, but the solver raises a part with a width to 10 columns, so these nine cases repeat the case of 10 columns.
- verify: Batch 3 did not judge the read checks of tasks.md or the requirements of the client-theme and client-config deltas.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | drift | ["artifact",["specs/editor-counts/spec.md","Requirement: A text above the limit shows that it is not saved"],"IF the text of an editor has more than 1,048,576 bytes, THEN its readout SHALL show `over 1 MiB, not saved`"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? suggestion 0.73 | D3 adds one more copy of the rule 'text over DRAFT_MAX bytes is not saved', which mu-model and mu-tui already write several times. |
| R-2 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A bad table of counts makes its layer bad"],"**THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.show` and `bytes`"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The three scenarios of a bad table end in one stderr line of `mu config show`, and the only covering task proves them in the layer tests of mu-config, which run no server and no `mu`. The file name, the field path and the one line stay unproven. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A layer sets each field of the counts"],"**THEN** stdout holds `editor-counts.show = [\\"lines\\"]` with the source `clients/devices/laptop.toml`"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The scenario of a device layer ends in two stdout lines with their sources from a running server. The plan names a merge test in mu-config and one unit test in `config_verb.rs`, so no named test shows that the server puts the merged table and its sources into the reply. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The configuration reply gets one message"],"A client that gets no message keeps its defaults, so an empty `show` in a message means \\"off\\" and never \\"not sent\\"."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | D2 depends on an empty `show` in the message meaning off and on an absent message meaning the defaults. No task names a test of either value on the way from the reply to the client configuration. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A narrow editor shortens the readout"],"IF the readout, its two blank cells and one cell of the line need more columns than the editor has, THEN the client SHALL leave out the lines count"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | No planned test has a readout that fits exactly. The scenarios use 40, 30, 20 and 10 columns, and `11 chars` needs 11, so a fit check that is too strict by one passes. `two_editors_side_by_side`, the test of I2, has 44 cells of readout in about 59 columns and cannot fail. Editors of 1 and 2 columns are legal and are not tested. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: One draw step puts the readout on the lines"],"The second condition gives a shared line to the upper editor, also while the upper editor is empty."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | D4 gives a shared line to the upper editor also while that editor is empty. The one scenario has text in both editors, so an implementation that lets the lower readout take the line of an empty upper editor passes `a_shared_line_is_the_upper_editors`. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: The limit count is a percent of the draft limit"],"The limit count SHALL show the bytes of the text as a percent of 1,048,576, rounded down, followed by ` of 1 MiB`."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The percent is rounded down, and no scenario has a value above 1 percent that rounding to the nearest changes. A text of 1,048,575 bytes would read `100% of 1 MiB` with the wrong rounding, and each planned scenario would still pass. |
| R-8 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Invariants"],"I3: The characters count of a text is the count of the statusline segment `typed` for that text."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The new module writes its own characters count, while the statusline segment `typed` already has that rule and I3 requires the two to agree. |
| R-9 | 1 | 3 | should-fix | deviates-design | drift | ["artifact",["design.md","D3: The text of the readout is a module of its own"],"The bytes include one for each line break, as the text that the client saves does."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | scope? in-change 0.90 | D3 counts from the lines and adds one byte for each line break itself, a second form of the join that `EditorState::text` owns. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"A count of one SHALL read `char`, `word` or `line`, and each other count `chars`, `words` or `lines`."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? suggestion 0.64 | The words form of the lines count (`1 line`, `N lines`) repeats the helper `line_count` of mu-model, which the design does not name. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: The text of the readout is a module of its own"],"The editor state keeps the counts and drops them at each edit and at each new text."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.62 | D3 drops the counts at each edit, but the only edit hook of the editor state, `textarea()`, also runs as a read in each draw of the editor with the input focus. A drop placed there counts the text again at each draw, which the goal of the design excludes. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"with the helpers of `crates/mu-tui/tests/time_divider.rs`"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.61 | pap-2: The design takes the test helpers from `time_divider.rs`, but those build a `Divider` and draw an output pane. None starts a client, types, pastes or reads the screen, which each planned test needs.; pfi-6: `## Reuse` takes test helpers from time_divider.rs, which renders one pane; drawn-screen helpers for a client are in tests/support/mod.rs. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"the part of the buffer that the text uses, and the part that is left"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The goal asks for the part of the limit that is used and the part that is left. The readout shows only the percent used, and no artifact says that the part left is dropped or why. Choice C3 of explore.md records only the percent used. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: Two theme parts add to the style under them"],"so with no field set the readout looks like the line, also while the line is lit under the mouse."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.69 | The readout takes the style of the line also while the line is lit under the mouse or in a drag. D5 says so, and no scenario and no named test has a lit line. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: The readout changes no cell of a pane, only cells of a divider line. Enforced: `crates/mu-tui/src/view.rs`. Test: `default_readout`."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | I1 holds over each layout, size and text, and its test `default_readout` draws one layout that has a line below the editor. The solver can also put two panes together with no divider, and there a wrong row check would write on the next pane. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The configuration reply gets one message"],"`GetClientConfigResponse` gets the message `EditorCounts` with `repeated string show` and `string labels`."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.62 | The client can get a reply with an unknown count, a repeated count or an unknown label form, such as from a newer server. Neither a scenario nor `Not covered` says what the client then keeps, while the statusline keeps its last value and shows a notice. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"Words SHALL be the runs of characters between white space."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.60 | A paste keeps a tab, and a text can hold a no-break space or another Unicode space. No scenario counts words between them, and the spec does not say which characters are white space. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The table is a table of a client layer"],"The names of the counts and of the label forms are checked as the segments of the statusline are"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | `labels` is one word of a closed set; the closest pattern is the `Echo` enum (`ALL`, `name`, `named`, `TryFrom`), not the list check `Segment::check`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261231-102948.108.yaml | e8adff7ed6c3130397cc7f40572ea8953616995f | sha256:c17da741bbf4e6c32ed914eeb0d3de84c9f04e7342d2cfdd2b59ce843d824c1e |
| crates/mu-cli/src/config_verb.rs | 7c5773863bcc0a5321aaff5afded20d9181ede79 | sha256:c7aac6512727c88d5ccc3f79100ef7b88420b97bffbdd2a04e2d4ba4d66ef7be |
| crates/mu-cli/tests/client.rs | 4270c7abeea958292718e7f68058cc2a90f6bc7f | sha256:9362641f02370763bbcd946c2ed1ec0cfe4df853281975b6fbe82284eb860f0f |
| crates/mu-cli/tests/config_store.rs | b3fc747bcc6fd07f0f5092d8dbaa23977eaa722b | sha256:4ffdc6eae149a4544f929e31b2fb7cdb9ccce82799b7be3dce8df491fedb7458 |
| crates/mu-config/src/label.rs | bca81be526186dc0d35d196c4e3161033fdebcf8 | sha256:1552d265770e009a94932fc070d6ff4abf76a352e2736be733b69ff3b9323ced |
| crates/mu-config/src/layer.rs | db0b512308995a1181c36bf113bf9b4aabaf5431 | sha256:756c370e0ee3c24bc85c0001016968d6c799558ff5fe466a3700520ade93391f |
| crates/mu-config/src/lib.rs | a2901ff480a3a049dffd2aeaed955eac5e5bc3e6 | sha256:7a4be57aca8f8d15d06f096ff4b8d9e19c488f8ce69b5b97295143511f8e10ca |
| crates/mu-config/src/theme.rs | 92dd1ee27a6c7921f654a4da6117c420145f48bd | sha256:2f73fe82161d49415e6b174f618607041cf0b89eee1ec1320b6b3c90b93383ec |
| crates/mu-config/tests/layer.rs | 122f72a7d6bfac2937d185f6146063021b722180 | sha256:ac9efc262b908d5952c9f5959bd44260b64e97a9df0d5f11f8be7d7a87e6fb33 |
| crates/mu-config/tests/theme.rs | 385b18b3219aef149c4f16d7d949d84f185f3e6b | sha256:dbbd405a198ca6857a8f049b331978df7ef15f1f599b3d263312fcc30c20cd7b |
| crates/mu-model/src/configure.rs | 71dfc808faa4a6efe6e6c80ef1b1239359037ca8 | sha256:d87f0ca6c5b1987f66419ecb43589e3b20e638a91c2307904140495655dad36d |
| crates/mu-model/src/edge.rs | ac58744ffcf293c6d40866ccd45daea8c0c9daa6 | sha256:a2731753636f925cc9f0536b370cbc7ab31fb2da3546524d1f00a9cd110b9495 |
| crates/mu-model/src/lib.rs | acbacca963f514e7dd34cc59040454d8c41f4e25 | sha256:1c65229e6f9fcdcb5a141417bd57ebd7b7ec7832213525c14d2ac1920b447e41 |
| crates/mu-model/src/state.rs | a06e49716193b1ef1b283c41c0b48228a0c012be | sha256:085e95bafcddb291d9b14bac0a00190f5a06a6af76af8c93c2b45fdde75cf6a2 |
| crates/mu-model/src/state/drafts.rs | f734b3a4d9edf939ed1ef17f1b76b5e205d611aa | sha256:cd366efd33761c24f5186a4855c0a5fe232da203147e812e0a51e2a8da682afa |
| crates/mu-model/tests/dividers.rs | ad2d2b09a7f189de6bff84268f11e0d61d8a48ff | sha256:c949ce350e5c225c19bcbfa546a219464e2f6dd353c465f03a83bae054d313a6 |
| crates/mu-proto/proto/mu/v1/portal.proto | 780a09be9a5320cb83fbc507d3ebdd7bfb557bc3 | sha256:c01d92ec38117c3fca6b52f992c72e3fde21687c2abb1ba1b76f1fc7915a0918 |
| crates/mu-server/src/service.rs | 135d2644a2f54900e5d00f144f8cb241df7245bb | sha256:383724ad29b5c9267f932776f3acf3509d9877d690dc7d8a02e98f9d1e34a375 |
| crates/mu-server/src/store.rs | 75e4ecd6f2978667798091cd1bfc370b066b5384 | sha256:189183a85ee48c4d7ce3ff514140cd5b445031823861041d7b7b0a8d4e28da9e |
| crates/mu-tui/src/completion.rs | c19fb064c16491330d957eef5505e189c096776a | sha256:e72a305faa59b4d17f44f11d2fcee23758cad7054c60af7c555ec398c534dcfa |
| crates/mu-tui/src/drafts.rs | f0fe7fce3216d27bc0ce2ff1dc041b587ed84773 | sha256:72ad45bcfc015bd328946412b7d4b24373bcae18102117e24d33503264e18290 |
| crates/mu-tui/src/editor.rs | 2f2709c1fa888d78012387dc25af5badef5f5141 | sha256:88c5230d863bda8ff36cca80939ac3ae33d13b0aaff42aaa117b78a2985af7af |
| crates/mu-tui/src/editor_counts.rs | 59c9a1d125204fff412497643eb7d6d0ff680db1 | sha256:8d7848b8ffa84891a43a210cb3a622ec9788e576fcfbc5f77f3ffd9acd3efa00 |
| crates/mu-tui/src/lib.rs | d771e5d68555b799c9ff73994a2a7f119d6dcd87 | sha256:dbe619cd56b9fe8d037ccb9cd030c3faf9428691724d348a463efdbd5e5f200b |
| crates/mu-tui/src/statusline.rs | bfccaa13110ef3ff9db2ec869f0ffa1a81818183 | sha256:9a57337cedcb5783a4657a45c00431cddad0b55dcec3af24d6d757c7f0ffeb1b |
| crates/mu-tui/src/view.rs | 53e255db8edbe97cc66b2f6d79dcaf4e2552d6c0 | sha256:ccaae2c682e55c453496bccc2482b969586c53bf1691f64be558650c5503b761 |
| crates/mu-tui/tests/editor_counts.rs | a3ba26bfe0a252b6dccc6aebebb20f8d4ad4a74d | sha256:2c74f21df298b18effd60a75c34600842b0bd26a8893351d14c972223ae77268 |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | fc51511213b815afe5d0723b26661ac0bf79f06a | sha256:9713b87c29a3e061368596e26feab327aa2ec39d0dbd782bdfcbe0981ef0ba38 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_warning_alert.snap | 40ef69600f20e8ccbc3ed38c1d9e198fd70882a1 | sha256:0db9ac649394805274e974574fd861ea16cc6cb3f42898b1396eaf2e0041876b |
| crates/mu-tui/tests/snapshots/history_search__the_look_of_the_history_search.snap | fe56f7e86d6a6f31cc0730e29ad9d09160d61977 | sha256:8cb41d87cef3489a92359296681f7e6e7b24c86737c96fb73a95cd595e9c4292 |
| crates/mu-tui/tests/snapshots/question__the_box_on_40_columns.snap | fecbb7040e66c47748588b38f1bb456437fa3bf0 | sha256:c3d6a7a4f1b6352147cdf39ae50f2eafb515fa2b054946f52e10f0ff2dfe8601 |
| crates/mu-tui/tests/snapshots/question__the_box_on_80_columns.snap | 0b9d1f4c48ca7dc823025b9264a7fa8de14ee3cc | sha256:8f2a8a7404cea8fdb9c9215b7a14e6d7561dc3a1b55272f940c18c3ec5d26544 |
| docs/src/content/docs/glossary.md | ac8c8aeecdfca4e6e7d049933de3e4a5e258b090 | sha256:59883a9ebab020b49a959431e835dd07668b7ed028f1f347326cfa7ed92e17f7 |
| docs/src/content/docs/guides/client.md | f3bce3e95f09c20cb323b2beb2ab5482a8cd265e | sha256:434048299d0aa364cc6985eeef7c3c1ae45c66624b901cfbae6a94c8ecef72ca |
| openspec/changes/editor-counts/.openspec.yaml | ba3096cab7527fe39a9450d3c26c97bb20dd03d7 |  |
| openspec/changes/editor-counts/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/editor-counts/design.md | 125c8b422d2e817d384d1eb044f9b4a88391f633 |  |
| openspec/changes/editor-counts/explore.md | 61835381b249d48029276563709bc8c2ac68ac82 |  |
| openspec/changes/editor-counts/proposal.md | 71923c30ccce436571248780f7da51fedba41dc2 |  |
| openspec/changes/editor-counts/specs/client-config/spec.md | 4259dcc8c225608cdca8c50230c8b8993ded9689 |  |
| openspec/changes/editor-counts/specs/client-theme/spec.md | 1a1e2aabcb66b0048076c118dbd06f1bf2c8f6b5 |  |
| openspec/changes/editor-counts/specs/editor-counts/spec.md | 1d77d4ed02d6fab041b085f200f766ed7ac6d01f |  |
| openspec/changes/editor-counts/tasks.md | sha256:823055f1c185752a5a412fddd9ab95489b0e0cb2c46898911235baf9c037c63c |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-31)

Verdict approve at head 3bd09bd045e6e438c7ed43d6d07ad27ded77e003.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
