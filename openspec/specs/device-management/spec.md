# device-management Specification

## Purpose

A person sees and manages the devices of a server: the host and each paired device. A device has an id that never changes, one name that a person can change, and settings of its own.

## Requirements

### Requirement: Each device has an id that never changes
The server SHALL give each device an id, a ULID as text of 26 upper-case characters. A paired device SHALL get it at its pairing. The id SHALL stay the same after a rename, after a restart of the server, and after a new pairing with the same key. A pairing with a new key SHALL give a new id. No command SHALL take an id.

#### Scenario: A rename keeps the id
- **GIVEN** the device `laptop` is paired, and `mu device list --json` on the host gave its id
- **WHEN** the user runs `mu device rename laptop tablet` on the host, stops the server, starts it again and runs `mu device list --json`
- **THEN** the entry with the name `tablet` has the same id, and no entry has the name `laptop`

#### Scenario: The same key pairs again
- **GIVEN** a machine is paired as `laptop`, and `mu device list --json` gave its id
- **WHEN** the same machine runs `mu join --device laptop` with a new link of the server, and the host accepts
- **THEN** `mu device list --json` holds one entry `laptop`, with the same id

#### Scenario: A pairing after a revoke
- **GIVEN** a machine is paired as `laptop`, `mu device list --json` gave its id, and the host then revoked `laptop`
- **WHEN** the machine runs `mu join --device laptop` with a new link of the server, and the host accepts
- **THEN** the entry `laptop` of `mu device list --json` has another id than before

### Requirement: The form of a device name
A device name SHALL have 1 to 64 characters from `a` to `z`, `0` to `9`, `-`, `_` and `.`. IF a flag or an argument for the name of a device holds another text, THEN the verb SHALL exit with status 1 and name that text on stderr.

#### Scenario: A name of 64 characters
- **GIVEN** the device `laptop` is paired, and `<name>` is 64 times the letter `a`
- **WHEN** the user runs `mu device rename laptop <name>`
- **THEN** the exit status is 0, and `mu device list` shows `<name>`

#### Scenario: A name of 65 characters
- **GIVEN** the device `laptop` is paired, and `<name>` is 65 times the letter `a`
- **WHEN** the user runs `mu device rename laptop <name>`
- **THEN** the exit status is 1, stderr contains `<name>`, and `mu device list` still shows `laptop`

### Requirement: The host of the server is one device
Each client on the Unix socket of the server SHALL be a client of one device, the host. The host SHALL become a device, with an id, when a client first runs on it or when a call on the socket first writes its settings, such as the call of `mu layout use`. No other call SHALL make the host a device. A request SHALL hold no name of the device of its caller.

#### Scenario: Two clients on the host
- **GIVEN** a server with no paired device
- **WHEN** `mu client` and `mu client --surface chat` run on its Unix socket at the same time, and the user runs `mu device list --json`
- **THEN** the array holds one entry, with `host` set to `true` and `attached` set to `true`

#### Scenario: A layout before the first client
- **GIVEN** a server on which no client ever ran on the Unix socket, and no paired device
- **WHEN** the user runs `mu layout use default` and then `mu device list --json` on the host
- **THEN** the array holds one entry with `host` set to `true`, and `clients/devices/<id of the host>.toml` holds `layout = "default"`

#### Scenario: No client ran on the host
- **GIVEN** a server on which no client ever ran on the Unix socket, and the device `laptop` is paired
- **WHEN** the user runs `mu world list --json` and then `mu device list --json` on the host
- **THEN** the array of the second command holds one entry, `laptop`

#### Scenario: The old verb
- **GIVEN** the host is a device with the name `desk`
- **WHEN** the user runs `mu device forget desk`
- **THEN** the exit status is 2, stderr contains `forget`, and `mu device list` still shows `desk`

