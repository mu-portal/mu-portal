# Design

## Context

See proposal.md for the reason. `History` in `crates/mu-tui/src/history.rs` holds at most 1000 texts of one world, the oldest first, and the open walk: a place and a draft. `history_prev` and `history_next` in `crates/mu-tui/src/update.rs` move the walk and put its text in the editor.

`Modal` in `crates/mu-tui/src/modal.rs` holds one of two contents: the entry view or the completion menu. The entry view takes its keys from the modal keymap, and it has a filter row. The completion menu sits on the editor with the input focus, through an `Anchor` that each draw sets again. `rank_words` in `crates/mu-tui/src/entry_view.rs` ranks the names of both with `nucleo-matcher`.

`rank_words` has two tiers: the texts that hold each word of the filter as a substring, and then the fuzzy matches. Both come from the crate, and `ranked_by` drops each text of more than 256 bytes (`LONGEST_MATCH`). nucleo-matcher 0.3.1 has these faults. The source shows the first two, and a test program showed the others on 2026-12-12:

- The fuzzy match takes a slice of its matrix past the allocation for a long text. The substring match uses no matrix.
- The score of one word is a `u16`. A match of a word of some 2500 characters can overflow it.
- In a text with a character that is not ASCII, the substring match misses a word at the end. `wave` does not match `é wave`.
- The substring match misses a word at the end of an ASCII text, if two or more characters come before the first letter of the word. `10pm` does not match `meet at 10pm`. The same match ignores no case, so `10pm` never matches `10PM`.
- A pattern reads `a\ b` as the one word `a b`. So `think a\ b` does not match itself.
- `!bob` in the fuzzy tier matches each short text that does not hold `bob`.

`rank_words` has a fault of its own. A text is in the prefix part if its first matched character is the first character of the text. So for `page b`, the text `page ann, bob` counts as a text that starts with it.

