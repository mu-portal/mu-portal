# Spec Delta

## ADDED Requirements

### Requirement: The verbs of mu layout and mu world take the names of the client commands
The verbs of `mu layout` and `mu world` that do the act of a client command SHALL take the name of that command, without the noun that the verb group names, as the table of the change lists. IF the user runs an old verb, such as `mu layout hide` or `mu world password`, THEN `mu` SHALL fail with a usage error.

#### Scenario: A new verb
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu layout plan-show --server unix://<dir>/s.sock bare`
- **THEN** stdout holds `1. output` and `2. editor below main`
- **AND** the exit status is 0

#### Scenario: An old verb of mu layout
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu layout hide --server unix://<dir>/s.sock bare notes`
- **THEN** the exit status is 2, and stderr contains `hide`

#### Scenario: An old verb of mu world
- **WHEN** the user runs `mu world password alpha/aria`
- **THEN** the exit status is 2, and stderr contains `password`

#### Scenario: The current world in an output
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu layout output-set --server unix://<dir>/s.sock --worlds current bare main`
- **THEN** the exit status is 0
- **AND** `mu layout output-set --server unix://<dir>/s.sock --worlds focus bare main` exits with status 2

## MODIFIED Requirements

### Requirement: The server checks every client layer at start
At the start, `mu server` SHALL read and check each file under `clients/` in the configuration directory. A bad client layer SHALL NOT stop the start. For each bad layer, the server SHALL write one line to stderr that names the file and the reason. A bad layer is a file that the server cannot read or parse. A file with an unknown field or a bad value is also a bad layer. So is a file under `clients/` that is not one of the layer files.

#### Scenario: A bad device layer at start
- **GIVEN** `<dir>/clients/devices/laptop.toml` holds `echo = "loud"`, and `<dir>` holds the world `alpha/aria`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/laptop.toml` and `echo`
- **AND** an API call on `<dir>/s.sock` lists the world `alpha/aria`

#### Scenario: A file that is not a layer
- **GIVEN** `<dir>/clients/extra.toml` holds `echo = "show"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/extra.toml`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A device file with a bad name
- **GIVEN** `<dir>/clients/devices/Laptop.toml` holds `echo = "show"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/Laptop.toml`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A link to nothing under clients
- **GIVEN** `<dir>/clients/devices/laptop.toml` is a symbolic link to a file that does not exist
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/laptop.toml`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A binding of a dot
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+." = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `"alt+period" = "client-quit"` with the source `clients/global.toml`

#### Scenario: An unlistable clients directory
- **GIVEN** the test runs as a user that is not root, and `<dir>/clients` exists with mode 000
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A control character in a layer name
- **GIVEN** `<dir>/clients/devices/` holds a file whose name is `lap`, the character ESC, and `.toml`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds no ESC character, and holds the character U+FFFD

#### Scenario: A line break in a layer name
- **GIVEN** `<dir>/clients/devices/` holds a file whose name is `lap`, a line break, and `.toml`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds exactly one line that contains `clients/devices/lap`

#### Scenario: A line break in a binding
- **GIVEN** `<dir>/clients/global.toml` holds `[keys]` with `"alt+\n" = "client-quit"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds exactly one line that contains `clients/global.toml`

#### Scenario: A link to an unreadable directory under clients
- **GIVEN** the test runs as a user that is not root, `<other>/locked` is a directory with mode 000 outside `<dir>`, and `<dir>/clients/devices/x` is a symbolic link to `<other>/locked`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds a line that contains `clients/devices/x`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A file that is not TOML
- **GIVEN** `<dir>/clients/notes.txt` exists
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/notes.txt`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A loop of links under clients
- **GIVEN** `<dir>/clients/devices/a` and `<dir>/clients/devices/b` are symbolic links to `<dir>/clients/devices`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds a line that contains `clients/devices/a`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A clients directory in another case
- **GIVEN** the file system of `<dir>` ignores case, and `<dir>/Clients/global.toml` holds `echo = "hide"`
- **WHEN** a server serves `<dir>` on `<dir>/s.sock`, and the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "hide"`

#### Scenario: A layer for an unknown OS
- **GIVEN** `<dir>/clients/os/windows.toml` holds `echo = "show"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/os/windows.toml` and `windows`

#### Scenario: A FIFO under clients
- **GIVEN** `<dir>/clients/devices/laptop.toml` is a FIFO with no writer
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/laptop.toml`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A layer for an unknown kind
- **GIVEN** `<dir>/clients/kinds/tiu.toml` holds `echo = "show"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/kinds/tiu.toml` and `tiu`

