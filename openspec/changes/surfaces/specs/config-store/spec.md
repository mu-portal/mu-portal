# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Client layers merge from global to device`
- TO: `### Requirement: Client layers merge from global to surface`

- FROM: `### Requirement: UseLayout sets the layout of a device`
- TO: `### Requirement: UseLayout sets the layout of a device or a surface`

## MODIFIED Requirements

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

### Requirement: GetClientConfig resolves one client
The call `GetClientConfig` SHALL take a kind, an OS, and at most one of the name of a device and the id of a surface. With neither, it SHALL use the device of the caller. It SHALL return the resolved configuration, its revision, the source of each field and of each binding, and one notice for each bad layer that applies. A source SHALL be a file path relative to the configuration directory, or `default`. A notice SHALL name the file and the reason. A bad name SHALL be an error that names it.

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

### Requirement: SaveLayout with a key sets the entry of a world
The call `SaveLayout` SHALL also take an optional key, which is a world name or the name of a game. If the device of the caller or a surface of it uses the layout and the call holds a key, the server SHALL set the entry of that key in `[world-layouts]` of the settings of that device or of that surface, in the same write as the layout file, and SHALL NOT set the field `layout`. A key in a call that does not use the layout SHALL be an error, and SHALL write nothing.

#### Scenario: A save with a key
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client on the device `laptop` calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main` and the key `alpha/aria`, for its device
- **THEN** `<dir>/clients/layouts/mine.toml` holds the two lines
- **AND** `<dir>/clients/devices/<id of laptop>.toml` holds the entry `"alpha/aria" = "mine"` in `[world-layouts]`, and no field `layout`

#### Scenario: A save with a key and no device
- **GIVEN** a server serves an empty configuration directory `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the line `editor` and the key `alpha/aria`, and not for its device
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

### Requirement: EditLayout of a built-in layout can name a world
`EditLayout` SHALL also take a world name. For a built-in layout, the server SHALL then save by the rules of the client for the current world: the same name, and the same entry or field, in the settings of the device or of the surface that the call names.

#### Scenario: An edit of the built-in layout of one world
- **GIVEN** `<dir>/clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout block-place default "tabs at top" --world alpha/aria` on the device `laptop`
- **THEN** `<dir>/clients/layouts/laptop.alpha.aria.toml` holds four lines
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` and `layout = "default"`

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
