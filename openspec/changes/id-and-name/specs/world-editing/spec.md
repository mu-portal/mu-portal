## MODIFIED Requirements

### Requirement: mu world add writes a new world
`mu world add <game>/<character>` SHALL ask the server to add the world. WHEN `games/<game>.toml` does not exist, the server SHALL write it with `host`, `port` and `extends`, and with `tls.enabled` from `--tls` or `--tls=false` if given. The server SHALL write `characters/<game>/<character>.toml`. If the flags give a login, the file SHALL hold `login.name` and `login.secret`. The command SHALL print each path that it wrote, then `<world>: added`, and exit with status 0.

#### Scenario: A world on a new game
- **GIVEN** a server serves `<dir>/conf`, which holds no world, on `<dir>/s.sock`
- **WHEN** the user runs `mu world add alpha/aria --server unix://<dir>/s.sock --host mux.example.org --port 4201 --tls --type tinymux --login-name Aria --secret env:ARIA_PW`
- **THEN** stdout is the lines `games/alpha.toml`, `characters/alpha/aria.toml` and `alpha/aria: added`
- **AND** `mu world show alpha/aria --config <dir>/conf` shows `host = "mux.example.org"`, `port = 4201` and `enabled = true` under `tls` with the source `games/alpha.toml`, and `name = "Aria"` and `secret = "env:ARIA_PW"` with the source `characters/alpha/aria.toml`
- **AND** `<dir>/conf/games/alpha.toml` holds `extends = "tinymux"`
- **AND** the exit status is 0

#### Scenario: A world with no login
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** the exit status is 0, and `mu world show alpha/aria --config <dir>/conf` shows no login

#### Scenario: The new world joins the list
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world add beta/bryn` on its socket with `--host b.example.org --port 4000 --type tinymux`
- **THEN** `ListWorlds` holds `alpha/aria` and `beta/bryn`, and `beta/bryn` is `disconnected`

#### Scenario: A new game with TLS off
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux --tls=false`
- **THEN** the exit status is 0, and `<dir>/conf/games/alpha.toml` holds `enabled = false` in the table `tls`

### Requirement: mu world remove deletes the character file
`mu world remove <game>/<character>` SHALL ask the server to delete `characters/<game>/<character>.toml`. A link SHALL be deleted, and the file that it names SHALL stay. The server SHALL NOT delete the game file. After the delete, no client SHALL get a notice of the deleted file. The command SHALL print `<world>: removed`, or `<world>: removed, stays until it disconnects` for a `connected` world, and exit with status 0.

#### Scenario: Remove a disconnected world
- **GIVEN** a server serves `<dir>/conf` with the disconnected worlds `alpha/aria` and `alpha/ann`
- **WHEN** the user runs `mu world remove alpha/aria` on its socket
- **THEN** stdout is `alpha/aria: removed` and a line end
- **AND** `characters/alpha/aria.toml` does not exist, and `games/alpha.toml` exists
- **AND** `ListWorlds` holds `alpha/ann` and not `alpha/aria`

#### Scenario: Remove a connected world
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stdout is `alpha/aria: removed, stays until it disconnects` and a line end
- **AND** after the game closes the connection, `ListWorlds` does not hold `alpha/aria`, and the game gets no new connection

#### Scenario: Remove the last character of a game
- **GIVEN** the world `alpha/aria` is the only character of the game `alpha`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** `games/alpha.toml` holds what it held, and the exit status is 0

#### Scenario: Remove a linked character file
- **GIVEN** `characters/alpha/aria.toml` is a symbolic link to `<dir>/shared/aria.toml`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the link does not exist, and `<dir>/shared/aria.toml` holds what it held

#### Scenario: A remove drops the notice of its file
- **GIVEN** a store serves a directory, then the user writes `port = 0` into `characters/alpha/bad.toml` and `characters/alpha/odd.toml`, and the store reloads
- **WHEN** the store removes `alpha/bad`
- **THEN** the notices of a client name `characters/alpha/odd.toml` and not `characters/alpha/bad.toml`

### Requirement: An add checks the world before it writes
The server SHALL resolve the new world with every check that `mu world list` makes on a file, before its first write. A new game SHALL need `--type`, and its error SHALL name the built-in types. IF a check fails, THEN the call SHALL fail with an error that names the field or the file. It SHALL write no file and make no directory.