### Requirement: Client layers merge from global to device
The client configuration of a kind, an OS and a device SHALL merge in this order: the defaults, `global.toml`, the kind, the OS and the device. A field SHALL take its value from the last layer that sets it. A table SHALL merge field by field. The table `[keys]` SHALL merge key by key, so a later layer replaces the binding of each key that it names and keeps the others. Two names of one key in two layers SHALL count as one key.

#### Scenario: The device wins
- **GIVEN** `clients/global.toml` holds `echo = "show"` and `clients/devices/laptop.toml` holds `echo = "hide"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/laptop.toml`

#### Scenario: Keys merge key by key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"` and `"alt+p" = "world-prev"`
- **AND** `clients/os/<os>.toml` for the OS of the test holds `[keys]` with `"alt+p" = "none"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout binds `alt+n` to `world-next` with the source `clients/global.toml`
- **AND** stdout binds `alt+p` to `none` with the source `clients/os/<os>.toml`

#### Scenario: Two names of one key in two layers
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+z" = "editor-redo"`, `clients/devices/laptop.toml` holds `[keys]` with `"shift+ctrl+z" = "none"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout binds one key, Ctrl+Shift+Z, to `none` with the source `clients/devices/laptop.toml`
- **AND** stderr is empty

#### Scenario: A layer without echo keeps the earlier echo
- **GIVEN** `clients/global.toml` holds `echo = "hide"`, `clients/devices/laptop.toml` holds `[keys]` with `"alt+n" = "world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "hide"` with the source `clients/global.toml`

### Requirement: mu config show prints one client configuration
`mu config show` SHALL print the configuration that `GetClientConfig` returns as TOML, with a comment on each field and each binding that names its source. The default of `--kind` SHALL be `tui`. The default of `--os` SHALL be the OS of the machine. The default of `--device` SHALL follow the requirement "The device name". It SHALL write each notice to stderr. It SHALL NOT start a server. If no server answers, it SHALL exit with status 1, and stderr SHALL name the server URL.

#### Scenario: No server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** the exit status is 1, and stderr contains `<dir>/s.sock`
- **AND** no file `<dir>/s.sock` exists

#### Scenario: Another OS
- **GIVEN** `clients/os/linux.toml` holds `echo = "hide"` and `clients/os/macos.toml` holds `echo = "show"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --os linux --device laptop`
- **THEN** stdout holds `echo = "hide"` with the source `clients/os/linux.toml`

#### Scenario: An unknown OS flag
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop --os windows`
- **THEN** the exit status is 1, and stderr contains `windows`

#### Scenario: Show filters a control character in a notice
- **GIVEN** `<dir>/clients/global.toml` holds `[keys]` with `"alt+\u001b" = "client-quit"`, and a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds no ESC character, and holds the character U+FFFD

### Requirement: An attached client gets a new configuration
After a reload that changes `clients/`, the server SHALL send a new store hash to each watching client. The server SHALL keep no state about a client. A client SHALL fetch its configuration when the hash differs, and SHALL apply a new revision without a restart. After a gap in its watch stream, the client SHALL compare the hash again. If a layer that applies to the client is bad after the reload, the client SHALL show one notice for it.

#### Scenario: A new binding works without a restart
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/laptop.toml`, runs `mu config reload`, and presses Alt+N in the client
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload while the stream is down
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, connects through a relay, and the top row shows `[alpha/aria]`
- **WHEN** the relay cuts the connection and holds, the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/laptop.toml` and runs `mu config reload`, and then the relay releases
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload across a server restart
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the server stops, the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/laptop.toml`, and a new server starts on the same socket with the same directory
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A bad layer after a reload
- **GIVEN** `mu client` runs with the device `laptop`, `clients/devices/laptop.toml` holds `echo = "hide"`, and the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user writes `echo = "loud"` to that file and runs `mu config reload`
- **THEN** the screen shows a notice with `clients/devices/laptop.toml` and `echo`
- **AND** after the user types `hello` and presses Enter, the cells of `> hello` are dim

