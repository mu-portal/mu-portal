# Spec Delta

## ADDED Requirements

### Requirement: A layout can set the target of an editor
The table `[editors.<name>]` of a layout SHALL hold only `to`, the name of an output. IF the table has another field, names a block that is not an editor, or `to` is no block name, THEN the layout SHALL be bad, and the error SHALL name the table. A `to` that names no output of the plan SHALL NOT make the layout bad.

#### Scenario: A table of an editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `[editors.editor]` with `to = "pages"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `[editors.editor]` and `to = "pages"`

#### Scenario: A table of an output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `[editors.main]` with `to = "main"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editors.main`

#### Scenario: Another field
- **GIVEN** `clients/layouts/mine.toml` holds the line `editor` and `[editors.editor]` with `from = "main"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `from`

## MODIFIED Requirements

### Requirement: A layout can hold several editors
Each `editor` after the first SHALL set its own name with `as`. Each editor SHALL keep its own text for each world, and one more text while there is no current world. A key that sends SHALL send the text of the editor with the input focus to its target, and SHALL clear only that editor. The target of an editor with no binding is the current world. The editors of a world with no binding SHALL share the input history of that world.

#### Scenario: Two editors keep two texts
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one`, presses Alt+E, and types `two`
- **THEN** the left editor holds `one`, and the right editor holds `two`

#### Scenario: Enter sends the editor with the input focus
- **GIVEN** the layout of the scenario "Two editors keep two texts", the editor `editor` holds `one`, and `scratch` holds `two` and has the input focus
- **WHEN** the user presses Enter
- **THEN** the server records a player event `two` for `alpha/aria`
- **AND** the left editor still holds `one`, and the right editor is empty

#### Scenario: One text for each world
- **GIVEN** the layout of the scenario "Two editors keep two texts", the fake worlds `alpha/aria` and `beta/bryn`, and `scratch` holds `two` for `alpha/aria`
- **WHEN** the user presses Alt+Right
- **THEN** the editor `scratch` is empty
- **WHEN** the user presses Alt+Left
- **THEN** the editor `scratch` holds `two`

#### Scenario: A second editor with no id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `editor above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `editor`

#### Scenario: Five editors
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and four more lines that each place an editor with its own name
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

### Requirement: A rule lies between each two panes
The client SHALL draw a rule of one column of `│` between two parts of a split of columns, and a rule of one row of `─` between two parts of a split of rows. Where two rules meet, it SHALL draw the box character that joins them. It SHALL draw no rule on the outer edge, except one under a bound editor with none. Each rule SHALL take its row or its column from the parts beside it. The readout of an editor SHALL cover the cells of a rule that it takes, also a joined box character.

#### Scenario: The joins of a rule
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 2 holds `─` in each column and `┬` in column 56
- **AND** the rule above the editor holds `┴` in column 56, and column 56 holds `│` in each row between

#### Scenario: No rule on the outer edge
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** column 1 and column 80 hold no `│`, and row 1 and row 24 hold no `─`

#### Scenario: A readout covers a join
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 25%`, and a server has the fake world `alpha/aria`
- **WHEN** the user types `hello world` in `mu client`, in a terminal of 80 columns and 24 rows
- **THEN** row 23 ends with ` 11 chars · 2 words · 1 line · <1% of 1 MiB ─`
- **AND** row 23 holds no `┴`

#### Scenario: A bound editor at the bottom edge
- **GIVEN** the layout in use holds the lines `output`, `output as pages right of main` and `editor as reply below pages`, `[outputs.pages]` sets `group = "player"`, `[editors.reply]` sets `to = "pages"`, and no block lies below `reply`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 holds a rule under `reply` with the label of `reply`, and row 23 is the last row of `reply`

### Requirement: A tab lasts until the layout on the screen changes
The tabs of a pane SHALL stay until the client stops, or the layout on the screen loses the output of the pane or changes its `group`, `show`, `omit` or `worlds`. Then the core SHALL drop each tab beside `all` with its lines, and the tab `all` SHALL be in front. Another change of the layout SHALL keep the tabs. Later lines SHALL make new tabs. WHEN a client starts, the lines that the core loads from the journal SHALL make the tabs, as new lines do.

#### Scenario: A new layout drops the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`
- **WHEN** a configuration gives the current world another layout whose output `comms` has `show = ["chan-p*"]`, and the core gives a snapshot
- **THEN** the pane of `comms` has no tab beside `all`

#### Scenario: A new client makes the tabs from the journal
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `[Public] Bob: hi`, and a layout with the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** a second client starts
- **THEN** its title row of `comms` shows `[comms] | [all] chan-public`

#### Scenario: A resize keeps the tabs
- **GIVEN** the layout in use has the output `comms` with `group = "stream"` right of `main`, whose tab `chan-public` is in front
- **WHEN** the user runs `/block-size comms 40%`
- **THEN** the tab `chan-public` of `comms` is still in front

#### Scenario: A binding keeps the tabs
- **GIVEN** the layout in use has the output `pages` with `group = "player"` and the editor `reply`, and the tab `Bob` of `pages` is in front
- **WHEN** the user runs `/editor-set reply to pages`
- **THEN** the tab `Bob` of `pages` is still in front, and the line below `reply` holds `to Bob`