#### Scenario: A bad port
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 0 --type tinymux`
- **THEN** stderr names `games/alpha.toml` and `port`, and the exit status is 1
- **AND** `<dir>/conf/games` and `<dir>/conf/characters` do not exist

#### Scenario: A line break in the login name
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --secret env:ARIA_PW`, and a `--login-name` that holds an LF
- **THEN** stderr names `characters/alpha/aria.toml` and `login.name`
- **AND** `<dir>/conf/games/alpha.toml` does not exist
- **AND** the exit status is 1

#### Scenario: A new game with no type
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201` and no `--type`
- **THEN** stderr names `--type` and `tinymux`
- **AND** `<dir>/conf/games` does not exist
- **AND** the exit status is 1

#### Scenario: A refused add makes no directory
- **GIVEN** a server serves `<dir>/conf`, which does not exist
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 0 --type tinymux`
- **THEN** the exit status is 1, and `<dir>/conf` does not exist

#### Scenario: A file where a directory goes
- **GIVEN** a server serves `<dir>/conf`, and `<dir>/conf/characters/alpha` is a file
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr names `characters/alpha`, and the exit status is 1
- **AND** `<dir>/conf/games` does not exist

#### Scenario: A new game with no host
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--port 4201 --type tinymux` and no `--host`
- **THEN** stderr names `alpha/aria` and `host`
- **AND** `<dir>/conf/games/alpha.toml` does not exist
- **AND** the exit status is 1

#### Scenario: An unknown type
- **GIVEN** a server serves `<dir>/conf`, which holds no `types/nope.toml`
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type nope`
- **THEN** stderr names `nope`
- **AND** `<dir>/conf/games/alpha.toml` does not exist
- **AND** the exit status is 1

#### Scenario: A bad global file
- **GIVEN** `<dir>/conf/global.toml` holds `columns = "wide"`, and a server serves `<dir>/conf`
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr names `global.toml` and `columns`
- **AND** `<dir>/conf/games/alpha.toml` does not exist
- **AND** the exit status is 1

#### Scenario: A bad id
- **WHEN** the user runs `mu world add Alpha/aria`, or `mu world add alpha`, with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr names the world
- **AND** no file is written, and the exit status is 2

### Requirement: An add refuses a world that exists
IF the name of an add has a character file or is a fake world, THEN the call SHALL fail and write nothing. Its error SHALL name the world.

#### Scenario: A character file that exists
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world add alpha/aria` on its socket
- **THEN** stderr names `alpha/aria`
- **AND** `characters/alpha/aria.toml` holds what it held
- **AND** the exit status is 1

#### Scenario: A character file in another case
- **GIVEN** the file system of `<dir>/conf` ignores case, and `<dir>/conf/characters/alpha/Aria.toml` exists
- **WHEN** the user runs `mu world add alpha/aria` with no game flag
- **THEN** stderr names `characters/alpha/aria.toml`, and the exit status is 1
- **AND** `characters/alpha/Aria.toml` holds what it held

#### Scenario: A fake world with the id
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW` and serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr names `alpha/aria`
- **AND** `<dir>/conf/games/alpha.toml` does not exist
- **AND** the exit status is 1

### Requirement: A remove refuses a world that it cannot remove
IF the name of a remove has no character file and the engine does not have its world, or the name is a fake world, THEN the call SHALL fail and delete nothing. Its error SHALL name the world. IF a directory is at the character path, THEN the call SHALL fail, delete nothing, and name the directory. A `RemoveWorld` call with a text that is no world name SHALL fail with `invalid_argument` and the reason.

#### Scenario: An unknown world
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world remove alpha/nobody` on its socket
- **THEN** stderr names `alpha/nobody`, and the exit status is 1

#### Scenario: A fake world
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW`
- **WHEN** the user runs `mu world remove alpha/aria` on its socket
- **THEN** stderr names `alpha/aria`, and the exit status is 1
- **AND** `ListWorlds` holds `alpha/aria`

#### Scenario: A directory at the character path
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user replaced `characters/alpha/aria.toml` with a directory
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stderr names `characters/alpha/aria.toml is a directory, not a character file`, the exit status is 1, and the directory exists

#### Scenario: The API refuses a bad id
- **WHEN** a client calls `RemoveWorld` with `Alpha/Aria`
- **THEN** the call fails with `invalid_argument`, and the message starts with `"Alpha/Aria": `

### Requirement: An add or a remove of a world that the engine still has
WHEN the engine still has a world whose character file is gone, as after a hand delete with no reload, or after a remove or a reload that took out a connected world, an add SHALL print `<world>: added`, or for a connected world that the add gives new values, the change line that `mu config reload` prints. After a hand delete, a remove SHALL take that world out of the engine and print `<world>: removed`, or `<world>: removed, stays until it disconnects` for a `connected` world.

