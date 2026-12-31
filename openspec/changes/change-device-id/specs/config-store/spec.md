## MODIFIED Requirements

### Requirement: The server checks every client layer at start
At the start, `mu server` SHALL read and check each file under `clients/` in the configuration directory. A bad client layer SHALL NOT stop the start. For each bad layer, the server SHALL write one line to stderr that names the file and the reason. A bad layer is a file that the server cannot read or parse. A file with an unknown field or a bad value is also a bad layer. So is a file under `clients/` that is not one of the layer files.

#### Scenario: A bad device layer at start
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds `echo = "loud"`, and `<dir>` holds the world `alpha/aria`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/<id of laptop>.toml` and `echo`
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
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` is a symbolic link to a file that does not exist
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/<id of laptop>.toml`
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
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` is a FIFO with no writer
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/<id of laptop>.toml`
- **AND** an API call on `<dir>/s.sock` succeeds

#### Scenario: A layer for an unknown kind
- **GIVEN** `<dir>/clients/kinds/tiu.toml` holds `echo = "show"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/kinds/tiu.toml` and `tiu`

### Requirement: The layer files of a client
The layer files SHALL be `clients/global.toml`, `clients/kinds/<kind>.toml`, `clients/os/<os>.toml` and `clients/devices/<id>.toml`, and each SHALL be optional. A kind SHALL be `tui`. An OS SHALL be `macos` or `linux`. The `<id>` SHALL be the id of a device of the server. A kind, an OS or a device with no file SHALL have no layer and SHALL NOT be an error.

#### Scenario: No clients directory
- **GIVEN** `<dir>` holds the world `alpha/aria` and no `clients` directory, and `mu server --config <dir> --socket <dir>/s.sock` serves
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "dim"` with the source `default`
- **AND** the exit status is 0

#### Scenario: A device with no file
- **GIVEN** the server has the devices `laptop` and `desk`, `<dir>/clients/devices/<id of laptop>.toml` holds `echo = "hide"`, and `mu server --config <dir> --socket <dir>/s.sock` serves
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device desk`
- **THEN** stdout holds `echo = "dim"` with the source `default`
- **AND** stderr is empty

### Requirement: Client layers merge from global to device
The client configuration of a kind, an OS and a device SHALL merge in this order: the defaults, `global.toml`, the kind, the OS and the device. A field SHALL take its value from the last layer that sets it. A table SHALL merge field by field. The table `[keys]` SHALL merge key by key, so a later layer replaces the binding of each key that it names and keeps the others. Two names of one key in two layers SHALL count as one key.

#### Scenario: The device wins
- **GIVEN** `clients/global.toml` holds `echo = "show"` and `clients/devices/<id of laptop>.toml` holds `echo = "hide"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: Keys merge key by key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"` and `"alt+p" = "world-prev"`
- **AND** `clients/os/<os>.toml` for the OS of the test holds `[keys]` with `"alt+p" = "none"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout binds `alt+n` to `world-next` with the source `clients/global.toml`
- **AND** stdout binds `alt+p` to `none` with the source `clients/os/<os>.toml`

#### Scenario: Two names of one key in two layers
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+z" = "editor-redo"`, `clients/devices/<id of laptop>.toml` holds `[keys]` with `"shift+ctrl+z" = "none"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout binds one key, Ctrl+Shift+Z, to `none` with the source `clients/devices/<id of laptop>.toml`
- **AND** stderr is empty

#### Scenario: A layer without echo keeps the earlier echo
- **GIVEN** `clients/global.toml` holds `echo = "hide"`, `clients/devices/<id of laptop>.toml` holds `[keys]` with `"alt+n" = "world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "hide"` with the source `clients/global.toml`

### Requirement: A bad layer is skipped as a whole
The resolution SHALL skip each bad layer, as for a layer with no file. It SHALL use each good layer. No field or binding of a bad layer SHALL apply.

#### Scenario: One bad binding skips its whole layer
- **GIVEN** `clients/global.toml` holds `echo = "show"`, `clients/devices/<id of laptop>.toml` holds `echo = "hide"` and `[keys]` with `"alt+n" = "fly"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "show"` with the source `clients/global.toml`
- **AND** stdout binds no key `alt+n`