### Requirement: The name of the host
The first name of the host SHALL be the host name of the machine in lowercase. IF that is no valid device name, THEN it SHALL be `host`. IF a paired device has the name, THEN the host SHALL get the name with `-2`, or with the next free number. A later change of the host name of the machine SHALL NOT change the name of the device. The link of `mu pair` SHALL give the name of the host as the name of the server. `mu pair --device <name>` SHALL set the name of the host.

#### Scenario: The first name
- **GIVEN** the host name of the machine is `Desk`, and no device is paired
- **WHEN** a client runs on the Unix socket for the first time, and the user runs `mu device list`
- **THEN** stdout holds one line with `desk` and `host`

#### Scenario: A paired device has the host name
- **GIVEN** the host name of the machine is `desk`, a paired device has the name `desk`, and no client ever ran on the Unix socket
- **WHEN** a client runs on the Unix socket, and the user runs `mu device list`
- **THEN** stdout holds a line with `desk` and the scope of the paired device, and a line with `desk-2` and `host`

### Requirement: Each name belongs to one device
No two devices of a server SHALL have the same name, the host included. IF the name of a new pairing is in use, THEN the server SHALL refuse it before it shows a code, and wait for another name on the same connection.

#### Scenario: A pairing with the name of the host
- **GIVEN** the host is a device with the name `desk`
- **WHEN** another machine runs `mu join --device desk` with a link of the server
- **THEN** stderr of `mu join` says that `desk` is in use and offers another name, and no command shows a code before the answer

#### Scenario: A name of a paired device for the host
- **GIVEN** the host is a device with the name `desk`, and the device `laptop` is paired
- **WHEN** the user runs `mu pair --device laptop` on the host
- **THEN** the exit status is 1, stderr contains `laptop`, stdout holds no link, and `mu device list` still shows `desk`

### Requirement: The settings of a device are found by its id
The settings of a device SHALL be the file `clients/devices/<id>.toml` of the configuration directory, where `<id>` is the id of the device. The server SHALL use them for each client of that device, before the settings of its surface. It SHALL find the device from the Unix socket or from the key of the connection. A device with no such file SHALL have no settings of its own, and this SHALL NOT be an error. A notice about the file SHALL hold the path of the file and the name of the device.

