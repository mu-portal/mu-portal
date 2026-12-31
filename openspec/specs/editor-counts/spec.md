# editor-counts Specification

## Purpose

Defines the counts that each editor shows about its own text on a divider line, and the table `[editor-counts]` that picks them.

## Requirements

### Requirement: An editor shows the counts of its text
WHILE an editor holds text, the client SHALL show the readout of that editor: its counts in the order characters, words, lines and limit, with ` · ` between two counts. An empty editor SHALL have no readout. The readout SHALL take no row and no cell from the text of an editor.

#### Scenario: The default readout
- **GIVEN** the layout `default` is in use, no layer holds `[editor-counts]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello world` in a terminal of 80 columns and 24 rows
- **THEN** row 23, the line below the editor, ends with ` 11 chars · 2 words · 1 line · <1% of 1 MiB ─`
- **AND** row 22 holds only `hello world`

#### Scenario: An empty editor
- **GIVEN** the layout `default` is in use, and the editor holds `hi`
- **WHEN** the user deletes both characters
- **THEN** row 23, the line below the editor, holds `─` in each of its 80 columns

### Requirement: The readout sits on a divider line
The client SHALL show the readout at the right end of the divider line below its editor, inside the columns of that editor, with one blank cell on each side and one cell of the line to its right. IF no divider line is below the editor, THEN the readout SHALL sit on the line above it. An editor with neither line SHALL show none.

#### Scenario: No line below
- **GIVEN** the layout in use holds the lines `output` and `editor below main`
- **WHEN** the user types `one` in a terminal of 80 columns and 24 rows
- **THEN** row 23, the line above the editor, ends with ` 3 chars · 1 word · 1 line · <1% of 1 MiB ─`

#### Scenario: No line at all
- **GIVEN** the layout in use holds the lines `output` and `editor at right, 50%`, so the editor takes each row of the right half
- **WHEN** the user types `one`
- **THEN** the screen holds no `chars`

#### Scenario: Two editors side by side
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user types `one`, presses Alt+E, and types `two three`, in a terminal of 120 columns and 24 rows
- **THEN** row 23 ends with ` 9 chars · 2 words · 1 line · <1% of 1 MiB ─`
- **AND** row 23 holds ` 3 chars · 1 word · 1 line · <1% of 1 MiB ─` above the left editor

### Requirement: A shared line belongs to the upper editor
WHERE one divider line lies below an editor and above a second editor that has a column in common with it, the line SHALL show the readout of the upper editor, and no readout of the lower editor.

#### Scenario: Two stacked editors
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as notes below editor`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types `one`, presses Alt+E, and types `two three`
- **THEN** row 23, the line between the two editors, ends with ` 3 chars · 1 word · 1 line · <1% of 1 MiB ─`
- **AND** no row holds `9 chars`

#### Scenario: The upper editor is empty
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as notes below editor`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+E and types `two three` in `notes`
- **THEN** each cell of row 23, the line between the two editors, holds `─`

### Requirement: Each count has one meaning
Characters SHALL be the code points of the text, with each line break. Words SHALL be the runs of characters between Unicode white space. Lines SHALL be the lines that the line breaks of the text make, not the wrapped rows. A count of one SHALL read `char`, `word` or `line`, and each other count `chars`, `words` or `lines`. A count SHALL show in plain digits.

#### Scenario: A character of two bytes
- **GIVEN** the layout `default` is in use
- **WHEN** the user types `héllo`
- **THEN** the line below the editor holds `5 chars · 1 word · 1 line`

#### Scenario: Two lines
- **GIVEN** the layout `default` is in use
- **WHEN** the user types `one`, presses Ctrl+J, and types `two three`
- **THEN** the line below the editor holds `13 chars · 3 words · 2 lines`

#### Scenario: A wrapped line is one line
- **GIVEN** the layout `default` is in use
- **WHEN** the user types 100 letters `x` with no space, in a terminal of 80 columns and 24 rows
- **THEN** the line below the editor holds `100 chars · 1 word · 1 line`

#### Scenario: A tab
- **GIVEN** the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes `one`, a tab and `two`
- **THEN** the line below the editor holds `2 words`

#### Scenario: Only spaces
- **GIVEN** the layout `default` is in use
- **WHEN** the user types three spaces
- **THEN** the line below the editor holds `3 chars · 0 words · 1 line`

### Requirement: The limit count is a percent of the draft limit
The limit count SHALL show the bytes of the text as a percent of 1,048,576, rounded down, followed by ` of 1 MiB`. Below 1 percent it SHALL read `<1% of 1 MiB`.

#### Scenario: Just below 1 percent
- **GIVEN** the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 10,485 letters `a`
- **THEN** the line below the editor holds `<1% of 1 MiB`

#### Scenario: Bytes and not characters
- **GIVEN** the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 5,243 letters `é`, which are 10,486 bytes
- **THEN** the line below the editor holds `5243 chars` and `1% of 1 MiB`, and no `<1%`

#### Scenario: One byte below the limit
- **GIVEN** the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 1,048,575 letters `a`
- **THEN** the line below the editor holds `99% of 1 MiB`

#### Scenario: The largest text
- **GIVEN** the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 1,048,576 letters `a`
- **THEN** the line below the editor holds `100% of 1 MiB`

### Requirement: A text above the limit shows that it is not saved
IF the text of an editor has more than 1,048,576 bytes, THEN its readout SHALL show `over 1 MiB, not saved` in place of the limit count, in each label form. It SHALL do so also where `show` leaves `limit` out, after the other counts. An empty list `show` SHALL still give no readout.

#### Scenario: One byte too many
- **GIVEN** the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 1,048,577 letters `a`, in a terminal of 80 columns and 24 rows
- **THEN** the line below the editor holds `1048577 chars · 1 word · 1 line · over 1 MiB, not saved`