### Requirement: GetClientConfig resolves one client
The call `GetClientConfig` SHALL take a kind, an OS and an optional name of a device. With no name, it SHALL use the device of the caller. It SHALL return the resolved client configuration and its revision. It SHALL return the source of each field and of each binding, and one notice for each bad layer that applies. A source SHALL be a file path relative to the configuration directory, or `default`. A notice SHALL name the file and the reason. A bad name SHALL be an error that names it.

#### Scenario: A notice for a bad layer that applies
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `echo = "loud"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/devices/<id of laptop>.toml` and `echo`
- **AND** the exit status is 0

#### Scenario: A bad device name in a call
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** a client calls `GetClientConfig` with the kind `tui`, the OS `linux` and the device `My Laptop`
- **THEN** the call fails, and its error contains `My Laptop`

#### Scenario: A bad kind in a call
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** a client calls `GetClientConfig` with the kind `gui`, the OS `linux` and the device `laptop`
- **THEN** the call fails, and its error contains `gui`

#### Scenario: A bad OS in a call
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** a client calls `GetClientConfig` with the kind `tui`, the OS `windows` and the device `laptop`
- **THEN** the call fails, and its error contains `windows`

#### Scenario: No notice for a bad layer of another device
- **GIVEN** the server has the devices `laptop` and `desk`, `clients/devices/<id of laptop>.toml` holds `echo = "loud"`, and the server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device desk`
- **THEN** stderr is empty

### Requirement: The revision of a client configuration
The revision SHALL be a text. A change to the content of a layer that applies to the client SHALL change it. So SHALL an added or a removed layer of that client. Without such a change, the revision SHALL stay the same, also across a restart of the server. `mu config show` SHALL print the revision on its first line, as `# revision <text>`.

#### Scenario: The same files give the same revision
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds `echo = "hide"`, and a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop` twice, with a restart of the server between the two runs
- **THEN** both first lines are the same

#### Scenario: A changed layer gives a new revision
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and the user ran `mu config show --server unix://<dir>/s.sock --device laptop`
- **WHEN** the user writes `echo = "hide"` to `<dir>/clients/devices/<id of laptop>.toml`, runs `mu config reload --server unix://<dir>/s.sock`, and runs the same `mu config show` again
- **THEN** the two first lines differ

#### Scenario: A layer of another device leaves the revision
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and the user ran `mu config show --server unix://<dir>/s.sock --device laptop`
- **WHEN** the user writes `echo = "hide"` to `<dir>/clients/devices/<id of desk>.toml`, runs `mu config reload --server unix://<dir>/s.sock`, and runs the same `mu config show` again
- **THEN** the two first lines are the same

### Requirement: mu config show prints one client configuration
`mu config show` SHALL print the configuration that `GetClientConfig` returns as TOML, with a comment on each field and each binding that names its source. The default of `--kind` SHALL be `tui`. The default of `--os` SHALL be the OS of the machine. The default of `--device` SHALL be the device of the caller. It SHALL write each notice to stderr. It SHALL NOT start a server. If no server answers, it SHALL exit with status 1, and stderr SHALL name the server URL.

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

### Requirement: The server keeps and writes the result of a reload
If the configuration directory does not exist at a reload, the server SHALL keep the current client layers, and `mu config reload` SHALL print a line to stderr that names the directory and exit with status 1. The server SHALL write each notice of a reload to its own stderr.

#### Scenario: A reload of a removed directory
- **GIVEN** `<dir>/clients/global.toml` holds `echo = "show"`, and a server serves `<dir>`
- **WHEN** the user moves `<dir>` away and runs `mu config reload`, and then runs `mu config show --device laptop`
- **THEN** the exit status of the reload is 1, and stderr contains `the configuration directory does not exist`
- **AND** stdout of the show holds `echo = "show" # clients/global.toml`

#### Scenario: The server writes the notices of a reload
- **GIVEN** a server serves `<dir>`
- **WHEN** the user writes `echo = "loud"` to `<dir>/clients/devices/<id of laptop>.toml` and runs `mu config reload`
- **THEN** stderr of the server gets a line with `clients/devices/<id of laptop>.toml` and `echo`

### Requirement: An attached client gets a new configuration
After a reload that changes `clients/`, the server SHALL send a new store hash to each watching client. A client SHALL fetch its configuration when the hash differs, and SHALL apply a new revision without a restart. After a gap in its watch stream, the client SHALL compare the hash again. If a layer that applies to the client is bad after the reload, the client SHALL show one notice for it.

