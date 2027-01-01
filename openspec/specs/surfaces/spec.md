# surfaces Specification

## Purpose

A surface is one running terminal client of a device, with an id, a name, settings and a current world of its own. So several terminals on one device show different screens, and each one comes back as the person left it.

## Requirements

### Requirement: Each terminal client runs one surface of its device
`mu client` SHALL run the surface `default` of its device. `mu client --surface <name>` SHALL run the surface with that name. Clients that run different surfaces of one device SHALL be able to run at the same time.

#### Scenario: Three terminals
- **GIVEN** a server with the fake world `alpha/aria`, and no client runs on the host `desk`
- **WHEN** the user starts `mu client`, `mu client --surface chat` and `mu client --surface main-only` in three terminals of the host
- **THEN** each of the three shows the world tab of `alpha/aria`
- **AND** `mu surface list` prints one line each for `desk#chat`, `desk#default` and `desk#main-only`, and each line holds `attached`

### Requirement: The first start with a name makes the surface
WHEN a client starts with a name that no surface of its device has, the server SHALL make a surface with that name and a new id, and SHALL keep it after the client ends. For each name but `default`, the client SHALL then show the notice `new surface <name>`. WHEN a client starts with the name of a surface that exists, it SHALL show no such notice.

#### Scenario: The first start and the second start
- **GIVEN** the host is a device with the name `desk` and has no surface `chat`
- **WHEN** the user starts `mu client --surface chat`, quits it, and starts `mu client --surface chat` again
- **THEN** the first client shows the notice `new surface chat`, and the second one does not
- **AND** `mu surface list` prints one line with `desk#chat`

#### Scenario: The surface default
- **GIVEN** a server on whose host no client ever ran
- **WHEN** the user starts `mu client`
- **THEN** the client shows no notice with `new surface`, and `mu surface list` prints one line, with `#default`

### Requirement: The form of a surface name
The name of a surface SHALL have 1 to 64 characters from `a` to `z`, `0` to `9`, `-`, `_` and `.`. No two surfaces of one device SHALL have the same name. Two devices MAY each have a surface with the same name. IF the name of `mu client --surface` has another form, THEN the client SHALL exit with status 1 before it opens the screen, and name it on stderr.

#### Scenario: A bad name
- **GIVEN** a server serves the socket of the host, and the host has no surface
- **WHEN** the user runs `mu client --surface "My Chat"`
- **THEN** the exit status is 1, stderr contains `My Chat`, and `mu surface list` prints `no surfaces`

#### Scenario: One name on two devices
- **GIVEN** the host is a device with the name `desk`, and the device `laptop` is paired with the scope `play`
- **WHEN** the user runs `mu client --surface chat` on each of the two devices
- **THEN** `mu surface list` on the host prints one line with `desk#chat` and one line with `laptop#chat`

### Requirement: Each surface has an id that never changes
Each surface SHALL have an id from the system, a ULID as text of 26 characters. A rename, a restart of the server and a new start of the client SHALL keep it. A surface that is made again after a remove SHALL get a new id. Stored data and the API SHALL hold the id of the device and the id of the surface as two fields.

#### Scenario: An id after a rename and a restart
- **GIVEN** the host `desk` has the surface `chat`, no client runs, and `mu surface list --json` gave its `id`
- **WHEN** the user runs `mu surface rename chat pages`, and the server stops and starts again
- **THEN** the entry `pages` of `mu surface list --json` has the same `id`

#### Scenario: A surface that is made again
- **GIVEN** the host `desk` has the surface `chat`, no client runs, and `mu surface list --json` gave its `id`
- **WHEN** the user runs `mu surface remove chat --yes`, starts `mu client --surface chat` and quits it
- **THEN** the entry `chat` of `mu surface list --json` has another `id`

### Requirement: A surface runs in one client at a time
IF a client starts with a surface that a client runs, THEN it SHALL exit with status 1 before it opens the screen. Stderr SHALL hold `the surface <name> is in use on this device. Start another one with mu client --surface <name>`, with the name of the surface first and the text `<name>` as it stands at the end. The client that runs SHALL go on.

#### Scenario: A second plain start
- **GIVEN** `mu client` runs on the host
- **WHEN** the user runs `mu client` in a second terminal of the host
- **THEN** the exit status is 1, and stderr contains `the surface default is in use on this device. Start another one with mu client --surface <name>`
- **AND** the first client still shows its screen