#### Scenario: The settings of the host
- **GIVEN** the host is a device, `clients/global.toml` holds `echo = "show"`, and `clients/devices/<id of the host>.toml` holds `echo = "hide"`
- **WHEN** the user runs `mu config show` on the host
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<id of the host>.toml`

#### Scenario: A paired device
- **GIVEN** the device `laptop` is paired, and `clients/devices/<id of laptop>.toml` holds `echo = "hide"`
- **WHEN** the user runs `mu config show` on `laptop` with the URL of the joined server
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: Bad settings
- **GIVEN** the device `laptop` is paired, and `clients/devices/<id of laptop>.toml` holds `echo = "loud"`
- **WHEN** the server starts
- **THEN** stderr of the server holds one line with `clients/devices/<id of laptop>.toml`, `laptop` and `echo`

### Requirement: A settings file with a name that is no id is not used
IF a file `clients/devices/<name>.toml` has a name that is no id, THEN the server SHALL leave it as it is, use nothing of it, and give one notice at the start and at each reload. WHERE a device has that name, the notice SHALL also hold the path of the settings of that device. IF the name is an id that no device has, THEN the server SHALL do the same with a notice that says that no device has it.

#### Scenario: A file from an older build
- **GIVEN** the host is a device with the name `desk`, and `clients/devices/desk.toml` holds `echo = "hide"`
- **WHEN** the server starts, and the user runs `mu config show` on the host
- **THEN** stderr of the server holds one line with `clients/devices/desk.toml` and `clients/devices/<id of the host>.toml`
- **AND** stdout of `mu config show` holds `echo = "dim"` with the source `default`

#### Scenario: The person moves the file
- **GIVEN** the host is a device with the name `desk`, and `clients/devices/desk.toml` holds `echo = "hide"`
- **WHEN** the user moves the file to `clients/devices/<id of the host>.toml` and runs `mu config reload` and `mu config show`
- **THEN** the reload prints no notice, and stdout of `mu config show` holds `echo = "hide"`

#### Scenario: An id that no device has
- **GIVEN** no device has the id `01ARZ3NDEKTSV4RRFFQ69G5FAV`, and `clients/devices/01ARZ3NDEKTSV4RRFFQ69G5FAV.toml` holds `echo = "hide"`
- **WHEN** the server starts, and the user runs `mu config show` on the host
- **THEN** stderr of the server holds one line with `clients/devices/01ARZ3NDEKTSV4RRFFQ69G5FAV.toml`
- **AND** stdout of `mu config show` holds `echo = "dim"` with the source `default`

### Requirement: mu config show can show another device
With no `--device`, `mu config show` SHALL show the configuration of the device of the caller. With `--device <name>`, it SHALL show the configuration of the device with that name. IF no device has the name, THEN it SHALL show the configuration with no settings of a device, write one line to stderr that names it, and exit with status 0.

#### Scenario: Another device
- **GIVEN** the device `laptop` is paired, and its settings hold `echo = "hide"`
- **WHEN** the user runs `mu config show --device laptop` on the host
- **THEN** stdout holds `echo = "hide"`

#### Scenario: An unknown name
- **GIVEN** no device has the name `attic`, and `clients/global.toml` holds `echo = "show"`
- **WHEN** the user runs `mu config show --device attic`
- **THEN** stdout holds `echo = "show"`, stderr holds one line with `attic`, and the exit status is 0

### Requirement: mu client takes no device name
`mu client` SHALL have no flag `--device`. No verb SHALL read the variable `MU_DEVICE`.

#### Scenario: The old flag
- **WHEN** the user runs `mu client --device side`
- **THEN** the exit status is 2, and stderr contains `--device`

#### Scenario: The old variable
- **GIVEN** the host is a device with the name `desk`, and `MU_DEVICE` is `side`
- **WHEN** the user starts `mu client` on the Unix socket and runs `mu device list`
- **THEN** stdout holds one line, with `desk` and `attached`

### Requirement: mu device list can print JSON
WHERE the user gives `--json`, `mu device list` SHALL print one JSON array in the order of the names. Each entry SHALL hold exactly the keys `name`, `id`, `host`, `scope`, `attached`, `last_used` and `current_world`. `host` and `attached` SHALL be booleans. `scope` SHALL be `read`, `play` or `owner`, and `owner` for the host. `last_used` SHALL be a time in UTC by RFC 3339, or `null`. `current_world` SHALL be a name, or `null`. With no `--json`, the verb SHALL print no id.

#### Scenario: The host and a paired device
- **GIVEN** the host is a device with the name `desk`, and the device `laptop` is paired with the scope `play` and never ran a client
- **WHEN** the user runs `mu device list --json`
- **THEN** stdout parses as an array of two entries, first `desk` and then `laptop`
- **AND** the entry of `laptop` has an `id` of 26 characters, `host` false, the `scope` `play`, `attached` false, and `null` for `last_used` and `current_world`

#### Scenario: No id with no flag
- **GIVEN** the device `laptop` is paired, and `mu device list --json` gave its id
- **WHEN** the user runs `mu device list`
- **THEN** stdout holds `laptop` and does not hold the id

### Requirement: mu device show prints one device
`mu device show <name>` SHALL print the name, the scope, the presence and the text of the settings of the device. For a device with no settings, it SHALL print `no settings`. With `--json`, it SHALL print one object with the keys of an entry of `mu device list --json` and the key `settings`, which holds the text or `null`. IF no device has the name, THEN it SHALL exit with status 1 and name it on stderr.

#### Scenario: A device with settings
- **GIVEN** the device `laptop` is paired with the scope `play`, and its settings hold the comment `# my laptop` and `echo = "hide"`
- **WHEN** the user runs `mu device show laptop`
- **THEN** stdout holds `laptop`, `play`, `# my laptop` and `echo = "hide"`

