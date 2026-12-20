# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: An output can show the streams of all worlds`
- TO: `### Requirement: An output can show the streams of a set of worlds`

- FROM: `### Requirement: A line in an output of all worlds names its owner`
- TO: `### Requirement: A line in an output of a set of worlds names its owner`

## MODIFIED Requirements

### Requirement: An output can show the streams of a set of worlds
An `output` whose table has `worlds` SHALL show its streams for each world that one of its patterns matches, in one pane. If the current world changes, it SHALL keep its lines. A pattern SHALL be a glob with `*` and `?` that matches the whole id of a world, and `*` SHALL also match `/`. A pattern that matches no world SHALL be no error. The table of `main` SHALL NOT set `worlds`.

#### Scenario: A page from another world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["*"]`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `/world-switch beta/bryn`, types `[Public] hi`, presses Enter, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` shows `beta/bryn: You say, "[Public] hi"`
- **AND** the pane of `main` shows `Welcome, aria.`

#### Scenario: Two worlds of three
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["alpha/*", "beta/bryn"]`, and the server has the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, `[Public] two` to `beta/bryn` and `[Public] three` to `gamma/gil`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` and `beta/bryn: You say, "[Public] two"`
- **AND** the client shows one warning line that contains `chat` and `gamma/gil`, and after that line no pane of `chat` shows `[Public] three`

#### Scenario: A list that leaves out the current world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["beta/*"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] hi`
- **THEN** the pane of `chat` does not show `[Public] hi`
- **AND** the pane of `main` shows one warning line that contains `chat` and `alpha/aria`

#### Scenario: A pattern that matches no world
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `worlds = ["zeta/*"]`, and the server has no world of the game `zeta`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `worlds = ["zeta/*"]`

#### Scenario: Patterns of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `show = ["chan-*", "pages"]` and `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `[outputs.comms]`, `show = ["chan-*", "pages"]` and `worlds = ["*"]`

#### Scenario: The main output of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `worlds`

#### Scenario: The id all
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as all right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds the line `3. output as all right of main`

#### Scenario: The scope after the place
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat of all worlds right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `of`

#### Scenario: A place command with the scope
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs `/block-place output as notices right of main`, `/output-set notices worlds all` and then `/world-switch nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `alpha/aria: 🔶 ` and contains `nowhere/nobody`

### Requirement: A line in an output of a set of worlds names its owner
Each line in an output with `worlds` SHALL start with its owner and `: `. This SHALL hold for a list that matches one world too. The owner of a line of a world SHALL be the id of the world. The owner of a notice of the client SHALL be the world that the notice belongs to. A notice that belongs to no world SHALL show in each output with `worlds` that shows the stream `notices`, whatever its patterns, with the owner `client`. The prefix SHALL be dim.

#### Scenario: Two worlds in one pane
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["*"]`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, runs `/world-switch beta/bryn`, and sends `[Public] two`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` above `beta/bryn: You say, "[Public] two"`

#### Scenario: One world in the list
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["alpha/aria"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"`

#### Scenario: A notice in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.main]` `show = ["main"]` and `[outputs.notices]` `worlds = ["*"]`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

#### Scenario: A notice of no world in a list of one game
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.notices]` `worlds = ["alpha/*"]`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

### Requirement: A world sends a line by its own layout
A line of a world SHALL go to the panes that the layout of that world names for its streams. A pane of an output with `worlds` SHALL show the lines of each world whose layout has an output with that id and the same list of patterns, and that the list matches. Two outputs with the same id and different lists SHALL have two panes. If the current world changes to a world whose layout has no such output, that pane SHALL NOT show.

#### Scenario: A world with another layout
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `worlds = ["*"]`, and the world `beta/bryn` has the layout `default`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

#### Scenario: Two lists for one id
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `worlds = ["alpha/*"]`
- **AND** the world `beta/bryn` has a layout with the same lines and `[outputs.chat]` `worlds = ["*"]`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

### Requirement: A line shows in each output that matches it
A line SHALL show in each `output` that shows it. An output SHALL show a line if one of its streams matches the `show` of the output and none matches its `omit`, and, for an output with `worlds`, if one of its patterns matches the world of the line. One output SHALL show a line one time.

#### Scenario: Two outputs show main
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the panes of `main` and `log` each show `Welcome, aria.`

#### Scenario: A line in two streams of one output
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`
- **AND** the layout `default` is in use with `[outputs.main]` `show = ["main", "notices", "pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `page hi`
- **THEN** the pane of `main` shows `You say, "page hi"` one time

#### Scenario: A stream that only a list of other worlds shows
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `omit = ["pages"]` and `[outputs.pages]` `worlds = ["beta/*"]`, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** no pane shows the line
- **AND** the pane of `main` shows one warning line that contains `pages` and `alpha/aria`

### Requirement: The tables of a layout are checked
A layout SHALL be bad if a key of `outputs` is no id, if a table holds a field other than `show`, `omit` and `worlds`, if a table names a block that the plan places and that is no `output`, or if the layout holds more than 32 tables.

#### Scenario: A table of the editor
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.editor]` with `show = ["pages"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.editor`

