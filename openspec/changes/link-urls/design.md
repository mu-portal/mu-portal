# Design

## Context

See `proposal.md` for the reason. These facts shape the design:

- A pane copies its lines from the core into `Window` in `crates/mu-tui/src/window.rs`. `Look::line` makes a `Shown` from each line, with the text, the styles and the link of an image. The text of `Shown` holds no control character and no hidden character, because `clean` in `crates/mu-model/src/text.rs` maps and removes them.
- `draw_text` in `crates/mu-tui/src/pane.rs` puts each grapheme into a cell, and `draw_placeholders` does it for a picture.
- ratatui compares the cells of two frames and gives only the changed ones to the backend. The backend of termina writes the symbol of a cell as it is.
- The pinned ratatui has no field for a link. A proposal for it is open upstream, and nothing of it is merged.
- The finder of the server in `crates/mu-server/src/images.rs` uses `linkify` with `LinkKind::Url`, 8 KiB of text and 2,048 bytes for a URL. The change `world-id` works on that file.

## Goals / Non-Goals

**Goals:**

- No byte of a game can start, change or end an escape sequence.
- A frame that draws only a part of a link leaves no cell with a wrong link.
- The Mac app can use the same finder.

**Non-Goals:**

- A client that opens a URL.

## Decisions

### D1: The finder is in `mu-model`, and the sequence is in `mu-tui`

A new module `crates/mu-model/src/links.rs` gives the links of a text: the byte range of each URL and its target. It knows no terminal, so the Mac app can use it for its own links. `mu-tui` has all other parts: the sequence OSC 8, the `id`, the marks in the cells and the style. The module takes a `&str`, so no field goes into the API or into `crates/mu-model/src/edge.rs`. The pane calls it at the copy of a line. Thus a redraw does not search the text again.

Alternative: a shared finder in `mu-config`, which the server can use too, as #646 names. The server file belongs to another change now, and `mu-config` holds the configuration. #948 moves both to one finder after that change.

### D2: What makes a link

The finder takes these steps, and a URL that fails one stays plain text:

1. It searches the first 8 KiB of the text with `linkify` and `LinkKind::Url`, as the server does. The cut is at the start of a character. If the limit cuts the text, a URL in the last word gets no link, also if the search ends the URL before the cut. `linkify` ends a URL in front of a fragment that follows the host at once, as in `https://example.com#rules`. So the finder searches such a URL a second time with a `/` in front of the fragment, which gives the end by the same rules. The search goes on after the whole URL. The property test `a_fragment_after_the_host_ends_as_one_after_a_path` compares both forms in any text around them. The next steps check the whole URL.
2. The URL holds no U+FFFD. `clean` puts U+FFFD in the place of a control character, and with it the target is not the URL that the game sent.
3. `url::Url::parse` accepts it, and the scheme is `http` or `https`.
4. The target is the text that `Url` writes. It has percent-encoding in the path and Punycode in the name of the host. Each byte is from 33 to 126, which the finder checks again. So the target holds no ESC, no BEL and no byte of a C1 character.
5. The target, and not the text of the line, has at most 1,900 bytes. Ghostty reads at most 2,048 bytes of one OSC sequence, and the rest is room for `8;`, the `id` and the terminator.

The target type has no public constructor, so only the finder makes one, and the code that writes a sequence takes only this type.

### D3: A cell holds a mark, and a backend writes the sequence

