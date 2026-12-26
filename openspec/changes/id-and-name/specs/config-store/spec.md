## MODIFIED Requirements

### Requirement: The layout files
A layout file SHALL be `clients/layouts/<name>.toml`, where the name follows the rule of a device name. It SHALL hold the field `place`, a list of placement sentences, and can hold `quiet` and the tables `[outputs.<block>]`, and no other field. The server SHALL check each layout file at start and at reload. A bad layout file SHALL be skipped, with one notice that names the file and the reason. A file with the name of a built-in layout SHALL be bad.

#### Scenario: A layout file in use
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`
- **AND** `clients/global.toml` holds `layout = "mine"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `layout = "mine"` with the source `clients/global.toml`
- **AND** stderr is empty

#### Scenario: A bad layout file at start
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `place` with the one line `output`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`
- **AND** the server serves

#### Scenario: A file with a built-in name
- **GIVEN** `<dir>/clients/layouts/default.toml` holds `place` with the one line `editor`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/layouts/default.toml` and `built-in`

#### Scenario: An unknown field of a layout file
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `place = ["editor"]` and `colour = "red"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `colour`

### Requirement: SaveLayout with a key sets the entry of a world
The call `SaveLayout` SHALL also take an optional key, which is a world name or the name of a game. With a device name and a key, the server SHALL set the entry of that key in `[world-layouts]` of the device layer, in the same write as the layout file, and SHALL NOT set the field `layout`. A key with no device name SHALL be an error, and SHALL write nothing.

#### Scenario: A save with a key
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main`, the device `laptop` and the key `alpha/aria`
- **THEN** `<dir>/clients/layouts/mine.toml` holds the two lines
- **AND** `<dir>/clients/devices/laptop.toml` holds the entry `"alpha/aria" = "mine"` in `[world-layouts]`, and no field `layout`

#### Scenario: A save with a key and no device
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the line `editor`, no device and the key `alpha/aria`
- **THEN** the call fails, its error contains `device`, and `<dir>/clients/layouts/mine.toml` does not exist

### Requirement: The world layouts table names a layout for a world
The table `[world-layouts]` of a client layer SHALL map a world name or the name of a game to the name of a layout. An entry SHALL replace the entry of an earlier layer with the same key, and the other entries SHALL stay. `GetClientConfig` SHALL return each entry with its key, the name and the lines of its layout, and its source. An entry for a world that the server does not have SHALL give no notice.

#### Scenario: A device adds an entry
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`
- **AND** `clients/devices/laptop.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `world-layouts.alpha = "bare"` with the source `clients/global.toml`
- **AND** stdout holds `world-layouts."alpha/aria" = "default"` with the source `clients/devices/laptop.toml`

#### Scenario: A device replaces an entry
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, and `clients/devices/laptop.toml` holds `[world-layouts]` with `alpha = "default"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `world-layouts.alpha = "default"` with the source `clients/devices/laptop.toml`
- **AND** stdout does not hold `world-layouts.alpha = "bare"`

#### Scenario: An entry for a world that the server does not have
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `"zeta/zed" = "bare"`, and a server with no world serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty

#### Scenario: A change to the layout file of an entry changes the revision
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "mine"`, and the user ran `mu config show --device laptop`
- **WHEN** the user adds a line to `clients/layouts/mine.toml`, runs `mu config reload`, and runs the same `mu config show` again
- **THEN** the two first lines differ

### Requirement: A bad world layouts entry
A key of `[world-layouts]` SHALL be a world name or the name of a game. Any other key SHALL make its layer bad, and the notice SHALL name the file and the key. An entry whose name is of no good layout SHALL NOT be in the reply of `GetClientConfig`. The reply SHALL hold a notice that names the layer, the key and the layout.

#### Scenario: A key with two slashes
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `"a/b/c" = "bare"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `a/b/c`

#### Scenario: An entry with a layout that does not exist
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "gone"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`, `alpha` and `gone`
- **AND** stdout does not hold `world-layouts.alpha`

### Requirement: EditLayout of a built-in layout can name a world
`EditLayout` SHALL also take a world name. For a built-in layout, the server SHALL then save by the rules of the client for the current world: the same name, and the same entry or field of the device file.

