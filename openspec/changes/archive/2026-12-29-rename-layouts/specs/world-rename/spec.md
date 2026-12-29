# Spec Delta

## ADDED Requirements

### Requirement: A rename changes the lists of worlds of the layout files
WHEN a rename succeeds, each list `worlds` of each layout file SHALL hold `<new>` in the place of each pattern that is `<old>`, also if the pattern has upper-case letters. A pattern with `*` or `?` SHALL stay. Each comment and each other line of the file SHALL stay, and the file SHALL keep its name. A layout file with no such pattern SHALL stay as it is.

#### Scenario: A list with the name of the world
- **GIVEN** `clients/layouts/two.toml` places the output `comms` and holds a comment line above `[outputs.comms]` with `worlds = ["alpha/aria", "beta/*"]  # both`, and the disconnected world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria gamma/gil`
- **THEN** the file holds `worlds = ["gamma/gil", "beta/*"]  # both`, and each other line of the file is as before
- **AND** `mu layout plan-show two` on the socket prints `worlds = ["gamma/gil", "beta/*"]`

#### Scenario: Each form of a table
- **GIVEN** `clients/layouts/forms.toml` holds a list `worlds` with `alpha/aria` in an inline table, in a table that no line places, and in a list of several lines with a comment behind the pattern
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** each of the three lists holds `alpha/bryn` and not `alpha/aria`, and each comment of the file stays

#### Scenario: A pattern with upper-case letters
- **GIVEN** `clients/layouts/two.toml` holds `worlds = ["Alpha/Aria"]` in the table of an output
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the file holds `worlds = ["alpha/bryn"]`

#### Scenario: A file that does not name the world
- **GIVEN** `clients/layouts/device.alpha.aria.toml` holds `worlds = ["alpha/ann"]` in the table of an output
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** a file of that name still exists, and it holds the same bytes as before

#### Scenario: The output shows the renamed world
- **GIVEN** `mu client` is attached, and its layout has the output `comms` with `worlds = ["alpha/aria"]` and the stream of the lines of the game
- **WHEN** the user runs `mu world rename alpha/aria alpha/cara`, connects `alpha/cara`, and the game sends the line `hello`
- **THEN** the pane of `comms` shows `alpha/cara: hello`