#### Scenario: A clients directory that turns unlistable
- **GIVEN** the test runs as a user that is not root, and `mu client` runs with the device `laptop` on a server that serves `<dir>`
- **WHEN** the user sets the mode of `<dir>/clients` to 000 and runs `mu config reload`
- **THEN** the screen shows a notice that contains `clients`

### Requirement: mu layout prints layouts
`mu layout list` SHALL print each layout of `ListLayouts` with a picture of its panes, each pane with the name of its block. `mu layout plan-show <name>` SHALL print the numbered lines of one layout, its `quiet` and tables as a layout file writes them, and its picture. If the name is of a bad layout file, it SHALL write the notice of the file to stderr and exit with status 1.

#### Scenario: The picture of classic
- **GIVEN** `<dir>/clients/layouts/classic.toml` holds `place` with the lines `output`, `tabs above main` and `editor below main`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout plan-show classic`
- **THEN** stdout holds the three lines of `classic`
- **AND** stdout holds a picture with the words `tabs`, `main` and `editor` from top to bottom

#### Scenario: The picture of default
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout plan-show default`
- **THEN** stdout holds the four lines of `default` and `quiet = ["sent"]`
- **AND** stdout holds a picture with the words `tabs`, `main`, `editor` and `statusline` from top to bottom

### Requirement: EditLayout changes one line of a layout
The call `EditLayout` SHALL take the name of a layout, one change, and an optional device name. A change SHALL be one of these: place, hide or size a block, insert, replace or delete a line, set a table, or set `quiet`. The server SHALL apply the change with the rules of the client commands of the same names, and save the result as `SaveLayout` does. The reply SHALL hold the new layout, and SHALL say whether mu wrote the whole plan again.

#### Scenario: An edit places a block
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout block-place mine "output as notices right of main, 30%"`
- **THEN** `mu layout plan-show mine` holds three lines, and the last is `3. output as notices right of main, 30%`

#### Scenario: An edit gives the same file as the command
- **GIVEN** two servers, each with the layout file `mine` of the lines `output`, `tabs above main` and `editor below main`
- **WHEN** a client of the first server runs the command `/block-hide tabs`, and the user runs `mu layout block-hide mine tabs` on the second server
- **THEN** the two files `clients/layouts/mine.toml` hold the same lines

#### Scenario: An insert from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout plan-insert mine 2 "output as notices right of main"`
- **THEN** `mu layout plan-show mine` holds `2. output as notices right of main` and `3. editor below main`

#### Scenario: A delete by id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as side right of main`
- **WHEN** the user runs `mu layout plan-delete mine side`
- **THEN** `mu layout plan-show mine` holds two lines

#### Scenario: A table from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine comms --show 'chan-*,pages' --omit chan-ooc --worlds all`
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*", "pages"]`, `omit = ["chan-ooc"]` and `all_worlds = true`

#### Scenario: A field that the verb does not name stays
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --omit chan-ooc`
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*"]` and `omit = ["chan-ooc"]`

#### Scenario: An empty value resets a field
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --show ''`
- **THEN** `mu layout plan-show mine` holds `omit = ["chan-ooc"]` and no `show`

#### Scenario: An output verb with no field
- **GIVEN** a server serves `<dir>` with the layout file `mine`
- **WHEN** the user runs `mu layout output-set mine main`
- **THEN** the exit status is not 0, and stderr contains `--show`

#### Scenario: The quiet streams from the command line
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a server serves that directory
- **WHEN** the user runs `mu layout quiet-set mine sent 'chan-*'`
- **THEN** `mu layout plan-show mine` holds `quiet = ["sent", "chan-*"]`

### Requirement: EditLayout refuses what it cannot save
For a built-in layout, `EditLayout` SHALL need the device name, and SHALL save under that name if the name is free or if the request says to replace the layout that has it. A change that the layout rules refuse SHALL be an error with the reason, and SHALL write nothing.

#### Scenario: An edit of a built-in layout
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout block-hide default tabs --device laptop`
- **THEN** `<dir>/clients/layouts/laptop.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: A bad edit
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout block-hide mine editor`
- **THEN** the exit status is 1, and stderr contains `editor`
- **AND** the file still holds two lines

### Requirement: DescribeLayout gives the panes of a layout
The call `DescribeLayout` SHALL take the name of a layout, a width and a height. It SHALL return one entry for each block of the layout: its id, its name, the number of its line, the rectangle that it takes on a screen of that size, whether it is in front of its stack, and a text that names its data source. `mu layout block-list <name>` SHALL print the entries, and with `--json` it SHALL print them as one JSON document.