#### Scenario: An unknown name
- **WHEN** the user runs `mu device show attic`, and no device has that name
- **THEN** stdout is empty, stderr contains `attic`, and the exit status is 1

### Requirement: mu device rename changes the name of a device
`mu device rename <old> <new>` SHALL give the device a new name, print `<old>: renamed to <new>` and exit with status 0. It SHALL change no file of the configuration. IF no device has the old name, another device has the new name, or the new name is no valid device name, THEN it SHALL change nothing, name the reason on stderr and exit with status 1.

#### Scenario: A rename of the host
- **GIVEN** the host is a device with the name `desk`, and its settings hold `echo = "hide"`
- **WHEN** the user runs `mu device rename desk attic` and then `mu config show`
- **THEN** stdout of the first command is `desk: renamed to attic` and a line end
- **AND** stdout of the second command holds `echo = "hide"`, and each file under `clients/` has the same path and the same bytes as before

#### Scenario: A name in use
- **GIVEN** the host is a device with the name `desk`, and the device `laptop` is paired
- **WHEN** the user runs `mu device rename laptop desk`
- **THEN** the exit status is 1, stderr contains `desk` and `in use`, and `mu device list` still shows `laptop`

#### Scenario: A bad name
- **GIVEN** the device `laptop` is paired
- **WHEN** the user runs `mu device rename laptop "My Laptop"`
- **THEN** the exit status is 1, stderr contains `My Laptop`, and `mu device list` still shows `laptop`

### Requirement: A rename reaches a client that runs
A rename SHALL close no connection of the device. A client that runs on the device SHALL get the new name without a restart. A layout file whose name holds the old name SHALL keep its name.

#### Scenario: A layout after a rename
- **GIVEN** `mu client` runs on the host with the device name `desk`, it uses the built-in layout `default`, and no layout file exists
- **WHEN** the user runs `mu device rename desk attic`, and then hides the statusline in the client, which saves a new layout
- **THEN** the file `clients/layouts/attic.toml` exists, and the client did not lose its connection

### Requirement: mu device edit opens the settings in an editor
`mu device edit <name>` SHALL get the settings of the device from the server, and open them in the editor of `VISUAL`, then of `EDITOR`, then in `vi`. For a device with no settings, the editor SHALL open an empty text.

#### Scenario: The first settings of a device
- **GIVEN** the host is a device with the name `desk` and no settings, and `EDITOR` is a program that writes `echo = "hide"` to its file
- **WHEN** the user runs `mu device edit desk`
- **THEN** stdout is `desk: saved` and a line end, and `clients/devices/<id of the host>.toml` holds `echo = "hide"`

#### Scenario: From another machine
- **GIVEN** the device `laptop` is paired with the scope `owner`, the host is a device with the name `desk`, and `EDITOR` on `laptop` is a program that writes `echo = "hide"` to its file
- **WHEN** the user runs `mu device edit desk` on `laptop`
- **THEN** `clients/devices/<id of the host>.toml` on the machine of the server holds `echo = "hide"`

### Requirement: mu device edit saves the text of the editor
After the editor ends with status 0, `mu device edit <name>` SHALL send the text to the server. The server SHALL check it as a client layer, write it and apply it as a reload does. The verb SHALL then print `<name>: saved`. IF the text did not change, THEN it SHALL write nothing and print `<name>: not changed`.

#### Scenario: A client that runs
- **GIVEN** the settings of the host `desk` hold `echo = "show"`, `mu client` runs on the host, and `EDITOR` is a program that writes `echo = "hide"` to its file
- **WHEN** the user runs `mu device edit desk`
- **THEN** stdout is `desk: saved` and a line end, and the client hides the echo lines with no restart

#### Scenario: No change
- **GIVEN** the settings of `desk` hold `echo = "hide"`, and `EDITOR` is a program that changes nothing
- **WHEN** the user runs `mu device edit desk`
- **THEN** stdout is `desk: not changed` and a line end, and the exit status is 0