#### Scenario: A new binding works without a restart
- **GIVEN** `mu client` runs on the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/<id of laptop>.toml`, runs `mu config reload`, and presses Alt+N in the client
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload while the stream is down
- **GIVEN** `mu client` runs on the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, connects through a relay, and the top row shows `[alpha/aria]`
- **WHEN** the relay cuts the connection and holds, the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/<id of laptop>.toml` and runs `mu config reload`, and then the relay releases
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload across a server restart
- **GIVEN** `mu client` runs on the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the server stops, the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/<id of laptop>.toml`, and a new server starts on the same socket with the same directory
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A bad layer after a reload
- **GIVEN** `mu client` runs on the device `laptop`, `clients/devices/<id of laptop>.toml` holds `echo = "hide"`, and the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user writes `echo = "loud"` to that file and runs `mu config reload`
- **THEN** the screen shows a notice with `clients/devices/<id of laptop>.toml` and `echo`
- **AND** after the user types `hello` and presses Enter, the cells of `> hello` are dim

#### Scenario: A clients directory that turns unlistable
- **GIVEN** the test runs as a user that is not root, and `mu client` runs on the device `laptop` on a server that serves `<dir>`
- **WHEN** the user sets the mode of `<dir>/clients` to 000 and runs `mu config reload`
- **THEN** the screen shows a notice that contains `clients`

### Requirement: A client gets the notices of its bad layers at attach
When `mu client` attaches, it SHALL show one notice for each bad layer that applies to it, and SHALL run with the good layers.

#### Scenario: A bad device layer at attach
- **GIVEN** `clients/global.toml` holds `echo = "show"`, `clients/devices/<id of laptop>.toml` holds `echo = "loud"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client` on the device `laptop`, types `hello` and presses Enter
- **THEN** the screen shows a notice with `clients/devices/<id of laptop>.toml` and `echo`
- **AND** the screen shows `> hello`, and its cells are not dim

### Requirement: The layout files
A layout file SHALL be `clients/layouts/<name>.toml`, where the name follows the rule of a device name. It SHALL hold the field `place`, a list of placement sentences, and can hold `quiet` and the tables `[outputs.<block>]`, and no other field. The server SHALL check each layout file at start and at reload. A bad layout file SHALL be skipped, with one notice that names the file and the reason. A file with the name of a built-in layout SHALL be bad.

#### Scenario: A layout file in use
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`
- **AND** `clients/global.toml` holds `layout = "mine"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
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

### Requirement: The layout field names the layout in use
The field `layout` of a client layer SHALL name a built-in layout or a layout file. It SHALL merge as any other field, and its default SHALL be `default`. `GetClientConfig` SHALL return the name, the lines, the quiet streams and the tables of that layout, and the source of the field. If the name is of no good layout, the reply SHALL hold `default` and a notice that names the layer and the layout.

#### Scenario: The device names another layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `layout = "default"`, and `clients/devices/<id of laptop>.toml` holds `layout = "bare"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `layout = "bare"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: A layout that does not exist
- **GIVEN** `clients/global.toml` holds `layout = "gone"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `gone`
- **AND** stdout holds the lines of `default`

#### Scenario: A change to a layout file changes the revision
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and the user ran `mu config show --device laptop`
- **WHEN** the user adds a line to `clients/layouts/mine.toml`, runs `mu config reload`, and runs the same `mu config show` again
- **THEN** the two first lines differ

### Requirement: SaveLayout writes a layout file
The call `SaveLayout` SHALL take a name, the lines, quiet streams and tables of a layout, a version, and whether the device of the caller uses the layout from now on. The server SHALL check the name and the layout with the rules of a layout file, and then the version. If each check passes, it SHALL write `clients/layouts/<name>.toml` as a whole, so that a reader never sees a part of it. It SHALL then read the directory again, as a reload does. A failed check SHALL be an error that names the reason, and SHALL write nothing.

#### Scenario: A save writes the file
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** a client calls `SaveLayout` with the name `mine` and the lines `output` and `editor below main`
- **THEN** `<dir>/clients/layouts/mine.toml` holds those two lines in `place`
- **AND** `mu layout list` names `mine`