#### Scenario: A second start with a name
- **GIVEN** `mu client --surface chat` runs on the host
- **WHEN** the user runs `mu client --surface chat` in a second terminal of the host
- **THEN** the exit status is 1, and stderr contains `the surface chat is in use on this device`

### Requirement: A surface is free when the connection of its client ends
WHEN the connection of the client that runs a surface ends, the server SHALL let another client run that surface. The server SHALL keep in no file that a surface is in use.

#### Scenario: A client that is killed
- **GIVEN** `mu client --surface chat` runs on the host
- **WHEN** the client gets SIGKILL, `mu surface list` shows `chat` with no `attached`, and the user starts `mu client --surface chat` again
- **THEN** the new client shows its screen

#### Scenario: A server that is killed
- **GIVEN** `mu client --surface chat` runs on the host
- **WHEN** the client and the server get SIGKILL, and the user starts `mu client --surface chat` again
- **THEN** the new client shows its screen

### Requirement: A client that lost its surface to another client ends
IF a client connects again after a lost connection, and another client runs its surface by then, THEN the client that connects again SHALL end with status 1. Stderr SHALL say that the surface is in use and name it. The unsent text of its editors SHALL stay as drafts.

#### Scenario: A second client takes the surface
- **GIVEN** `mu client --surface chat` runs on the host through a relay, its editor holds the unsent text `one`, and the relay cuts its connection and holds
- **WHEN** the user starts `mu client --surface chat` in a second terminal without the relay, and the relay then releases
- **THEN** the first client ends with the exit status 1, and stderr contains `the surface chat is in use on this device`
- **AND** the second client still runs, and `/draft-list` in it lists `one`

### Requirement: A client keeps its surface after a restart of the server
WHEN the server starts again while a client runs, the client SHALL run the same surface again. IF the server then has no surface with the id, as after a restart with a journal in memory, THEN the client SHALL run the surface with its name, and the server SHALL make it if it does not exist.

#### Scenario: A restart with a journal file
- **GIVEN** `mu client --surface chat` runs on a server with a journal file, and `mu surface list --json` gave the `id` of `chat`
- **WHEN** the server stops and starts again, and the client connects again
- **THEN** `mu surface list --json` gives `chat` with the same `id` and `attached` true

#### Scenario: A restart with a journal in memory
- **GIVEN** `mu client --surface chat` runs on a server with a journal in memory
- **WHEN** the server stops and starts again, and the client connects again
- **THEN** `mu surface list --json` gives `chat` with `attached` true

### Requirement: A surface starts with its last current world
WHEN a client starts with a surface that has a last current world, that world SHALL be the current world of the client. IF the server does not list the world anymore, or the surface has no last current world, THEN the first world of the list SHALL be the current world.

#### Scenario: The last world comes back
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and `mu client --surface chat` shows `[alpha/aria]` in the top row
- **WHEN** the user switches to `beta/bryn`, quits, and starts `mu client --surface chat` again
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: Another surface keeps its own world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the surface `chat` ended with the current world `beta/bryn`
- **WHEN** the user starts `mu client` for the first time on the device
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A world that is gone
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the surface `chat` ended with the current world `beta/bryn`
- **WHEN** the user runs `mu world remove beta/bryn --yes` and starts `mu client --surface chat`
- **THEN** the top row shows `[alpha/aria]`

### Requirement: The settings of a surface come after the settings of its device
The settings of a surface SHALL be the file `clients/surfaces/<id of the device>/<id of the surface>.toml` of the configuration directory. The server SHALL use them as the last layer of the configuration of the client that runs the surface, after the settings of the device. A surface with no such file SHALL have no settings of its own, and this SHALL NOT be an error.

#### Scenario: The surface wins over the device
- **GIVEN** the host `desk` has the surfaces `default` and `chat`, `clients/devices/<id of desk>.toml` holds `echo = "show"`, and `clients/surfaces/<id of desk>/<id of chat>.toml` holds `echo = "hide"`
- **WHEN** the user runs `mu config show --surface chat` and `mu config show --surface default`
- **THEN** stdout of the first command holds `echo = "hide"` with the source `clients/surfaces/<id of desk>/<id of chat>.toml`
- **AND** stdout of the second command holds `echo = "show"` with the source `clients/devices/<id of desk>.toml`