#### Scenario: An edit of the built-in layout of one world
- **GIVEN** `<dir>/clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout block-place default "tabs at top" --device laptop --world alpha/aria`
- **THEN** `<dir>/clients/layouts/laptop.alpha.aria.toml` holds four lines
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` and `layout = "default"`

### Requirement: UseLayout can set the layout of one world
`UseLayout` SHALL also take the name of a world or of a game. The server SHALL then set that entry of `[world-layouts]` in the device file, and SHALL NOT change the field `layout`. With an empty layout name, it SHALL remove the entry. `mu layout use <name>` with `--world <world>` or `--game <game>` SHALL set the entry. `mu layout forget` with one of the two flags SHALL remove it. A bad key, and a removal of an entry that the device file does not hold, SHALL be an error, and SHALL write nothing.

#### Scenario: A use for one world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `<dir>/clients/devices/laptop.toml` holds the comment `# my laptop` and `layout = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout use bare --world alpha/aria --device laptop`
- **THEN** the file holds `# my laptop`, `layout = "default"`, and `"alpha/aria" = "bare"` in the table `[world-layouts]`

#### Scenario: A use for a game
- **GIVEN** `<dir>/clients` holds only `layouts/bare.toml`, which holds `place = ["output", "editor below main"]`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout use bare --game alpha --device laptop`
- **THEN** `mu config show --device laptop` holds `world-layouts.alpha = "bare"` with the source `clients/devices/laptop.toml`
- **AND** it holds `layout = "default"` with the source `default`

#### Scenario: Forget the layout of a world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `<dir>/clients/devices/laptop.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"` and `alpha = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout forget --world alpha/aria --device laptop`
- **THEN** the file holds `alpha = "default"`, and does not hold `alpha/aria`

#### Scenario: Forget an entry that is not there
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout forget --world alpha/ari --device laptop`
- **THEN** the exit status is 1, stderr holds `alpha/ari`, and `<dir>/clients/devices/laptop.toml` does not exist

#### Scenario: Forget an entry that is not there, in each form of the file
- **GIVEN** the device file has no final newline, or CRLF line ends, or an empty `[world-layouts]` table, and holds no entry `alpha/aria`
- **WHEN** a client calls `UseLayout` with an empty layout name and the key `alpha/aria`
- **THEN** the call fails, and the text of the file is the same as before

#### Scenario: A use with a bad world id
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout use bare --world a/b/c --device laptop`
- **THEN** the exit status is 1, and stderr contains `a/b/c`
- **AND** no file `<dir>/clients/devices/laptop.toml` exists

### Requirement: A reload prints each change of a world
The command SHALL print one line on stdout for each world that the reload changed: `<world>: added`, `<world>: changed, applied`, `<world>: scripts changed, applied`, `<world>: removed` or `<world>: removed, stays until it disconnects`. A change line SHALL name each of `host`, `port`, `tls` and `login` that waits for the next connect. A world with the same values and scripts, and a script that the watcher already applied, SHALL get no line.

#### Scenario: Each kind of change
- **GIVEN** a server serves `<dir>` with the disconnected worlds `alpha/aria` and `alpha/ann`
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, removes `characters/alpha/ann.toml`, adds `characters/alpha/amy.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied`, `alpha/ann: removed` and `alpha/amy: added`

#### Scenario: A change is listed once
- **GIVEN** a reload printed `alpha/amy: added`
- **WHEN** the user runs `mu config reload` again with no change of a file
- **THEN** stdout holds no line that contains `alpha/`

#### Scenario: A comment is no change
- **WHEN** the user adds only a comment line to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** stdout holds no line that contains `alpha/aria`

#### Scenario: A changed script
- **GIVEN** a server with `--script-watch off` serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied`
- **AND** stdout holds no line with `alpha/aria: changed`

#### Scenario: A script and a field
- **GIVEN** a server with `--script-watch off` serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied` and `alpha/aria: changed, applied`

