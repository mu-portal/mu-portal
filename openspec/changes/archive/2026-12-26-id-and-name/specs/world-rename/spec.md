## RENAMED Requirements

- FROM: `### Requirement: mu world rename gives a world a new id`
- TO: `### Requirement: mu world rename gives a world a new name`

- FROM: `### Requirement: A rename refuses an id that it cannot take`
- TO: `### Requirement: A rename refuses a name that it cannot take`

- FROM: `### Requirement: A rename refuses an id that the journal knows`
- TO: `### Requirement: A rename refuses a name that the journal knows`

## MODIFIED Requirements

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
IF the journal holds an event under the name `<new>`, THEN the rename SHALL fail and change nothing. Its error SHALL name `<new>` and say that the journal holds the history of an earlier world with that name. The exit status SHALL be 1.

#### Scenario: The history of a removed world
- **GIVEN** a server with `--journal-file <dir>/j.db`, the world `alpha/bryn` recorded an event, and the user then removed `alpha/bryn`
- **AND** the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/bryn` and contains `history`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and a read of the events of `alpha/bryn` gives the event of the removed world

### Requirement: A rename that the server cannot finish exits with status 1
A rename can give the journal the new name and then fail in one of its last steps. These steps delete the old character file, apply the world, read the configuration directory again and delete the old item. IF one of them fails, THEN the command SHALL print the lines of the rename, write each notice to stderr and exit with status 1. The server SHALL NOT undo the rename.

#### Scenario: An old item that the server cannot delete
- **GIVEN** a service account and a fake `op` that fails each `item delete`
- **AND** the secret of the disconnected world `alpha/aria` is an item that the server made
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stdout is `alpha/aria: renamed to alpha/bryn` and a line end
- **AND** stderr names the reference of the old item, and the exit status is 1
- **AND** `ListWorlds` holds `alpha/bryn` and not `alpha/aria`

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
