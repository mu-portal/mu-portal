# config-store Specification

## Purpose
Defines how the server owns the configuration directory. It covers the check of each file, the client configuration of one client, the report of a bad file, and the reload.

## Requirements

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
The layer files SHALL be `clients/global.toml`, `clients/kinds/<kind>.toml`, `clients/os/<os>.toml`, `clients/devices/<id>.toml` and `clients/surfaces/<id>/<id of the surface>.toml`, and each SHALL be optional. A kind SHALL be `tui`. An OS SHALL be `macos` or `linux`. The `<id>` SHALL be the id of a device of the server, and the `<id of the surface>` the id of a surface of that device. A kind, an OS, a device or a surface with no file SHALL have no layer and SHALL NOT be an error.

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

### Requirement: Client layers merge from global to surface
The client configuration of a kind, an OS, a device and a surface SHALL merge in this order: the defaults, `global.toml`, the kind, the OS, the device and the surface. A field SHALL take its value from the last layer that sets it. A table SHALL merge field by field. The table `[keys]` SHALL merge key by key, so a later layer replaces the binding of each key that it names and keeps the others. Two names of one key in two layers SHALL count as one key.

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
The call `GetClientConfig` SHALL take a kind, an OS, and at most one of the name of a device and the id of a surface. With neither, it SHALL use the device of the caller. It SHALL return the resolved configuration, its revision, the source of each field and of each binding, and one notice for each bad layer that applies. A source SHALL be a file path relative to the configuration directory, or `default`. A notice about a layer SHALL name the file and the reason. A bad name SHALL be an error that names it.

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

### Requirement: mu config reaches only a private socket
`mu config show` and `mu config reload` SHALL refuse a socket directory that exists and that another user owns, or whose mode gives access to the group or to others. The command SHALL write an error to stderr that names the directory and the mode, print nothing to stdout, and exit with status 1. Each command SHALL write the text that the server sends to stdout with each control character, other than the line break and the tab, as U+FFFD.

#### Scenario: An open socket directory
- **GIVEN** a server serves `<dir>`, and the directory of its socket has mode 0755
- **WHEN** the user runs `mu config show --device laptop` on that socket
- **THEN** the exit status is 1, stdout is empty, and stderr names the directory of the socket and the mode 0755

#### Scenario: A control character in the reply
- **GIVEN** a reply of `GetClientConfig` whose revision holds ESC, and a reload reply whose restart path holds ESC
- **WHEN** `mu config show` and `mu config reload` render them
- **THEN** neither output holds ESC, and the restart output is one line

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

### Requirement: A failed fetch is tried again
If the fetch of the configuration fails while the store hash still differs, the client SHALL show one notice and SHALL fetch again after a wait that grows with each failure.

#### Scenario: A failed fetch is tried again
- **GIVEN** an attached client got a store hash that differs from the hash of its configuration
- **WHEN** the fetch of the configuration fails
- **THEN** the client shows one notice, waits 100 ms, and fetches again
- **AND** each later failure waits longer, and an applied configuration starts the waits again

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

### Requirement: ListLayouts gives every layout
The call `ListLayouts` SHALL return each built-in layout and each good layout file: its name, its lines, its quiet streams, its tables, and whether it is built in. The order SHALL be by name. The reply SHALL also hold the notice of each bad layout file.

#### Scenario: The list with one player layout
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a server serves that directory
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and `mine` in that order
- **AND** `default` has the mark `built-in`, and `mine` has none

#### Scenario: The list with a bad layout file
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the one line `output`, and a server serves that directory
- **WHEN** the user runs `mu layout list`
- **THEN** stdout does not name `mine`
- **AND** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

### Requirement: SaveLayout writes a layout file
The call `SaveLayout` SHALL take a name, the lines, quiet streams and tables of a layout, a version, and who uses it: a surface, a device or nobody. The server SHALL check the name and the layout with the rules of a layout file, and then the version. If each check passes, it SHALL write `clients/layouts/<name>.toml` as a whole, so a reader never sees a part of it. It SHALL then read the directory again, as a reload does. A failed check SHALL give an error with the reason and write nothing.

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

