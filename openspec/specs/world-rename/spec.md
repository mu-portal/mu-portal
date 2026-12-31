# world-rename Specification

## Purpose

Defines the rename of a world through the server: the verb `mu world rename` and the call `RenameWorld`. A renamed world keeps its files, its scripts, its stored password, its layout and its history.

## Requirements

### Requirement: mu world rename gives a world a new name
`mu world rename <old> <new>` SHALL ask the server to give the world `<old>` the name `<new>`. The server SHALL write `characters/<new game>/<new character>.toml` with the text of the character file of `<old>`, and delete the character file of `<old>`. The command SHALL print `<old>: renamed to <new>` and exit with status 0. A renamed world SHALL enter the engine as an added world does.

#### Scenario: Rename the character part
- **GIVEN** a server serves `<dir>/conf` with the disconnected world `alpha/aria`, whose character file holds `autoconnect = false`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn` on its socket
- **THEN** stdout is `alpha/aria: renamed to alpha/bryn` and a line end, and the exit status is 0
- **AND** `characters/alpha/bryn.toml` holds `autoconnect = false`, and `characters/alpha/aria.toml` does not exist
- **AND** `ListWorlds` holds `alpha/bryn` and not `alpha/aria`

#### Scenario: A renamed world with autoconnect connects
- **GIVEN** the disconnected world `alpha/aria` has `autoconnect = true`, and its fake game listens
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the game gets a connection, and `ListWorlds` holds `alpha/bryn` as connected

### Requirement: A rename moves the scripts of the character
WHEN a rename succeeds, the server SHALL move the directory `scripts/characters/<old game>/<old character>` to `scripts/characters/<new game>/<new character>`, with each file in it. The server SHALL NOT change the scripts of another character.

#### Scenario: Rename a world with scripts
- **GIVEN** a server serves a directory with the disconnected worlds `alpha/aria` and `alpha/ann`, and the files `scripts/characters/alpha/aria/a.lua` and `scripts/characters/alpha/ann/a.lua`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** `scripts/characters/alpha/bryn/a.lua` holds what `scripts/characters/alpha/aria/a.lua` held
- **AND** `scripts/characters/alpha/aria` does not exist, and `scripts/characters/alpha/ann/a.lua` exists
- **AND** `mu world show alpha/bryn --config <dir>` lists the script `a.lua`

### Requirement: A rename into a new game copies the game
WHEN the game part of `<new>` has no game file, the server SHALL write `games/<new game>.toml` with the text of the game file of `<old>`. It SHALL also copy the directory `scripts/games/<old game>` to `scripts/games/<new game>`. The old game file and its scripts SHALL stay. The command SHALL print the path of the new game file on a line before the line of the rename.

#### Scenario: Rename into a new game
- **GIVEN** a server serves a directory with the disconnected world `alpha/aria`, the game file `games/alpha.toml` and the file `scripts/games/alpha/g.lua`
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** stdout is the lines `games/beta.toml` and `alpha/aria: renamed to beta/bryn`, and the exit status is 0
- **AND** `games/beta.toml` holds what `games/alpha.toml` holds, and `scripts/games/beta/g.lua` holds what `scripts/games/alpha/g.lua` holds
- **AND** `mu world show beta/bryn --config <dir>` prints the host and the port that `alpha/aria` had

#### Scenario: The old game stays
- **GIVEN** the world `alpha/aria` is the only character of the game `alpha`
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** `games/alpha.toml` holds what it held, and `mu world list --config <dir>` exits with status 0

### Requirement: A rename into a game that exists keeps the connection
WHEN the game part of `<new>` has a game file, the server SHALL write no game file and copy no game scripts. IF the renamed world gets another host, another port or another TLS value from that game, THEN the rename SHALL fail and change nothing. The TLS value is `tls.enabled` and `tls.pin`. Its error SHALL name the value that differs.

#### Scenario: A game with the same host
- **GIVEN** the games `alpha` and `beta` have game files with the same host, port and TLS value, and the disconnected world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria beta/aria`
- **THEN** stdout is `alpha/aria: renamed to beta/aria` and a line end, and `games/beta.toml` holds what it held

#### Scenario: A game with another pin
- **GIVEN** the games `alpha` and `beta` have game files with the same host, the same port and `tls.enabled = true`
- **AND** only `games/beta.toml` holds a `tls.pin`, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria beta/aria`
- **THEN** stderr names `tls.pin`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/beta/aria.toml` does not exist