#### Scenario: The layout of the device before this build
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/devices/<id of desk>.toml` holds `layout = "bare"`, the host `desk` has no surface, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, and in a second terminal `mu client --surface chat`
- **THEN** no row of the two screens shows a world tab

### Requirement: The settings of a surface are a client layer
The rules of a client layer SHALL also hold for the settings of a surface: the fields, the checks, the notices, a reload, a rename of a world, `mu migrate` and `mu doctor`. A notice about the file SHALL hold its path, and the name of the device and of the surface in the form `<device>#<surface>`.

#### Scenario: Bad settings of a surface
- **GIVEN** the host `desk` has the surface `chat`, and `clients/surfaces/<id of desk>/<id of chat>.toml` holds `echo = "loud"`
- **WHEN** the server starts
- **THEN** stderr of the server holds one line with the path of that file, `desk#chat` and `echo`

#### Scenario: A rename of a world
- **GIVEN** the host `desk` has the surface `chat`, and `clients/surfaces/<id of desk>/<id of chat>.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the file holds `"alpha/bryn" = "default"` and no entry of `alpha/aria`

#### Scenario: The check of the installation
- **GIVEN** `<dir>/conf/clients/surfaces/<id of desk>/<id of chat>.toml` holds `echo = "loud"`
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** a line holds `configuration`, `problem` and the path of that file from `clients/` on

### Requirement: A settings file that no surface has is not used
IF a file under `clients/surfaces/` has a path that is not the path of the settings of a surface that exists, THEN the server SHALL leave it as it is, use nothing of it, and give one notice with its path at the start and at each reload. `mu migrate --apply` is the one exception: if the file needs a migration, it SHALL rewrite this file too, and keep a copy of it.

#### Scenario: A file with the name of a surface
- **GIVEN** the host `desk` has the surface `chat` with no settings, and `clients/surfaces/<id of desk>/chat.toml` holds `echo = "hide"`
- **WHEN** the server starts, and the user runs `mu config show --surface chat`
- **THEN** stderr of the server holds one line with `clients/surfaces/<id of desk>/chat.toml`
- **AND** stdout of `mu config show` holds `echo = "dim"` with the source `default`

### Requirement: A layout command changes only the surface that runs it
Each command of the client that sets a layout or the layout of a world SHALL write the choice to the settings of the surface that runs it. It SHALL NOT change the settings of the device or of another surface.

#### Scenario: A layout for one surface
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, a server has the fake world `alpha/aria`, and `mu client` and `mu client --surface chat` run on the host and show the layout `default`
- **WHEN** the user runs the command `/layout-use bare` in the client of `chat`
- **THEN** the client of `chat` shows no world tab, and the top row of the other client still shows `[alpha/aria]`
- **AND** no file `clients/devices/<id of the host>.toml` exists

#### Scenario: The layout comes back
- **GIVEN** a server has the fake world `alpha/aria`, the user ran `/layout-use bare` in the client of `chat`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and the client quit
- **WHEN** the user starts `mu client --surface chat` again
- **THEN** no row of the screen shows a world tab

#### Scenario: Two surfaces with one layout file
- **GIVEN** a server has the fake world `alpha/aria`, `clients/global.toml` holds `layout = "mine"`, `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `mu client` and `mu client --surface chat` run on the host
- **WHEN** the user runs the command `/block-place tabs at top` in the client of `chat`
- **THEN** the top row of each of the two clients shows the world tabs

### Requirement: A layout verb can name a surface
WHERE the user gives `--surface <name>`, `mu layout use`, `mu layout forget` and each verb of `mu layout` that changes a built-in layout SHALL write the choice to the settings of that surface of the device of the caller. Without the flag, they SHALL write it to the settings of that device. IF the device has no surface with the name, THEN the verb SHALL change nothing, name it on stderr and exit with status 1.

