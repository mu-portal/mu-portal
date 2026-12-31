---
verdict: approve
phase: implementation
reviewed_at: 2026-12-31T18:29:16+00:00
head: c099a59d3cc0ffab263947c43c022e99b7cf56c7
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
| 4 | implementation | pass | e8ad49d29f6a625ef14beba567b93624287d3a3f | cb9739faaae51422cc2928911b80ec98c615c8726ca2c7fbfe90e8e79c234840 | 5f03710ffb53 | changes-requested | 2 | 0 | 0 | 0 |  |
| 5 | implementation | retry | 252991ccf477391b9ccd64bf2b00832358f5173f | cb9739faaae51422cc2928911b80ec98c615c8726ca2c7fbfe90e8e79c234840 | 5f03710ffb53 | approve | 0 | 0 | 0 | 3 |  |
| 6 | implementation | pass | c099a59d3cc0ffab263947c43c022e99b7cf56c7 | cb9739faaae51422cc2928911b80ec98c615c8726ca2c7fbfe90e8e79c234840 | 5f03710ffb53 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:116 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:153 — "pub editor_counts: Option<EditorCountsTable>,"; crates/mu-config/src/layer.rs:468 — "#[serde(deny_unknown_fields)]"; crates/mu-server/src/store.rs:540 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-cli/tests/config_store.rs:1151 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1157 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1311 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1327 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1853 — ""layout = \\"bare\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1866 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1872 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1967 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml""; crates/mu-cli/tests/config_store.rs:2904 — ""editor-counts.show = [\\"lines\\"] # clients/devices/laptop.toml"," |  | 6 |
| A rule lies between each two panes | MET | crates/mu-config/src/layout/solve.rs:402 — "divider = Some(area.slice(dir, at, gap));"; crates/mu-config/src/layout/solve.rs:477 — "(true, false, true, true) => '┴',"; crates/mu-tui/src/view.rs:76 — "each.set_char(cell.mark)"; crates/mu-tui/src/view.rs:111 — ".set_stringn(column, row, &readout.text, width, style);"; crates/mu-cli/tests/client.rs:2384 — "assert_eq!(char_at(&rows[20], 56), Some('┴'), "{}", client.contents());"; crates/mu-cli/tests/client.rs:2405 — "(edges, rows[0].contains('─'), rows[23].contains('─')),"; crates/mu-tui/tests/editor_counts.rs:369 — "assert!(empty.contains('┴'), "{empty}");"; crates/mu-tui/tests/editor_counts.rs:370 — "assert!(found.ends_with(&format!("{FULL}─")), "{found}");"; crates/mu-tui/tests/editor_counts.rs:371 — "assert!(!found.contains('┴'), "{found}");" |  | 6 |
| The editor counts have a style | MET | crates/mu-tui/src/view.rs:104 — "model.added(Part::EditorCount)"; crates/mu-tui/src/view.rs:111 — ".set_stringn(column, row, &readout.text, width, style);"; crates/mu-config/src/theme.rs:210 — "Self::EditorCount => "editor-count","; crates/mu-tui/tests/editor_counts.rs:512 — "assert!(readout.iter().all(\|cell\| cell.style() == line.style()));"; crates/mu-tui/tests/editor_counts.rs:516 — "assert!(readout.iter().all(\|cell\| cell.fg == Color::Green));"; crates/mu-config/tests/theme.rs:145 — "[Part::EditorCount, Part::EditorCountOver]" |  | 6 |
| The counts above the limit have a style | MET | crates/mu-tui/src/view.rs:102 — "warning.patch(model.added(Part::EditorCountOver))"; crates/mu-tui/src/editor_counts.rs:65 — "let over = over_draft_max(self.bytes);"; crates/mu-config/src/theme.rs:211 — "Self::EditorCountOver => "editor-count-over","; crates/mu-tui/tests/editor_counts.rs:567 — "cell.fg == Color::Rgb(229, 192, 123) && !cell.modifier.contains(Modifier::UNDERLINED)"; crates/mu-tui/tests/editor_counts.rs:576 — ".all(\|cell\| cell.fg == Color::Magenta && cell.modifier.contains(Modifier::BOLD))"; crates/mu-config/tests/theme.rs:145 — "[Part::EditorCount, Part::EditorCountOver]" |  | 6 |
| mu config show prints the defaults of a table that the server does not send | MET | crates/mu-cli/src/config_verb.rs:170 — "let (sent, counts) = (reply.editor_counts.as_option(), EditorCounts::default());"; crates/mu-cli/src/config_verb.rs:191 — ""editor-counts.show" => Some(sent.map_or_else("; crates/mu-cli/src/config_verb.rs:179 — "\|\| rules.idle_minutes.get().into(),"; crates/mu-cli/src/config_verb.rs:186 — "dividers.map_or(kinds.date, \|sent\| sent.date),"; crates/mu-cli/src/config_verb.rs:220 — ".map_or("default", String::as_str)"; crates/mu-cli/src/config_verb.rs:316 — "let text = render(&proto::GetClientConfigResponse::default());"; crates/mu-cli/src/config_verb.rs:325 — "assert!(text.contains(line), "{line}: {text}");" |  | 6 |
| An editor shows the counts of its text | MET | crates/mu-tui/src/view.rs:90 — "if counts.is_empty() {"; crates/mu-tui/src/view.rs:132 — ".any(\|line\| line.holds(area.x, row) && line.holds(right, row))"; crates/mu-tui/tests/editor_counts.rs:326 — "assert!(row(&mut app, 23).ends_with(&format!("{FULL}─")));"; crates/mu-tui/tests/editor_counts.rs:336 — "assert_eq!(row(&mut app, 23), plain(80));"; crates/mu-tui/tests/editor_counts.rs:646 — "prop_assert!(on_line && beside, "({x}, {y})\\n{}", screen(&with));" |  | 6 |
| The readout sits on a divider line | MET | crates/mu-tui/src/view.rs:108 — "let column = pane.x + u16::try_from(columns - 1 - width).unwrap_or_default();"; crates/mu-tui/src/view.rs:138 — "let above = area.y.checked_sub(1).filter(\|row\| holds(*row))?;"; crates/mu-tui/tests/editor_counts.rs:345 — "found.ends_with(" 3 chars · 1 word · 1 line · <1% of 1 MiB ─"),"; crates/mu-tui/tests/editor_counts.rs:355 — "assert!(found.contains("one") && !found.contains("chars"), "{found}");"; crates/mu-tui/tests/editor_counts.rs:413 — "found.ends_with(" 9 chars · 2 words · 1 line · <1% of 1 MiB ─")," |  | 6 |
| A shared line belongs to the upper editor | MET | crates/mu-tui/src/view.rs:140 — "other.y + other.height == above"; crates/mu-tui/tests/editor_counts.rs:438 — "assert!(!all.contains("9 chars"), "{all}");"; crates/mu-tui/tests/editor_counts.rs:439 — "assert_eq!(row(&mut lower, 23), plain(80));" |  | 6 |
| Each count has one meaning | MET | crates/mu-tui/src/editor_counts.rs:43 — "words: text.split_whitespace().count(),"; crates/mu-tui/src/editor_counts.rs:103 — "CountLabels::Words => format!("{count} {}", if count == 1 { one } else { many }),"; crates/mu-tui/tests/editor_counts.rs:159 — "assert!(found.contains(wanted), "{wanted}: {found}");"; crates/mu-tui/tests/editor_counts.rs:168 — "assert!(found.contains(" 1 char · 1 word · 1 line · "), "{found}");" |  | 6 |
| The limit count is a percent of the draft limit | MET | crates/mu-tui/src/editor_counts.rs:111 — "let percent = match self.bytes.saturating_mul(100) / DRAFT_MAX {"; crates/mu-tui/tests/editor_counts.rs:179 — "("a".repeat(LIMIT - 1), "· 99% of 1 MiB "),"; crates/mu-tui/tests/editor_counts.rs:183 — "assert!(found.contains(wanted), "{wanted}: {found}");" |  | 6 |
| A text above the limit shows that it is not saved | MET | crates/mu-tui/src/editor_counts.rs:67 — "if over && !parts.contains(&CountPart::Limit) {"; crates/mu-tui/src/editor_counts.rs:98 — "CountPart::Limit if over => return NOT_SAVED.to_owned(),"; crates/mu-tui/tests/editor_counts.rs:196 — "over.contains(" 1048577 chars · 1 word · 1 line · over 1 MiB, not saved "),"; crates/mu-tui/tests/editor_counts.rs:209 — "found.ends_with(" 1048577 · over 1 MiB, not saved ─"),"; crates/mu-tui/tests/editor_counts.rs:270 — "for text in ["hello world".to_owned(), "a".repeat(LIMIT + 1)] {" |  | 6 |
| A narrow editor shortens the readout | MET | crates/mu-tui/src/editor_counts.rs:76 — "let mut left_out = [CountPart::Lines, CountPart::Words, last].into_iter();"; crates/mu-tui/src/editor_counts.rs:83 — "if profile.width_of(&text) < columns {"; crates/mu-tui/tests/editor_counts.rs:256 — "assert_eq!(found, wanted, "{columns} columns");" |  | 6 |
| Arrange mode hides the readout | MET | crates/mu-tui/src/view.rs:218 — "if !model.arranges() {"; crates/mu-tui/tests/editor_counts.rs:448 — "assert!(app.arranges() && !on.contains("chars"), "{on}");"; crates/mu-tui/tests/editor_counts.rs:452 — "assert!(off.contains(" 3 chars "), "{off}");" |  | 6 |
| The field show picks the counts | MET | crates/mu-config/src/layer.rs:515 — "show: CountPart::ALL.to_vec(),"; crates/mu-tui/src/editor_counts.rs:62 — "if settings.show.is_empty() {"; crates/mu-server/src/service.rs:414 — "editor_counts: proto::EditorCounts {"; crates/mu-cli/tests/config_store.rs:2882 — ""editor-counts.show = [\\"chars\\", \\"words\\", \\"lines\\", \\"limit\\"] # default","; crates/mu-tui/tests/editor_counts.rs:265 — "assert_eq!(found, format!("{} 2 words · 11 chars ─", plain(59)));"; crates/mu-tui/tests/editor_counts.rs:466 — "assert_eq!(row(&mut app, 23), format!("{} 3 chars ─", plain(70)));" |  | 6 |
| The field labels sets the words of the counts | MET | crates/mu-tui/src/editor_counts.rs:104 — "CountLabels::Letters => format!("{count}{letter}"),"; crates/mu-tui/src/editor_counts.rs:117 — "CountLabels::Letters \| CountLabels::Bare => percent,"; crates/mu-tui/tests/editor_counts.rs:287 — "assert!(found.ends_with(wanted), "{labels}: {found}");"; crates/mu-config/tests/layer.rs:192 — "assert_eq!(EditorCounts::default().labels, CountLabels::Words);" |  | 6 |
| A layer sets each field of the counts | MET | crates/mu-config/src/layer.rs:471 — "#[serde(default, skip_serializing_if = "Option::is_none")]"; crates/mu-server/src/store.rs:904 — "editor_counts: merged"; crates/mu-cli/tests/config_store.rs:2904 — ""editor-counts.show = [\\"lines\\"] # clients/devices/laptop.toml","; crates/mu-cli/tests/config_store.rs:2905 — ""editor-counts.labels = \\"letters\\" # clients/global.toml"," |  | 6 |
| A bad table of counts makes its layer bad | MET | crates/mu-config/src/layer.rs:618 — "if let Some(counts) = &layer.editor_counts {"; crates/mu-config/src/layer.rs:468 — "#[serde(deny_unknown_fields)]"; crates/mu-server/src/store.rs:549 — "return bad(&format!("{path}: {error}"));"; crates/mu-core/src/world/parse.rs:56 — "ConfigError::field(place, path, "is not a valid field or value")"; crates/mu-cli/tests/config_store.rs:2847 — "&["clients/global.toml", "editor-counts.show", "bytes"],"; crates/mu-cli/tests/config_store.rs:2859 — "&["clients/global.toml", "editor-counts.show", "chars"],"; crates/mu-cli/tests/config_store.rs:2871 — "&["clients/global.toml", "editor-counts.labels", "short"]," |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 6 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 6 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 6 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 6 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 6 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 6 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 6 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 6 |
| The joins of a rule | [{"file":"crates/mu-cli/tests/client.rs","test":"the_joins_of_a_rule"}] | covered | pass | 6 |
| No rule on the outer edge | [{"file":"crates/mu-cli/tests/client.rs","test":"no_rule_on_the_outer_edge"}] | covered | pass | 6 |
| A readout covers a join | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_readout_covers_a_join"}] | covered | pass | 6 |
| The color of the line | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_readout_has_the_line_style"}] | covered | pass | 6 |
| A layer styles the readout | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_readout_has_the_line_style"}] | covered | pass | 6 |
| The warning color | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_warning_has_the_warning_style"}] | covered | pass | 6 |
| A layer styles the warning | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_warning_has_the_warning_style"}] | covered | pass | 6 |
| An older server that sends neither table | [{"file":"crates/mu-cli/src/config_verb.rs","test":"tables_that_an_older_server_does_not_send_have_their_defaults"}] | covered | pass | 6 |
| The default readout | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"default_readout"}] | covered | pass | 6 |
| An empty editor | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"an_empty_editor_has_none"}] | covered | pass | 6 |
| No line below | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"no_line_below_takes_the_line_above"}] | covered | pass | 6 |
| No line at all | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"no_line_shows_none"}] | covered | pass | 6 |
| Two editors side by side | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"two_editors_side_by_side"}] | covered | pass | 6 |
| Two stacked editors | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_shared_line_is_the_upper_editors"}] | covered | pass | 6 |
| The upper editor is empty | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_shared_line_is_the_upper_editors"}] | covered | pass | 6 |
| A character of two bytes | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 6 |
| Two lines | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 6 |
| A wrapped line is one line | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 6 |
| A tab | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 6 |
| Only spaces | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"each_count_has_its_meaning"}] | covered | pass | 6 |
| Just below 1 percent | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 6 |
| Bytes and not characters | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 6 |
| One byte below the limit | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 6 |
| The largest text | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_is_a_percent_of_bytes"}] | covered | pass | 6 |
| One byte too many | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_text_over_the_limit_is_not_saved"},{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_look_of_a_text_over_the_limit"}] | covered | pass | 6 |
| The limit count is off | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_limit_count_off_still_warns"}] | covered | pass | 6 |
| Back below the limit | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_text_over_the_limit_is_not_saved"}] | covered | pass | 6 |
| 40 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 6 |
| An editor of 30 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 6 |
| An editor of 20 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 6 |
| No form fits | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 6 |
| Above the limit in 30 columns | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_narrow_editor_shortens_the_readout"}] | covered | pass | 6 |
| Enter and leave arrange mode | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"arrange_mode_hides_the_readout"}] | covered | pass | 6 |
| The defaults with their source | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_device_sets_the_count_list"}] | covered | pass | 6 |
| Two counts in another order | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"the_list_sets_the_order"}] | covered | pass | 6 |
| Off | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"an_empty_list_shows_nothing"}] | covered | pass | 6 |
| A change while the client runs | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_new_configuration_applies"}] | covered | pass | 6 |
| Letters | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"letters_and_no_labels"}] | covered | pass | 6 |
| No labels | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"letters_and_no_labels"}] | covered | pass | 6 |
| A device sets the list | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_device_sets_the_count_list"}] | covered | pass | 6 |
| An unknown count | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_count"},{"file":"crates/mu-config/tests/layer.rs","test":"an_unknown_count_is_bad"}] | covered | pass | 6 |
| A count twice | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_count_twice"},{"file":"crates/mu-config/tests/layer.rs","test":"a_count_twice_is_bad"}] | covered | pass | 6 |
| An unknown label form | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_label_form"},{"file":"crates/mu-config/tests/layer.rs","test":"an_unknown_label_form_is_bad"}] | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --test layer --locked` (round 6)
- exit 0: `cargo nextest run -p mu-config --test theme --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli -p mu-model -p mu-server --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --lib --bins --locked` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `cargo nextest run -p mu-cli --lib --bins --locked -E 'test(~tables_that_an_older_server_does_not_send_have_their_defaults)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_rule_on_the_outer_edge)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_joins_of_a_rule)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_count_twice)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_sets_the_count_list)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_count)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_label_form)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test layer --locked -E 'test(=a_count_twice_is_bad)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test layer --locked -E 'test(=an_unknown_count_is_bad)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test layer --locked -E 'test(=an_unknown_label_form_is_bad)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_narrow_editor_shortens_the_readout)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_new_configuration_applies)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_readout_covers_a_join)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_shared_line_is_the_upper_editors)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_text_over_the_limit_is_not_saved)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=an_empty_editor_has_none)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=an_empty_list_shows_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=arrange_mode_hides_the_readout)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=default_readout)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=each_count_has_its_meaning)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=letters_and_no_labels)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=no_line_below_takes_the_line_above)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=no_line_shows_none)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_limit_count_off_still_warns)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_limit_is_a_percent_of_bytes)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_list_sets_the_order)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_readout_has_the_line_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_warning_has_the_warning_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=two_editors_side_by_side)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=the_look_of_a_text_over_the_limit)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The read check of task 3.1 holds: guides/client.md lines 417 to 457 state the place, the meaning of each count, the text over 1 MiB, the narrow editor, the table and the theme parts.
- verify: The read check of task 3.2 holds: glossary.md line 204 states what the editor counts are and that they show on a line between two panes, beside their editor.
- verify: The other batches grade the remaining requirements. This batch read the code of D1 to D5 and found no departure from a decision.
- verify: In a terminal with too few rows for each pane and rule, the solver keeps the cells of a part and draws no rule before it (solve.rs lines 396 to 401). This change does not touch the solver, and the sentence about the rule between two parts is unchanged from the main spec, so it lowers no grade here.
- verify: This batch checked decision D4 against view.rs. The other batches check the rest of the decisions with their requirements, and batch 1 checks the read checks of tasks.md.
- verify: Each task in apply.json is done.
- verify: The two scenarios with a layer give the theme fields to the client in the configuration reply and write no clients/global.toml. The property a_checked_theme_reads_back_from_its_text in crates/mu-config/tests/theme.rs covers the check of a layer table and its way through the reply for each part.
- verify: No test sets a leader on editor-count or editor-count-over. The code refuses it, because Part::has_leader lists only the notice parts and system, and no scenario asks for it.
- verify: The test calls `render` on an empty reply and starts no older server. `show` passes the reply to `render` unchanged, and `a_device_sets_the_count_list` runs the whole verb against a server of this build.
- verify: unlisted-edge: a terminal whose width profile gives East Asian Ambiguous characters two cells. view.rs places the readout by the profile width of ` · ` but draws it with set_stringn, which gives `·` one buffer cell, so the buffer keeps one more line cell on the right for each separator. The rule character `─` is of the same class, and the rules already draw it as one cell there. No recorded run shows the result on such a terminal, so this is no finding.
- verify: The test a_wrong_type_or_field_is_bad asserts only that the parse fails. The file and the field in the notice for a wrong type or an unknown field come from parse.rs, read at head. No scenario states that case.
- verify: The defect of R-19 and R-20 is gone: counts_row asks that one line holds both ends of the editor, and by a hand trace of the solver the test a_column_line_is_not_the_line_of_an_editor puts a column line below an editor with no rule there.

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
| R-15 | 1 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: The readout changes no cell of a pane, only cells of a divider line. Enforced: `crates/mu-tui/src/view.rs`. Test: `default_readout`."] | resolved | resolved in round 5 from fixed ae453eeaf144702ab112ae2cfb0e68ce67ef8823 | 4 |  |  | I1 holds over each layout, size and text, and its test `default_readout` draws one layout that has a line below the editor. The solver can also put two panes together with no divider, and there a wrong row check would write on the next pane. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The configuration reply gets one message"],"`GetClientConfigResponse` gets the message `EditorCounts` with `repeated string show` and `string labels`."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.62 | The client can get a reply with an unknown count, a repeated count or an unknown label form, such as from a newer server. Neither a scenario nor `Not covered` says what the client then keeps, while the statusline keeps its last value and shows a notice. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"Words SHALL be the runs of characters between white space."] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.60 | A paste keeps a tab, and a text can hold a no-break space or another Unicode space. No scenario counts words between them, and the spec does not say which characters are white space. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The table is a table of a client layer"],"The names of the counts and of the label forms are checked as the segments of the statusline are"] | resolved | resolved in round 3 from fixed 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | `labels` is one word of a closed set; the closest pattern is the `Echo` enum (`ALL`, `name`, `named`, `TryFrom`), not the list check `Segment::check`. |
| R-19 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An editor shows the counts of its text"] | resolved | resolved in round 5 from fixed ae453eeaf144702ab112ae2cfb0e68ce67ef8823 | 4 |  |  | the requirement 'An editor shows the counts of its text' is PARTIAL: "The readout SHALL take no row and no cell from the text of an editor." Both scenarios hold. The sentence fails on the input of ver-1: in an 80 by 8 terminal with five rows of editors, the last row has no rule above it, and the readout of r4 is drawn over the text of r5. The check of the row in view.rs line 126 accepts a vertical divider. |
| R-20 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The readout sits on a divider line"] | resolved | resolved in round 5 from fixed ae453eeaf144702ab112ae2cfb0e68ce67ef8823 | 4 |  |  | the requirement 'The readout sits on a divider line' is PARTIAL: "The client SHALL show the readout at the right end of the divider line below its editor". The three scenarios hold. On the input of ver-1, no rule lies below r4, only one cell of a vertical divider. The readout of r4 is then drawn on the row of the editor r5 and not on a divider line. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261231-102948.108.yaml | e8adff7ed6c3130397cc7f40572ea8953616995f | sha256:c17da741bbf4e6c32ed914eeb0d3de84c9f04e7342d2cfdd2b59ce843d824c1e |
| crates/mu-cli/src/config_verb.rs | 7c5773863bcc0a5321aaff5afded20d9181ede79 | sha256:c7aac6512727c88d5ccc3f79100ef7b88420b97bffbdd2a04e2d4ba4d66ef7be |
| crates/mu-cli/tests/client.rs | 4270c7abeea958292718e7f68058cc2a90f6bc7f | sha256:9362641f02370763bbcd946c2ed1ec0cfe4df853281975b6fbe82284eb860f0f |
| crates/mu-cli/tests/config_store.rs | b3fc747bcc6fd07f0f5092d8dbaa23977eaa722b | sha256:4ffdc6eae149a4544f929e31b2fb7cdb9ccce82799b7be3dce8df491fedb7458 |
| crates/mu-config/src/label.rs | bca81be526186dc0d35d196c4e3161033fdebcf8 | sha256:1552d265770e009a94932fc070d6ff4abf76a352e2736be733b69ff3b9323ced |
| crates/mu-config/src/layer.rs | 36b17e3635a9eb5dfff56777b9241ce12376cb4b | sha256:628b3ff6b33fc7eb7227afbffd1412bf31a2e2afc61183881b47f6d0612db171 |
| crates/mu-config/src/lib.rs | a2901ff480a3a049dffd2aeaed955eac5e5bc3e6 | sha256:7a4be57aca8f8d15d06f096ff4b8d9e19c488f8ce69b5b97295143511f8e10ca |
| crates/mu-config/src/theme.rs | 92dd1ee27a6c7921f654a4da6117c420145f48bd | sha256:2f73fe82161d49415e6b174f618607041cf0b89eee1ec1320b6b3c90b93383ec |
| crates/mu-config/tests/layer.rs | 3ae79ba2c07d08d274914c6cc052722fbae1704c | sha256:127870a45fbe570d1ca70015689a04013b375d4ec9b27b88b53ddbf9c3fd49bc |
| crates/mu-config/tests/theme.rs | 385b18b3219aef149c4f16d7d949d84f185f3e6b | sha256:dbbd405a198ca6857a8f049b331978df7ef15f1f599b3d263312fcc30c20cd7b |
| crates/mu-model/src/configure.rs | 71dfc808faa4a6efe6e6c80ef1b1239359037ca8 | sha256:d87f0ca6c5b1987f66419ecb43589e3b20e638a91c2307904140495655dad36d |
| crates/mu-model/src/edge.rs | 55ca8e1ce49e6bf0ff728db7a48bcd58e2297f68 | sha256:a2731753636f925cc9f0536b370cbc7ab31fb2da3546524d1f00a9cd110b9495 |
| crates/mu-model/src/lib.rs | acbacca963f514e7dd34cc59040454d8c41f4e25 | sha256:1c65229e6f9fcdcb5a141417bd57ebd7b7ec7832213525c14d2ac1920b447e41 |
| crates/mu-model/src/state.rs | a06e49716193b1ef1b283c41c0b48228a0c012be | sha256:085e95bafcddb291d9b14bac0a00190f5a06a6af76af8c93c2b45fdde75cf6a2 |
| crates/mu-model/src/state/drafts.rs | f734b3a4d9edf939ed1ef17f1b76b5e205d611aa | sha256:cd366efd33761c24f5186a4855c0a5fe232da203147e812e0a51e2a8da682afa |
| crates/mu-model/tests/dividers.rs | 1b6daec32677159ddcfd3fe68929b602fa5b4140 | sha256:42eae2765b5ba449b5d01f31089f4d3b0995523081d1070ea616a256f292063c |
| crates/mu-proto/proto/mu/v1/portal.proto | 06a151f717d271d89e4bba9d3e747f52e1caead1 | sha256:c01d92ec38117c3fca6b52f992c72e3fde21687c2abb1ba1b76f1fc7915a0918 |
| crates/mu-server/src/service.rs | 0d470e617a0c7b99ad59e7d59739bd5a8ce58ad8 | sha256:383724ad29b5c9267f932776f3acf3509d9877d690dc7d8a02e98f9d1e34a375 |
| crates/mu-server/src/store.rs | 75e4ecd6f2978667798091cd1bfc370b066b5384 | sha256:189183a85ee48c4d7ce3ff514140cd5b445031823861041d7b7b0a8d4e28da9e |
| crates/mu-tui/src/completion.rs | c19fb064c16491330d957eef5505e189c096776a | sha256:e72a305faa59b4d17f44f11d2fcee23758cad7054c60af7c555ec398c534dcfa |
| crates/mu-tui/src/drafts.rs | f0fe7fce3216d27bc0ce2ff1dc041b587ed84773 | sha256:72ad45bcfc015bd328946412b7d4b24373bcae18102117e24d33503264e18290 |
| crates/mu-tui/src/editor.rs | 2f2709c1fa888d78012387dc25af5badef5f5141 | sha256:88c5230d863bda8ff36cca80939ac3ae33d13b0aaff42aaa117b78a2985af7af |
| crates/mu-tui/src/editor_counts.rs | 59c9a1d125204fff412497643eb7d6d0ff680db1 | sha256:8d7848b8ffa84891a43a210cb3a622ec9788e576fcfbc5f77f3ffd9acd3efa00 |
| crates/mu-tui/src/lib.rs | d771e5d68555b799c9ff73994a2a7f119d6dcd87 | sha256:dbe619cd56b9fe8d037ccb9cd030c3faf9428691724d348a463efdbd5e5f200b |
| crates/mu-tui/src/statusline.rs | bfccaa13110ef3ff9db2ec869f0ffa1a81818183 | sha256:9a57337cedcb5783a4657a45c00431cddad0b55dcec3af24d6d757c7f0ffeb1b |
| crates/mu-tui/src/update.rs | 3031e55e9729cdb395ed2fc782907d518d18593b | sha256:e72a305faa59b4d17f44f11d2fcee23758cad7054c60af7c555ec398c534dcfa |
| crates/mu-tui/src/view.rs | c19d1a2b06ce434532dfb824d32ab6b7d20c838d | sha256:eb1274beec98fdb7e418e03bb630fec5011a222497f05ea5b4c2c1761becc17c |
| crates/mu-tui/tests/editor_counts.rs | 57bff5b67ed7fd2da2c2c689e6403ab9ea934fbb | sha256:c68f75feff2b9032a05c2fe09bad5fa7415d02b6e52a005773a65acab1961f17 |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | fc51511213b815afe5d0723b26661ac0bf79f06a | sha256:9713b87c29a3e061368596e26feab327aa2ec39d0dbd782bdfcbe0981ef0ba38 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_warning_alert.snap | 40ef69600f20e8ccbc3ed38c1d9e198fd70882a1 | sha256:0db9ac649394805274e974574fd861ea16cc6cb3f42898b1396eaf2e0041876b |
| crates/mu-tui/tests/snapshots/editor_counts__the_look_of_a_text_over_the_limit.snap | 4b3b67bea90ed2105430ac33ac8a831096bb4269 | sha256:52779f1e66a919c8c41609e9f15c4a6b2d29158f6f6f7fbfda336d2090b2e866 |
| crates/mu-tui/tests/snapshots/history_search__the_look_of_the_history_search.snap | fe56f7e86d6a6f31cc0730e29ad9d09160d61977 | sha256:8cb41d87cef3489a92359296681f7e6e7b24c86737c96fb73a95cd595e9c4292 |
| crates/mu-tui/tests/snapshots/question__the_box_on_40_columns.snap | fecbb7040e66c47748588b38f1bb456437fa3bf0 | sha256:c3d6a7a4f1b6352147cdf39ae50f2eafb515fa2b054946f52e10f0ff2dfe8601 |
| crates/mu-tui/tests/snapshots/question__the_box_on_80_columns.snap | 0b9d1f4c48ca7dc823025b9264a7fa8de14ee3cc | sha256:8f2a8a7404cea8fdb9c9215b7a14e6d7561dc3a1b55272f940c18c3ec5d26544 |
| docs/src/content/docs/decisions/client-chrome.md | 566c80c5a9bc082ba7efacc34acb4aed41c942bc | sha256:d69cf22b67241e31a17c901f48eeca7830d7418ad75b7fb8a4b54d27de681cab |
| docs/src/content/docs/glossary.md | 7fc89b8d4dd1649a1c6844ce191470fbd8f75bad | sha256:59883a9ebab020b49a959431e835dd07668b7ed028f1f347326cfa7ed92e17f7 |
| docs/src/content/docs/guides/client.md | 64ab9c27943869e0f6d785056701092efa8ef383 | sha256:86bd915ac3188f1219a7c1b95296a4e7ca614aca59c93807ca3246f3315e3ff7 |
| openspec/changes/editor-counts/.openspec.yaml | ba3096cab7527fe39a9450d3c26c97bb20dd03d7 |  |
| openspec/changes/editor-counts/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/editor-counts/design.md | aeedcae20c923d368155fc00dda436e05b4f1a56 |  |
| openspec/changes/editor-counts/explore.md | 61835381b249d48029276563709bc8c2ac68ac82 |  |
| openspec/changes/editor-counts/proposal.md | acfb812bf6b180548460c9b5e344193776ec5644 |  |
| openspec/changes/editor-counts/specs/client-config/spec.md | 4259dcc8c225608cdca8c50230c8b8993ded9689 |  |
| openspec/changes/editor-counts/specs/client-layout/spec.md | 8d8c862667403a785cc06e682a9dc97a84914ef4 |  |
| openspec/changes/editor-counts/specs/client-theme/spec.md | 1a1e2aabcb66b0048076c118dbd06f1bf2c8f6b5 |  |
| openspec/changes/editor-counts/specs/config-store/spec.md | 338ddde215a3ac40d462b3a66a9a004340c06da8 |  |
| openspec/changes/editor-counts/specs/editor-counts/spec.md | 5240d91a0436925fb6b6711de6c2c3b6d9788a06 |  |
| openspec/changes/editor-counts/tasks.md | sha256:11df1d3f4234d5e7e7e6e7f84e7987d20195ae76003313f971b48582bc6ef80c |  |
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