#### Scenario: A game with another host
- **GIVEN** `games/alpha.toml` holds `host = "a.example.org"`, `games/beta.toml` holds `host = "b.example.org"`, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria beta/aria`
- **THEN** stderr names `host`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/beta/aria.toml` does not exist

#### Scenario: A game with another port
- **GIVEN** the game files of `alpha` and `beta` hold the same host and TLS value, with the ports 4000 and 4001
- **AND** the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria beta/aria`
- **THEN** stderr names `port`, the exit status is 1, and `characters/beta/aria.toml` does not exist

#### Scenario: A game with another TLS value
- **GIVEN** the game files of `alpha` and `beta` hold the same host and port, and only `beta` turns on TLS
- **AND** the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria beta/aria`
- **THEN** stderr names `tls`, the exit status is 1, and `characters/beta/aria.toml` does not exist

### Requirement: A rename moves the item that the server made
WHEN the server made the secret item of `<old>`, the server SHALL store a new item for `<new>` with the same password. The new item SHALL go to the store that `[secrets].store` names. It SHALL write the reference of the new item into the character file of `<new>`, and delete the old item. The password SHALL NOT be in a file, an error or a line of the command.

#### Scenario: A Keychain item moves
- **GIVEN** a server with the Keychain in memory, and the disconnected world `alpha/aria` that an add gave the password `made-up-pass`
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** the Keychain in memory holds the item `mu` / `beta/bryn` with the password `made-up-pass`, and no item `mu` / `alpha/aria`
- **AND** `characters/beta/bryn.toml` holds `keychain:mu/beta/bryn`, and no file of the directory holds `made-up-pass`

#### Scenario: A 1Password item moves
- **GIVEN** a service account, a fake `op` that records its arguments, and the disconnected world `alpha/aria` whose secret is an item that the server made
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** the fake `op` got an `item create` with the title `mu beta/bryn`, and then an `item delete` of the old item
- **AND** the secret of `characters/beta/bryn.toml` names the new item

### Requirement: A rename keeps a reference that the server did not make
WHEN the server did not make the secret item of `<old>`, the character file of `<new>` SHALL hold the same reference. The server SHALL NOT write or delete the secret. For a 1Password reference, the server SHALL read the item one time, to learn whether it made the item. It SHALL read no other secret.

#### Scenario: An env reference
- **GIVEN** the disconnected world `alpha/aria` has `login.secret = "env:ARIA_PW"`, and the variable is not set
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the exit status is 0, and `characters/alpha/bryn.toml` holds `env:ARIA_PW`

#### Scenario: A Keychain item of the user
- **GIVEN** a server with the Keychain in memory that holds the item `games` / `aria`, and the disconnected world `alpha/aria` with `login.secret = "keychain:games/aria"`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the Keychain in memory holds the item `games` / `aria` and no item of the service `mu`
- **AND** `characters/alpha/bryn.toml` holds `keychain:games/aria`

### Requirement: A rename gives the layout entries the new key
WHEN a rename succeeds, each client layer file SHALL hold for the key `<new>` of `[world-layouts]` what it held for the key `<old>`. A file with no entry of `<old>` SHALL hold no entry of `<new>`. No file SHALL hold an entry of `<old>`. An entry with the key of a game SHALL stay. Each other line of a file SHALL stay, except a key binding whose entry takes a world and whose argument is `<old>`. IF a client layer file does not read as TOML, THEN the rename SHALL fail and change nothing.

#### Scenario: A world entry gets the new key
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"` and `alpha = "side"`, a comment line, and the disconnected world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** `mu config show` on the socket prints `world-layouts."beta/bryn" = "bare"` and `world-layouts.alpha = "side"`, and no line with `alpha/aria`
- **AND** `clients/global.toml` still holds the comment line

#### Scenario: An entry of each layer
- **GIVEN** `clients/global.toml` and `clients/devices/<id of laptop>.toml` each hold an entry of `alpha/aria` in `[world-layouts]`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** each of the two files holds an entry of `alpha/bryn` with the layout that it held for `alpha/aria`, and no entry of `alpha/aria`