#### Scenario: The limit count is off
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `show = ["chars"]` and `labels = "none"`, and the layout `default` is in use
- **WHEN** the user pastes 1,048,577 letters `a`
- **THEN** the line below the editor holds `1048577 · over 1 MiB, not saved`

#### Scenario: Back below the limit
- **GIVEN** the layout `default` is in use, and the editor holds 1,048,577 letters `a`
- **WHEN** the user presses Backspace
- **THEN** the line below the editor holds `100% of 1 MiB`, and no `not saved`

### Requirement: A narrow editor shortens the readout
IF the readout, its two blank cells and one cell of the line need more columns than the editor has, THEN the client SHALL leave out the lines count, then the words count, then the limit count, until it fits. With the text above the limit, it SHALL leave out the characters count in place of the limit count. IF no form fits, THEN the line SHALL stay plain.

#### Scenario: 40 columns
- **GIVEN** the layout `default` is in use
- **WHEN** the user types `hello world` in a terminal of 40 columns and 8 rows
- **THEN** the line below the editor ends with ` 11 chars · 2 words · <1% of 1 MiB ─`, and holds no `line`

#### Scenario: An editor of 30 columns
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 30`, and `scratch` has the input focus
- **WHEN** the user types `hello world`
- **THEN** the line above `scratch` ends with ` 11 chars · <1% of 1 MiB ─`, and holds no `words` there

#### Scenario: An editor of 20 columns
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 20`, and `scratch` has the input focus
- **WHEN** the user types `hello world`
- **THEN** the line above `scratch` ends with ` 11 chars ─`, and holds no `MiB` there

#### Scenario: No form fits
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 10`, and `scratch` has the input focus
- **WHEN** the user types `hello world`
- **THEN** each cell of the line above `scratch` holds `─`

#### Scenario: Above the limit in 30 columns
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 30`, and `scratch` has the input focus
- **WHEN** the user pastes 1,048,577 letters `a`
- **THEN** the line above `scratch` ends with ` over 1 MiB, not saved ─`, and holds no `chars` there

### Requirement: Arrange mode hides the readout
WHILE arrange mode is on, the client SHALL show no readout.

#### Scenario: Enter and leave arrange mode
- **GIVEN** the layout `default` is in use, and the editor holds `one`
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no `chars`
- **WHEN** the user presses Esc
- **THEN** the line below the editor holds `3 chars`

### Requirement: The field show picks the counts
`show` of `[editor-counts]` SHALL be a list of `chars`, `words`, `lines` and `limit`. The readout SHALL hold the listed counts in the order of the list. The default SHALL be `["chars", "words", "lines", "limit"]`. With an empty list, the client SHALL show no readout.

#### Scenario: The defaults with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `editor-counts.show = ["chars", "words", "lines", "limit"]` and `editor-counts.labels = "words"`, each with the source `default`

#### Scenario: Two counts in another order
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `show = ["words", "chars"]`, and the layout `default` is in use
- **WHEN** the user types `hello world`
- **THEN** the line below the editor ends with ` 2 words · 11 chars ─`, and holds no `line` and no `MiB`

#### Scenario: Off
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `show = []`, and the layout `default` is in use
- **WHEN** the user types `hello world`
- **THEN** each cell of the line below the editor holds `─`

#### Scenario: A change while the client runs
- **GIVEN** a client with the layout `default` and no `[editor-counts]`, and the editor holds `one`
- **WHEN** the user writes `[editor-counts]` with `show = ["chars"]` to `clients/global.toml`, and runs `mu config reload`
- **THEN** the line below the editor ends with ` 3 chars ─`, and holds no `word`

### Requirement: The field labels sets the words of the counts
`labels` of `[editor-counts]` SHALL be `words`, `letters` or `none`, and its default SHALL be `words`. With `letters`, the counts SHALL read as `11c`, `2w` and `1l`. With `none`, they SHALL be the digits alone. With `letters` and `none`, the limit count SHALL be the percent alone.

#### Scenario: Letters
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `labels = "letters"`, and the layout `default` is in use
- **WHEN** the user types `hello world`
- **THEN** the line below the editor ends with ` 11c · 2w · 1l · <1% ─`

#### Scenario: No labels
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `labels = "none"`, and the layout `default` is in use
- **WHEN** the user types `hello world`
- **THEN** the line below the editor ends with ` 11 · 2 · 1 · <1% ─`

### Requirement: A layer sets each field of the counts
A layer that sets `show` SHALL replace the whole list of an earlier layer. A layer that sets one of `show` and `labels` SHALL keep the other field of the earlier layer.

#### Scenario: A device sets the list
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `show = ["chars", "words"]` and `labels = "letters"`
- **AND** `clients/devices/<id of laptop>.toml` holds `[editor-counts]` with `show = ["lines"]`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `editor-counts.show = ["lines"]` with the source `clients/devices/<id of laptop>.toml`
- **AND** stdout holds `editor-counts.labels = "letters"` with the source `clients/global.toml`

### Requirement: A bad table of counts makes its layer bad
The layer SHALL be bad, and its notice SHALL name the file and the field, in each of these cases:

- an unknown count, or a count twice, in `show`
- a `show` that is not a list of texts
- a `labels` that is not `words`, `letters` or `none`
- an unknown field in `[editor-counts]`

#### Scenario: An unknown count
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `show = ["bytes"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.show` and `bytes`

#### Scenario: A count twice
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `show = ["chars", "chars"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.show` and `chars`

#### Scenario: An unknown label form
- **GIVEN** `clients/global.toml` holds `[editor-counts]` with `labels = "short"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.labels` and `short`