#### Scenario: An unknown field of a table
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.main]` with `shows = ["main"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `shows`

#### Scenario: The old field all_worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `all_worlds = true`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `all_worlds`, `output-worlds` and `mu migrate --apply`

#### Scenario: A table of no line has no part in a check
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`, `[outputs.main]` with `show = ["main"]`, and `[outputs.gone]` with `show = ["notices"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A table of no line takes no line
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.gone]` `show = ["pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** the pane of `main` shows one warning line that contains `pages`

#### Scenario: Thirty-two tables
- **GIVEN** a layout file with 32 tables of `outputs`
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: Too many tables
- **GIVEN** a layout file with 33 tables of `outputs`
- **WHEN** mu reads it
- **THEN** the error holds `32`

### Requirement: At most one output is the main output
A layout SHALL hold at most one `output` with the id `main`, and a layout with none SHALL be good. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own id with `as`. The id `main` SHALL give the block no other role than its default `show`, and than the pane of a world that the requirement "The pane of a world" gives it.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor` and `output left of notices`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **WHEN** the user runs `mu layout plan-show side`
- **THEN** the exit status is 0, and stdout holds `1. output as side` and `2. editor below side`

#### Scenario: No main output and no output of the notices
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A second main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as main right of editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `main`

#### Scenario: A second screen with no main
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, `quiet = ["*"]`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **AND** `clients/devices/side.toml` holds `layout = "side"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device side` in a terminal of 80 columns and 24 rows, the world `alpha/aria` sends `Welcome, aria.` in the stream `main`, and then the line `Hi there.` in the stream `pages`
- **THEN** the pane of `side` shows `Hi there.`
- **AND** no row shows `Welcome, aria.`, and no row shows a warning line
- **AND** row 24 is the editor

#### Scenario: The default layout keeps main
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout plan-show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`, and `quiet = ["sent"]`

#### Scenario: The table of main with all worlds in a layout with no main
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as notices` and `editor below notices`, and `[outputs.main]` with `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `worlds`

### Requirement: The pane of a world
The pane of a world SHALL be the pane of the output `main` of the layout of that world. IF that layout holds no `main`, THEN it SHALL be the pane of the output on the lowest-numbered output line of the plan, also when that output shows no line of the world or has `worlds`. WHILE another output is in front of the stack of that output, it SHALL be the pane of the output in front. The pane of no world SHALL follow the same rule in the layout of no world.

#### Scenario: The lowest-numbered output line
- **GIVEN** the layout of `alpha/aria` holds the lines `editor`, `output as chat above editor` and `output as side left of chat`, with `[outputs.chat]` `show = ["chan-*", "notices"]`, and `alpha/aria` is the current world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `chat`

#### Scenario: The main output beats the order of the lines
- **GIVEN** the layout of `alpha/aria` holds the lines `editor`, `output as side above editor` and `output left of side`, and `alpha/aria` is the current world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `main` of `alpha/aria`

#### Scenario: The output in front of the stack
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`, and `alpha/aria` is the current world
- **WHEN** the user runs the entry `pane-next`, and the client takes a snapshot
- **THEN** the title row shows `side [chat]`, and the pane of the world is the pane of `chat`

#### Scenario: The first output shows all worlds
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `worlds = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the one shared pane of `side`

#### Scenario: The pane of no world
- **GIVEN** the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`, and the server has no world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `side` of no world

### Requirement: A place changes no table
A `/block-place` SHALL change no table. A table SHALL stay when its output is hidden, and SHALL apply again when a line places that id. A table of an id that no line places SHALL have no effect.

#### Scenario: A move keeps the table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-place output as comms right of main`
- **THEN** the third line is `output as comms right of main`
- **AND** `/output-set comms` shows `show = ["chan-*"]` and `worlds = ["*"]`

#### Scenario: A hidden output keeps its table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-hide comms` and then `/block-place output as comms right of main`
- **THEN** `/output-set comms` shows `show = ["chan-*"]`

#### Scenario: A table of no line
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.gone]` with `show = ["chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `[outputs.gone]`

### Requirement: A prompt goes to the outputs that show its streams
A prompt of a world SHALL be the unfinished line of each `output` of that world that shows it. An `output` with `worlds` SHALL show no prompt, because its pane is shared. This SHALL hold for a list that matches one world too.

#### Scenario: A prompt in two outputs
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as log right of main` and `output as chat below log`, with `[outputs.log]` `show = ["main"]` and `[outputs.chat]` `show = ["chan-*"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the panes of `main` and `log` show `HP 10>` as their unfinished line, and the pane of `chat` does not

#### Scenario: No prompt in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]` and `worlds = ["*"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the pane of `log` does not show `HP 10>`

#### Scenario: No prompt in an output of one world
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]` and `worlds = ["alpha/aria"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the pane of `log` does not show `HP 10>`
- **AND** the pane of `main` shows `HP 10>` as its unfinished line

## ADDED Requirements

### Requirement: A bad list of worlds is refused
IF the list `worlds` of a table is empty, holds more than 32 patterns, or holds a pattern that is empty, longer than 129 characters, or has a character other than `a` to `z`, `0` to `9`, `-`, `/`, `*` and `?`, THEN the layout SHALL be bad. A pattern with no `*` and no `?` SHALL be a world id. Before mu checks a pattern, it SHALL turn each upper-case letter to lower case. The error SHALL name the field `outputs.<id>.worlds`.

#### Scenario: An empty list of worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = []`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds`

#### Scenario: A game name with no wildcard
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["alpha"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds` and `alpha`

#### Scenario: An empty pattern
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = [""]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds`

#### Scenario: A character that no world id holds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["alpha/a_b*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds` and `alpha/a_b*`

#### Scenario: A list of worlds at both limits
- **GIVEN** a layout file whose output `side` has `worlds` with 32 patterns, one of them of 129 characters
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: A list of 33 worlds
- **GIVEN** a layout file whose output `side` has `worlds` with 33 patterns
- **WHEN** mu reads it
- **THEN** the error names `outputs.side.worlds` and holds `32`

#### Scenario: A pattern of 130 characters
- **GIVEN** a layout file whose output `side` has `worlds` with one pattern of 130 characters
- **WHEN** mu reads it
- **THEN** the error names `outputs.side.worlds` and holds `129`

#### Scenario: A pattern in upper case
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["Alpha/*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `worlds = ["alpha/*"]`

### Requirement: An output of a set of worlds keeps the notices only with the pattern of every world
IF the list of an output with `worlds` holds no pattern `*`, THEN that output SHALL NOT count as an output that shows the stream `notices`. So a layout whose only output that shows `notices` has a list with no `*` SHALL be bad, and the client SHALL refuse a change that leaves the layout in that state.

#### Scenario: The only notices output of one game
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]` and `worlds = ["alpha/*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: The only notices output of every world
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]` and `worlds = ["alpha/*", "*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0

#### Scenario: A command that narrows the only notices output
- **GIVEN** the layout in use holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `worlds = ["*"]`
- **WHEN** the user runs `/output-set side worlds alpha/*`
- **THEN** the pane of `side` shows a warning line that contains `notices`
- **AND** `/output-set side` shows `worlds = ["*"]`