#### Scenario: An old entry of the new id
- **GIVEN** `clients/global.toml` holds `"alpha/aria" = "bare"` and `"alpha/bryn" = "side"`, and `clients/devices/<id of laptop>.toml` holds only `"alpha/bryn" = "wide"`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** `clients/global.toml` holds `"alpha/bryn" = "bare"`, and `clients/devices/<id of laptop>.toml` holds no entry of `alpha/bryn`

#### Scenario: A layer file that is not TOML
- **GIVEN** `clients/global.toml` holds the text `[world-layouts`, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/global.toml`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/alpha/bryn.toml` does not exist

### Requirement: A rename keeps the history of the world
WHEN a rename succeeds, the journal SHALL give each event of `<old>` under the name `<new>`. Each event SHALL keep its sequence number, its event id and its other fields. A world that later takes the name `<old>` SHALL NOT get those events.

#### Scenario: The history follows the new id
- **GIVEN** a server with `--journal-file <dir>/j.db`, and the world `alpha/aria` recorded the player event `before` with the sequence number `<n>` and then disconnected
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`, and a client reads the stream from sequence 1
- **THEN** the stream holds the event `before` with the world `beta/bryn`, the sequence number `<n>` and the same `id` as before the rename
- **AND** the stream holds no event with the world `alpha/aria`

#### Scenario: The history outlives a restart
- **GIVEN** the rename of `alpha/aria` to `beta/bryn` succeeded on a server with `--journal-file <dir>/j.db`
- **WHEN** the server restarts with `--journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the stream holds the event `before` with the world `beta/bryn`

#### Scenario: A new world with the old id starts with no history
- **GIVEN** the rename of `alpha/aria` to `beta/bryn` succeeded, and the user then added a new world `alpha/aria`, which recorded the player event `after`
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives `after` and not `before`
- **AND** a read of the events of `beta/bryn` gives `before` and not `after`

#### Scenario: A memory journal keeps the history
- **GIVEN** a server with `--journal-kind memory`, and the world `alpha/aria` recorded the player event `before` and then disconnected
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`, and a client reads the stream from sequence 1
- **THEN** the stream holds the event `before` with the world `beta/bryn`

### Requirement: A rename refuses a world that is not disconnected
IF the world `<old>` is connecting, connected or reconnecting, THEN the rename SHALL fail and change nothing. A world that waits for its disconnect after a remove SHALL get the same refusal. Its error SHALL name `<old>` and say to disconnect it first. The exit status SHALL be 1.

#### Scenario: A connected world
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/aria` and contains `disconnect`, stdout is empty, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, `characters/alpha/bryn.toml` does not exist, and the game still holds its connection

#### Scenario: A world that waits for its disconnect
- **GIVEN** the world `alpha/aria` is connected, and the user ran `mu world remove alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/aria` and contains `disconnect`, and the exit status is 1

#### Scenario: A world that reconnects
- **GIVEN** `alpha/aria` waits to connect again to a game that does not listen
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/aria`, the exit status is 1, and `ListWorlds` holds `alpha/aria`

### Requirement: A rename refuses a world that it cannot move
IF the server applied no character file for `<old>`, or `<old>` is a fake world, THEN the rename SHALL fail and change nothing. IF a path that the rename moves or copies is a symbolic link, THEN the rename SHALL fail and change nothing. These paths are the character file, its scripts directory, the game file and the scripts directory of the game. Each error SHALL name the world or the path. The exit status SHALL be 1.

#### Scenario: An unknown world
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/nobody alpha/bryn`
- **THEN** stderr names `alpha/nobody`, and the exit status is 1