Each cell of a link gets the symbol of its grapheme behind a mark. The mark is `ESC ] 8 ; id=<id> ; ESC \`, a sequence with an `id` and no URL. If a mark reaches a terminal, it only ends a link. The cell also gets `CellDiffOption::ForcedWidth` with the width of its grapheme, because the width of the symbol is not the width on the screen.

A new backend `Links<B>` in `crates/mu-tui/src/links.rs` goes around the backend of termina. It gets the changed cells of a frame, takes the mark off each symbol, and looks for the `id` in the table of the frame. When the link changes from one written cell to the next, it writes the sequence of the new link, or the closing sequence. It closes a link at the end of each draw, also if the backend under it fails. `leave` in `crates/mu-tui/src/screen.rs` writes the closing sequence too, because a panic can end the client in the middle of a draw. A mark with no entry in the table counts as no link. If the grapheme of a cell still holds a control character, the backend draws U+FFFD in its place, because each cell of the client goes through it. The table holds each target one time, so a screen full of long URLs costs one mark for each cell and not one URL.

The draw of the panes and the backend share one handle to the table, because the closure that draws a frame cannot reach the backend. The client empties the table at the start of each frame.

One public function in `crates/mu-tui/src/links.rs` splits a symbol into its mark and its grapheme. The backend calls it, and so does each other reader of a symbol:

- `add_style` in `crates/mu-tui/src/modal.rs`, which knows a picture by the first character of the symbol. With the mark in front, a backdrop or an arrange part can overwrite the id of the image.
- The helpers in `crates/mu-tui/tests/support/mod.rs` that read the text and the width of a cell.

The mark is part of the symbol, so the comparison of ratatui sees a cell whose link changed and whose character did not.

Alternative: the whole sequence in the symbol of each cell, as the example of ratatui does. A hostile game could fill 30,000 cells with 1,900 bytes each, in two buffers.

Alternative: the opening sequence in the first cell and the closing one in the last. A frame that draws only one of them leaves wrong links on the screen.

Alternative: a field for a link in the fork of ratatui. It is the best end state, but it is a change of another repository, and the upstream form is open. When ratatui gets such a field, `Links<B>` and the marks can go.

### D4: The `id` of a link

The `id` has the place of the pane in the layout, the number of the line, the byte of the start of the URL and a hash of the target. The key of the hash is random and new in each run of the client, so a game cannot prepare two URLs with the same hash. The unfinished line has the letter `u` in the place of the number, which no finished line has. It holds letters, digits and `-` only, and it stays the same from frame to frame. So the rows of one URL join, two URLs differ, and an unfinished line whose URL grows gets a new `id`. An image uses the number of its line and the byte where its URL starts, and its target comes from the clean text of its line.

### D5: The style lies under the style of the line

The theme part `link` has a color and an underline. The style of a cell is the style of the part with the style of the line on top, so a color of the game wins and the attributes of both show. The reverse of a selection comes last, as today. A placeholder cell of a picture gets a mark and no style, because its foreground color is the id of the image.

### What enforces each rule

The tests of the scenarios enforce the requirements. `crates/mu-cli/tests/workspace_boundary.rs` enforces which crates `mu-model` can use, and it gets `linkify` and `url`. A property test gives the finder and the backend any text, and checks that each target holds only the bytes 33 to 126 and that the output opens no sequence that the client did not make. Review alone enforces that `mu-model` holds no terminal code for links.

### Telemetry, seams, diagrams and stored data

The change adds no entry point and no exit point, because the client opens nothing. `Links<B>` implements the `Backend` trait of ratatui, which is no seam of the project. The change builds no planned part of the architecture and changes no stored data. So it needs no span, no contract test, no diagram and no migration.

## Risks / Trade-offs

- [A game shows a URL that looks like a known site] → The text of the link is the URL itself, and the terminal shows the target. A name with letters outside ASCII has Punycode in the target.
- [A terminal without OSC 8] → ECMA-48 says that a terminal skips an unknown OSC sequence. The text still shows with the style of a link.
- [The change `world-id` edits `mu-model`] → This change adds one file and one line in `crates/mu-model/src/lib.rs`, which that change does not edit.
- [The text of a cell has a mark in tests that read a buffer] → The helpers of the tests call the function of D3 that splits a symbol. The test `a_backdrop_keeps_the_image_id` keeps the marks in its buffer.

## Requirement map

| Requirement | Decision |
|---|---|
| A URL in a line is a link | D1, D3, D4 |
| A link does not change its line | D3 |
| Only a safe URL is a link | D2 |
| A picture is a link to its URL | D3, D4, D5 |
| Lines show their source | D2, D3 |
| Each part of the chrome has a style | D5 |
| A link has a style | D5 |

## Reuse

- The search: `linkify`, as `crates/mu-server/src/images.rs` uses it.
- The parser and the encoded form: `url`, which `crates/mu-server/src/images.rs` uses.
- The clean text: `clean` in `crates/mu-model/src/text.rs`.
- The forced width of a cell: `draw_text` in `crates/mu-tui/src/pane.rs`.
- The theme part: `Part::SourceBar` and its neighbors in `crates/mu-config/src/theme.rs`.
- The bytes of a frame in a test: `Recorder` in `crates/mu-tui/tests/support/mod.rs`. It logs a draw of cells as one word today, and it gets a second log with the place and the text of each draw between the writes.
- The backend: `crates/mu-tui/src/links.rs` (new), around `TerminaBackend` in `crates/mu-tui/src/screen.rs`.
- The finder: `crates/mu-model/src/links.rs` (new).

## Invariants

- I1: Each target of a link holds only the bytes 33 to 126 and at most 1,900 of them. Enforced: `crates/mu-model/src/links.rs`. Test: `each_target_is_printable_and_short`.
- I2: The client writes a sequence with a URL only for a link that the finder made. Enforced: `crates/mu-tui/src/links.rs`. Test: `no_text_starts_a_link`.
- I3: No link is open after a draw. Enforced: `crates/mu-tui/src/links.rs`. Test: `each_draw_closes_its_link`.
- I4: Two URLs in the lines on the screen never have the same `id`. Enforced: `crates/mu-tui/src/pane.rs`. Test: `two_panes_with_the_same_line`.
- I5: After each frame, the link of each cell is the one that a full draw of that frame gives. Enforced: `crates/mu-tui/src/links.rs`. Test: `a_partial_draw_gives_the_links_of_a_full_draw`.

## Not covered

- A URL that the game breaks over two lines. Each line is a text of its own. If the first part is a URL, only that part is a link.
- A URL that a style of the game changes in its middle. The text is one, so the link covers all of it, and each part keeps its color.
- A path after a host that ends with a dot, or after an empty port, as in `https://example.com./map` and `https://example.com:/map`. `linkify` ends such a URL at the host.
- A terminal with a shorter limit than 2,048 bytes, such as an old `screen`. The limit follows the target terminals, Ghostty and Rex.
- The style that a terminal shows for a link under the mouse. The terminal owns it.