### Requirement: A write makes the directories that it needs
Before a write, the server SHALL make `clients`, `clients/layouts`, `clients/devices`, `clients/surfaces` and the directory of the device in `clients/surfaces` if the write needs them and they are missing. A link to a directory SHALL count as a directory, and the write SHALL go through the link. If one of these paths exists and is not a directory, the call SHALL fail with an error that names the path, and SHALL write nothing.

#### Scenario: A save through a linked directory
- **GIVEN** `<dir>/clients` is a symbolic link to a directory that holds `layouts/mine.toml` with the lines `output` and `editor below main`
- **WHEN** a client calls `EditLayout` on `mine` with the place `tabs above main`
- **THEN** the call succeeds, and the file `layouts/mine.toml` of the linked directory holds the lines `output`, `editor below main` and `tabs above main`
- **AND** `<dir>/clients` is still a symbolic link

#### Scenario: A clients path that is a file
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory, and the user then makes the empty file `<dir>/clients`
- **WHEN** a client calls `SaveLayout` with the name `mine` and the lines `output` and `editor below main`
- **THEN** the call fails, and its error contains `clients`
- **AND** `<dir>/clients` is still an empty file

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

### Requirement: A write ends with a reload if its caller goes away
A write call SHALL finish its files and the reload after it, also if its caller goes away in the middle, as a call with a deadline that ends does. So the server never serves an older state than its files hold after a write.

#### Scenario: The caller goes away
- **GIVEN** a server serves `<dir>`, and a client calls `SaveLayout` with the name `mine` and the line `editor`
- **WHEN** the client drops the call after the server started it
- **THEN** `<dir>/clients/layouts/mine.toml` exists, and the store hash of the server changed

### Requirement: SaveLayout with a key sets the entry of a world
The call `SaveLayout` SHALL also take an optional key, which is a world name or the name of a game. If the device of the caller or a surface of it uses the layout and the call holds a key, the server SHALL set the entry of that key in `[world-layouts]` of the settings of that device or of that surface, in the same write as the layout file, and SHALL NOT set the field `layout`. A key in a call that does not use the layout SHALL be an error, and SHALL write nothing.

#### Scenario: A save with a key
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client on the device `laptop` calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main` and the key `alpha/aria`, for its device
- **THEN** `<dir>/clients/layouts/mine.toml` holds the two lines
- **AND** `<dir>/clients/devices/<id of laptop>.toml` holds the entry `"alpha/aria" = "mine"` in `[world-layouts]`, and no field `layout`

#### Scenario: A save with a key and no device
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main`, and the key `alpha/aria`, and not for its device
- **THEN** the call fails, its error contains `device`, and `<dir>/clients/layouts/mine.toml` does not exist

### Requirement: UseLayout sets the layout of a device or a surface
The call `UseLayout` SHALL take the name of a layout, and act on the device of the caller, or on the surface of that device that the call names. `SaveLayout` for that device or that surface SHALL do the same in the same write as the layout file. The server SHALL set the field `layout` in the settings file of that device or of that surface, and SHALL keep each other line of the file, its comments included. With no such file, it SHALL make one. It SHALL then read the directory again.

#### Scenario: A device file with a comment
- **GIVEN** `<dir>/clients/devices/<id of laptop>.toml` holds the comment `# my laptop` and `echo = "show"`, and a server serves `<dir>`
- **WHEN** a client on the device `laptop` calls `UseLayout` with the layout `default`
- **THEN** the file holds `# my laptop`, `echo = "show"` and `layout = "default"`