#### Scenario: A fake world
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/aria`, the exit status is 1, and `ListWorlds` holds `alpha/aria`

#### Scenario: A linked character file
- **GIVEN** `characters/alpha/aria.toml` is a symbolic link to `<dir>/shared/aria.toml`, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `characters/alpha/aria.toml` and `symbolic link`, and the exit status is 1
- **AND** the link exists, and `<dir>/shared/aria.toml` holds what it held

#### Scenario: A linked game file
- **GIVEN** the disconnected world `alpha/aria`, and `games/alpha.toml` is a symbolic link to another file
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** stderr names `games/alpha.toml` and contains `symbolic link`, and the exit status is 1
- **AND** no file `games/beta.toml` exists

#### Scenario: A linked scripts directory of the game
- **GIVEN** the disconnected world `alpha/aria`, and `scripts/games/alpha` is a symbolic link to another directory
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** stderr names `scripts/games/alpha` and contains `symbolic link`, and the exit status is 1
- **AND** no file `games/beta.toml` exists

#### Scenario: A linked scripts directory
- **GIVEN** `scripts/characters/alpha/aria` is a symbolic link to `<dir>/shared/aria`, and the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `scripts/characters/alpha/aria`, the exit status is 1, and `characters/alpha/aria.toml` exists

### Requirement: A rename refuses a name that it cannot take
IF `<new>` equals `<old>`, or a world `<new>` is in the engine or in the files, THEN the rename SHALL fail and change nothing. IF a file or a directory is at a path that the rename writes, THEN the rename SHALL fail and change nothing. Its error SHALL name the world or the path. The exit status SHALL be 1. A `RenameWorld` call with a text that is no world name SHALL fail with `invalid_argument` and the reason.

#### Scenario: The same id
- **WHEN** the user runs `mu world rename alpha/aria alpha/aria` for the disconnected world `alpha/aria`
- **THEN** stderr names `alpha/aria`, and the exit status is 1

#### Scenario: A world that exists
- **GIVEN** a server serves the disconnected worlds `alpha/aria` and `alpha/ann`
- **WHEN** the user runs `mu world rename alpha/aria alpha/ann`
- **THEN** stderr names `alpha/ann`, the exit status is 1, and both character files hold what they held

#### Scenario: A file that waits for a reload
- **GIVEN** a server serves the disconnected world `alpha/aria`, and the user then wrote `characters/alpha/bryn.toml` by hand with no reload
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `characters/alpha/bryn.toml`, the exit status is 1, and the file holds what the user wrote

#### Scenario: Scripts at the new path
- **GIVEN** a server serves the disconnected world `alpha/aria`, and the directory `scripts/characters/alpha/bryn` exists
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `scripts/characters/alpha/bryn`, and the exit status is 1

#### Scenario: The API refuses a bad id
- **WHEN** a client calls `RenameWorld` with the world `alpha/aria` and the new name `Alpha/Bryn`
- **THEN** the call fails with `invalid_argument`, and the message starts with `"Alpha/Bryn": `

### Requirement: A rename refuses a name that the journal knows
IF the journal holds an event under the name `<new>`, THEN the rename SHALL fail and change nothing. Its error SHALL name `<new>` and say that the journal holds the history of an earlier world with that name. The exit status SHALL be 1. IF the journal holds the name `<new>` for a removed world with no event, THEN the rename SHALL take the name, the renamed world SHALL keep its own id, and the id of the removed world SHALL go.

#### Scenario: The history of a removed world
- **GIVEN** a server with `--journal-file <dir>/j.db`, the world `alpha/bryn` recorded an event, and the user then removed `alpha/bryn`
- **AND** the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/bryn` and contains `history`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and a read of the events of `alpha/bryn` gives the event of the removed world

#### Scenario: The name of a removed world with no event
- **GIVEN** a server with `--journal-file <dir>/j.db`, the world `alpha/bryn` recorded no event, and the user then removed `alpha/bryn`
- **AND** the disconnected world `alpha/aria` has the id `<id>` and one event
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the exit status is 0, and `mu world list --json` gives `alpha/bryn` the id `<id>`
- **AND** a read of the events of `alpha/bryn` gives the event of the renamed world

### Requirement: A rename refuses a server that cannot do it
WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`. IF the server must move an item, and it has no store for passwords or cannot read the password, THEN the rename SHALL fail. Its error SHALL name the store or the reference. Each failure SHALL change nothing and exit with status 1.

#### Scenario: A server that waits for a restore
- **GIVEN** a server with `--journal-file <dir>/new.db --wait-for-restore` and the world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr says that the server waits for a restore, the exit status is 1, and `characters/alpha/aria.toml` exists

#### Scenario: A server with no store for passwords
- **GIVEN** a server whose `[secrets].store` names no store
- **AND** the secret of the disconnected world `alpha/aria` is a Keychain item that the server made
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr says that the server has no store for passwords, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/alpha/bryn.toml` does not exist

#### Scenario: A password that the server cannot read
- **GIVEN** a service account, and the disconnected world `alpha/aria` whose secret is a 1Password item that the server made
- **AND** a fake `op` that then fails each `read`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names the reference, the exit status is 1, and the fake `op` got one `read` and no `item create`
- **AND** `characters/alpha/aria.toml` holds what it held