#### Scenario: The layout of a surface from the shell
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --surface chat` runs on the host and shows the layout `default` with the tab of the fake world `alpha/aria`
- **WHEN** the user runs `mu layout use bare --surface chat`
- **THEN** the exit status is 0, the client of `chat` shows no world tab, and no file `clients/devices/<id of the host>.toml` exists

#### Scenario: An unknown surface
- **GIVEN** the host has no surface `attic`
- **WHEN** the user runs `mu layout use default --surface attic`
- **THEN** the exit status is 1, stderr contains `attic`, and `mu surface list` shows no `attic`

### Requirement: A layout verb without a surface names the surfaces that keep their own choice
WHEN a verb of `mu layout` writes a choice to the settings of the device, it SHALL print one line `<surface> keeps its own layout` for each surface of that device whose settings hold the same field or the same entry of a world.

#### Scenario: One surface with its own layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the host has the surfaces `chat` and `default`, and only the settings of `chat` hold a `layout`
- **WHEN** the user runs `mu layout use bare`
- **THEN** stdout holds the line `chat keeps its own layout` and no line with `default keeps`
- **AND** the exit status is 0

### Requirement: mu config show can show a surface
WHERE the user gives `--surface <name>`, `mu config show` SHALL show the configuration of a client that runs that surface. Without the flag, it SHALL show the configuration of the device with no settings of a surface. IF no surface has the name, THEN it SHALL print nothing to stdout, name it on stderr and exit with status 1. `--device` and `--surface` together SHALL be a usage error.

#### Scenario: A surface of another device
- **GIVEN** the device `laptop` is paired and has the surface `chat`, whose settings hold `echo = "hide"`
- **WHEN** the user runs `mu config show --surface laptop#chat` on the host
- **THEN** stdout holds `echo = "hide"`

#### Scenario: An unknown surface
- **GIVEN** the host has no surface `attic`
- **WHEN** the user runs `mu config show --surface attic`
- **THEN** stdout is empty, stderr contains `attic`, and the exit status is 1

#### Scenario: Both flags
- **WHEN** the user runs `mu config show --device laptop --surface chat`
- **THEN** the exit status is 2

### Requirement: A typed name finds a surface
Each verb that takes a surface SHALL take `<surface>` for a surface of the device of the caller, and `<device>#<surface>` for a surface of the named device. `mu client` and `mu layout` SHALL take only the first form. IF no surface has the name, THEN the verb SHALL change nothing, name it on stderr and exit with status 1.

#### Scenario: A surface of another device
- **GIVEN** the host `desk` and the paired device `laptop` each have the surface `chat`
- **WHEN** the user runs `mu surface rename laptop#chat pages` on the host
- **THEN** `mu surface list` prints one line each for `desk#chat` and `laptop#pages`

#### Scenario: An unknown name
- **GIVEN** the host has no surface `attic`
- **WHEN** the user runs `mu surface show attic`
- **THEN** stdout is empty, stderr contains `attic`, and the exit status is 1

### Requirement: mu surface list shows the surfaces
`mu surface list` SHALL print one line for each surface of each device, in the order of the device names and then of the surface names. A line SHALL hold `<device>#<surface>`, then `attached`, the time of the last use, or `not attached` where the server knows no last use, and then the current world. It SHALL hold no id. With no surface, the verb SHALL print `no surfaces`.

#### Scenario: One surface that runs and one that ended
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, `mu client` runs on the host `desk` with the current world `alpha/aria`, and the surface `chat` of `desk` ended with the current world `beta/bryn`
- **WHEN** the user runs `mu surface list`
- **THEN** the first line holds `desk#chat` and `beta/bryn`, and does not hold `attached`
- **AND** the second line holds `desk#default`, `attached` and `alpha/aria`

#### Scenario: No surface
- **GIVEN** a server on which no client ever ran
- **WHEN** the user runs `mu surface list`
- **THEN** stdout is `no surfaces` and a line end, and the exit status is 0

### Requirement: mu surface list can print JSON
WHERE the user gives `--json`, `mu surface list` SHALL print one JSON array in the same order. Each entry SHALL hold exactly the keys `device`, `device_id`, `name`, `id`, `attached`, `last_used` and `current_world`. `attached` SHALL be a boolean, `last_used` a time in UTC by RFC 3339 or `null`, and `current_world` a name or `null`.

#### Scenario: One surface
- **GIVEN** a server with the fake world `alpha/aria`, and `mu client` runs on the host `desk`
- **WHEN** the user runs `mu surface list --json`
- **THEN** stdout parses as an array with one entry, with `device` `desk`, `name` `default`, `attached` true and `current_world` `alpha/aria`
- **AND** `device_id` and `id` each have 26 characters, and `device_id` is the `id` of `desk` in `mu device list --json`

