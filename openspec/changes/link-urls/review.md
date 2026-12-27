---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-27T19:20:58+00:00
head: 3d7f7f4e36f13bbd225d38a18e819783c97cc11f
round: 3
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
| R-14 | verify | blocker | in-change | ver-1.1: I4 names crates/mu-tui/src/links.rs as the place that keeps the ids of two URLs apart. That file takes any id as a string and builds none. The pane, the line, the start byte and the hash go into the id in link_prefix and link_id of crates/mu-tui/src/pane.rs, so the Enforced path of I4 is wrong. The code itself keeps the ids apart.; ver-2.2: I4 names `crates/mu-tui/src/links.rs` as the place that keeps the ids of two URLs apart. That file only reads and writes a given id. `link_prefix` and `link_id` in `crates/mu-tui/src/pane.rs` build the id from the pane, the line, the start byte and the hash.; ver-3.1: I4 names crates/mu-tui/src/links.rs as the place that keeps two URLs from sharing an id, but that file only stores and looks up ids that it is given. link_prefix and link_id in crates/mu-tui/src/pane.rs build the id from the pane, the line, the start byte and the hash. | design.md > Invariants — "I4: Two URLs in the lines on the screen never have the same `id`. Enforced: `crates/mu-tui/src/links.rs`." | ver-1.1, ver-3.1: Change the Enforced path of I4 in design.md to crates/mu-tui/src/pane.rs, or move link_prefix and link_id into crates/mu-tui/src/links.rs.; ver-2.2: Change the `Enforced:` path of I4 in design.md to `crates/mu-tui/src/pane.rs`, or move `link_prefix` and `link_id` to `crates/mu-tui/src/links.rs`. |  | severity? should-fix 0.78 | wrong-behaviour |
| R-15 | verify | blocker | in-change | A URL with a fragment directly after its host loses the fragment. For `https://example.com#rules`, linkify ends the link before `#`, so the cells of `#rules` are in no link and the link opens `https://example.com/`. The checks of D2 then see only the short URL: `https://example.com#a` BEL `b` and a fragment of 2,000 letters also get a link, where the spec asks for plain text. | crates/mu-model/src/links.rs:70 — "range: link.start()..link.end()," | In `links_in`, when the text after a link starts with `#`, extend the range over the fragment before the checks of the cut, the lost character and the length, or give such a URL no link. Add unit tests for `https://example.com#rules`, for a U+FFFD in that fragment and for a fragment over the limit. |  | severity? should-fix 0.77 | wrong-behaviour |
| R-16 | verify | blocker | in-change | the requirement 'A URL in a line is a link' is PARTIAL: The spec says: "Each row that holds a part of the URL SHALL have the link of the whole URL". For the line `https://example.com#rules`, linkify ends the URL before `#`, so `#rules` is in no link and the link opens `https://example.com/`. All eight scenarios hold and have a test that proves them. See ver-1. | review > requirement — "A URL in a line is a link" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | blocker | in-change | the requirement 'Only a safe URL is a link' is PARTIAL: The spec says: "The pane SHALL show these as plain text with no link", and names a URL that holds a control character and one over 1,900 bytes. For the line `https://example.com#a` BEL `b`, the finder checks only `https://example.com`, so that part gets a link. A fragment of 2,000 letters gives the same result. All seven scenarios hold and have a test that proves them. The cause is the one of ver-1. | review > requirement — "Only a safe URL is a link" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each part of the chrome has a style | MET | crates/mu-tui/src/window.rs:132 — "patch(self.theme.style(Part::Link), self.truecolor)"; crates/mu-tui/src/pane.rs:1013 — "let style = link_at(offset).map_or(own, \|_\| over(link_style, own));"; crates/mu-tui/src/view.rs:60 — "let style = model.part(Part::Rule);"; crates/mu-cli/tests/client.rs:4018 — "look.fg == ACCENT && look.bold"; crates/mu-cli/tests/client.rs:4068 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:4092 — "looks.iter().all(\|look\| look.fg == rgb(168, 157, 141)),"; crates/mu-cli/tests/client.rs:4137 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))" |  | 3 |
| A link has a style | MET | crates/mu-config/src/theme.rs:588 — "..style("#56b6c2", false, false)"; crates/mu-config/src/theme.rs:246 — "Self::NoticeInfo \| Self::NoticeWarning \| Self::NoticeError \| Self::System"; crates/mu-tui/src/pane.rs:886 — "link.patch(Style {"; crates/mu-tui/src/pane.rs:1048 — "cell.set_style(Style::default().fg(Color::Rgb(red, green, blue)));"; crates/mu-cli/tests/config_store.rs:1891 — ""theme.link.fg = \\"#56b6c2\\" # default","; crates/mu-cli/tests/config_store.rs:1900 — "bad_theme("[theme.link]\\nleader = \\"x\\"\\n", "theme.link.leader").await;"; crates/mu-tui/tests/links.rs:534 — "assert_eq!(style_of_the_link(&screen), (blue, Modifier::UNDERLINED));"; crates/mu-tui/tests/links.rs:546 — "assert_eq!(style_of_the_link(&screen), (Color::Red, attributes));"; crates/mu-tui/tests/links.rs:555 — "(Color::Green, Modifier::empty())"; crates/mu-tui/tests/links.rs:607 — "(Color::Rgb(0, 0, 7), Modifier::empty())" |  | 3 |
| A URL in a line is a link | PARTIAL | crates/mu-model/src/links.rs:70 — "range: link.start()..link.end(),"; crates/mu-tui/src/pane.rs:1008 — "let links = RowLinks::new(&shown.urls, row.start..row.end, prefix, &mut state.links);"; crates/mu-tui/src/links.rs:120 — ".map(\|target\| format!("\\x1b]8;id={id};{}\\x1b\\\\", target.as_str()));"; crates/mu-tui/tests/links.rs:334 — "ids[0].len() == 1 && ids[0] == ids[1] && !ids[0][0].is_empty()," | The spec says: "Each row that holds a part of the URL SHALL have the link of the whole URL". For the line `https://example.com#rules`, linkify ends the URL before `#`, so `#rules` is in no link and the link opens `https://example.com/`. All eight scenarios hold and have a test that proves them. See ver-1. | 3 |
| A link does not change its line | MET | crates/mu-tui/src/pane.rs:1005 — "let Some(row_text) = shown.text.get(row.start..row.end) else {"; crates/mu-tui/src/pane.rs:600 — "wrap(&shown.text, width, &self.caps.profile, &mut rows);"; crates/mu-tui/tests/links.rs:515 — "assert_eq!(pane.release().as_deref(), Some(line));" |  | 3 |
| Only a safe URL is a link | PARTIAL | crates/mu-model/src/links.rs:67 — ".filter(\|link\| !start[link.end()..].starts_with(is_lost))"; crates/mu-model/src/links.rs:29 — "let safe = matches!(url.scheme(), "http" \| "https")"; crates/mu-tui/tests/links.rs:422 — "assert_eq!(screen.urls(0), [pair(&longest, &longest)]);"; crates/mu-tui/tests/links.rs:488 — "assert_eq!(screen.all_urls(), []);" | The spec says: "The pane SHALL show these as plain text with no link", and names a URL that holds a control character and one over 1,900 bytes. For the line `https://example.com#a` BEL `b`, the finder checks only `https://example.com`, so that part gets a link. A fragment of 2,000 letters gives the same result. All seven scenarios hold and have a test that proves them. The cause is the one of ver-1. | 3 |
| A picture is a link to its URL | MET | crates/mu-tui/src/pane.rs:981 — "draw_placeholders(image, row.start, id, at, width, buf);"; crates/mu-tui/src/modal.rs:490 — "if split(cell.symbol()).1.starts_with(PLACEHOLDER) {"; crates/mu-tui/tests/links.rs:601 — "assert_eq!(screen.ids(0), screen.ids(1));"; crates/mu-tui/tests/links.rs:617 — "assert_eq!(screen.urls(0), [pair(PICTURE, PICTURE)]);"; crates/mu-tui/tests/links.rs:625 — "assert_eq!(screen.all_urls(), []);"; crates/mu-tui/tests/pictures.rs:660 — "assert_eq!((red, rig.ids()), (true, vec![256]));" |  | 3 |
| Lines show their source | MET | crates/mu-tui/src/window.rs:148 — "LineKind::Game \| LineKind::Echo(Sender::Player) => (line.text, spans_of(&line.runs)),"; crates/mu-tui/src/window.rs:138 — "LineKind::System \| LineKind::Notice(_) \| LineKind::Echo(_) => true,"; crates/mu-model/src/text.rs:94 — "let prefix = if index == 0 { "> " } else { "  " };"; crates/mu-model/src/server.rs:391 — "Some(Source::SOURCE_SYSTEM \| Source::SOURCE_CREDENTIAL) => {"; crates/mu-config/src/ansi.rs:17 — "keep: &[('\\t', ' ')],"; crates/mu-tui/src/pane.rs:1097 — "let control = grapheme.contains(char::is_control);"; crates/mu-tui/src/links.rs:120 — ".map(\|target\| format!("\\x1b]8;id={id};{}\\x1b\\\\", target.as_str()));"; crates/mu-tui/tests/app.rs:325 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:345 — ""hi there\\u{fffd}\\u{fffd}\\u{fffd}~\\u{a0}.","; crates/mu-tui/tests/app.rs:657 — "(vec![(Color::Red, Modifier::BOLD); 3], plain(6))"; crates/mu-tui/tests/app.rs:669 — "assert_eq!(rows(&mut app), ["before", "abc"]);"; crates/mu-tui/tests/status_column.rs:303 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);"; crates/mu-tui/tests/links.rs:215 — "prop_assert!(cells.iter().all(\|cell\| !cell.2.contains(char::is_control)));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 3 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 3 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 3 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 3 |
| The default of a link | crates/mu-cli/tests/config_store.rs: the_default_of_a_link | covered | pass | 3 |
| A link in a line with no style | crates/mu-tui/tests/links.rs: a_link_in_a_line_with_no_style | covered | pass | 3 |
| A link in a colored line | crates/mu-tui/tests/links.rs: a_link_in_a_colored_line | covered | pass | 3 |
| A layer styles a link | crates/mu-tui/tests/links.rs: a_layer_styles_a_link | covered | pass | 3 |
| A leader on a link | crates/mu-cli/tests/config_store.rs: a_leader_on_a_link | covered | pass | 3 |
| A URL in a line | crates/mu-tui/tests/links.rs: a_url_in_a_line | covered | pass | 3 |
| A URL that wraps | crates/mu-tui/tests/links.rs: a_url_that_wraps | covered | pass | 3 |
| Two lines with the same URL | crates/mu-tui/tests/links.rs: two_lines_with_the_same_url | covered | pass | 3 |
| Another URL in the same cells | crates/mu-tui/tests/links.rs: another_url_in_the_same_cells | covered | pass | 3 |
| One URL two times in a line | crates/mu-tui/tests/links.rs: one_url_two_times_in_a_line | covered | pass | 3 |
| Two panes with the same line | crates/mu-tui/tests/links.rs: two_panes_with_the_same_line | covered | pass | 3 |
| Another URL in the unfinished line | crates/mu-tui/tests/links.rs: another_url_in_the_unfinished_line | covered | pass | 3 |
| The unfinished line has a link | crates/mu-tui/tests/links.rs: the_unfinished_line_has_a_link | covered | pass | 3 |
| The copy of a line with a link | crates/mu-tui/tests/links.rs: the_copy_of_a_line_with_a_link | covered | pass | 3 |
| Another scheme | crates/mu-tui/tests/links.rs: another_scheme | covered | pass | 3 |
| A letter outside ASCII | crates/mu-tui/tests/links.rs: a_letter_outside_ascii | covered | pass | 3 |
| A control character in a URL | crates/mu-tui/tests/links.rs: a_control_character_in_a_url | covered | pass | 3 |
| A hidden character in a URL | crates/mu-tui/tests/links.rs: a_hidden_character_in_a_url | covered | pass | 3 |
| A link of the game | crates/mu-tui/tests/links.rs: a_link_of_the_game | covered | pass | 3 |
| The longest link | crates/mu-tui/tests/links.rs: the_longest_link | covered | pass | 3 |
| A URL at the end of the searched text | crates/mu-tui/tests/links.rs: a_url_at_the_end_of_the_searched_text | covered | pass | 3 |
| A drawn picture | crates/mu-tui/tests/links.rs: a_drawn_picture | covered | pass | 3 |
| A picture that failed | crates/mu-tui/tests/links.rs: a_picture_that_failed | covered | pass | 3 |
| A drawn picture under a modal | crates/mu-tui/tests/pictures.rs: a_drawn_picture_under_a_modal | covered | pass | 3 |
| A picture with a long URL | crates/mu-tui/tests/links.rs: a_picture_with_a_long_url | covered | pass | 3 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 3 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 3 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 3 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 3 |
| A line of the game that copies a system line | crates/mu-tui/tests/status_column.rs: a_game_copies_a_system_line | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-cli --locked` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_of_a_link)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_in_a_line_with_no_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_in_a_colored_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_layer_styles_a_link)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_on_a_link)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_in_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_that_wraps)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=two_lines_with_the_same_url)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_url_in_the_same_cells)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=one_url_two_times_in_a_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=two_panes_with_the_same_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_url_in_the_unfinished_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_unfinished_line_has_a_link)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_copy_of_a_line_with_a_link)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_scheme)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_letter_outside_ascii)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_control_character_in_a_url)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_hidden_character_in_a_url)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_of_the_game)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_longest_link)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_at_the_end_of_the_searched_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_drawn_picture)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_picture_that_failed)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pictures --locked -E 'test(=a_drawn_picture_under_a_modal)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_picture_with_a_long_url)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_a_system_line)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The sentence 'only `modal-backdrop` and `link` add to them' leaves out `arrange-content` and `arrange-drop`, which also add to the lines of a game in arrange mode. The main spec already has that gap, and its own requirements for arrange mode ask for that style, so it lowers no grade. The guide names all four parts.
- verify: D4 says that an image uses the byte 0 in its id. In a shared pane, the text of the line starts with the owner, and the code uses the start of the URL after that prefix. The id stays unique and stable, so this has no effect.
- verify: In crates/mu-tui/tests/pictures.rs, the doc comment about arrange mode at line 644 now stands above a_drawn_picture_under_a_modal and not above arrange_mode_keeps_the_ids_of_a_picture.
- verify: The read check of task 4.1 holds: the section Links of the guide, lines 201 to 218, makes each of the four statements, and the theme part is in the sentence at line 627 and in both tables.
- verify: unlisted-edge: a URL whose host has an underscore, such as `https://my_site.example.com/`, gets no link, because linkify takes it for no host name.
- verify: unlisted-edge: in a line over 8 KiB, a URL that ends directly at byte 8,192, or whose last word has no space before that byte, gets no link although the limit does not cut it. D2 step 1 decides this.
- verify: D4 gives an image the byte 0 in its id. In a shared pane, the code uses the byte after the prefix of the owner. The ids stay different and stable, so nothing goes wrong.
- verify: ver-1 comes from a read of linkify 0.12.0, the version in Cargo.lock. No recorded run has a URL with a fragment directly after its host.
- verify: Batch 3 graded only 'Lines show their source'. It read no read check of tasks.md, which batch 1 owns.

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
| R-14 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: Two URLs in the lines on the screen never have the same `id`. Enforced: `crates/mu-tui/src/links.rs`."] | fixed | c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  | severity? should-fix 0.78 | ver-1.1: I4 names crates/mu-tui/src/links.rs as the place that keeps the ids of two URLs apart. That file takes any id as a string and builds none. The pane, the line, the start byte and the hash go into the id in link_prefix and link_id of crates/mu-tui/src/pane.rs, so the Enforced path of I4 is wrong. The code itself keeps the ids apart.; ver-2.2: I4 names `crates/mu-tui/src/links.rs` as the place that keeps the ids of two URLs apart. That file only reads and writes a given id. `link_prefix` and `link_id` in `crates/mu-tui/src/pane.rs` build the id from the pane, the line, the start byte and the hash.; ver-3.1: I4 names crates/mu-tui/src/links.rs as the place that keeps two URLs from sharing an id, but that file only stores and looks up ids that it is given. link_prefix and link_id in crates/mu-tui/src/pane.rs build the id from the pane, the line, the start byte and the hash. |
| R-15 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/links.rs",70] | fixed | c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  | severity? should-fix 0.77 | A URL with a fragment directly after its host loses the fragment. For `https://example.com#rules`, linkify ends the link before `#`, so the cells of `#rules` are in no link and the link opens `https://example.com/`. The checks of D2 then see only the short URL: `https://example.com#a` BEL `b` and a fragment of 2,000 letters also get a link, where the spec asks for plain text. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A URL in a line is a link"] | fixed | c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  |  | the requirement 'A URL in a line is a link' is PARTIAL: The spec says: "Each row that holds a part of the URL SHALL have the link of the whole URL". For the line `https://example.com#rules`, linkify ends the URL before `#`, so `#rules` is in no link and the link opens `https://example.com/`. All eight scenarios hold and have a test that proves them. See ver-1. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Only a safe URL is a link"] | fixed | c65f5cc6332a705e4062ee942d2815ee043494b9 | 3 |  |  | the requirement 'Only a safe URL is a link' is PARTIAL: The spec says: "The pane SHALL show these as plain text with no link", and names a URL that holds a control character and one over 1,900 bytes. For the line `https://example.com#a` BEL `b`, the finder checks only `https://example.com`, so that part gets a link. A fragment of 2,000 letters gives the same result. All seven scenarios hold and have a test that proves them. The cause is the one of ver-1. |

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
| crates/mu-model/src/lib.rs | 7917333a624b11ea3a09596f6920412783be9285 | sha256:6f8058c303ec61569043a9d6838dacc492428bbea20213b5037e1d1d10414e25 |
| crates/mu-model/src/links.rs | c3405185185b33075c67e26792ea865d94bc6429 | sha256:8d905e129919c401f984d286ba0739ad9f325e21c37b81398560c59477fa6df4 |
| crates/mu-tui/src/lib.rs | 68df0cbe12570d6635dec1ae01ec96e81c503514 | sha256:6f8058c303ec61569043a9d6838dacc492428bbea20213b5037e1d1d10414e25 |
| crates/mu-tui/src/links.rs | 7a6c8a4a856f0ec5e5c1245774b21682973f66b5 | sha256:4ee394256668872aed2c2ab26876c698142a71f1647ea209dbb4230c5c31af3d |
| crates/mu-tui/src/modal.rs | 4ed35b7037256fe6597900c10c187622d5d511b1 | sha256:bc3bab54a7e7cc60f147fd2cd98d731c735d19db38c4cdf532c411591110a578 |
| crates/mu-tui/src/model.rs | 1666249da98cc4ca0007f19116c4a8736bcdda0a | sha256:b0d768f5d9160ea5130112008a93538bcc51982ed6dd8e2ceea5ff28614aae5c |
| crates/mu-tui/src/pane.rs | 0177e28ca31cabbf7beb7b23a65ca31ad93e0d61 | sha256:54e9bf2ab6b3495371716310cfbb0ee567e69f0a678130ad9ae824ada8ad2bc9 |
| crates/mu-tui/src/run.rs | 1b0cbb110ee94593ec38f1fd0f26ed91b5cfb2a8 | sha256:1ae9d98ccea264b8e37b46ba3fa315d226d907e86f9c6b64bd89a0e52ede2ec7 |
| crates/mu-tui/src/screen.rs | 31e1a1740b4c4d3ea092b016861e7292fb2423aa | sha256:087810414bc760d08cfd80ad6c000587c48c3060cd54fabb66bb5fb3c27f4ec0 |
| crates/mu-tui/src/view.rs | 427996ffb01a6d9274937e7de4339972d2b04f67 | sha256:58bb571bf1f52fb60fb58b1912ecced0739ec950df639ad0ab0f47df23f48851 |
| crates/mu-tui/src/window.rs | 3f3842995a153ed1070c1d894b869fcf89ccb51d | sha256:c9a5ace9b99e640c4ce22d39222278690a27d21ef2ba1557d38e7a96594ac991 |
| crates/mu-tui/tests/links.proptest-regressions | 958ae93ed796520c4e8e8ee3d6f7378b45b16b96 | sha256:4587733c320fa82f8f1fad811e3ced24b37606942f8a9bc7d6db1f6d7a3ec161 |
| crates/mu-tui/tests/links.rs | 4cf6e5971e01de73911fe10f2d0be4f6d15fda54 | sha256:28a01d0a746610686509a7e2bf592a4707241ce71ea0ec0adfab46cfe7c41c3a |
| crates/mu-tui/tests/pane.rs | 7299ea9813a6eb5d190a02ddf341ba6d91631bb2 | sha256:89f0452d0f84068726f13cb1f429ddb6a2d3ba9a93fa8969a5e8dece46273f8a |
| crates/mu-tui/tests/pictures.rs | 24468b08e646b77a95930368f06d0392d87f0bb2 | sha256:0741bd60ff6e2ca6f2034f9fd2768d5068c150429f6ac2a31b55b4a84ff64d57 |
| crates/mu-tui/tests/screen.rs | 1ab262206e540cc3be232387a17fcaab70e14d7a | sha256:dd6269c911cdc3dc04996f7416accd333507892741d56eedede4a67054ea11c6 |
| crates/mu-tui/tests/send.rs | a3edcd143bfc5e4dc5effce02e59d0a12421cd8b | sha256:b405f3b30ea81e03acf45516437d5d90cde9656bdf3c3fd5939dfe09e98bcd6b |
| crates/mu-tui/tests/status_column.rs | 56612ce2c0410e70667771698f6445577efc56cb | sha256:6d6325a82d4bb4f2266bbb3ea0d7b9c1c6468fae2ddb674f7eb5a8d72242f422 |
| crates/mu-tui/tests/support/mod.rs | 5f3c71fd700f12a4ac1cc2300b23bf28297f68ee | sha256:1f2ee81ea032341353dc0a6c236b064cf6fcff80d1515d0de3e4e46d4ab7de4a |
| crates/mu-tui/tests/update.rs | df02a94ee6e5b537cf42d028710c3ea8a71f4aa4 | sha256:87303d0ca2bdf87e66417ec1c0569be5760c3ce30fe5a150fd7f6131ef217790 |
| docs/src/content/docs/guides/client.md | a702be83fb2c1ecb21b8cd58b8fb8f2d97eede8f | sha256:71024abaf811fed3f8a8ab9d32c0d288078ed2ccce6fcd5e709dfbbcc46af90c |
| openspec/changes/link-urls/.openspec.yaml | 65d2a605fd039f3f6f9e955bfd5a049d7a1671b6 |  |
| openspec/changes/link-urls/clarify.md | 3d4d9447258fe2db4ae287ab06763bb590196ef4 |  |
| openspec/changes/link-urls/design.md | 2da90dae4745e5e9ebe63980421cb0ab7b291cef |  |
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