### Requirement: A rename refuses an item that it cannot check
IF the secret of `<old>` is a 1Password reference, and the server cannot learn whether it made the item, THEN the rename SHALL fail. Its error SHALL name the reference. The failure SHALL change nothing and exit with status 1.

#### Scenario: An item that the server cannot check
- **GIVEN** a service account, and the disconnected world `alpha/aria` whose secret is an `op://` reference
- **AND** a fake `op` that fails each `item get`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names the reference, the exit status is 1, and the fake `op` got no `read` and no `item create`
- **AND** `characters/alpha/aria.toml` holds what it held, and `characters/alpha/bryn.toml` does not exist

### Requirement: A failed step undoes the steps before it
IF a step of a rename fails after another step made a change, THEN the server SHALL undo each finished step, in the reverse order. The error SHALL name the step that failed. After the undo, the world `<old>` SHALL be as before the rename. IF an undo fails, THEN the error SHALL also name each path and each reference that the rename left. IF the server cannot add the world `<old>` again, THEN the error SHALL say that the world is out of the server until the next `mu config reload`.

#### Scenario: A layer file that the server cannot write
- **GIVEN** the test runs as a user that is not root, with a server that has the Keychain in memory
- **AND** the disconnected world `alpha/aria` has a stored password and the file `scripts/characters/alpha/aria/a.lua`
- **AND** `clients/global.toml` holds an entry of `alpha/aria` in `[world-layouts]`, and the directory `clients` has the mode 0500
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/global.toml`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` and `scripts/characters/alpha/aria/a.lua` hold what they held, and no path of `alpha/bryn` exists
- **AND** the Keychain in memory holds the item `mu` / `alpha/aria` and no item `mu` / `alpha/bryn`, and `ListWorlds` holds `alpha/aria`

#### Scenario: A journal that refuses the rename
- **GIVEN** a store with a journal that fails each rename, and the disconnected world `alpha/aria` with the file `scripts/characters/alpha/aria/a.lua`
- **WHEN** the store renames `alpha/aria` to `alpha/bryn`
- **THEN** the call fails, and its error names the journal
- **AND** `characters/alpha/aria.toml` and `scripts/characters/alpha/aria/a.lua` hold what they held, and no path of `alpha/bryn` exists

#### Scenario: An undo that fails
- **GIVEN** the test runs as a user that is not root, a service account, and a fake `op` that fails each `item delete`
- **AND** the secret of the disconnected world `alpha/aria` is an item that the server made
- **AND** `clients/global.toml` holds an entry of `alpha/aria`, and the directory `clients` has the mode 0500
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/global.toml` and the reference of the new item, and the exit status is 1
- **AND** `characters/alpha/aria.toml` holds what it held

#### Scenario: An undo that cannot add the world again
- **GIVEN** a server with the disconnected world `alpha/aria`, and a journal that fails the rename with the text `the disk is full`, and after that fails each read of the id of a world with the same text
- **WHEN** the server renames `alpha/aria` to `beta/bryn`
- **THEN** the rename fails, and its error says that the undo left the world `alpha/aria` out of the server until the next `mu config reload`, and contains `the disk is full`
- **AND** the server does not list `alpha/aria`

#### Scenario: A reload adds the world that a failed undo left out
- **GIVEN** a rename of the world `alpha/aria` with the id `<id>` failed, its undo left the world out of the server, and the journal works again
- **WHEN** the server reads its configuration directory again, as `mu config reload` asks
- **THEN** the server lists `alpha/aria` with the id `<id>`

### Requirement: A rename that the server cannot finish exits with status 1
A rename can give the journal the new name and then fail in one of its last steps. These steps delete the old character file, apply the world, read the configuration directory again and delete the old item. IF one of them fails, THEN the command SHALL print the lines of the rename, write each notice to stderr and exit with status 1. The server SHALL NOT undo the rename.

#### Scenario: An old item that the server cannot delete
- **GIVEN** a service account and a fake `op` that fails each `item delete`
- **AND** the secret of the disconnected world `alpha/aria` is an item that the server made
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stdout is `alpha/aria: renamed to alpha/bryn` and a line end
- **AND** stderr names the reference of the old item, and the exit status is 1
- **AND** `ListWorlds` holds `alpha/bryn` and not `alpha/aria`

### Requirement: A rename applies only its own world
WHEN a rename succeeds, the server SHALL apply the change of `<old>` and of `<new>` at once, as `mu config reload` applies a world. It SHALL NOT apply a change of another world file.

#### Scenario: Another new file waits for the reload
- **GIVEN** a server serves `<dir>/conf` with the disconnected world `alpha/aria`, and the user then wrote the good files of `gamma/gil` by hand
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** `ListWorlds` holds `alpha/bryn`, and not `alpha/aria` or `gamma/gil`
- **AND** after `mu config reload`, `ListWorlds` holds `gamma/gil`

### Requirement: The rename verb follows the rules of the world verbs
`mu world rename` SHALL refuse a socket directory of another user, and one whose mode gives access to the group or to others, as `mu world add` does. WHEN nothing listens on the socket, the verb SHALL start `mu server` in the background and then make its call. A text that is no world name SHALL be a usage error with the exit status 2.

#### Scenario: An open socket directory
- **GIVEN** a server serves `<dir>/conf`, and the directory of its socket has mode 0755
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn` on that socket
- **THEN** the exit status is 1, stdout is empty, and stderr names the directory of the socket and the mode 0755