#### Scenario: A save of a bad layout
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine` and the one line `output`
- **THEN** the call fails, and its error contains `editor`
- **AND** no file `<dir>/clients/layouts/mine.toml` exists

#### Scenario: A save with a built-in name
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `default` and the line `editor`
- **THEN** the call fails, and its error contains `default`

#### Scenario: A save with a bad name
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `../x` and the line `editor`
- **THEN** the call fails, and no file is written outside `<dir>/clients/layouts`

#### Scenario: A save with the name of two dots
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `..` and the lines `output` and `editor below main`
- **THEN** the call fails, and its error contains `..`
- **AND** `<dir>/clients` holds no file

#### Scenario: A save writes the tables
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main`, the quiet stream `sent` and a table of `main` with `omit` `pages`
- **THEN** `<dir>/clients/layouts/mine.toml` holds `quiet = ["sent"]` and `[outputs.main]` with `omit = ["pages"]`

### Requirement: A write checks first, and keeps links and permissions
The server SHALL make each check of a write call before its first write, so a refused call writes no file and makes no directory. It SHALL store the lines of a layout as mu writes them. A write to a symbolic link to a regular file SHALL replace that file and keep the link. A link to anything else SHALL be an error. A write SHALL keep the permissions of a file that it replaces. An error of a write SHALL hold no line of a file.

#### Scenario: A refused save writes no layout file
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds `echo = `, and a server serves `<dir>`
- **WHEN** a client on the device `laptop` calls `SaveLayout` with the name `mine`, the line `editor`, for its device
- **THEN** the call fails, and `<dir>/clients/layouts/mine.toml` does not exist

#### Scenario: A refused edit of a built-in layout writes no layout file
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds `echo = `, and a server serves `<dir>`
- **WHEN** a client on the device `laptop` calls `EditLayout` on `default` with the hide of `tabs`
- **THEN** the call fails, and `<dir>/clients/layouts/laptop.toml` does not exist

#### Scenario: A write to a linked device file
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` is a symbolic link to a file that holds `# shared` and `echo = "show"`
- **WHEN** a client on the device `laptop` calls `UseLayout` with the layout `default`
- **THEN** the path is still a symbolic link, and the linked file holds `# shared` and `layout = "default"`

#### Scenario: A link to a directory
- **GIVEN** `<dir>/clients/layouts/mine.toml` is a symbolic link to a directory outside `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine` and the line `editor`
- **THEN** the call fails, its error contains `clients/layouts/mine.toml` and `no regular file`, and holds no path outside `<dir>`
- **AND** the path is still a symbolic link, and the directory holds what it held

#### Scenario: A link to nothing
- **GIVEN** `<dir>/clients/layouts/mine.toml` is a symbolic link to a file that does not exist
- **WHEN** a client calls `SaveLayout` with the name `mine` and the line `editor`
- **THEN** the call fails, its error contains `a link to nothing`, and the file still does not exist

#### Scenario: A refused call makes no directory
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** a client on the device `laptop` calls `UseLayout` with an empty layout name and the key `alpha/ari`
- **THEN** the call fails, and `<dir>/clients` does not exist

#### Scenario: A save that makes a good layer bad
- **GIVEN** the text of `<dir>/clients/devices/<id of laptop>.toml` changed after the server read it, so that the edit of the field `layout` gives a bad layer
- **WHEN** a client on the device `laptop` calls `SaveLayout` with the name `mine`, the line `editor`, for its device
- **THEN** the call fails, and `<dir>/clients/layouts/mine.toml` does not exist

#### Scenario: A write keeps the permissions
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` has the mode 0640
- **WHEN** a client on the device `laptop` calls `UseLayout` with the layout `default`
- **THEN** the file has the mode 0640

#### Scenario: An error holds no line of the file
- **GIVEN** the text of a layer is `echo = "show"` and then the line `password hunter2`
- **WHEN** the server edits the field `layout` of that text
- **THEN** the error holds `line 2`, and does not hold `hunter2`

#### Scenario: A save stores the lines as mu writes them
- **GIVEN** a server serves an empty configuration directory
- **WHEN** a client calls `SaveLayout` with the lines `  output  ` and `editor   below   main`
- **THEN** the layout file holds the lines `output` and `editor below main`

### Requirement: SaveLayout with a key sets the entry of a world
The call `SaveLayout` SHALL also take an optional key, which is a world name or the name of a game. If the device of the caller uses the layout and the call holds a key, the server SHALL set the entry of that key in `[world-layouts]` of the settings of that device, in the same write as the layout file, and SHALL NOT set the field `layout`. A key in a call that does not use the layout SHALL be an error, and SHALL write nothing.

#### Scenario: A save with a key
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client on the device `laptop` calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main` and the key `alpha/aria`, for its device
- **THEN** `<dir>/clients/layouts/mine.toml` holds the two lines
- **AND** `<dir>/clients/devices/<id of laptop>.toml` holds the entry `"alpha/aria" = "mine"` in `[world-layouts]`, and no field `layout`