#### Scenario: No device file
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout use default` on the device `laptop`
- **THEN** `<dir>/clients/devices/<id of laptop>.toml` holds `layout = "default"`

#### Scenario: A surface with no settings
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory, and the device `laptop` has the surface `chat`
- **WHEN** a client on the device `laptop` calls `UseLayout` with the layout `default` for the surface `chat`
- **THEN** `<dir>/clients/surfaces/<id of laptop>/<id of chat>.toml` holds `layout = "default"`
- **AND** no file `<dir>/clients/devices/<id of laptop>.toml` exists

### Requirement: UseLayout refuses what it cannot apply
An unknown layout SHALL be an error that names it, and SHALL write nothing. So SHALL a settings file that the call would change and that is a bad layer.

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

### Requirement: mu layout reaches only a private socket
`mu layout use <name>` SHALL call `UseLayout`, which acts on the device of the caller, or on the surface of it that `--surface` names. No `mu layout` command SHALL have the flag `--device`. Each `mu layout` command SHALL follow the requirement "mu config reaches only a private socket". No `mu layout` command SHALL start a server.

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
For a built-in layout, `EditLayout` SHALL save under the name of the device of the caller, or under `<device>-<surface>` for a call that names a surface other than `default`, if the name is free or if the request says to replace the layout that has it. A change that the layout rules refuse SHALL be an error with the reason, and SHALL write nothing.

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

#### Scenario: An edit of a built-in layout for a surface
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory, and the device `laptop` has the surface `chat`
- **WHEN** the user runs `mu layout block-hide default tabs --surface chat` on the device `laptop`
- **THEN** `<dir>/clients/layouts/laptop-chat.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --surface laptop#chat` holds `layout = "laptop-chat"`, and `mu config show --device laptop` holds `layout = "default"`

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

### Requirement: UseLayout can set the layout of one world
`UseLayout` SHALL also take the name of a world or of a game. The server SHALL then set that entry of `[world-layouts]` in the settings file of the call, and SHALL NOT change the field `layout`. With an empty layout name, it SHALL remove the entry. `mu layout use <name>` with `--world <world>` or `--game <game>` SHALL set the entry. `mu layout forget` with one of the two flags SHALL remove it. A bad key, and a removal of an entry that is not there, SHALL be an error, and SHALL write nothing.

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
`EditLayout` SHALL also take a world name. For a built-in layout, the server SHALL then save by the rules of the client for the current world: the same name, and the same entry or field, in the settings of the device or of the surface that the call names.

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

### Requirement: A bad file keeps the last good world
IF a world has a bad character file, or takes values from a bad `global.toml`, game file or type file, THEN the server SHALL keep the last good configuration of that world, and SHALL add no world that has none. A file or directory that the server cannot read SHALL remove no world. The other worlds SHALL apply.

#### Scenario: A bad character file keeps the world
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, which has the port of a fake game on TCP
- **WHEN** the user writes `port = 0` to `characters/alpha/aria.toml`, runs `mu config reload`, and then connects `alpha/aria`
- **THEN** the exit status of the reload is 1
- **AND** the fake game gets a connection

#### Scenario: A bad file beside a good change
- **WHEN** the user writes `port = 0` to `characters/alpha/aria.toml`, adds the good world `beta/bryn`, and runs `mu config reload`
- **THEN** an API call lists `alpha/aria` and `beta/bryn`

#### Scenario: A removed game file
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user removes `games/alpha.toml` and runs `mu config reload`
- **THEN** stderr holds a line that contains `characters/alpha/aria.toml`
- **AND** an API call still lists `alpha/aria`

#### Scenario: A bad global file
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user writes `port = 0` to `global.toml`, adds `characters/alpha/amy.toml`, and runs `mu config reload`
- **THEN** an API call lists `alpha/aria` and not `alpha/amy`

#### Scenario: An unreadable character directory
- **GIVEN** the test runs as a user that is not root, and a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user sets the mode of `characters/alpha` to 000 and runs `mu config reload`
- **THEN** the exit status is 1, and an API call still lists `alpha/aria`

### Requirement: Only a reload or a world write applies the worlds
A write through the API other than `AddWorld`, `RemoveWorld` and `RenameWorld`, such as a saved layout, SHALL NOT add, change or remove a world. `AddWorld` and `RemoveWorld` SHALL apply only the world that they name. `RenameWorld` SHALL apply only the world that it renames.

#### Scenario: A saved layout leaves the worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then added the good files of `beta/bryn`
- **WHEN** the user runs `mu layout use` with a built-in layout
- **THEN** an API call lists `alpha/aria` and not `beta/bryn`

#### Scenario: A world write leaves the other worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then removed the character file of `alpha/aria` by hand
- **WHEN** the user runs `mu world add beta/bryn` with `--host b.example.org --port 4000 --type tinymux`
- **THEN** an API call lists `alpha/aria` and `beta/bryn`