### Requirement: mu surface show prints one surface
`mu surface show <name>` SHALL print the line of `mu surface list` for the surface and the text of its settings. For a surface with no settings, it SHALL print `no settings`. With `--json`, it SHALL print one object with the keys of an entry of `mu surface list --json` and the key `settings`, which holds the text or `null`.

#### Scenario: A surface with settings
- **GIVEN** the settings of the surface `chat` of the host `desk` hold the comment `# side screen` and `echo = "hide"`
- **WHEN** the user runs `mu surface show chat`
- **THEN** stdout holds `desk#chat`, `# side screen` and `echo = "hide"`

#### Scenario: A surface with no settings
- **GIVEN** the surface `chat` of the host has no settings
- **WHEN** the user runs `mu surface show chat` and then `mu surface show chat --json`
- **THEN** stdout of the first command holds `no settings`, and the object of the second command holds `null` for `settings`

### Requirement: mu surface rename changes the name of a surface
`mu surface rename <old> <new>` SHALL give the surface a new name, also while it runs, print `<old>: renamed to <new>` and exit with status 0. It SHALL change no file of the configuration and close no connection. IF another surface of the device has the new name, or the new name has a bad form, THEN it SHALL change nothing, name the reason on stderr and exit with status 1.

#### Scenario: A rename of a surface that runs
- **GIVEN** `mu client --surface chat` runs on the host `desk`
- **WHEN** the user runs `mu surface rename chat pages`
- **THEN** stdout is `chat: renamed to pages` and a line end, and `mu surface list` prints a line with `desk#pages` and `attached`
- **AND** each file under `clients/` has the same path and the same bytes as before

#### Scenario: A name in use
- **GIVEN** the host has the surfaces `chat` and `pages`
- **WHEN** the user runs `mu surface rename chat pages`
- **THEN** the exit status is 1, stderr contains `pages` and `in use`, and `mu surface list` still shows both names

### Requirement: The surface default can be renamed and removed
A rename and a remove SHALL work for the surface `default` as for each other surface. WHEN a client then starts with no `--surface`, the server SHALL make a new surface `default`.

#### Scenario: A rename of default
- **GIVEN** the host `desk` has only the surface `default`, and no client runs
- **WHEN** the user runs `mu surface rename default main-only` and then starts `mu client`
- **THEN** `mu surface list` prints one line each for `desk#default` and `desk#main-only`, and only `desk#default` is `attached`

### Requirement: mu surface edit opens and saves the settings
`mu surface edit <name>` SHALL open the settings of the surface in the editor of `VISUAL`, then of `EDITOR`, then in `vi`, with an empty text for a surface with no settings. After the editor ends with status 0, the server SHALL check the text as a client layer, write it and apply it as a reload does. The verb SHALL then print `<name>: saved`, or `<name>: not changed` for the same text.

#### Scenario: A client that runs
- **GIVEN** `mu client --surface chat` runs on the host with a layout that shows the echo lines, and `EDITOR` is a program that writes `echo = "hide"` to its file
- **WHEN** the user runs `mu surface edit chat`
- **THEN** stdout is `chat: saved` and a line end, and the client hides the echo lines with no restart

#### Scenario: No change
- **GIVEN** the settings of `chat` hold `echo = "hide"`, and `EDITOR` is a program that changes nothing
- **WHEN** the user runs `mu surface edit chat`
- **THEN** stdout is `chat: not changed` and a line end, and the exit status is 0

### Requirement: mu surface edit loses no text
IF the server refuses the text of `mu surface edit`, because it is a bad client layer or because the settings changed after the verb read them, THEN the server SHALL write nothing. The verb SHALL exit with status 1, name the reason on stderr, keep the text in a file with the mode 0600, and name that file. IF the editor ends with another status than 0, THEN the verb SHALL send nothing, keep a changed text in the same way, and exit with status 1.

#### Scenario: A bad value
- **GIVEN** the settings of `chat` hold `echo = "hide"`, and `EDITOR` is a program that writes `echo = "loud"` to its file
- **WHEN** the user runs `mu surface edit chat`
- **THEN** the exit status is 1, stderr contains `echo` and the path of a file that holds `echo = "loud"`, and the settings still hold `echo = "hide"`