#### Scenario: A save with a key and no device
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the line `editor` and the key `alpha/aria`, and not for its device
- **THEN** the call fails, its error contains `device`, and `<dir>/clients/layouts/mine.toml` does not exist

### Requirement: UseLayout sets the layout of a device
The call `UseLayout` SHALL take the name of a layout, and act on the device of the caller. `SaveLayout` for that device SHALL do the same in the same write as the layout file. The server SHALL set the field `layout` in `clients/devices/<id>.toml`, where `<id>` is the id of the device, and SHALL keep each other line of the file, its comments included. With no such file, it SHALL make one. It SHALL then read the directory again.

#### Scenario: A device file with a comment
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds the comment `# my laptop` and `echo = "show"`, and a server serves `<dir>`
- **WHEN** a client on the device `laptop` calls `UseLayout` with the layout `default`
- **THEN** the file holds `# my laptop`, `echo = "show"` and `layout = "default"`

#### Scenario: No device file
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout use default` on the device `laptop`
- **THEN** `<dir>/clients/devices/<id of laptop>.toml` holds `layout = "default"`

### Requirement: UseLayout refuses what it cannot apply
An unknown layout SHALL be an error that names it, and SHALL write nothing. So SHALL a settings file of the device that is a bad layer.

#### Scenario: An unknown layout
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout use gone` on the device `laptop`
- **THEN** the exit status is 1, and stderr contains `gone`
- **AND** no file `<dir>/clients/devices/<id of laptop>.toml` exists

#### Scenario: A bad device layer
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds `echo = `, and a server serves `<dir>`
- **WHEN** a client on the device `laptop` calls `UseLayout` with the layout `default`
- **THEN** the call fails, and its error contains `clients/devices/<id of laptop>.toml`
- **AND** the file still holds `echo = `

### Requirement: An attached client gets a saved layout
After a `SaveLayout` or a `UseLayout`, the watch of the configuration SHALL send a new hash, as after a reload. Each attached client whose layout changed SHALL draw the new layout.

#### Scenario: A use from the command line
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the layout `bare`
- **WHEN** the user runs `mu layout use default` on the device `laptop` in another terminal
- **THEN** the bottom row of the client is the statusline

### Requirement: mu layout reaches only a private socket
`mu layout use <name>` SHALL call `UseLayout`, which acts on the device of the caller. No `mu layout` command SHALL have the flag `--device`. Each `mu layout` command SHALL follow the requirement "mu config reaches only a private socket". No `mu layout` command SHALL start a server.

#### Scenario: An open socket directory
- **GIVEN** a server serves `<dir>`, and the directory of its socket has mode 0755
- **WHEN** the user runs `mu layout list` on that socket
- **THEN** the exit status is 1, and stdout is empty

#### Scenario: No server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu layout list --server unix://<dir>/s.sock`
- **THEN** the exit status is 1, and no file `<dir>/s.sock` exists

### Requirement: EditLayout changes one line of a layout
The call `EditLayout` SHALL take the name of a layout, and one change. A change SHALL be one of these: place, hide or size a block, insert, replace or delete a line, set a table, or set `quiet`. The server SHALL apply the change with the rules of the client commands of the same names, and save the result as `SaveLayout` does. The reply SHALL hold the new layout, and SHALL say whether mu wrote the whole plan again.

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
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*", "pages"]`, `omit = ["chan-ooc"]` and `worlds = ["*"]`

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
For a built-in layout, `EditLayout` SHALL save under the name of the device of the caller if the name is free or if the request says to replace the layout that has it. A change that the layout rules refuse SHALL be an error with the reason, and SHALL write nothing.