#### Scenario: No server listens
- **GIVEN** `MU_CONFIG` is `<dir>/conf`, which holds the world `alpha/aria` with `autoconnect = false`, and nothing listens on `<dir>/run/s.sock`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn --server unix://<dir>/run/s.sock`
- **THEN** the exit status is 0, and an API call on `<dir>/run/s.sock` lists `alpha/bryn`

#### Scenario: A bad id on the command line
- **WHEN** the user runs `mu world rename alpha/aria Alpha/Bryn`
- **THEN** the exit status is 2, and stderr names `Alpha/Bryn`

### Requirement: An attached client follows a rename
WHEN a rename succeeds, each attached terminal client SHALL show the world `<new>` and hide the world `<old>`, with no restart.

#### Scenario: A client sees the new id
- **GIVEN** `mu client` is attached to a server with the disconnected worlds `alpha/aria` and `alpha/ann`
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn` on the same socket
- **THEN** the top row of the client shows `alpha/ann` and `beta/bryn`, and not `alpha/aria`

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

### Requirement: A rename writes the new name into the key bindings
WHEN a rename succeeds, each binding in `[keys]` of each client layer file that runs `world-switch`, `world-connect`, `world-disconnect` or `players-refresh` with the argument `<old>` SHALL have the argument `<new>`. Each other binding SHALL stay, also if its text holds `<old>`. A binding of `output-set` SHALL keep `<old>`, because its argument is a text that can hold a list of worlds. Each comment in `[keys]` SHALL stay.

#### Scenario: A binding in each client layer file
- **GIVEN** the world `alpha/aria` is disconnected
- **AND** `clients/global.toml` holds in `[keys]` the comment line `# Aria` and the binding `"f8" = "world-switch alpha/aria"`
- **AND** `clients/devices/<id of laptop>.toml` holds in `[keys]` the binding `"f9" = "world-connect alpha/aria"`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** `clients/global.toml` holds the comment line `# Aria` and the binding `"f8" = "world-switch alpha/bryn"`
- **AND** `clients/devices/<id of laptop>.toml` holds the binding `"f9" = "world-connect alpha/bryn"`

#### Scenario: Each entry that takes a world
- **GIVEN** the world `alpha/aria` is disconnected
- **AND** `clients/global.toml` holds in `[keys]` the bindings `f5 = "world-switch alpha/aria"`, `f6 = "world-connect alpha/aria"`, `f7 = "world-disconnect alpha/aria"` and `f8 = "players-refresh alpha/aria"`
- **WHEN** the user runs `mu world rename alpha/aria beta/bryn`
- **THEN** `clients/global.toml` holds the bindings `f5 = "world-switch beta/bryn"`, `f6 = "world-connect beta/bryn"`, `f7 = "world-disconnect beta/bryn"` and `f8 = "players-refresh beta/bryn"`

#### Scenario: A binding that stays
- **GIVEN** the world `alpha/aria` is disconnected
- **AND** `clients/global.toml` holds in `[keys]` the bindings `f5 = "output-set main worlds alpha/aria"`, `f6 = "pane-tab-send alpha/aria"` and `f7 = "world-switch alpha/ariana"`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the exit status is 0, and `clients/global.toml` holds the same three bindings as before the rename