### Requirement: mu device edit loses no text
IF the server refuses the text, because it is a bad client layer or because the settings changed after the verb read them, THEN the server SHALL write nothing. The verb SHALL exit with status 1, name the reason on stderr, keep the text of the person in a file with the mode 0600, and name that file. IF the editor ends with another status than 0, THEN the verb SHALL send nothing, keep a changed text in the same way, and exit with status 1.

#### Scenario: A bad value
- **GIVEN** the settings of `desk` hold `echo = "hide"`, and `EDITOR` is a program that writes `echo = "loud"` to its file
- **WHEN** the user runs `mu device edit desk`
- **THEN** the exit status is 1, stderr contains `echo` and the path of a file that holds `echo = "loud"`, and the settings still hold `echo = "hide"`

#### Scenario: A change in the meantime
- **GIVEN** the settings of `desk` hold `echo = "hide"`, and `mu device edit desk` waits for the editor
- **WHEN** another program writes `echo = "show"` to the settings file, and the editor then saves `echo = "dim"` and ends
- **THEN** the exit status is 1, stderr says that the settings changed, and the settings file holds `echo = "show"`

#### Scenario: An editor that fails
- **GIVEN** the settings of `desk` hold `echo = "show"`, and `EDITOR` is a program that writes `echo = "hide"` to its file and ends with status 1
- **WHEN** the user runs `mu device edit desk`
- **THEN** the exit status is 1, stderr contains the path of a file with the mode 0600 that holds `echo = "hide"`, and the settings still hold `echo = "show"`

### Requirement: mu device revoke asks first and deletes the settings
Without `--yes`, `mu device revoke <name>` SHALL name the device, say that its settings are deleted too where it has any, and ask one question. Only `y` or `yes` SHALL count as a yes. IF the answer is another text, or stdin ends, THEN it SHALL change nothing and exit with status 1. A revoke SHALL delete the settings file of the device. IF the server cannot delete the file, THEN the revoke SHALL still take effect, and the verb SHALL exit with status 1 and name the file.

#### Scenario: A yes
- **GIVEN** the device `laptop` is paired and has settings
- **WHEN** the user runs `mu device revoke laptop` and answers `y`
- **THEN** the output holds `laptop`, `settings` and `[y/N]`, then `laptop: revoked`, and the file `clients/devices/<id of laptop>.toml` does not exist

#### Scenario: A no
- **GIVEN** the device `laptop` is paired and has settings
- **WHEN** the user runs `mu device revoke laptop` and answers `n`
- **THEN** the exit status is 1, `mu device list` still shows `laptop`, and its settings file exists

#### Scenario: Settings that the server cannot delete
- **GIVEN** the device `laptop` is paired and has settings, and the directory `clients/devices` has the mode 0500
- **WHEN** the user runs `mu device revoke laptop` and answers `y`
- **THEN** the exit status is 1, stderr contains `clients/devices/<id of laptop>.toml`, and `mu device list` does not show `laptop`

### Requirement: What a revoke refuses
IF the named device is the host, or is the device that the verb runs on, THEN `mu device revoke` SHALL change nothing and exit with status 1. For the host, stderr SHALL say that it is the host. For the device itself, stderr SHALL name `mu leave`.

#### Scenario: The host
- **GIVEN** the host is a device with the name `desk`
- **WHEN** the user runs `mu device revoke desk --yes`
- **THEN** the exit status is 1, stderr contains `desk` and `host`, and `mu device list` still shows `desk`

#### Scenario: The device itself
- **GIVEN** the device `laptop` is paired with the scope `owner`
- **WHEN** the user runs `mu device revoke laptop --yes` on `laptop`
- **THEN** the exit status is 1, stderr contains `mu leave`, and `mu device list` still shows `laptop`

### Requirement: A verb acts on the device that it found
`mu device edit` and `mu device revoke` SHALL act on the device that had the name when the verb started, also IF a device gets another name before the verb ends.