#### Scenario: An edit of a built-in layout
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout block-hide default tabs` on the device `laptop`
- **THEN** `<dir>/clients/layouts/laptop.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: A bad edit
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout block-hide mine editor`
- **THEN** the exit status is 1, and stderr contains `editor`
- **AND** the file still holds two lines

### Requirement: The world layouts table names a layout for a world
The table `[world-layouts]` of a client layer SHALL map a world name or the name of a game to the name of a layout. An entry SHALL replace the entry of an earlier layer with the same key, and the other entries SHALL stay. `GetClientConfig` SHALL return each entry with its key, the name and the lines of its layout, and its source. An entry for a world that the server does not have SHALL give no notice.

#### Scenario: A device adds an entry
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`
- **AND** `clients/devices/<id of laptop>.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `world-layouts.alpha = "bare"` with the source `clients/global.toml`
- **AND** stdout holds `world-layouts."alpha/aria" = "default"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: A device replaces an entry
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, and `clients/devices/<id of laptop>.toml` holds `[world-layouts]` with `alpha = "default"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `world-layouts.alpha = "default"` with the source `clients/devices/<id of laptop>.toml`
- **AND** stdout does not hold `world-layouts.alpha = "bare"`

#### Scenario: An entry for a world that the server does not have
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `[world-layouts]` with `"zeta/zed" = "bare"`, and a server with no world serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty

#### Scenario: A change to the layout file of an entry changes the revision
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "mine"`, and the user ran `mu config show --device laptop`
- **WHEN** the user adds a line to `clients/layouts/mine.toml`, runs `mu config reload`, and runs the same `mu config show` again
- **THEN** the two first lines differ

### Requirement: UseLayout can set the layout of one world
`UseLayout` SHALL also take the name of a world or of a game. The server SHALL then set that entry of `[world-layouts]` in the device file, and SHALL NOT change the field `layout`. With an empty layout name, it SHALL remove the entry. `mu layout use <name>` with `--world <world>` or `--game <game>` SHALL set the entry. `mu layout forget` with one of the two flags SHALL remove it. A bad key, and a removal of an entry that the device file does not hold, SHALL be an error, and SHALL write nothing.

#### Scenario: A use for one world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `<dir>/clients/devices/<id of laptop>.toml` holds the comment `# my laptop` and `layout = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout use bare --world alpha/aria` on the device `laptop`
- **THEN** the file holds `# my laptop`, `layout = "default"`, and `"alpha/aria" = "bare"` in the table `[world-layouts]`

#### Scenario: A use for a game
- **GIVEN** `<dir>/clients` holds only `layouts/bare.toml`, which holds `place = ["output", "editor below main"]`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout use bare --game alpha` on the device `laptop`
- **THEN** `mu config show --device laptop` holds `world-layouts.alpha = "bare"` with the source `clients/devices/<id of laptop>.toml`
- **AND** it holds `layout = "default"` with the source `default`

#### Scenario: Forget the layout of a world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `<dir>/clients/devices/<id of laptop>.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"` and `alpha = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout forget --world alpha/aria` on the device `laptop`
- **THEN** the file holds `alpha = "default"`, and does not hold `alpha/aria`

#### Scenario: Forget an entry that is not there
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout forget --world alpha/ari` on the device `laptop`
- **THEN** the exit status is 1, stderr holds `alpha/ari`, and `<dir>/clients/devices/<id of laptop>.toml` does not exist

#### Scenario: Forget an entry that is not there, in each form of the file
- **GIVEN** the device file has no final newline, or CRLF line ends, or an empty `[world-layouts]` table, and holds no entry `alpha/aria`
- **WHEN** a client calls `UseLayout` with an empty layout name and the key `alpha/aria`
- **THEN** the call fails, and the text of the file is the same as before

#### Scenario: A use with a bad world id
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout use bare --world a/b/c` on the device `laptop`
- **THEN** the exit status is 1, and stderr contains `a/b/c`
- **AND** no file `<dir>/clients/devices/<id of laptop>.toml` exists

### Requirement: EditLayout of a built-in layout can name a world
`EditLayout` SHALL also take a world name. For a built-in layout, the server SHALL then save by the rules of the client for the current world: the same name, and the same entry or field of the device file.