#### Scenario: A layout file that the server cannot write
- **GIVEN** the test runs as a user that is not root, `clients/global.toml` holds an entry of `alpha/aria` in `[world-layouts]`, and `clients/layouts/two.toml` holds `worlds = ["alpha/aria"]` in the table of an output
- **AND** the directory `clients/layouts` has the mode 0500, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/layouts/two.toml`, and the exit status is 1
- **AND** the two files and `characters/alpha/aria.toml` hold what they held, and `ListWorlds` holds `alpha/aria`

#### Scenario: A journal that refuses the rename after the edit
- **GIVEN** a store with a journal that fails each rename, and `clients/layouts/two.toml` holds `worlds = ["alpha/aria"]` in the table of an output
- **WHEN** the store renames `alpha/aria` to `beta/bryn`
- **THEN** the call fails, and `clients/layouts/two.toml` holds the same bytes as before

### Requirement: A rename refuses a layout file that does not load
IF a layout file does not load, or the server cannot read a directory of the client layers or of the layout files, THEN the rename SHALL fail and change nothing, also if no client uses that layout. Its error SHALL name the file or the directory, and the reason. For a file in an old form, the error SHALL also name `mu migrate --apply`. The exit status SHALL be 1.

#### Scenario: A layout file with an unknown block
- **GIVEN** `clients/layouts/old.toml` holds a line that places no known block, no client uses `old`, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/layouts/old.toml`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/alpha/bryn.toml` does not exist

#### Scenario: A layout file in an old form
- **GIVEN** `clients/layouts/old.toml` holds `all_worlds = true` in the table of an output, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/layouts/old.toml` and `mu migrate --apply`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/alpha/bryn.toml` does not exist

#### Scenario: A directory that the server cannot read
- **GIVEN** the test runs as a user that is not root, a store with the world `alpha/aria`, and one of the directories `clients`, `clients/devices` and `clients/layouts` then gets the mode 0000
- **WHEN** the store renames `alpha/aria` to `alpha/bryn`
- **THEN** the call fails, and its error names that directory
- **AND** `characters/alpha/aria.toml` exists, and `characters/alpha/bryn.toml` does not exist

### Requirement: A rename keeps a change that somebody makes meanwhile
The server SHALL compare each client file with the expected text directly before it writes or undoes that file. IF somebody else changed the file before that check, THEN the file SHALL keep that change, and the error SHALL name the file. At a write, the rename SHALL then fail and undo each step before it. At an undo, the server SHALL go on with the other steps. A change that is saved between the check and the write is not covered.

#### Scenario: A hand edit during the rename
- **GIVEN** `clients/layouts/two.toml` holds `worlds = ["alpha/aria"]` in the table of an output, and the store checked a rename of `alpha/aria`
- **WHEN** a person adds a comment line to the file before the store writes it
- **THEN** the rename fails, and its error names `clients/layouts/two.toml`
- **AND** the file holds the comment line and `alpha/aria`, and `characters/alpha/aria.toml` holds what it held

#### Scenario: A hand edit before the undo
- **GIVEN** a store with a journal that fails each rename, and `clients/layouts/two.toml` holds `worlds = ["alpha/aria"]` in the table of an output
- **WHEN** the store renames `alpha/aria` to `alpha/bryn`, and a person writes another text to the file after the store wrote it and before the journal fails
- **THEN** the rename fails, and its error names `clients/layouts/two.toml`
- **AND** the file holds the text of the person, and `characters/alpha/aria.toml` holds what it held

#### Scenario: Two names of one file
- **GIVEN** `clients/layouts/b.toml` is a symbolic link to `clients/layouts/a.toml`, which holds `worlds = ["alpha/aria"]` in the table of an output
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the exit status is 0, `clients/layouts/a.toml` holds `worlds = ["alpha/bryn"]`, and `clients/layouts/b.toml` is still a link

### Requirement: A rename names each output that no longer shows the world
WHEN a list `worlds` matched `<old>` and matches `<new>` with no pattern after the rename, and a line of its layout places the output, `mu world rename` SHALL print one line on stderr. The line SHALL name the layout file, the field, each pattern that matched `<old>`, and the two names. The line SHALL NOT change stdout or the exit status. The reply of `RenameWorld` SHALL hold the text of each such line.

#### Scenario: A pattern of the old game
- **GIVEN** `clients/layouts/game.toml` places the output `pages`, whose table holds `worlds = ["alpha/*"]`, and the disconnected world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria gamma/gil`
- **THEN** stderr holds one line, with `clients/layouts/game.toml`, `outputs.pages.worlds`, `"alpha/*"`, `alpha/aria` and `gamma/gil`
- **AND** the last line of stdout is `alpha/aria: renamed to gamma/gil`, and the exit status is 0
- **AND** the file holds the same bytes as before

#### Scenario: A line and a last step that fails
- **GIVEN** the output of the scenario "A pattern of the old game", a service account and a fake `op` that fails each `item delete`, and the secret of `alpha/aria` is an item that the server made
- **WHEN** the user runs `mu world rename alpha/aria gamma/gil`
- **THEN** stderr holds the line about `outputs.pages.worlds` and the reference of the old item, and the exit status is 1

#### Scenario: Two patterns that matched
- **GIVEN** the table of a placed output holds `worlds = ["alpha/*", "*/aria", "beta/*"]`
- **WHEN** the user runs `mu world rename alpha/aria gamma/gil`
- **THEN** stderr holds one line for that output, with `"alpha/*"` and `"*/aria"` and not `"beta/*"`

#### Scenario: A list that still matches
- **GIVEN** three placed outputs with the lists `["alpha/*", "alpha/aria"]`, `["alpha/*", "gamma/*"]` and `["*"]`
- **WHEN** the user runs `mu world rename alpha/aria gamma/gil`
- **THEN** stderr is empty, and the exit status is 0

#### Scenario: An output that no line places
- **GIVEN** `clients/layouts/game.toml` holds the table `[outputs.pages]` with `worlds = ["alpha/*"]`, and no line of it places `pages`
- **WHEN** the user runs `mu world rename alpha/aria gamma/gil`
- **THEN** stderr is empty, and the exit status is 0