#### Scenario: A rename during the question
- **GIVEN** the devices `laptop` and `tablet` are paired, and `mu device revoke laptop` waits at its question
- **WHEN** another terminal renames `laptop` to `phone` and then `tablet` to `laptop`, and the user answers `y`
- **THEN** the exit status of the revoke is 0, and `mu device list --json` shows no `phone`, and shows `laptop` with the id that `tablet` had

#### Scenario: A rename during the edit
- **GIVEN** the device `laptop` is paired, and `mu device edit laptop` has its editor open
- **WHEN** another terminal renames `laptop` to `phone`, and the editor saves `echo = "hide"` and ends
- **THEN** the exit status of the edit is 0, and `mu device show phone` prints `echo = "hide"`

### Requirement: A device with the scope owner manages the devices
A caller on the Unix socket and a paired device with the scope `owner` SHALL be able to run `mu device list`, `show`, `rename`, `edit` and `revoke`. For a paired device with the scope `read` or `play`, the server SHALL refuse each of them with the code `permission_denied`. The calls of a pairing SHALL work only on the Unix socket.

#### Scenario: A revoke from another device
- **GIVEN** the devices `tablet` with the scope `owner` and `laptop` with the scope `play` are paired
- **WHEN** the user runs `mu device revoke laptop --yes` on `tablet`
- **THEN** stdout is `laptop: revoked` and a line end, and `laptop` cannot connect again

#### Scenario: A device with the scope play
- **GIVEN** the device `laptop` is paired with the scope `play`
- **WHEN** the user runs `mu device rename laptop attic` on `laptop`
- **THEN** the exit status is 1, and `mu device list` on the host still shows `laptop`

#### Scenario: A pairing from another device
- **GIVEN** the device `tablet` is paired with the scope `owner`
- **WHEN** it calls `OpenPairing`
- **THEN** the server refuses the call with the code `permission_denied`

### Requirement: A device file of the format 1 moves to the format 3
WHEN the server opens a device file of the format 1, it SHALL keep a copy with the mode 0600 at `<journal>.devices.format-1` and move the file to the format 3. Each paired device SHALL keep its key, its name, its scope and its day, and SHALL get an id. The keys of the server SHALL stay.

#### Scenario: A device from an older build
- **GIVEN** a stopped server with a device file of the format 1 that holds the device `laptop` with the scope `play`
- **WHEN** the server of this build starts, and `laptop` runs `mu config show` with no new pairing
- **THEN** the exit status is 0, and `mu device list --json` on the host holds `laptop` with the scope `play` and an `id` of 26 characters

### Requirement: A presence file of the format 2 keeps only the positions of the person
WHEN the server opens a presence file of the format 1 or 2, it SHALL keep a copy with the mode 0600 at `<journal>.presence.format-<n>` and move the file to the format 4. The read positions of the person SHALL stay. The record and the positions of each device SHALL go. A presence file of the format 4 SHALL name a device by its id, and hold no name of a device and no hash of a key.

#### Scenario: A presence file from an older build
- **GIVEN** a stopped server with a presence file of the format 2, in which the person has the position 10 for the stream `main` of `alpha/aria`, and the device `desk` has a last use
- **WHEN** the server of this build starts, and a client reads the presence
- **THEN** the position of the person is 10, and no device has a last use

### Requirement: A client on the host works with no device file
IF the server cannot read its device file, THEN a client on the Unix socket SHALL still run, with the shared settings and no settings of a device. The server SHALL log one warning that names the file. `mu device list`, `show`, `rename`, `edit` and `revoke` SHALL exit with status 1 and name the file.

#### Scenario: A damaged device file
- **GIVEN** `<journal>.devices` holds the text `not a database`, and `clients/global.toml` holds `echo = "show"`
- **WHEN** the server starts, and the user runs `mu config show` and then `mu device list` on the host
- **THEN** stdout of the first command holds `echo = "show"`, and the second command exits with status 1 and names `<journal>.devices` on stderr