#### Scenario: An edit of the built-in layout of one world
- **GIVEN** `<dir>/clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout block-place default "tabs at top" --world alpha/aria` on the device `laptop`
- **THEN** `<dir>/clients/layouts/laptop.alpha.aria.toml` holds four lines
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` and `layout = "default"`

### Requirement: mu config reload applies the directory
`mu config reload` SHALL ask the server to read and check the configuration directory again. The server SHALL apply the new client layers and the worlds. It SHALL NOT apply a change to `server.toml`, and the command SHALL print one line that says that this change applies at restart. The command SHALL print one line for each bad file to stderr. If every file is good, the exit status SHALL be 0. If a file is bad, it SHALL be 1. The good layers SHALL apply in both cases.

#### Scenario: A reload applies a client layer
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and `<dir>` holds no `clients` directory
- **WHEN** the user writes `echo = "hide"` to `<dir>/clients/global.toml`, runs `mu config reload --server unix://<dir>/s.sock`, and then runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** the exit status of the reload is 0
- **AND** stdout of the show holds `echo = "hide"` with the source `clients/global.toml`

#### Scenario: A reload with a bad layer
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user writes `echo = "show"` to `<dir>/clients/global.toml` and `echo = "loud"` to `<dir>/clients/devices/<id of laptop>.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/<id of laptop>.toml` and `echo`
- **AND** the exit status is 1
- **AND** `mu config show --server unix://<dir>/s.sock --device laptop` prints `echo = "show"` with the source `clients/global.toml`

#### Scenario: A reload applies a new world
- **GIVEN** a server serves `<dir>` with the world `alpha/aria` on `<dir>/s.sock`
- **WHEN** the user writes `extends = "tinymux"`, `host = "localhost"` and `port = 4201` to `<dir>/games/beta.toml`, writes an empty `<dir>/characters/beta/bryn.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stdout holds the line `beta/bryn: added`
- **AND** the exit status is 0
- **AND** an API call on `<dir>/s.sock` lists `alpha/aria` and `beta/bryn`

#### Scenario: A reload with two bad world files
- **GIVEN** a server serves `<dir>` with the worlds `alpha/aria` and `beta/bryn` on `<dir>/s.sock`
- **WHEN** the user writes `port = 0` to `<dir>/characters/alpha/aria.toml` and to `<dir>/characters/beta/bryn.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds a line that contains `characters/alpha/aria.toml` and a line that contains `characters/beta/bryn.toml`
- **AND** the exit status is 1

#### Scenario: A reload with a bad game of two worlds
- **GIVEN** a server serves `<dir>` with the worlds `alpha/aria` and `alpha/ann` on `<dir>/s.sock`, both of the game `alpha`
- **WHEN** the user writes `port = 0` to `<dir>/games/alpha.toml` and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds exactly one line that contains `games/alpha.toml`
- **AND** the exit status is 1

#### Scenario: A reload with two stray files
- **GIVEN** a server serves `<dir>` with the world `alpha/aria` on `<dir>/s.sock`
- **WHEN** the user creates `<dir>/worlds.toml` and `<dir>/games/Beta.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds a line that contains `worlds.toml` and a line that contains `games/Beta.toml`
- **AND** the exit status is 1

#### Scenario: A reload with a bad world file
- **GIVEN** a server serves `<dir>` with the world `alpha/aria` on `<dir>/s.sock`
- **WHEN** the user writes `port = 0` to `<dir>/characters/alpha/aria.toml` and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds a line that contains `characters/alpha/aria.toml` and `port`
- **AND** the exit status is 1
- **AND** an API call on `<dir>/s.sock` still lists `alpha/aria`

#### Scenario: A reload with a link to nothing in games
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and then the user adds `<dir>/games/ghost.toml` as a symbolic link to a file that does not exist and writes `echo = "hide"` to `clients/global.toml`
- **WHEN** the user runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr contains `games/ghost.toml`, and the exit status is 1
- **AND** `mu config show --server unix://<dir>/s.sock --device laptop` prints `echo = "hide"`

#### Scenario: A reload lists a changed server file
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and `<dir>/server.toml` is empty
- **WHEN** the user writes `[telemetry]` to `<dir>/server.toml` and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stdout holds a line that contains `server.toml` and `restart`
- **AND** the exit status is 0

#### Scenario: A second reload lists a changed server file again
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and after the start `<dir>/server.toml` got `[telemetry]` and `mu config reload --server unix://<dir>/s.sock` ran once
- **WHEN** the user runs `mu config reload --server unix://<dir>/s.sock` again
- **THEN** stdout holds a line that contains `server.toml` and `restart`

#### Scenario: A reload with no server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** the exit status is 1, and stderr contains `<dir>/s.sock`
- **AND** no file `<dir>/server.log` exists

