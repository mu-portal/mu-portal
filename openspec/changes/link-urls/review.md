---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-27T20:38:15+00:00
head: a52a9cd8b0c53a45b71113012cc58ce3a1e7a820
round: 6
next_id: 20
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
| R-19 | verify | blocker | in-change | ver-1.1: The property test `each_target_is_printable_and_short` never runs. It has no `#[test]` attribute, and `proptest!` only copies the attributes that a function has. So it compiles as a plain function that nothing calls, and invariant I1, which names it as its test, has no property test. The two other functions of the same block have the attribute.; ver-2.1: The property test `each_target_is_printable_and_short` never runs, because it has no `#[test]` attribute. The macro `proptest!` copies only the attributes that the function has, so this one becomes a plain function that nothing calls. It is the test that I1 of the design names, so no run checks I1 on any text.; ver-3.1: The property test `each_target_is_printable_and_short` has no `#[test]` attribute, so no test run executes it. The macro `proptest!` copies only the attributes that a function has, and the two functions above it in the block have `#[test]`. The function is the only test that design.md names for I1, so nothing checks I1 on any text, and task 1.1 asks for it. | crates/mu-model/src/links.rs:345 — "fn each_target_is_printable_and_short(" | ver-1.1: Put `#[test]` above `fn each_target_is_printable_and_short` in the `proptest!` block of `crates/mu-model/src/links.rs`. Then make sure that the output of `cargo nextest run -p mu-model --locked` names the test and that it passes.; ver-2.1: Put `#[test]` on the line above `fn each_target_is_printable_and_short(` in crates/mu-model/src/links.rs. Then run `cargo nextest run -p mu-model --locked` and make sure that its output lists the test.; ver-3.1: Put `#[test]` above `fn each_target_is_printable_and_short` in crates/mu-model/src/links.rs, run `cargo nextest run -p mu-model --locked`, and make sure that the list of the run names the test and that it passes. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 1d5554a3e6cfe1930d4919359517aa6f362805f7 | 00f2590b6892fa9d2b4602731757bd91c8e636abee97264a12db3d474009c87e | 931d9b97c41d | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 5361cacc3d31b197582f8758f5a7a6d2ad7f2935 | ad2770d1dad2e529af2aa311e15449e54b61072a23e99845576b770a330ee380 | 35c96b785623 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 3d7f7f4e36f13bbd225d38a18e819783c97cc11f | e0fae90012a18b3ad387db2802d948536c4a13f44bb7622bae4983d234b9a8df | 35c96b785623 | changes-requested | 4 | 0 | 0 | 13 |  |
| 4 | implementation | retry | 269b002d0879d9fd0e4b6647878f57bf3eadf40b | c666ff5943d4a659119dbe106a29661eba43c882f5f8ffcfe2348bddfd469972 | 35c96b785623 | changes-requested | 1 | 0 | 1 | 3 |  |
| 5 | implementation | retry | 2615b67fbaee42c2641396a941d91b1fa744cb20 | 5465b32da2cccc17600842aed62a9f28d5261fb8ebc2527e77d0d6fef694292e | 35c96b785623 | changes-requested | 0 | 0 | 2 | 0 | escalated: the operator picks spec, code or test |
| 6 | implementation | pass | a52a9cd8b0c53a45b71113012cc58ce3a1e7a820 | 831e24ea7c2b3459494f4cfdd535a417207728f2bbc5f2781fd79440e5145b18 | 35c96b785623 | changes-requested | 1 | 0 | 0 | 2 | The operator approved a sixth round after the fix of R-16 and R-18 |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each part of the chrome has a style | MET | crates/mu-tui/src/pane.rs:1013 — "let style = link_at(offset).map_or(own, \|_\| over(link_style, own));"; crates/mu-config/src/theme.rs:566 — "(Part::TabFocus, style("#61afef", true, false)),"; crates/mu-cli/tests/client.rs:4018 — "look.fg == ACCENT && look.bold"; crates/mu-cli/tests/client.rs:4068 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:4092 — "looks.iter().all(\|look\| look.fg == rgb(168, 157, 141)),"; crates/mu-cli/tests/client.rs:4137 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))" |  | 6 |
| A link has a style | MET | crates/mu-config/src/theme.rs:588 — "..style("#56b6c2", false, false)"; crates/mu-config/src/theme.rs:246 — "Self::NoticeInfo \| Self::NoticeWarning \| Self::NoticeError \| Self::System"; crates/mu-tui/src/pane.rs:881 — "fn over(link: Style, own: Style) -> Style {"; crates/mu-tui/src/pane.rs:1048 — "cell.set_style(Style::default().fg(Color::Rgb(red, green, blue)));"; crates/mu-cli/tests/config_store.rs:1891 — ""theme.link.fg = \\"#56b6c2\\" # default","; crates/mu-cli/tests/config_store.rs:1900 — "bad_theme("[theme.link]\\nleader = \\"x\\"\\n", "theme.link.leader").await;"; crates/mu-tui/tests/links.rs:562 — "assert_eq!(style_of_the_link(&screen), (blue, Modifier::UNDERLINED));"; crates/mu-tui/tests/links.rs:574 — "assert_eq!(style_of_the_link(&screen), (Color::Red, attributes));"; crates/mu-tui/tests/links.rs:583 — "(Color::Green, Modifier::empty())"; crates/mu-tui/tests/links.rs:680 — "(Color::Rgb(0, 0, 7), Modifier::empty())" |  | 6 |
| A URL in a line is a link | MET | crates/mu-model/src/links.rs:88 — "while let Some(range) = next_url(&finder, start, from) {"; crates/mu-model/src/links.rs:70 — "let with_slash = format!("{}/{fragment}", &text[from..range.end]);"; crates/mu-tui/src/pane.rs:1008 — "let links = RowLinks::new(&shown.urls, row.start..row.end, prefix, &mut state.links);"; crates/mu-tui/src/pane.rs:898 — "format!("{prefix}-{start}-{:x}", KEY.hash_one(target))"; crates/mu-tui/src/links.rs:125 — "Some(format!("\\x1b]8;id={id};{url}\\x1b\\\\"))"; crates/mu-tui/tests/links.rs:342 — "(MAP.to_owned(), Some(MAP.to_owned())),"; crates/mu-tui/tests/links.rs:362 — "ids[0].len() == 1 && ids[0] == ids[1] && !ids[0][0].is_empty(),"; crates/mu-tui/tests/links.rs:406 — "assert_eq!(screen.urls(1), [pair(two, two)]);"; crates/mu-tui/tests/links.rs:510 — "assert!(ids.len() == 2 && ids[0] != ids[1], "{ids:?}");" |  | 6 |
| A link does not change its line | MET | crates/mu-tui/src/pane.rs:542 — "copy.push_str(text.get(start..end)?);"; crates/mu-tui/src/pane.rs:600 — "wrap(&shown.text, width, &self.caps.profile, &mut rows);"; crates/mu-tui/tests/links.rs:543 — "assert_eq!(pane.release().as_deref(), Some(line));" |  | 6 |
| Only a safe URL is a link | MET | crates/mu-model/src/links.rs:29 — "let safe = matches!(url.scheme(), "http" \| "https")"; crates/mu-model/src/links.rs:30 — "&& url.as_str().len() <= TARGET_MAX"; crates/mu-model/src/links.rs:91 — "if is_cut && !rest.contains(char::is_whitespace) {"; crates/mu-tui/src/links.rs:113 — "plain.set_symbol(if grapheme.contains(char::is_control) {"; crates/mu-tui/tests/links.rs:435 — "assert_eq!(shown(80, 1, &[line]).urls(0), []);"; crates/mu-tui/tests/links.rs:442 — "assert_eq!(screen.urls(0), [pair(url, "https://example.com/caf%C3%A9")]);"; crates/mu-tui/tests/links.rs:450 — "assert_eq!(screen.urls(0), [pair(&longest, &longest)]);"; crates/mu-tui/tests/links.rs:531 — "assert_eq!((shown, screen.all_urls()), (true, vec![]));"; crates/mu-model/src/links.rs:234 — "assert_eq!(found(&text), [], "{text:?}");" |  | 6 |
| A picture is a link to its URL | MET | crates/mu-tui/src/pane.rs:981 — "draw_placeholders(image, row.start, id, at, width, buf);"; crates/mu-tui/src/pane.rs:1048 — "cell.set_style(Style::default().fg(Color::Rgb(red, green, blue)));"; crates/mu-tui/src/modal.rs:490 — "if split(cell.symbol()).1.starts_with(PLACEHOLDER) {"; crates/mu-tui/tests/links.rs:674 — "assert_eq!(screen.ids(0), screen.ids(1));"; crates/mu-tui/tests/links.rs:691 — "assert_eq!(screen.urls(0), [pair(PICTURE, PICTURE)], "{owner:?}");"; crates/mu-tui/tests/links.rs:700 — "assert_eq!(screen.all_urls(), []);"; crates/mu-tui/tests/pictures.rs:658 — "assert_eq!((red, rig.ids()), (true, vec![256]));" |  | 6 |
| Lines show their source | MET | crates/mu-model/src/convert.rs:67 — "walk(input, &SCREEN, &mut converter);"; crates/mu-model/src/text.rs:94 — "let prefix = if index == 0 { "> " } else { "  " };"; crates/mu-model/src/state/lines.rs:416 — "_ => clean_styled(text),"; crates/mu-tui/src/window.rs:138 — "LineKind::System \| LineKind::Notice(_) \| LineKind::Echo(_) => true,"; crates/mu-tui/src/links.rs:113 — "plain.set_symbol(if grapheme.contains(char::is_control) {"; crates/mu-tui/src/links.rs:124 — "let url = targets.get(id)?.as_str();"; crates/mu-tui/tests/app.rs:325 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:345 — ""hi there\\u{fffd}\\u{fffd}\\u{fffd}~\\u{a0}.","; crates/mu-tui/tests/app.rs:657 — "(vec![(Color::Red, Modifier::BOLD); 3], plain(6))"; crates/mu-tui/tests/app.rs:669 — "assert_eq!(rows(&mut app), ["before", "abc"]);"; crates/mu-tui/tests/status_column.rs:303 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);"; crates/mu-tui/tests/status_column.rs:264 — "[row(BAR, support::system("connected"))]"; crates/mu-tui/tests/links.rs:239 — "prop_assert!(url.is_empty() \|\| targets.iter().any(\|target\| target == url), "{}", url);" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 6 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 6 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 6 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 6 |
| The default of a link | crates/mu-cli/tests/config_store.rs: the_default_of_a_link | covered | pass | 6 |
| A link in a line with no style | crates/mu-tui/tests/links.rs: a_link_in_a_line_with_no_style | covered | pass | 6 |
| A link in a colored line | crates/mu-tui/tests/links.rs: a_link_in_a_colored_line | covered | pass | 6 |
| A layer styles a link | crates/mu-tui/tests/links.rs: a_layer_styles_a_link | covered | pass | 6 |
| A leader on a link | crates/mu-cli/tests/config_store.rs: a_leader_on_a_link | covered | pass | 6 |
| A URL in a line | crates/mu-tui/tests/links.rs: a_url_in_a_line | covered | pass | 6 |
| A URL that wraps | crates/mu-tui/tests/links.rs: a_url_that_wraps | covered | pass | 6 |
| Two lines with the same URL | crates/mu-tui/tests/links.rs: two_lines_with_the_same_url | covered | pass | 6 |
| Another URL in the same cells | crates/mu-tui/tests/links.rs: another_url_in_the_same_cells | covered | pass | 6 |
| One URL two times in a line | crates/mu-tui/tests/links.rs: one_url_two_times_in_a_line | covered | pass | 6 |
| Two panes with the same line | crates/mu-tui/tests/links.rs: two_panes_with_the_same_line | covered | pass | 6 |
| Another URL in the unfinished line | crates/mu-tui/tests/links.rs: another_url_in_the_unfinished_line | covered | pass | 6 |
| The unfinished line has a link | crates/mu-tui/tests/links.rs: the_unfinished_line_has_a_link | covered | pass | 6 |
| The copy of a line with a link | crates/mu-tui/tests/links.rs: the_copy_of_a_line_with_a_link | covered | pass | 6 |
| Another scheme | crates/mu-tui/tests/links.rs: another_scheme | covered | pass | 6 |
| A letter outside ASCII | crates/mu-tui/tests/links.rs: a_letter_outside_ascii | covered | pass | 6 |
| A control character in a URL | crates/mu-tui/tests/links.rs: a_control_character_in_a_url | covered | pass | 6 |
| A hidden character in a URL | crates/mu-tui/tests/links.rs: a_hidden_character_in_a_url | covered | pass | 6 |
| A link of the game | crates/mu-tui/tests/links.rs: a_link_of_the_game | covered | pass | 6 |
| The longest link | crates/mu-tui/tests/links.rs: the_longest_link | covered | pass | 6 |
| A URL at the end of the searched text | crates/mu-tui/tests/links.rs: a_url_at_the_end_of_the_searched_text | covered | pass | 6 |
| A drawn picture | crates/mu-tui/tests/links.rs: a_drawn_picture | covered | pass | 6 |
| A picture that failed | crates/mu-tui/tests/links.rs: a_picture_that_failed | covered | pass | 6 |
| A drawn picture under a modal | crates/mu-tui/tests/pictures.rs: a_drawn_picture_under_a_modal | covered | pass | 6 |
| A picture with a long URL | crates/mu-tui/tests/links.rs: a_picture_with_a_long_url | covered | pass | 6 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 6 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 6 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 6 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 6 |
| A line of the game that copies a system line | crates/mu-tui/tests/status_column.rs: a_game_copies_a_system_line | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-model --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 6)
- exit 0: `cargo nextest run -p mu-config -p mu-cli --locked` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_of_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_in_a_line_with_no_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_in_a_colored_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_layer_styles_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_on_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_in_a_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_that_wraps)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=two_lines_with_the_same_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_url_in_the_same_cells)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=one_url_two_times_in_a_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=two_panes_with_the_same_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_url_in_the_unfinished_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_unfinished_line_has_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_copy_of_a_line_with_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_scheme)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_letter_outside_ascii)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_control_character_in_a_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_hidden_character_in_a_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_of_the_game)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_longest_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_at_the_end_of_the_searched_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_drawn_picture)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_picture_that_failed)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test pictures --locked -E 'test(=a_drawn_picture_under_a_modal)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_picture_with_a_long_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_a_system_line)'` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_of_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_in_a_line_with_no_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_in_a_colored_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_layer_styles_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_on_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_in_a_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_that_wraps)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=two_lines_with_the_same_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_url_in_the_same_cells)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=one_url_two_times_in_a_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=two_panes_with_the_same_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_url_in_the_unfinished_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_unfinished_line_has_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_copy_of_a_line_with_a_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_scheme)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_letter_outside_ascii)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_control_character_in_a_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_hidden_character_in_a_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_of_the_game)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_longest_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_at_the_end_of_the_searched_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_drawn_picture)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_picture_that_failed)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test pictures --locked -E 'test(=a_drawn_picture_under_a_modal)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_picture_with_a_long_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_a_system_line)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The sentence "only `modal-backdrop` and `link` add to them" leaves out `arrange-content` and `arrange-drop`. Another requirement of the current client-theme spec says that these two add to each cell that they cover, and the guide names all four. The gap is older than this change, so it lowers no grade.
- verify: The read check of task 4.1 holds. The part Links of the guide says that the terminal opens a link, names Cmd and a click for Ghostty and Rex on macOS, limits links to http and https, and shows the table [theme.link].
- verify: ver-1 is about the test of a requirement of batch 2. It lowers no grade of this batch.
- verify: unlisted-edge: a layer that sets `fg = "default"` for the part `system` gives a link in a system line the color of the part `link`, because the code takes the color of the terminal as no color of the line.
- verify: ver-1 lowers no grade: each scenario of 'Only a safe URL is a link' has another test that runs and fails without its behavior. The code of the finder enforces I1.
- verify: verification-runs.txt gives exit codes only, so it does not show that each_target_is_printable_and_short was left out. The missing attribute at head and the source of proptest 1.12.0 show it. Clippy with -D warnings can be expected to report an unused function, but the run of `mise run check` has exit code 0. This review did not find out why.
- verify: unlisted-edge: a whole URL inside the first 8 KiB gets no link if the limit cuts the text and no whitespace follows the URL before the limit. D2 step 1 decides this for the last word.
- verify: unlisted-edge: linkify ends a URL with a path at an ASCII space or U+00A0, but not at another space such as U+3000, so the text after U+3000 goes into the link.
- verify: ver-1 does not lower the grade of this batch: no scenario of 'Lines show their source' relies on that test. It bears on I1 and on the requirement 'Only a safe URL is a link', which another batch grades.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A picture is a link to its URL"],"The link SHALL NOT change the style of a placeholder cell."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The mark in front of a placeholder hides it from `add_style`, which knows a picture cell only by the first character of its symbol. A backdrop or an arrange part with a color then overwrites the image id, so the link changes the style of the cell and the picture breaks. No decision or task changes `add_style`. |
| R-2 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Reuse"],"The bytes of a frame in a test: `Recorder` in `crates/mu-tui/tests/screen.rs`."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | pap-2: The design cites `Recorder` in `tests/screen.rs` for the bytes of a frame. It is defined in `tests/support/mod.rs`, and it logs each draw of cells as the one word `cells`. A test on it cannot tell which characters are inside a link, which the scenarios ask.; pfi-4: `Recorder` keeps no symbol of a drawn cell, so its log is not the bytes of a frame: a mark or sequence left in a symbol never shows there. It also lives in `tests/support/mod.rs`. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The link on the screen"],"Then leave the hash out of the `id` for a moment, and make sure that \\"Another URL in the same cells\\" fails."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The red check of task 2.2 cannot go red. Two finished lines have different numbers, so their ids differ with no hash. Only an unfinished line keeps its number and start byte while its URL changes, and no scenario or test uses that input. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A URL in a line is a link"],"Two URLs in the lines on the screen SHALL NOT have the same `id`."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | ped-2: The unfinished line has no number, and D4 builds the id from the number of the line. If the code takes a fixed number, or the end of the pane at the time of the copy, the unfinished line can share the id of a finished line with the same URL, for example after an echo that does not end it.; ped-3: The uniqueness of the id is a SHALL NOT over all lines on the screen, but it is no invariant of the design, and the one planned scenario changes only the line number. An id without the pane or without the start byte passes every planned test. PaneState has no pane id today, so the pane part is easy to lose. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/modal.rs",489] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | ped-4: add_style finds a placeholder by the first character of the symbol. With a mark in front, it finds none, so a modal backdrop or arrange mode sets the foreground color of the picture cell and the terminal loses the image id. No decision or task names this reader. If the test helper takes the marks off before the test calls lay_backdrop, a_backdrop_keeps_the_image_id still passes.; pfi-3: A marked placeholder no longer starts with PLACEHOLDER, so `add_style` lays a modal backdrop over its foreground color, which is the image id. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/output-pane/spec.md","Requirement: Only a safe URL is a link"],"The pane SHALL look for URLs in the first 8 KiB of a line only, and a URL that this limit cuts SHALL have no link."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | No planned test puts an input on byte 8,192 itself. A game line can have 64 KiB, so a multi-byte character can lie across the limit, and a slice there panics. A cut directly after a `.` inside a URL is a second input: linkify ends the link before the `.`, so a check of the link end against the cut end lets a shortened URL through. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: Only a safe URL is a link"],"a URL whose encoded form is longer than 1,900 bytes"] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The limit of 1,900 bytes is on the encoded form, but the boundary scenario names only a URL of 1,900 and of 1,901 bytes. For an ASCII URL the two forms have the same length, so a finder that measures the text as sent passes. A URL of 700 letters `é` then gives a target of over 4,000 bytes, and Ghostty drops it. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: No link is open after a draw."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | I3 has no test for a draw that fails after the opening sequence. The inner backend can return an error in the middle of a draw, and a panic of another task can run `leave` then. `leave` writes no closing sequence, so a terminal can keep the link open for the text after the exit. The same edge has a test for the synchronized update. |
| R-9 | 1 | 3 | should-fix | deviates-design | drift | ["path","crates/mu-server/src/images.rs",176] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  | scope? in-change 0.62 | The new finder repeats the bounded URL search of the server (8 KiB cut, `LinkKind::Url`, the rule for the last word of a cut text), and the later merge has no issue or task. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Risks / Trade-offs"],"The helper of the tests takes the mark off, as the backend does."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | pfi-2: The design has the backend and a test helper each take the mark off a symbol, so the mark format gets two readers that can change apart.; pap-3: The mitigation for tests that read a buffer names a test helper that no task changes. Several readers exist, such as `untrimmed` of the support module, and it also takes the width of the symbol, which the mark changes. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/output-pane/spec.md","Requirement: A picture is a link to its URL"],"The rules for the scheme, the encoded form and the length of a link SHALL apply to that URL."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  |  | The server takes the URL of a picture up to 2,048 bytes, and a link stops at 1,900 bytes of the encoded form. A picture whose URL is between the two is drawn with no link, and no scenario shows it. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"A frame that draws only a part of a link leaves no cell with a wrong link."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  | severity? should-fix 0.60 | The second goal of the design holds for any two frames, but no invariant line names it, and the planned tests use only a few fixed frames. Wide characters make it harder: the ForcedWidth branch of the diff does not write the second cell of an old wide character again. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: What makes a link"],"`clean` puts U+FFFD in the place of a control character, and with it the target is not the URL that the game sent."] | resolved | resolved in round 3 from fixed 447f451f8216d466690e2c8772aa3ba260c5c48e | 1 |  | severity? should-fix 0.71 | A URL with a hidden character, such as U+202E, is in no scenario and not under Not covered. The pane removes the character, so a text link goes to a URL that the game did not send, which is the reason D2 gives to refuse U+FFFD. The URL of an image line still holds the character, so a picture and its text row can get different targets. |
| R-14 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: Two URLs in the lines on the screen never have the same `id`. Enforced: `crates/mu-tui/src/links.rs`."] | resolved | resolved in round 4 from fixed c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  | severity? should-fix 0.78 | ver-1.1: I4 names crates/mu-tui/src/links.rs as the place that keeps the ids of two URLs apart. That file takes any id as a string and builds none. The pane, the line, the start byte and the hash go into the id in link_prefix and link_id of crates/mu-tui/src/pane.rs, so the Enforced path of I4 is wrong. The code itself keeps the ids apart.; ver-2.2: I4 names `crates/mu-tui/src/links.rs` as the place that keeps the ids of two URLs apart. That file only reads and writes a given id. `link_prefix` and `link_id` in `crates/mu-tui/src/pane.rs` build the id from the pane, the line, the start byte and the hash.; ver-3.1: I4 names crates/mu-tui/src/links.rs as the place that keeps two URLs from sharing an id, but that file only stores and looks up ids that it is given. link_prefix and link_id in crates/mu-tui/src/pane.rs build the id from the pane, the line, the start byte and the hash. |
| R-15 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/links.rs",70] | resolved | resolved in round 4 from fixed c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  | severity? should-fix 0.77 | A URL with a fragment directly after its host loses the fragment. For `https://example.com#rules`, linkify ends the link before `#`, so the cells of `#rules` are in no link and the link opens `https://example.com/`. The checks of D2 then see only the short URL: `https://example.com#a` BEL `b` and a fragment of 2,000 letters also get a link, where the spec asks for plain text. |
| R-16 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A URL in a line is a link"] | resolved | resolved in round 6 from fixed 0d306c74f78bdba708de85850a179a52c749adda | 5 |  |  | the requirement 'A URL in a line is a link' is PARTIAL: The spec says: "Each row that holds a part of the URL SHALL have the link of the whole URL". For the line `https://example.com#rules`, linkify ends the URL before `#`, so `#rules` is in no link and the link opens `https://example.com/`. All eight scenarios hold and have a test that proves them. See ver-1. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Only a safe URL is a link"] | resolved | resolved in round 4 from fixed c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  |  | the requirement 'Only a safe URL is a link' is PARTIAL: The spec says: "The pane SHALL show these as plain text with no link", and names a URL that holds a control character and one over 1,900 bytes. For the line `https://example.com#a` BEL `b`, the finder checks only `https://example.com`, so that part gets a link. A fragment of 2,000 letters gives the same result. All seven scenarios hold and have a test that proves them. The cause is the one of ver-1. |
| R-18 | 4 | 6 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/links.rs",68] | resolved | resolved in round 6 from fixed 0d306c74f78bdba708de85850a179a52c749adda | 5 |  | severity? should-fix 0.83 | The second search for a fragment loses the single quote in front of the URL, so it does not stop at the closing quote. For the line `'https://example.com#a','https://example.org/b'`, one link covers `https://example.com#a','https://example.org/b`. The second URL then opens example.com, and the cells `','` are in a link. With `https://example.com/#a` in the same line, linkify stops at the quote and gives two links. |
| R-19 | 6 | 6 | blocker | in-change | false-test | ["path","crates/mu-model/src/links.rs",345] | fixed | 357283c864ebbf15af7785536c33ab1bd5ba8954 | 6 |  |  | ver-1.1: The property test `each_target_is_printable_and_short` never runs. It has no `#[test]` attribute, and `proptest!` only copies the attributes that a function has. So it compiles as a plain function that nothing calls, and invariant I1, which names it as its test, has no property test. The two other functions of the same block have the attribute.; ver-2.1: The property test `each_target_is_printable_and_short` never runs, because it has no `#[test]` attribute. The macro `proptest!` copies only the attributes that the function has, so this one becomes a plain function that nothing calls. It is the test that I1 of the design names, so no run checks I1 on any text.; ver-3.1: The property test `each_target_is_printable_and_short` has no `#[test]` attribute, so no test run executes it. The macro `proptest!` copies only the attributes that a function has, and the two functions above it in the block have `#[test]`. The function is the only test that design.md names for I1, so nothing checks I1 on any text, and task 1.1 asks for it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261227-140354.548.yaml | 1a211b9d6539e7e2d12ee89dc2b10723251419b7 | sha256:b0d5264c1750ca18b2548d3821c1659ca07a7f35ebfe9b92f70ab4b6a8857d06 |
| Cargo.lock | 324e4558bea848f1ceda5fabf5a1ebb7e5d78401 | sha256:c65656bc217d3d8b5ab4454274652c8f3f327e9cc7c4b892ea3055f0937f8846 |
| crates/mu-cli/tests/client.rs | e32a35d6dc8ca5a9102e1c3d23750d5a2fcbc5a6 | sha256:c76072039f7e8049bf849b2032d5d7d6e278f4db2852594f8aca932c77dc1677 |
| crates/mu-cli/tests/config_store.rs | 09ac0d12e82a965d360e3ca4e6af13cbf9da1a34 | sha256:e6c3b0956f2b5510c522ac2d0e4d758f3af24f9d7b56b73483d9f0bc7c6d2794 |
| crates/mu-cli/tests/workspace_boundary.rs | 3cbd5c7e7054e1772f592f789d63105b450756fa | sha256:b93fc015c18d5454b41d7a5ec95d5263c025b94ff35922db2a61a165f93408f8 |
| crates/mu-config/src/theme.rs | 597877e94206dc4b9a2f93fb4f9b15dea5b101a8 | sha256:06919e913b1f1dc9fd44ceeef1ef34d9425de5f4dbb1943d18ec5cb34d47cc83 |
| crates/mu-config/tests/theme.rs | 0f026058af5ff19f4c814d308b59e277c5fc1f12 | sha256:524e70f9bbd419dd9451a6ae68f7deea1bf4f2a7cbe30a96502c1c14bd1fded0 |
| crates/mu-model/Cargo.toml | cb711ded2dc5bb2e00fac92574479682edf7eb50 | sha256:29413ddd8b62ac325d76be856aab4f1b69085a3cf74ec083c767cfb4342b2943 |
| crates/mu-model/proptest-regressions/links.txt | 3406443fdbe0e4000e777f91c53519b702494754 | sha256:0f51786fba5adf17aa922c2434a2449601b6e45dcc2952244c1feb48fc879509 |
| crates/mu-model/src/lib.rs | 7917333a624b11ea3a09596f6920412783be9285 | sha256:6f8058c303ec61569043a9d6838dacc492428bbea20213b5037e1d1d10414e25 |
| crates/mu-model/src/links.rs | 10d1d0bc626bb0ff694bddd96b2c257acfe15926 | sha256:86efc2fbb59fb77d77c7f614732882b7fbab4cb9eb17c65e233ef36b48db300a |
| crates/mu-tui/src/lib.rs | 68df0cbe12570d6635dec1ae01ec96e81c503514 | sha256:6f8058c303ec61569043a9d6838dacc492428bbea20213b5037e1d1d10414e25 |
| crates/mu-tui/src/links.rs | 8286d1e47edecd41c4f069f7746b7efe6fb450f1 | sha256:6d0b75b0a818dd379c1798147ed4c14b0fbfcc38bfc20487e2a73e13e7dba771 |
| crates/mu-tui/src/modal.rs | 4ed35b7037256fe6597900c10c187622d5d511b1 | sha256:bc3bab54a7e7cc60f147fd2cd98d731c735d19db38c4cdf532c411591110a578 |
| crates/mu-tui/src/model.rs | 1666249da98cc4ca0007f19116c4a8736bcdda0a | sha256:b0d768f5d9160ea5130112008a93538bcc51982ed6dd8e2ceea5ff28614aae5c |
| crates/mu-tui/src/pane.rs | 38aa81f56e687882f1b56d162102463d8b795210 | sha256:eaa13c60ed31eea4170d0d4d778b5afce5a5908bdf2366102de05bb9c6b5812c |
| crates/mu-tui/src/run.rs | 1b0cbb110ee94593ec38f1fd0f26ed91b5cfb2a8 | sha256:1ae9d98ccea264b8e37b46ba3fa315d226d907e86f9c6b64bd89a0e52ede2ec7 |
| crates/mu-tui/src/screen.rs | 31e1a1740b4c4d3ea092b016861e7292fb2423aa | sha256:087810414bc760d08cfd80ad6c000587c48c3060cd54fabb66bb5fb3c27f4ec0 |
| crates/mu-tui/src/view.rs | 427996ffb01a6d9274937e7de4339972d2b04f67 | sha256:58bb571bf1f52fb60fb58b1912ecced0739ec950df639ad0ab0f47df23f48851 |
| crates/mu-tui/src/window.rs | 3f3842995a153ed1070c1d894b869fcf89ccb51d | sha256:c9a5ace9b99e640c4ce22d39222278690a27d21ef2ba1557d38e7a96594ac991 |
| crates/mu-tui/tests/links.proptest-regressions | 958ae93ed796520c4e8e8ee3d6f7378b45b16b96 | sha256:4587733c320fa82f8f1fad811e3ced24b37606942f8a9bc7d6db1f6d7a3ec161 |
| crates/mu-tui/tests/links.rs | 4ed5c6270e70c0beff2d16f996049b5449cb2f2c | sha256:8a22381e482e83b97e3755b616efe25dbb93e294eb9ef3d2110730b0c50d6410 |
| crates/mu-tui/tests/pane.rs | 7299ea9813a6eb5d190a02ddf341ba6d91631bb2 | sha256:89f0452d0f84068726f13cb1f429ddb6a2d3ba9a93fa8969a5e8dece46273f8a |
| crates/mu-tui/tests/pictures.rs | 28b27d6d5fadde0000e4c21f98b4d3b5ba43e6de | sha256:0741bd60ff6e2ca6f2034f9fd2768d5068c150429f6ac2a31b55b4a84ff64d57 |
| crates/mu-tui/tests/screen.rs | 1ab262206e540cc3be232387a17fcaab70e14d7a | sha256:dd6269c911cdc3dc04996f7416accd333507892741d56eedede4a67054ea11c6 |
| crates/mu-tui/tests/send.rs | a3edcd143bfc5e4dc5effce02e59d0a12421cd8b | sha256:b405f3b30ea81e03acf45516437d5d90cde9656bdf3c3fd5939dfe09e98bcd6b |
| crates/mu-tui/tests/status_column.rs | 56612ce2c0410e70667771698f6445577efc56cb | sha256:6d6325a82d4bb4f2266bbb3ea0d7b9c1c6468fae2ddb674f7eb5a8d72242f422 |
| crates/mu-tui/tests/support/mod.rs | 5f3c71fd700f12a4ac1cc2300b23bf28297f68ee | sha256:1f2ee81ea032341353dc0a6c236b064cf6fcff80d1515d0de3e4e46d4ab7de4a |
| crates/mu-tui/tests/update.rs | df02a94ee6e5b537cf42d028710c3ea8a71f4aa4 | sha256:87303d0ca2bdf87e66417ec1c0569be5760c3ce30fe5a150fd7f6131ef217790 |
| docs/src/content/docs/decisions/client-chrome.md | 87a0d770b9117b3b7af6f3a7b5f55e42d345743a | sha256:139a1ca2bd657d2124e47ecfa703e2626de69a2682e868ac5b8a294f62418ecb |
| docs/src/content/docs/guides/client.md | 27be072f0504fd508216534215fe955902026a18 | sha256:43a775d5bdbf65e75e9e06cef62ecaf18b7aa925cc5e0957a62e387693015b8e |
| openspec/changes/link-urls/.openspec.yaml | 65d2a605fd039f3f6f9e955bfd5a049d7a1671b6 |  |
| openspec/changes/link-urls/clarify.md | 3d4d9447258fe2db4ae287ab06763bb590196ef4 |  |
| openspec/changes/link-urls/design.md | 9c945e45a6b5d63678862cd750a9a4f3bbb9826e |  |
| openspec/changes/link-urls/explore.md | d8e33fb58ba6feeec0a5870f872038d1318e729c |  |
| openspec/changes/link-urls/proposal.md | 83f60c46baee72ef4014bcbed2591ea9a8c7e4f0 |  |
| openspec/changes/link-urls/specs/client-theme/spec.md | 218847cbcc6a4eb82ea0ea7867538cdbdc64a59a |  |
| openspec/changes/link-urls/specs/output-pane/spec.md | be5178d77eb3e95927d08b94a44c009976188c7f |  |
| openspec/changes/link-urls/specs/terminal-client/spec.md | 4024545c332194c16538bf6c9925925330b35e19 |  |
| openspec/changes/link-urls/tasks.md | sha256:56ed5bab12d562e0c2be7ac6dd83125f9a4fade9dabb02a08b03efd48fe5572e |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-27)

Verdict approve at head 5361cacc3d31b197582f8758f5a7a6d2ad7f2935.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