The change `rule-model` (#459) runs at the same time. It edits `crates/mu-core`, `crates/mu-cli/src/world.rs`, the guides `configuration.md` and `layouts.md`, and the specs `line-rules`, `world-config` and `telemetry`. This design needs no edit of those files. Its tests on the binary go into `crates/mu-cli/tests/client.rs`, which `rule-model` does not name.

## Goals / Non-Goals

**Goals:**

- The search reuses the modal keymap, the ranking, the filter editing and the place of the completion menu.
- No key and no paste changes the editor while the search is open, except Enter in the search.

**Non-Goals:**

- No shared trait for the three contents of a modal. A third arm in each `match` is enough.
- No history from the server. #165 adds it as a second source of texts. `Search` then takes its texts from that source, and its ranking, its rows and its box stay. Enter then needs a rule for a text that is older than the 1000 entries of `History`.
- No stored index of the history. Each change of the search text ranks the whole history again.

## Decisions

### D1: The entry `history-search` opens the search, and its key moves the selection in it

The registry gets `history-search` in the group `History`, after `history-next`, with `edits: true` and `Action::HistorySearch`. `ENTRY_NAMES` of `crates/mu-config/src/entries.rs` gets the same name at the same place, for the panes only. `Keymap::default` binds Ctrl+R to it, in place of `ignore`.

`Keymap::modal` gets no new key, because the help and the list of commands have no use for Ctrl+R. With the search open, `dispatch_key` looks up a key in this order:

1. The exact binding of the modal keymap.
2. `modal-up`, if the key is no printable character and the keymap of the panes binds exactly that key to `history-search`.
3. The modal keymap with its fallback to the key with no modifier.

So a layer that moves `history-search` to another key needs no second line, and `"ctrl+r" = "none"` in `[keys.modal]` still turns the second press off.

Alternative: bind Ctrl+R to `modal-up` in the modal keymap. Rejected by the owner: the key then also acts in the help and in the list of commands.

Alternative: let `history-search` run in the modal context too, and move the selection if the search is open. Rejected: it adds a name to the entries of `[keys.modal]`, to its error text and to two requirements of `client-config`, and the entry then has two meanings.

### D2: A new module holds the search

`crates/mu-tui/src/history_search.rs` holds `Search`: the search text, the entries, the rows, the selected row and the anchor. An entry is a text and its place in the history. A row is the index of an entry and the matched places of its text.

`Search::new(history, filter, anchor)` reads the history from the newest to the oldest, and keeps the first entry of each text. The rows are in the order of the screen: the best match last. So `modal-up`, PageUp, Home and the wheel act on the screen with no reversed case. With an empty search text, the ranking gives the order of the entries, the newest first, and the rows are its reverse. After each change of the search text, the last row is selected. `erase` with an empty search text and `type_text` with no character change nothing, so the selection stays.

`Search` moves its selection with `ModalMove::target(now, end, rows)`. This new method in `crates/mu-tui/src/modal.rs` takes the arithmetic that `EntryView::move_selection` holds inline today, and `EntryView` calls it too. With no row it gives no place, as the guard of `EntryView::move_selection` does today. `Menu` keeps its own move, because a line move there goes past an end to the other end.

`Search::set_history` reads the history again and ranks it with the same search text. If the text that was selected is still a row, it stays selected. Else the last row is selected.

Alternative: rows from the best to the worst, drawn from the bottom up. Rejected: each move, the offset and the range in the frame then need a reversed case.

### D3: `Modal` gets a third content

`Content::History(Search)` and `ModalKind::History` join the two kinds. `Modal::type_text` and `Modal::erase` send typed text to the entry view or to the search, and `on_paste` and `dispatch_key` call them. `Modal::type_text` gets the first line of a paste with its tabs. The entry view drops them, as today, and the search writes one space for each. Today both ask for the entry view, and a paste with no entry view goes to the editor. So this is the one place where a third content can leak text into the editor, and I1 guards it.

Two small functions come out of `EntryView` in `crates/mu-tui/src/entry_view.rs`, and both contents call them. `erase_last(text)` removes the last grapheme, and tells whether it removed one. `filter_line(text, styles)` gives the line `> ` with the text, or with `type to filter`.

`Modal::rows_in_view` takes the frame and the search row from the height. `Modal::detail_rows` is 0 for the search. `Modal::fit` and `Modal::move_selection` work as they are. `Modal::history` opens the modal with the last row in view.

`mouse_event` needs no change: a modal with no completion menu uses the modal keymap.

### D4: The search opens from the model

`open_history_search` in `crates/mu-tui/src/update.rs` follows `open_menu`. It does nothing in arrange mode, with an open modal, with no world in focus, or with no room. It hides the ghost text. The first search text is `Model::input` with one space for each tab, if it holds no line break. The space separates two words, so a text with a tab finds itself. Else it is empty.

Enter in `modal_run` closes the search. Then it calls the new `History::walk_to(place, draft)`, and puts the text in the editor with `set_text`, which leaves the cursor at the end. `walk_to` opens a walk with the draft, or moves the open walk and keeps its draft. `modal_run` returns the effects of `edited`, because a key in a modal has no snapshot of the editor. With no selected row, it returns with no change.

`act_modal` closes the search for `modal-close`, with no new code. `open_view` already replaces a modal that is no entry view.

`put_back` pushes refused texts into a history. If that history belongs to the world in focus and the search is open, it calls `Search::set_history`. `Model::end_completion` closes the search as it closes the menu, so a move of the focus ends it. The method gets the name `end_world_modal`.

Alternative: keep the list as it was when the search opened. Rejected: a push at the limit of 1000 drops the oldest entry, so the stored places can be wrong.

### D5: The substring tier of the ranking is code of mu

`rank_words` gets its first tier from a new function `ranked_by_words` in `crates/mu-tui/src/entry_view.rs`, in place of the substring pattern of the crate:

1. It folds the case of the filter and of each text with `char::to_lowercase`, unless the filter holds an uppercase letter. Then it reads both as graphemes, and it compares whole graphemes. It folds no accent.
2. It splits the filter with `split_whitespace`, which gives no empty word. So a filter of only white space has no word, and it matches each text. No character has another meaning.
3. It drops a text that does not contain each word as a string. In the others it finds each word with `slice::windows` on the graphemes. From all places of a word, it takes the first one at the start of a word: after white space or at the start of the text, then after another character that is no letter and no digit, then any place.
4. A text equal to the filter comes first, then the texts that start with the whole filter, then the others. In each part, the sum of the kinds of the places orders the texts, and then the order of the list.

The matched places of a text are in ascending order, with no place two times, because `marked` finds a place with a binary search. So the order of the words in the filter does not change the marks.

This tier has no limit for a text or for a word. Both tiers of `rank_entries` that use the substring pattern use this function, and `same_text` and `exact` go away.

The fuzzy tier stays with the crate, and it keeps the limit of 256 bytes. Its pattern is `Pattern::new` with `AtomKind::Fuzzy`, so `!`, `^`, `$` and `'` have no special meaning. It gets `CaseMatching::Respect` or `CaseMatching::Ignore` from the same question about the filter, and `Normalization::Never`. So both tiers have one rule for case and for accents.

The palette and the completion use the same function, so they lose the same faults. A prototype of this code passed all 970 tests of `mu-tui` at the commit 98a4685b with no change of a test. So no order of the palette or the completion that a test names changes.

Alternative: fold accents, so that `cafe` finds `café`. Rejected: `normalize` of nucleo-matcher 0.3.1 gives a wrong letter for many letters from U+1E00, such as `g` for `ṣ`, and no fold for `ế` and for capitals such as `Š`. A right fold needs one more dependency, and the issue does not ask for it.

Alternative: pad each text at its end, and keep the substring match of the crate. Rejected: it does not find `10PM` for `10pm`, it needs the limit of a word, and the crate then gives a wrong score to a text that is not ASCII.

Alternative: cut each text to 256 bytes before the match. Rejected: the owner decided that the match covers the whole text.

Alternative: the greedy fuzzy match of the crate for long texts. Rejected: it gives a loose match of a few characters somewhere in a pose of 4096 characters, so nearly each pose matches each short search text.

### D6: The row uses `marked` for each part of a line

`Search::line` cuts the text to the graphemes that fit, then splits that part at each line break and each tab. It calls `marked` of `crates/mu-tui/src/entry_view.rs` for each piece, with the place of its first grapheme as `start`. Between two pieces it writes `⏎` in the style of `modal-filter` for a line break, or one space for a tab. So a matched place stays right, and a combining character at the start of a line does not join the `⏎`.

`line` takes the width of each grapheme from the width profile of the terminal. If the text does not fit, it keeps the cells that the profile gives `…`, and writes `…` at the end. That can be 2 cells. It reads only the graphemes that fit, so a long pose costs no more than a short one.

Alternative: replace the line breaks in the text and call `marked` one time. Rejected: a combining character at the start of a line joins the `⏎`, and then each later matched place is wrong by one.

### D7: The box sits on the editor and keeps its size

`menu_area` splits into a function that takes the anchor, the wanted size and the least rows, and both the menu and the search call it. The search asks for the width of the screen at column 1. It asks for 3 rows and the count of its different texts, from 1 to 10. It needs at least 4 rows. The count does not depend on the search text, so the box stays in place while the user types.

The frame of `draw_menu` in `crates/mu-tui/src/view.rs` moves into a new function `list_frame`. It takes the title, the offset, the count of the rows and the rows in view. It draws the frame with the range in its bottom row, and it gives back the area inside. `draw_menu`, `draw_modal` and the new `draw_history` call it. `draw_modal` gives it a count of 0 for the page of an entry, which shows no range.

`mark_selected` counts from the top of the area that it gets. So `draw_history` gives it only the rows that hold a text, and not the empty rows above them.

`draw_history` draws the title `History`, the list at the bottom of its area, and the search row as the last row. The last cell of the search row is for the cursor alone. So on a screen of 80 columns, a search text of 73 cells shows whole. A longer one shows its last 73 cells, through `Profile::cut` with `from_end`. The cursor of the terminal always shows right after the text. It draws no backdrop.

`view` sets the anchor of the search and closes it with no room, as it does for the menu.

### D8: The documents follow the change

The guide `client.md` gets a section on the search and the new rows of its key tables. `first-run.md` gets a row for Ctrl+R. `decisions/input-editor.md` says what Ctrl+R does. `architecture/terminal-client.mdx` and `contributing/tui-style.md` name the third modal.

## Enforcement

| Rule | Enforced by |
|---|---|
| The rank, the order and the rows | Tests in `crates/mu-tui/tests/history_search.rs`, on `Model` and `update` |
| The place and the size of the box | Tests in the same file, on the buffer of a test terminal, and the property test of I4 |
| No key sends, and no text reaches the editor | The property test of I1 |
| The search works from the keys of a terminal | Tests in `crates/mu-cli/tests/client.rs` on the built binary |
| The binding of a layer | A test in `crates/mu-cli/tests/client.rs` |
| The default keys equal the tables of the guide | `the_guide_lists_every_default_key` in `crates/mu-tui/tests/keymap.rs` |
| The text of the pages | Review alone |

## Risks / Trade-offs

- [Each key ranks up to 1000 texts of any length] → The prototype of D5 ranked 1000 texts of 4096 characters in 8 to 50 milliseconds for one key, in a release build on the Mac of the owner. Half of the texts were not ASCII. Most texts of a real history are much shorter.
- [The substring tier is own code, where the project prefers a library] → It is one function on slices of the standard library, and `unicode-segmentation`, which the project already uses. The property test of I6 compares it with its rule.
- [The search text of a half-written pose matches nothing] → The owner chose it. Backspace erases it, and Esc keeps the pose.

## Requirement map

| Requirement | Decision |
|---|---|
| The editing keys follow readline | D1 |
| A modal draws over the panes and moves none | D7 |
| The content of a modal gives its size | D7 |
| A modal scrolls its lines | D2, D3 |
| A modal has its own key context | D1, D3 |
| A modal takes the mouse while it is open | D3 |
| Ctrl+R opens the history search | D1, D4 |
| The text of the editor starts the search | D4 |
| The newest text is at the bottom | D2 |
| Typed text narrows the list | D3, D7 |
| The best match is at the bottom | D2, D5 |
| Case and accents in the match | D5 |
| The match covers the whole text | D5 |
| Each text takes one row | D6 |
| The keys move the selection | D1, D2, D3 |
| Enter puts the text in the editor | D4 |
| Enter starts a walk at the text | D4 |
| Esc keeps the editor | D4 |
| The search sits on the editor | D7 |
| The search goes below the editor | D7 |
| The search needs room next to the editor | D4, D7 |
| The search follows its world | D2, D4 |
| Help replaces the search | D4 |

## Reuse

- `crates/mu-tui/src/history_search.rs` (new) follows `Menu` in `crates/mu-tui/src/completion.rs` for its anchor and its selection, and `EntryView` in `crates/mu-tui/src/entry_view.rs` for its filter.
- The ranking is `rank_words` in `crates/mu-tui/src/entry_view.rs`. The fuzzy tier comes from the crate `nucleo-matcher` that the project already uses.
- The move of the selection is the arithmetic of `EntryView::move_selection` in `crates/mu-tui/src/entry_view.rs`, moved to `ModalMove` in `crates/mu-tui/src/modal.rs`.
- `History::walk_to` follows `History::older` in `crates/mu-tui/src/history.rs`.
- `open_history_search` follows `open_menu` in `crates/mu-tui/src/update.rs`.
- The box follows `menu_area` in `crates/mu-tui/src/modal.rs`, and the drawing follows `draw_menu` in `crates/mu-tui/src/view.rs`.
- The row uses `marked` of `crates/mu-tui/src/entry_view.rs`, and the frame comes out of `draw_menu` into `list_frame` in `crates/mu-tui/src/view.rs`.
- The search text uses `erase_last` and `filter_line`, which come out of `EntryView` in `crates/mu-tui/src/entry_view.rs`.
- The width of a row comes from the profile in `crates/mu-tui/src/width.rs`.
- `crates/mu-tui/tests/history_search.rs` (new) uses the helpers in `crates/mu-tui/tests/support/mod.rs`. Its tests follow the tests of the completion menu in `crates/mu-tui/tests/app.rs`.
- The tests on the binary follow `enter_in_the_menu_accepts_and_does_not_run` in `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: While the search is open, no typed character, no paste and no key of the modal context other than `modal-run` changes the text of an editor, and none sends a text. Enforced: `crates/mu-tui/src/update.rs`. Test: `the_search_changes_no_editor` in `crates/mu-tui/tests/history_search.rs`, a property test.
- I2: With an empty search text, the list holds each text of the history one time, in the order of the newest entry of each text. Enforced: `crates/mu-tui/src/history_search.rs`. Test: `each_text_shows_once` in `crates/mu-tui/tests/history_search.rs`, a property test.
- I3: No text and no search text stops the client with a panic. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: `long_texts_and_long_words_do_not_panic` in `crates/mu-tui/tests/history_search.rs`, a property test with texts of up to 8192 bytes.
- I4: The box of the search covers no cell of the editor with the input focus. Enforced: `crates/mu-tui/src/modal.rs`. Test: `the_search_never_covers_the_editor` in `crates/mu-tui/tests/history_search.rs`, a property test.
- I5: The place of a walk is always the place of an entry. After Enter in the search, the editor holds that entry, and no newer entry has the same text. Enforced: `crates/mu-tui/src/history.rs` for the walk, `crates/mu-tui/src/history_search.rs` for the newest entry of a text, and `crates/mu-tui/src/update.rs` for the editor. Test: `history_keeps_its_invariants` in `crates/mu-tui/tests/app.rs`, with a new step that opens the search, moves and presses Enter.
- I6: A text that holds each word of the search text as whole graphemes matches, at each place and at each length, by the rule of case. The matched places are the places of those words, in ascending order with no place two times. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: `a_text_that_holds_each_word_matches` in `crates/mu-tui/tests/history_search.rs`, a property test that takes its words out of random texts.
- I7: No row is wider than the list, for each text and each width profile. Enforced: `crates/mu-tui/src/history_search.rs`. Test: `a_row_is_never_wider_than_its_width` in `crates/mu-tui/tests/history_search.rs`, a property test.

## Not covered

- A second press of a key sequence that a layer binds to `history-search`, such as `leader h s`. A modal reads no key sequence, so only a single key moves the selection. Up works there.
- A matched character after the cut of a long row. The row shows no mark then. A row that moves its start to the match needs a second `…` and hides the start of the text, which tells the texts apart.
- A loose match in a text of more than 256 bytes. D5 gives the reason.
- A match between the two forms of one letter: `é` as one character, and `e` with a separate combining accent. They look the same and do not match as a word. The loose tier reads only the first character of each grapheme, so it can match `cafe` to the second form, and two emoji that start with the same character.
- A combining character after white space. The two are one grapheme of the text, but the split of the search text cuts between them. So such a text does not match itself as words.
- The two small forms of the Greek sigma. `ς` at the end of a word does not match `σ` or `Σ`.
- A backslash before a space in the loose tier. There it joins two words, and the first tier comes before.
- A change to a recalled text during a walk. Enter in the search replaces it, and the walk keeps its first draft. Up and Down lose such a change today too.
- A search text of many thousand words against a text of the same length. The ranking then takes long for each key. Only the player can type or paste such a text.
- The speed of a key with a full history. No test measures time. The section on the risks gives the measured time.
- Two terminals that draw `⏎` with different widths. The width profile measures the characters that the client knows, and `⏎` takes the width that the profile gives.