#### Scenario: A rename leaves the other worlds
- **GIVEN** a server serves `<dir>` with the disconnected world `alpha/aria`, and the user then added the good files of `gamma/gil`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** an API call lists `alpha/bryn`, and not `alpha/aria` and not `gamma/gil`

### Requirement: Each client gets the notice of a bad world
WHEN a reload finds a bad world file, the server SHALL send each attached client a notice that names the file and the field. A client that attaches later SHALL get the notice too, until a reload finds the file good.

#### Scenario: An attached client sees a bad world
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user writes `port = 0` to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** the screen shows a notice with `characters/alpha/aria.toml` and `port`

#### Scenario: A later client sees a bad world
- **GIVEN** a reload found `port = 0` in `characters/alpha/aria.toml`
- **WHEN** the user starts `mu client`
- **THEN** the screen shows a notice with `characters/alpha/aria.toml`

#### Scenario: A good file ends the notice
- **GIVEN** a reload found `port = 0` in `characters/alpha/aria.toml`
- **WHEN** the user fixes the file, runs `mu config reload`, and then starts `mu client`
- **THEN** the screen shows no notice with `characters/alpha/aria.toml`

### Requirement: A reload reports a script that does not load
IF a script of a world does not load at a reload, THEN the command SHALL print one line on stderr for that world. The line SHALL name the world, the file of the script and the line number of the error. The exit status SHALL be 1. The other changes of the reload SHALL apply.

#### Scenario: A syntax error in a script
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and `scripts/characters/alpha/aria/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error on line 2 of that file, adds the good world `beta/bryn`, and runs `mu config reload`
- **THEN** stderr holds one line that names `alpha/aria`, `scripts/characters/alpha/aria/a.lua` and the line 2
- **AND** stdout holds `beta/bryn: added`, and no line with `scripts changed`
- **AND** the exit status is 1

#### Scenario: A new world with a script that does not load
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user adds `characters/alpha/amy.toml` and a `scripts/characters/alpha/amy/a.lua` with a syntax error, and runs `mu config reload`
- **THEN** stderr holds one line that names `alpha/amy` and `scripts/characters/alpha/amy/a.lua`
- **AND** stdout holds `alpha/amy: added`
- **AND** the exit status is 1

### Requirement: Each layout has a version
The server SHALL give each layout file a version, which is a text. Two files with the same bytes SHALL have the same version, also after a restart of the server. Two files with other bytes SHALL have two versions. Each layout in a reply of `GetClientConfig`, `ListLayouts` and `EditLayout` SHALL have its version. The version of a built-in layout SHALL be empty, because it has no file.

#### Scenario: The version stays across a restart
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a client called `ListLayouts`
- **WHEN** the server starts again, and a client calls `ListLayouts`
- **THEN** the version of `mine` is the same in both replies, and it is not empty

#### Scenario: A changed file has another version
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a client called `ListLayouts`
- **WHEN** the user adds the comment `# mine` to the file and runs `mu config reload`, and a client calls `ListLayouts`
- **THEN** the version of `mine` differs between the two replies

#### Scenario: Each reply gives the same version
- **GIVEN** `clients/global.toml` holds `layout = "mine"` and `[world-layouts]` with `"alpha/aria" = "mine"`, and `mine` is a good layout file
- **WHEN** a client calls `GetClientConfig` and `ListLayouts`
- **THEN** the layout of the screen, the layout of the entry and the row `mine` of the list have the same version

#### Scenario: A built-in layout
- **WHEN** a client calls `GetClientConfig` and `ListLayouts` on a server with no layout file
- **THEN** each version of `default` is empty

#### Scenario: An edit gives the new version
- **GIVEN** `clients/layouts/mine.toml` is a good layout file
- **WHEN** a client calls `EditLayout` on `mine`, and then `ListLayouts`
- **THEN** the version in the reply of the edit is the version of `mine` in the list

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

### Requirement: An old form names the migration
IF a file of the configuration directory holds a form that a step of the list of configuration steps changes, THEN the error or the notice of the server for that file SHALL name the file, the step and the command `mu migrate --apply`. The rules of a start and of a reload SHALL stay: an old world file or `server.toml` stops the start, and an old client layer is skipped.