### Requirement: A save names the version that it started from
`SaveLayout` SHALL take the version that the save started from, or no version for a new layout. The server SHALL compare it with the file, also if the server did not reload that file. IF the file has another version, or a file exists for a save with no version, or no file exists for a save with a version, THEN the call SHALL fail and write nothing. The error SHALL name the layout, and SHALL hold the version of a file that exists. The reply of a save SHALL hold the new version.

#### Scenario: Two saves in a row
- **GIVEN** a client called `SaveLayout` with the new name `mine`
- **WHEN** the client calls `SaveLayout` for `mine` with other lines and the version of the first reply
- **THEN** the call succeeds, and the file holds the lines of the second call

#### Scenario: A save from an older version
- **GIVEN** two clients have the same version of `mine`, and the first one saved `mine` with the line `tabs at top`
- **WHEN** the second client calls `SaveLayout` for `mine` with its version
- **THEN** the call fails, its error contains `mine`, and it holds the version that the first client got
- **AND** the file holds `tabs at top`

#### Scenario: A save over a hand edit
- **GIVEN** a client has the version of `mine`, and then the user adds a line to `clients/layouts/mine.toml` and runs no reload
- **WHEN** the client calls `SaveLayout` for `mine` with its version
- **THEN** the call fails, and the file holds the line of the user
- **AND** the next reply of `ListLayouts` holds that line too

#### Scenario: A new layout with a taken name
- **GIVEN** `clients/layouts/mine.toml` is a good layout file
- **WHEN** a client calls `SaveLayout` for `mine` with no version
- **THEN** the call fails, its error holds the version of the file, and the file is as before

#### Scenario: A taken name of a bad layout file
- **GIVEN** `clients/layouts/mine.toml` holds `place = `
- **WHEN** a client calls `SaveLayout` for `mine` with no version
- **THEN** the call fails, its error holds the version of the file, and the file still holds `place = `
- **AND** the same call with that version succeeds

#### Scenario: A save of a layout that is gone
- **GIVEN** a client has the version of `mine`, and then the user deletes `clients/layouts/mine.toml` and runs no reload
- **WHEN** the client calls `SaveLayout` for `mine` with its version
- **THEN** the call fails, its error contains `mine` and holds no version, and the file does not exist

#### Scenario: A refused save leaves the device file
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and no file `clients/devices/<id of laptop>.toml` exists
- **WHEN** a client on the device `laptop` calls `SaveLayout` for `mine` with no version, for its device
- **THEN** the call fails, and no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: Two saves at the same time
- **GIVEN** two clients have the same version of `mine`
- **WHEN** both call `SaveLayout` for `mine` with that version and with two contents at the same time
- **THEN** one call succeeds, the other one fails, and the file holds the content of the call that succeeded

#### Scenario: A path that is no file
- **GIVEN** `clients/layouts/mine.toml` is a FIFO
- **WHEN** a client calls `SaveLayout` for `mine`
- **THEN** the call fails, and its error contains `clients/layouts/mine.toml` and `no regular file`

### Requirement: An edit replaces another layout only on request
IF an edit of a built-in layout makes a layout whose name a layout file has, THEN `EditLayout` SHALL fail with an error that names that layout, and SHALL write nothing. WHERE the request says to replace it, the server SHALL write the new layout over that file. Each command of `mu layout` that changes a layout SHALL take the flag `--replace` for that. Without the flag, the error on stderr SHALL name the flag.

#### Scenario: The name is taken
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`
- **WHEN** the user runs `mu layout block-hide default tabs` on the device `laptop`
- **THEN** the exit status is 1, and stderr contains `laptop` and `--replace`
- **AND** the file still holds its two lines, and no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: A replace on request
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`
- **WHEN** the user runs `mu layout block-hide default tabs --replace` on the device `laptop`
- **THEN** the file holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: The flag with a free name
- **GIVEN** a server serves `<dir>`, which holds no layout file
- **WHEN** the user runs `mu layout block-hide default tabs --replace` on the device `laptop`
- **THEN** the exit status is 0, and `clients/layouts/laptop.toml` exists

#### Scenario: The flag with a player layout
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `tabs at top`
- **WHEN** the user runs `mu layout block-hide mine tabs --replace`
- **THEN** the file holds the lines `output` and `editor below main`, as without the flag