#### Scenario: An add after a hand delete
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user deleted `<dir>/conf/characters/alpha/aria.toml` by hand with no reload
- **WHEN** the user runs `mu world add alpha/aria` on its socket
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: added`, and the exit status is 0

#### Scenario: An add over a connected world after a hand delete
- **GIVEN** `alpha/aria` is connected to a fake game, with `autoconnect = true` in its character file
- **AND** the user deleted `characters/alpha/aria.toml` by hand, and ran no reload
- **WHEN** the user runs `mu world add alpha/aria`
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: changed, applied`, and the exit status is 0

#### Scenario: A remove after a hand delete
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **AND** the user deleted `characters/alpha/aria.toml` by hand, and ran no reload
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stdout is `alpha/aria: removed` and a line end, the exit status is 0, and `ListWorlds` is empty

#### Scenario: An add after a remove of a connected world
- **GIVEN** `alpha/aria` is connected to a fake game, with `autoconnect = true` in its character file
- **AND** `mu world remove alpha/aria` printed `alpha/aria: removed, stays until it disconnects`
- **WHEN** the user runs `mu world add alpha/aria`
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: changed, applied`, and the exit status is 0

#### Scenario: An add with the same values after a remove of a connected world
- **GIVEN** `alpha/aria` is connected to a fake game, with an empty character file
- **AND** `mu world remove alpha/aria` printed `alpha/aria: removed, stays until it disconnects`
- **WHEN** the user runs `mu world add alpha/aria` with no flag
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: added`, and the exit status is 0

#### Scenario: An add with the same values after a reload of a connected world
- **GIVEN** `alpha/aria` is connected to a fake game, with an empty character file
- **AND** the user deleted `characters/alpha/aria.toml` by hand and ran `mu config reload`
- **WHEN** the user runs `mu world add alpha/aria` with no flag
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: added`, and the exit status is 0

### Requirement: A remove of a world that waits for its disconnect
IF the user writes the character file of a world again by hand while the world waits for its disconnect, THEN a remove SHALL delete the file and print `<world>: removed, stays until it disconnects`.

#### Scenario: A remove after a hand recreate of a world that waits for its disconnect
- **GIVEN** `alpha/aria` is connected to a fake game, with an empty character file
- **AND** `mu world remove alpha/aria` printed `alpha/aria: removed, stays until it disconnects`
- **AND** the user wrote `characters/alpha/aria.toml` again by hand
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stdout is `alpha/aria: removed, stays until it disconnects` and a line end, and the exit status is 0

### Requirement: mu world password-set stores a new password
`mu world password-set <game>/<character>` SHALL ask for a password as an add asks. The server SHALL store it in place of the old one and print `<world>: password changed`. It SHALL work only for a world whose secret is an item that the server made. For another world, the command SHALL name the reference on stderr and exit with status 1, and ask nothing.

#### Scenario: A new password
- **GIVEN** a server with the Keychain in memory, and the world `alpha/aria` that an add gave the password `old-pw`
- **WHEN** the user runs `mu world password-set alpha/aria` with the stdin `new-pw`
- **THEN** stdout is `alpha/aria: password changed` and a line end
- **AND** a read of `keychain:mu/alpha/aria` gives `new-pw`

#### Scenario: A password in a variable
- **GIVEN** the world `alpha/aria` has `login.secret = "env:ARIA_PW"`
- **WHEN** the user runs `mu world password-set alpha/aria`
- **THEN** stderr names `env:ARIA_PW`, and the exit status is 1

#### Scenario: A world with no login
- **GIVEN** the world `alpha/aria` has no login
- **WHEN** the user runs `mu world password-set alpha/aria`
- **THEN** stderr names `alpha/aria` and says that it has no login, and the exit status is 1

### Requirement: The server knows the items that it made
The server SHALL count these items as made by the server for a world. The first is the Keychain item of the reference `keychain:mu/<game>/<character>` of that world. The second is a 1Password item with the tag `mu`, whose field `mu.world` holds the name of that world.

#### Scenario: A Keychain item of another world
- **GIVEN** the world `alpha/aria` has `login.secret = "keychain:mu/alpha/ann"`
- **WHEN** the user runs `mu world password-set alpha/aria`
- **THEN** stderr names `keychain:mu/alpha/ann`, and the exit status is 1