#### Scenario: An old client layer at start
- **GIVEN** the list of steps holds the step `echo-mode`, which writes `echo` in place of `echo_mode` in a client layer
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "hide"`, and `<dir>` holds the world `alpha/aria`
- **WHEN** a server with that list starts on `<dir>`
- **THEN** its notice of `clients/global.toml` holds `echo-mode` and `mu migrate --apply`
- **AND** an API call lists the world `alpha/aria`

#### Scenario: An old world file at start
- **GIVEN** the list of steps holds the step `port-name`, which writes `port` in place of `port_number` in a world layer
- **AND** `<dir>/characters/alpha/aria.toml` holds `port_number = 4201`
- **WHEN** a server with that list starts on `<dir>`
- **THEN** the start fails, and its error holds `characters/alpha/aria.toml`, `port-name` and `mu migrate --apply`

#### Scenario: An old server.toml at start
- **GIVEN** the list of steps holds the step `export-name`, which writes `export` in place of `exporter` in `server.toml`
- **AND** `<dir>/server.toml` holds `exporter = "none"`
- **WHEN** the check of `server.toml` that a start runs reads `<dir>` with that list
- **THEN** the check fails, and its error holds `server.toml`, `export-name` and `mu migrate --apply`

#### Scenario: A bad file in no old form
- **GIVEN** the list of steps holds the step `echo-mode`, and `<dir>/clients/global.toml` holds `echo = "loud"`
- **WHEN** a server with that list starts on `<dir>`
- **THEN** its notice of `clients/global.toml` holds `echo` and does not hold `mu migrate`

### Requirement: The server never migrates a configuration file by itself
The server SHALL NOT change a configuration file in an old form at a start or at a reload. Only a call of the migration SHALL change it.

#### Scenario: A start keeps the old file
- **GIVEN** the list of steps holds the step `echo-mode`, and `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** a server with that list starts on `<dir>`, and the user runs `mu config reload`
- **THEN** `clients/global.toml` holds the same bytes as before the start, and no file `clients/global.toml.before-echo-mode` exists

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
- **AND** `mu layout output-set --server unix://<dir>/s.sock --worlds focus bare main` exits with status 1, and stderr contains `focus`

### Requirement: The table of an output in the API carries its worlds
The table of an output that the API gives SHALL carry the list `worlds`, which is empty for an output that follows the current world. A change of a table SHALL carry `worlds` as an optional list: an absent list SHALL keep the field, an empty list SHALL remove it, and any other list SHALL replace it. The API SHALL hold no field `all_worlds`.

#### Scenario: The list in a list of layouts
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and `[outputs.comms]` with `worlds = ["alpha/*"]`, and a server serves that directory
- **WHEN** a client calls `ListLayouts`
- **THEN** the table `comms` of the layout `mine` has the worlds `alpha/*`

#### Scenario: An absent list in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the list `show` of `pages` and no list of worlds
- **THEN** the file holds `show = ["pages"]` and `worlds = ["*"]`

#### Scenario: An empty list in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds an empty list of worlds
- **THEN** the file holds `show = ["chan-*"]` and no `worlds`

### Requirement: The flag worlds of mu layout output-set takes the value of the command
The flag `--worlds` of `mu layout output-set` SHALL take the values of the argument `worlds` of `/output-set`: a list of patterns, split by commas or spaces, `all` or `current`. IF a pattern is bad, THEN the verb SHALL exit with status 1, name the pattern and write nothing. IF the value is empty, THEN the verb SHALL exit with status 1, name `--worlds` and write nothing.

#### Scenario: A list of worlds from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine comms --worlds 'alpha/*,beta/bryn'`
- **THEN** `mu layout plan-show mine` holds `worlds = ["alpha/*", "beta/bryn"]`

#### Scenario: The current world from the command line
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --worlds current`
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*"]` and no `worlds`