### Requirement: mu surface remove asks first and deletes the settings
Without `--yes`, `mu surface remove <name>` SHALL name the surface, say that its settings are deleted too where it has any, and ask one question. Only `y` or `yes` SHALL count as a yes. After a yes, the server SHALL delete the surface, its settings and what the presence holds of it, and the verb SHALL print `<name>: removed`. IF the answer is another text, or stdin ends, THEN the verb SHALL change nothing and exit with status 1.

#### Scenario: A yes
- **GIVEN** the host `desk` has the surface `chat` with settings, and no client runs it
- **WHEN** the user runs `mu surface remove chat` and answers `y`
- **THEN** the output holds `chat`, `settings` and `[y/N]`, then `chat: removed`
- **AND** `mu surface list` shows no `chat`, and the file `clients/surfaces/<id of desk>/<id of chat>.toml` does not exist

#### Scenario: A no
- **GIVEN** the host has the surface `chat`, and no client runs it
- **WHEN** the user runs `mu surface remove chat` and answers `n`
- **THEN** the exit status is 1, and `mu surface list` still shows `chat`

#### Scenario: The read positions stay
- **GIVEN** the surface `chat` reported the position 10 for the stream `main` of `alpha/aria`, and its client ended
- **WHEN** the user runs `mu surface remove chat --yes`, and a client reads the presence
- **THEN** the position of the person for that stream is 10

### Requirement: A surface that runs is not removed
IF a client runs the surface, THEN `mu surface remove` SHALL change nothing, say on stderr that the surface is in use, and exit with status 1.

#### Scenario: A remove of a surface that runs
- **GIVEN** `mu client --surface chat` runs on the host
- **WHEN** the user runs `mu surface remove chat --yes`
- **THEN** the exit status is 1, stderr contains `chat` and `in use`, and the client still shows its screen

### Requirement: A verb of a surface acts on the surface that it found
`mu surface edit` and `mu surface remove` SHALL act on the surface that had the name when the verb started, also IF a surface gets another name before the verb ends.

#### Scenario: A rename during the question
- **GIVEN** the host has the surfaces `chat` and `pages`, no client runs, and `mu surface remove chat` waits at its question
- **WHEN** another terminal renames `chat` to `old` and then `pages` to `chat`, and the user answers `y`
- **THEN** the exit status of the remove is 0, and `mu surface list --json` shows no `old`, and shows `chat` with the id that `pages` had

### Requirement: A device with the scope read has no surfaces
WHERE a device has the scope `read`, `mu client` SHALL run with the settings of the device and with no surface, in any number of terminals at the same time. `mu client --surface <name>` SHALL then exit with status 1, and stderr SHALL name the scopes `read` and `play`.

#### Scenario: Two clients that only read
- **GIVEN** the device `tablet` is paired with the scope `read`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in two terminals of `tablet`
- **THEN** each of the two shows the world tab of `alpha/aria`, and `mu surface list` on the host shows no line with `tablet#`

#### Scenario: A named surface with the scope read
- **GIVEN** the device `tablet` is paired with the scope `read`
- **WHEN** the user runs `mu client --surface chat` on `tablet`
- **THEN** the exit status is 1, and stderr contains `read` and `play`

### Requirement: A client on the host needs no device file for its screen
IF the server cannot read its device file, THEN `mu client` on the Unix socket SHALL still run, with the shared settings and no surface. A command of that client that chooses a layout SHALL change nothing and show a warning that contains `no surface`. `mu client --surface <name>`, each verb of `mu surface` and each other verb with `--surface <name>` SHALL exit with status 1 and name the file.

#### Scenario: A damaged device file
- **GIVEN** `<journal>.devices` holds the text `not a database`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` on the host, and runs `mu client --surface chat` in a second terminal
- **THEN** the first client shows the world tab of `alpha/aria`
- **AND** the second one exits with status 1, and stderr contains `<journal>.devices`

#### Scenario: A layout for a surface with a damaged device file
- **GIVEN** the host `desk` has the surface `chat` and the layout file `bare.toml`, and the server cannot read `<journal>.devices`
- **WHEN** the owner runs `mu layout use bare --surface chat`
- **THEN** the command exits with status 1, and stderr holds the path `<journal>.devices` and no `no surface has this name`

#### Scenario: A layout command with no surface
- **GIVEN** `mu client` started on the host while `<journal>.devices` held `not a database`, it shows the tab of the fake world `alpha/aria`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and the user then deleted `<journal>.devices`
- **WHEN** the user runs the command `/layout-use bare` in that client
- **THEN** the top row still shows `[alpha/aria]`, a warning contains `no surface`, and `clients/devices/` holds no file

### Requirement: A revoke of a device deletes its surfaces
WHEN the owner revokes a device, the server SHALL also delete each surface of the device, the settings of each one, and what the presence holds of each one. IF the server cannot delete a settings file, THEN the revoke SHALL still take effect, and `mu device revoke` SHALL exit with status 1 and name the file.

#### Scenario: A device with two surfaces
- **GIVEN** the device `laptop` is paired and has the surfaces `default` and `chat`, each with settings
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** stdout is `laptop: revoked` and a line end, `mu surface list` shows no line with `laptop#`, and the directory `clients/surfaces/<id of laptop>` does not exist