#### Scenario: Describe gives each block
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server serves `<dir>`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs `mu layout block-list side --width 80 --height 24 --json`
- **THEN** stdout is JSON with five entries, one for each of `tabs`, `output`, `notices`, `editor` and `statusline`
- **AND** each entry has an id and a line number
- **AND** the entry of `notices` has the width 24, and the entry of `tabs` has the width 80 and the height 1

#### Scenario: Describe of an unknown layout
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout block-list gone`
- **THEN** the exit status is 1, and stderr contains `gone`

#### Scenario: The data source of a table
- **GIVEN** a layout file `mine` whose `[outputs.main]` has `omit = ["pages"]`
- **WHEN** the user runs `mu layout block-list mine`
- **THEN** the line of `main` contains `without` and `pages`

### Requirement: EditLayout of a built-in layout can name a world
`EditLayout` SHALL also take a world id. For a built-in layout, the server SHALL then save by the rules of the client for the current world: the same name, and the same entry or field of the device file.

#### Scenario: An edit of the built-in layout of one world
- **GIVEN** `<dir>/clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout block-place default "tabs at top" --device laptop --world alpha/aria`
- **THEN** `<dir>/clients/layouts/laptop.alpha.aria.toml` holds four lines
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` and `layout = "default"`

### Requirement: An edit starts from the file
`EditLayout` SHALL apply its change to the present content of the layout file, also if the server did not reload that file. IF the file is bad, THEN the call SHALL fail with the notice of the file, and SHALL write nothing. IF the file is gone, THEN the call SHALL fail with an error that names the layout.

#### Scenario: An edit keeps a hand edit
- **GIVEN** a server serves `mine` with the lines `output` and `editor below main`, and then the user adds the line `tabs at top` to the file and runs no reload
- **WHEN** the user runs `mu layout block-place mine "output as side right of main"`
- **THEN** the file holds `tabs at top` and `output as side right of main`

#### Scenario: An edit of a file that became bad
- **GIVEN** a server serves the good layout file `mine`, and then the user writes `place = ` to the file and runs no reload
- **WHEN** the user runs `mu layout block-place mine "tabs at top"`
- **THEN** the exit status is 1, and stderr contains `clients/layouts/mine.toml`
- **AND** the file still holds `place = `

#### Scenario: An edit of a file that is gone
- **GIVEN** a server serves the good layout file `mine`, and then the user deletes the file and runs no reload
- **WHEN** the user runs `mu layout block-place mine "tabs at top"`
- **THEN** the exit status is 1, stderr contains `mine`, and the file does not exist

#### Scenario: An edit of a new file
- **GIVEN** a server runs, and then the user writes the good layout file `mine` and runs no reload
- **WHEN** the user runs `mu layout block-place mine "tabs at top"`
- **THEN** the file holds its lines and `tabs at top`

### Requirement: An edit replaces another layout only on request
IF an edit of a built-in layout makes a layout whose name a layout file has, THEN `EditLayout` SHALL fail with an error that names that layout, and SHALL write nothing. WHERE the request says to replace it, the server SHALL write the new layout over that file. Each command of `mu layout` that changes a layout SHALL take the flag `--replace` for that. Without the flag, the error on stderr SHALL name the flag.

#### Scenario: The name is taken
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`
- **WHEN** the user runs `mu layout block-hide default tabs --device laptop`
- **THEN** the exit status is 1, and stderr contains `laptop` and `--replace`
- **AND** the file still holds its two lines, and no file `clients/devices/laptop.toml` exists

#### Scenario: A replace on request
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`
- **WHEN** the user runs `mu layout block-hide default tabs --device laptop --replace`
- **THEN** the file holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: The flag with a free name
- **GIVEN** a server serves `<dir>`, which holds no layout file
- **WHEN** the user runs `mu layout block-hide default tabs --device laptop --replace`
- **THEN** the exit status is 0, and `clients/layouts/laptop.toml` exists

#### Scenario: The flag with a player layout
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `tabs at top`
- **WHEN** the user runs `mu layout block-hide mine tabs --replace`
- **THEN** the file holds the lines `output` and `editor below main`, as without the flag