#### Scenario: A bad world pattern from the command line
- **GIVEN** a layout file `mine` whose plan places `comms`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --worlds alpha`
- **THEN** the exit status is 1, and stderr contains `alpha`
- **AND** the file holds the same bytes as before

#### Scenario: An empty worlds flag
- **GIVEN** a layout file `mine` whose output `comms` has `worlds = ["*"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --worlds ''`
- **THEN** the exit status is 1, and stderr contains `--worlds`
- **AND** the file holds the same bytes as before

### Requirement: The table of an output in the API carries its group
The table of an output that the API gives SHALL carry `group`, with the values none, stream and player. A change of a table SHALL carry `group` as an optional value: an absent value SHALL keep the field, none SHALL remove it, and stream or player SHALL set it. A group number that the server does not know SHALL read as no group in a table, and SHALL make the server refuse a change.

#### Scenario: The group in a list of layouts
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as pages right of main`, and `[outputs.pages]` with `group = "player"`, and a server serves that directory
- **WHEN** a client calls `ListLayouts`
- **THEN** the table `pages` of the layout `mine` has the group player

#### Scenario: An absent group in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `group = "stream"`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the list `show` of `pages` and no group
- **THEN** the file holds `show = ["pages"]` and `group = "stream"`

#### Scenario: A group of none in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `group = "stream"`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the group none
- **THEN** the file holds `show = ["chan-*"]` and no `group`

#### Scenario: An unknown group number in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `group = "stream"`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the group number 9
- **THEN** the call fails with `InvalidArgument`, and the file holds the same bytes as before

### Requirement: The flag group of mu layout output-set takes the value of the command
The flag `--group` of `mu layout output-set` SHALL take the values of the argument `group` of `/output-set`: `stream`, `player` or `none`. IF the value is another text, THEN the verb SHALL exit with status 1, name `--group` and the value, and write nothing.

#### Scenario: A group from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as pages right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine pages --group player`
- **THEN** `mu layout plan-show mine` holds `group = "player"`

#### Scenario: A bad group from the command line
- **GIVEN** a layout file `mine` whose plan places `pages`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine pages --group world`
- **THEN** the exit status is 1, and stderr contains `--group` and `world`
- **AND** the file holds the same bytes as before

### Requirement: ListWorlds gives the page form of a world
`ListWorlds` SHALL give, for each world, its `names.reply` as `reply_form`. A world with an empty `names.reply` SHALL give an empty `reply_form`. A reply from a server that does not know the field SHALL read as an empty `reply_form`.

#### Scenario: The page form of a configured world
- **GIVEN** a server with the configured world `alpha/aria` of the type `tinymux`
- **WHEN** a client calls `ListWorlds`
- **THEN** the world `alpha/aria` has the reply form `page {names}={text}`

#### Scenario: A game with no page form
- **GIVEN** a server with the configured world `alpha/aria` whose game `alpha` extends `tinymux` and sets `names.reply = ""`
- **WHEN** a client calls `ListWorlds`
- **THEN** the world `alpha/aria` has an empty reply form

### Requirement: The server passes the renames of a save
`SaveLayout` SHALL take an optional list of at most 64 renames, each an old and a new block name. The server SHALL keep in memory a step for each of the last 32 saves, edits and renames of a world that wrote a layout, also one with no rename of a block. `GetClientConfig` SHALL give the steps with the layout, each with the versions before and after it. IF an entry is no block name, THEN the save SHALL fail and write nothing.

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

### Requirement: The JSON of a layout holds the name and the kind of each block
With `--json`, `mu layout block-list <name>` SHALL print each entry with the name of its block under the key `name` and the kind of its block under the key `kind`. No entry SHALL hold the key `id`.

#### Scenario: The keys of an entry
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout block-list side --width 80 --height 24 --json`
- **THEN** the keys `name` of the five entries hold `main`, `tabs`, `editor`, `statusline` and `notices`, in that order
- **AND** the entry with the name `main` holds `output` under the key `kind`
- **AND** the entry with the name `notices` holds `output` under the key `kind`
- **AND** no entry holds the key `id`

### Requirement: A rename of a world adds a step to each layout that it changes
WHEN a rename of a world changes a layout file, the server SHALL keep a step for that layout among the steps of its saves, with the version of the file before the rename, the version after it and no rename of a block. IF the rename fails, THEN the server SHALL keep no such step.

#### Scenario: A rename of a world between two saves
- **GIVEN** a server with the player layout `mine`, whose output `comms` has `worlds = ["alpha/aria"]`, and a save of `mine` that renamed the block `main-2` to `channels`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`, a caller then saves `mine` with the rename of `channels` to `talk`, and a caller asks for the client configuration
- **THEN** the last three steps of `mine` hold the first rename, no rename and the second rename, in this order
- **AND** the version before of each of the last two steps is the version after of the step before it

#### Scenario: A rename that fails
- **GIVEN** a store with a journal that fails each rename, and the layout `mine`, which the device `laptop` shows, holds `worlds = ["alpha/aria"]` in the table of an output
- **WHEN** the store renames `alpha/aria` to `beta/bryn`, and then reads its directory again
- **THEN** the configuration of `laptop` holds no step of `mine`

#### Scenario: A layout file that is a link
- **GIVEN** the layout file of `other` is a symbolic link to the one of `mine`, which holds `worlds = ["alpha/aria"]` in the table of an output, and the device `laptop` shows `other`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`, and a caller asks for the client configuration of `laptop`
- **THEN** the last step of `other` holds no rename, and its version after is the version of `other` in the configuration

### Requirement: ListWorlds gives the style rules of a world
`ListWorlds` SHALL give, for each world, the rules that decide its styles, in the order of the check, with the `match_kib` of the world. These rules SHALL be each rule with `style`, and each rule with `stop` that comes before one of them. A world with no rule with `style` SHALL give no rule. A reply from a server that does not know the field SHALL read as no rule.

#### Scenario: A style and the stop before it
- **GIVEN** the character `alpha/aria` has the rules `talk` with `stream = "talk"`, `quiet` with `stop = true`, `me` with `style = { fg = "red" }`, and `last` with `stop = true`, in that order
- **AND** `global.toml` has the rule `chan` with `stream = "chat"`
- **WHEN** a client calls `ListWorlds`
- **THEN** the world `alpha/aria` has the style rules `quiet` and `me`, in that order

#### Scenario: A world with no style
- **GIVEN** no layer has a rule with `style`
- **WHEN** a client calls `ListWorlds`
- **THEN** each world has no style rule

### Requirement: A change of the style rules counts in the watch
WHEN a reload changes the style rules or the `match_kib` of a listed world, the server SHALL count one change of the list of the worlds for the clients that watch the configuration. This SHALL hold for a world with an open session and for one with none. A reload that changes only other line rules SHALL count no such change.

#### Scenario: A new color
- **GIVEN** a server with the connected world `alpha/aria`, whose rule `me` has `style = { fg = "red" }`
- **WHEN** the file changes to `style = { fg = "blue" }`, and a reload runs
- **THEN** the count of the changes of the list rises
- **AND** `ListWorlds` gives the rule `me` with the color blue

#### Scenario: A world with no session
- **GIVEN** a server with the disconnected world `alpha/aria`, and no rule with a style
- **WHEN** `global.toml` gets a rule with a style, and a reload runs
- **THEN** the count of the changes of the list rises

#### Scenario: Another cut
- **GIVEN** a server with the world `alpha/aria`, which has a rule with a style
- **WHEN** only its `match_kib` changes, and a reload runs
- **THEN** the count of the changes of the list rises, and `ListWorlds` gives the new `match_kib`

#### Scenario: Another stream
- **GIVEN** a server with the connected world `alpha/aria`, which has the rule `me` with a style and the rule `chan` with `stream = "chat"`
- **WHEN** the file changes to `stream = "talk"` in `chan`, and a reload runs
- **THEN** the count of the changes of the list stays the same

### Requirement: mu config show prints the defaults of a table that the server does not send
IF the server is of an older build and its reply holds no table `seen`, no table `notify`, no table `time-dividers` or no table `editor-counts`, THEN `mu config show` SHALL print each field of that table with its default value and the source `default`.

#### Scenario: An older server that sends neither table
- **GIVEN** a server of an older build on `<dir>/s.sock`, whose reply to `GetClientConfig` holds no table `seen`, no table `notify`, no table `time-dividers` and no table `editor-counts`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines `seen.idle-minutes = 10 # default` and `seen.terminal-focus = true # default`
- **AND** stdout holds the lines `notify.notice = true # default`, `notify.bell = true # default` and `notify.desktop = true # default`
- **AND** stdout holds the lines `time-dividers.date = true # default` and `time-dividers.reconnect = true # default`
- **AND** stdout holds the lines `editor-counts.show = ["chars", "words", "lines", "limit"] # default` and `editor-counts.labels = "words" # default`