#### Scenario: A connected world with a new host and port
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes only the host and the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, host and port apply at the next connect`

#### Scenario: A connected world with a new port and a new line break
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes the port and `line_break` and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied, port applies at the next connect`

#### Scenario: A disconnected world with a new port
- **GIVEN** `alpha/aria` is disconnected
- **WHEN** the user changes the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied`

#### Scenario: Every field that can wait
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes the host, the port, the TLS and the login name, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, host, port, tls and login apply at the next connect`

#### Scenario: A world that waits to reconnect
- **GIVEN** `alpha/aria` is in the state `reconnecting`
- **WHEN** the user changes the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied`

#### Scenario: A world that is connecting
- **GIVEN** `alpha/aria` is in the state `connecting`
- **WHEN** the user changes the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, port applies at the next connect`

### Requirement: The server passes the renames of a save
`SaveLayout` SHALL take an optional list of renames, each an old and a new block name, at most 64. The server SHALL keep a step for each of the last 32 saves and edits of each layout in memory, also one with no rename, and `GetClientConfig` SHALL give them with the layout, with the versions before and after each save. IF an entry is no block name, THEN the save SHALL fail and write nothing.

#### Scenario: The renames come back
- **GIVEN** a server with the player layout `mine`
- **WHEN** a caller saves `mine` with the rename of `main-2` to `channels` and asks for the client configuration
- **THEN** the configuration holds that rename with the version before and the version after

#### Scenario: A bad id
- **GIVEN** a server with the player layout `mine`
- **WHEN** a caller saves it with a rename to `with`
- **THEN** the call fails with a reason that contains `with`, and the file does not change

#### Scenario: A server restart
- **GIVEN** a save with a rename, then a restart of the server
- **WHEN** a caller asks for the client configuration
- **THEN** it holds no rename

#### Scenario: The limit of one save
- **GIVEN** a server with `mine`
- **WHEN** a caller saves with 64 renames, and then with 65
- **THEN** the first save succeeds, and the second fails and writes nothing

#### Scenario: The oldest step goes
- **GIVEN** 33 saves of `mine`, each with a rename
- **WHEN** a caller asks for the client configuration
- **THEN** it holds 32 steps, and not the first

### Requirement: mu layout block-rename renames a block
`mu layout block-rename <layout> <block> <name>` SHALL call `EditLayout` with a rename. The server SHALL apply it with the rules of `/block-rename`, keep the rename as for `SaveLayout`, and reply with the new plan. The verb SHALL print the line about a leftover table, if there is one, to stderr.

#### Scenario: Rename from the shell
- **GIVEN** `mine` holds the lines `output` and `output as side right of main`
- **WHEN** the user runs `mu layout block-rename mine side comms`
- **THEN** the exit status is 0, and `mine.toml` holds `output as comms right of main`

#### Scenario: A taken name
- **GIVEN** the same layout
- **WHEN** the user runs `mu layout block-rename mine side main`
- **THEN** the exit status is 1, stderr contains `main`, and the file does not change

### Requirement: DescribeLayout gives the panes of a layout
The call `DescribeLayout` SHALL take the name of a layout, a width and a height. It SHALL return one entry for each block of the layout: its name, its kind, the number of its line, the rectangle that it takes on a screen of that size, whether it is in front of its stack, and a text that names its data source. `mu layout block-list <name>` SHALL print the entries, and with `--json` it SHALL print them as one JSON document.

#### Scenario: Describe gives each block
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server serves `<dir>`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs `mu layout block-list side --width 80 --height 24 --json`
- **THEN** stdout is JSON with five entries, one for each of `tabs`, `output`, `notices`, `editor` and `statusline`
- **AND** each entry has the name of its block and a line number
- **AND** the entry of `notices` has the width 24, and the entry of `tabs` has the width 80 and the height 1

#### Scenario: Describe of an unknown layout
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout block-list gone`
- **THEN** the exit status is 1, and stderr contains `gone`

#### Scenario: The data source of a table
- **GIVEN** a layout file `mine` whose `[outputs.main]` has `omit = ["pages"]`
- **WHEN** the user runs `mu layout block-list mine`
- **THEN** the line of `main` contains `without` and `pages`