### Requirement: The presence holds each surface
`WatchPresence` SHALL give, in the record of each device, one entry for each of its surfaces: its id, its name, whether a client runs it, the time of its last use and its current world. Both values SHALL stay after the client ends and after a restart of the server.

#### Scenario: Two surfaces of one device
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and on the host `desk`, `mu client` with the current world `alpha/aria` and `mu client --surface chat` with the current world `beta/bryn`
- **WHEN** a client reads the first message of `WatchPresence`
- **THEN** the record of `desk` holds two entries, `default` with `alpha/aria` and `chat` with `beta/bryn`, and a client runs each of them

#### Scenario: After the end and a restart
- **GIVEN** the surface `chat` of the host ended with the current world `beta/bryn`, and the server has a journal file
- **WHEN** the server stops and starts again, and a client reads the first message of `WatchPresence`
- **THEN** the entry `chat` holds `beta/bryn` and the time of its last use, and no client runs it

### Requirement: Each report names its surface
Each call of `ReportPresence` SHALL name its surface by the id. IF it names none, THEN the call SHALL end with `invalid_argument` and an error that contains `different builds`. The server SHALL then take no value of the message.

#### Scenario: A client of an older build
- **GIVEN** the record of the host `desk` has the current world `alpha/aria`
- **WHEN** a client on the host reports the current world `beta/bryn` with no surface, as a client of an older build does
- **THEN** the call ends with `invalid_argument`, its error contains `different builds`, and the record still holds `alpha/aria`

### Requirement: A device uses only its own surfaces
IF a call of `ReportPresence`, `SaveLayout`, `EditLayout` or `UseLayout` names a surface that the device of the caller does not have, THEN the call SHALL fail with the code `not_found`, and the server SHALL change nothing.

#### Scenario: A surface of another device
- **GIVEN** the host `desk` has the surface `chat` with no settings, and the device `laptop` is paired with the scope `play`
- **WHEN** a client on `laptop` calls `UseLayout` with the layout `default` and the id of the surface `chat` of `desk`
- **THEN** the call fails with `not_found`, and no file `clients/surfaces/<id of desk>/<id of chat>.toml` exists

### Requirement: A device file of the format 2 gets the surfaces
WHEN the server opens a device file of the format 2, it SHALL keep a copy with the mode 0600 at `<journal>.devices.format-2` and move the file to the format 3, which holds the id, the device and the name of each surface. Each device and the keys of the server SHALL stay, and no device SHALL have a surface.

#### Scenario: A device from an older build
- **GIVEN** a stopped server with a device file of the format 2 that holds the host `desk` and the paired device `laptop` with the scope `play`
- **WHEN** the server of this build starts, and `laptop` runs `mu config show` with no new pairing
- **THEN** the exit status is 0, `mu device list --json` on the host gives both devices with the ids of before, and `mu surface list` prints `no surfaces`

### Requirement: A presence file of the format 3 keeps its records
WHEN the server opens a presence file of the format 3, it SHALL keep a copy with the mode 0600 at `<journal>.presence.format-3` and move the file to the format 4, which also holds the last use and the current world of each surface. Each record of a device and each read position SHALL stay.

#### Scenario: A presence file from an older build
- **GIVEN** a stopped server with a presence file of the format 3, in which the person has the position 10 for the stream `main` of `alpha/aria`, and the host `desk` has a last use and the current world `alpha/aria`
- **WHEN** the server of this build starts, and a client reads the presence
- **THEN** the position of the person is 10, and the record of `desk` has the same last use, the current world `alpha/aria` and no entry of a surface
