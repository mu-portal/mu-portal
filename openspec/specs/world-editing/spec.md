# world-editing Specification

## Purpose

Lets the user add and remove a world from `mu`. The server checks and writes the world files of its configuration directory, and applies the world with no restart.

## Requirements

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

### Requirement: An add reuses an existing game
WHEN the file `games/<game>.toml` exists, the add SHALL NOT write it. A game flag SHALL be accepted when it equals the value that the world gets from its layers without the flag. For `--type`, that value is the `extends` of the game file. IF a game flag differs from that value, THEN the call SHALL fail and write nothing. Its error SHALL name `games/<game>.toml` and the field.

#### Scenario: A second character on a game
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world add alpha/ann` on its socket with no game flag
- **THEN** stdout is the lines `characters/alpha/ann.toml` and `alpha/ann: added`
- **AND** `games/alpha.toml` holds what it held

#### Scenario: A game flag with the same value
- **GIVEN** `games/alpha.toml` sets `host = "mux.example.org"` and `port = 4201`
- **WHEN** the user runs `mu world add alpha/ann` with `--host mux.example.org --port 4201`
- **THEN** the exit status is 0, and `games/alpha.toml` holds what it held

#### Scenario: A game flag with another value
- **GIVEN** `games/alpha.toml` sets `port = 4201`
- **WHEN** the user runs `mu world add alpha/ann` with `--port 4202`
- **THEN** stderr names `games/alpha.toml` and `port`
- **AND** `characters/alpha/ann.toml` does not exist
- **AND** the exit status is 1

#### Scenario: A type flag with another value
- **GIVEN** `games/alpha.toml` sets `extends = "tinymux"`
- **WHEN** the user runs `mu world add alpha/ann` with `--type evennia`
- **THEN** stderr names `games/alpha.toml` and `extends`, and the exit status is 1

#### Scenario: A flag that equals a value from a type
- **GIVEN** `types/secure.toml` sets `extends = "tinymux"`, and `global.toml` sets `tls.enabled = true`, and `games/alpha.toml` sets `extends = "secure"` with no `tls`
- **WHEN** the user runs `mu world add alpha/ann` with `--tls`
- **THEN** the exit status is 0, and `games/alpha.toml` holds what it held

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

### Requirement: A refusal names only its own world
IF an add is refused because the new world does not resolve, THEN the error SHALL hold the errors of the files of the new world, of the type file that its game extends, of `global.toml` and of the new world, and no error of another world.

#### Scenario: A refusal names only its own world
- **GIVEN** a server serves `<dir>/conf`, then the user writes `port = 0` into `characters/alpha/aria.toml` and into `types/broken.toml`
- **WHEN** the user runs `mu world add alpha/a` with `--port 4201 --type tinymux`
- **THEN** stderr names `alpha/a` and `host`, and does not contain `aria`, and the exit status is 1
- **WHEN** the user runs `mu world add alpha/a` with `--host mux.example.org --type broken`
- **THEN** stderr names `types/broken.toml: port`, and the exit status is 1

#### Scenario: A refusal names the type file of an existing game
- **GIVEN** a server serves `<dir>/conf`, then the user writes `games/alpha.toml` with `extends = "broken"` and a host, and writes `port = 0` into `types/broken.toml` and into `characters/alpha/aria.toml`
- **WHEN** the user runs `mu world add alpha/a` with no flag
- **THEN** stderr names `types/broken.toml: port`, and does not contain `aria`, and the exit status is 1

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

### Requirement: An add writes both files or neither
IF the write of the character file fails after the add wrote a new game file, THEN the server SHALL delete that game file. The call SHALL fail with an error that names the character file.

#### Scenario: A character directory that refuses the write
- **GIVEN** the test runs as a user that is not root, and `<dir>/conf/characters/alpha` is a directory with mode 0500
- **AND** a server serves `<dir>/conf`, which holds no game file
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr names `characters/alpha/aria.toml`
- **AND** `<dir>/conf/games/alpha.toml` does not exist
- **AND** the exit status is 1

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

### Requirement: A remove refuses a world that it cannot remove
IF the name of a remove has no character file and the engine does not have its world, or the name is a fake world, THEN the call SHALL fail and delete nothing. Its error SHALL name the world. IF a directory is at the character path, THEN the call SHALL fail, delete nothing, and name the directory. A `RemoveWorld` call with a text that is no id SHALL fail with `invalid_argument` and the reason.

#### Scenario: An unknown world
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world remove alpha/nobody` on its socket
- **THEN** stderr contains `alpha/nobody: the server lists no world of this name`, and the exit status is 1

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
- **WHEN** a client calls `RemoveWorld` with `Alpha/Aria` in the field of the id
- **THEN** the call fails with `invalid_argument`, and the message contains `world_id`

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

### Requirement: A call that the server cannot finish exits with status 1
IF an add or a remove changed the files, but the server could not apply the world or could not read the configuration directory again, THEN the command SHALL print the lines of the change, write each notice to stderr, and exit with status 1.

#### Scenario: A remove that cannot read the directory again
- **GIVEN** the test runs as a user that is not root, and a server serves `<dir>/conf` with the world `alpha/aria`
- **AND** `<dir>/conf` has mode 0300, so the server can reach a file in it but cannot list it
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stdout is `alpha/aria: removed` and a line end
- **AND** stderr contains `could not read the configuration directory again`, and the exit status is 1

#### Scenario: An add that cannot read the directory again
- **GIVEN** the test runs as a user that is not root, and a server with the Keychain in memory serves `<dir>/conf` with `games/alpha.toml` and the world `alpha/aria`
- **AND** when the Keychain stores a password, it sets `<dir>/conf` to mode 0300, so the server can write a file under it but cannot list it
- **WHEN** the user runs `mu world add alpha/bryn --login-name Bryn` with the stdin `s3cret-pw` and a line end
- **THEN** stdout is `characters/alpha/bryn.toml` and a line end
- **AND** stderr contains `the files hold the world, but the server could not read the configuration directory again`, and the exit status is 1
- **AND** `<dir>/conf/characters/alpha/bryn.toml` exists

### Requirement: An add or a remove applies only its own world
WHEN an add or a remove succeeds, the server SHALL apply the change of its own world at once, as `mu config reload` applies a world. It SHALL NOT apply a change of another world file.

#### Scenario: Another new file waits for the reload
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user then wrote the good files of `beta/bryn` by hand
- **WHEN** the user runs `mu world add gamma/gil` with `--host g.example.org --port 4000 --type tinymux`
- **THEN** `ListWorlds` holds `alpha/aria` and `gamma/gil`, and not `beta/bryn`
- **AND** after `mu config reload`, `ListWorlds` holds `beta/bryn`

#### Scenario: A remove leaves the other new files
- **GIVEN** a server serves `<dir>/conf` with the worlds `alpha/aria` and `alpha/ann`, and the user then wrote the good files of `beta/bryn` by hand
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** `ListWorlds` holds `alpha/ann`, and not `alpha/aria` or `beta/bryn`
- **AND** after `mu config reload`, `ListWorlds` holds `beta/bryn`

### Requirement: The world verbs start a server
WHEN a world verb finds that nothing listens on the socket, it SHALL start `mu server` in the background, as `mu client` does. It SHALL make its call when the server answers. The started server SHALL find its configuration directory from the environment.

#### Scenario: No server listens
- **GIVEN** `MU_CONFIG` is `<dir>/conf`, which holds no world, and nothing listens on `<dir>/run/s.sock`
- **WHEN** the user runs `mu world add alpha/aria --server unix://<dir>/run/s.sock --host mux.example.org --port 4201 --type tinymux`
- **THEN** the exit status is 0, and `<dir>/conf/characters/alpha/aria.toml` exists
- **AND** an API call on `<dir>/run/s.sock` lists `alpha/aria`

### Requirement: A world call needs a configuration directory
IF the server has no configuration directory, THEN an add SHALL fail with an error that says so. A remove names a listed world, and such a server lists none. WHEN the server names a directory that is missing, an add SHALL make it.

#### Scenario: A missing directory
- **GIVEN** a server serves `<dir>/conf`, which does not exist
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** the exit status is 0, and `<dir>/conf/characters/alpha/aria.toml` exists

#### Scenario: No directory
- **GIVEN** a server runs with `MU_CONFIG` and `XDG_CONFIG_HOME` unset and `HOME` empty
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr contains `no configuration directory`, and the exit status is 1

### Requirement: The world verbs reach only a private socket
`mu world add` and `mu world remove` SHALL refuse a socket directory of another user. They SHALL also refuse one whose mode gives access to the group or to others. The command SHALL write an error to stderr that names the directory and the mode, print nothing to stdout, and exit with status 1.

#### Scenario: An open socket directory
- **GIVEN** a server serves `<dir>/conf`, and the directory of its socket has mode 0755
- **WHEN** the user runs `mu world remove alpha/aria` on that socket
- **THEN** the exit status is 1, stdout is empty, and stderr names the directory of the socket and the mode 0755

### Requirement: An attached client follows an add and a remove
WHEN an add or a remove succeeds, each attached terminal client SHALL show the added world and hide the removed world, with no restart.

#### Scenario: A client sees a new world
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user runs `mu world add beta/bryn` on the same socket with `--host b.example.org --port 4000 --type tinymux`
- **THEN** the top row of the client shows `beta/bryn`

#### Scenario: A client loses a removed world
- **GIVEN** `mu client` is attached to a server with the disconnected worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `mu world remove beta/bryn` on the same socket
- **THEN** the top row of the client shows `alpha/aria` and not `beta/bryn`

### Requirement: A remove deletes the scripts of the character
`mu world remove <game>/<character>` SHALL also delete the directory `scripts/characters/<game>/<character>` with each file in it. IF that directory is a link, THEN the server SHALL delete the link, and the directory that it names SHALL stay. The server SHALL NOT delete the scripts of another character.

#### Scenario: Remove a world with scripts
- **GIVEN** a server serves a directory with the worlds `alpha/aria` and `alpha/ann`, and the files `scripts/characters/alpha/aria/a.lua` and `scripts/characters/alpha/ann/a.lua`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** `scripts/characters/alpha/aria` does not exist, and `scripts/characters/alpha/ann/a.lua` exists
- **AND** `mu world list --config <dir>` exits with status 0

#### Scenario: Remove a linked scripts directory
- **GIVEN** `scripts/characters/alpha/aria` is a symbolic link to `<dir>/shared/aria`, which holds `a.lua`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the link does not exist, and `<dir>/shared/aria/a.lua` exists

### Requirement: --secret takes a reference and asks nothing
`--secret` SHALL take each form of a secret reference: `env:`, `keychain:` and `op://`. IF it has another form, THEN the command SHALL exit with status 2 and an error that names `--secret`. The error SHALL NOT hold the value. `--secret` without `--login-name` SHALL exit with status 2. With `--secret`, neither the add nor the server SHALL read the secret, and the add SHALL ask nothing.

#### Scenario: A password as the secret
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret hunter2`
- **THEN** stderr names `--secret` and holds the usage of `mu world add`, and does not contain `hunter2`
- **AND** the exit status is 2

#### Scenario: A password that starts with two hyphens
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret --hunter2`
- **THEN** stderr names `--secret` and holds the usage of `mu world add`, and does not contain `hunter2`
- **AND** the exit status is 2

#### Scenario: A secret with no name
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --secret env:ARIA_PW`
- **THEN** stderr names `--login-name`
- **AND** the exit status is 2

#### Scenario: The secret is not read
- **GIVEN** a server serves `<dir>/conf`, which holds no world, and `ARIA_PW` is not set
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret env:ARIA_PW`
- **THEN** the exit status is 0

#### Scenario: A 1Password reference
- **GIVEN** a server serves `<dir>/conf`, which holds no world, with no service account
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret op://MUSH/aria/password`
- **THEN** `characters/alpha/aria.toml` holds `secret = "op://MUSH/aria/password"`, and the exit status is 0

### Requirement: An add asks for the password
WHEN `mu world add` has `--login-name` and no `--secret`, the command SHALL ask for the password. On a terminal, it SHALL ask twice on stderr with no echo. IF the two answers differ, THEN it SHALL write nothing and exit with status 1. WHEN stdin is not a terminal, it SHALL read one line from stdin. IF that line is empty or stdin is empty, THEN the command SHALL exit with status 2 and name `--secret`.

#### Scenario: A password on stdin
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria` and the stdin `s3cret-pw` and a line end
- **THEN** `characters/alpha/aria.toml` holds `secret = "keychain:mu/alpha/aria"`, and the exit status is 0
- **AND** a read of `keychain:mu/alpha/aria` gives `s3cret-pw`

#### Scenario: Two answers on a terminal
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs the same add on a terminal and types `s3cret-pw` twice
- **THEN** the terminal shows no `s3cret-pw`, and the exit status is 0

#### Scenario: Two answers that differ
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs the same add on a terminal and types `s3cret-pw`, then `s3cret-px`
- **THEN** the exit status is 1, and `characters/alpha/aria.toml` does not exist

#### Scenario: Empty stdin
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs the same add with an empty stdin
- **THEN** stderr names `--secret`, the exit status is 2, and `characters/alpha/aria.toml` does not exist

### Requirement: An add asks only a server that can store
BEFORE `mu world add` asks for a password, it SHALL ask the server whether it has a store for passwords. IF it has none, THEN the command SHALL ask nothing, write an error that names `--secret` and `[secrets].store`, and exit with status 1.

#### Scenario: A server with no store
- **GIVEN** a server on Linux with no `MU_KEYCHAIN` and no `[secrets]` serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria` on a terminal, and types nothing
- **THEN** the terminal shows no prompt for a password, and stderr names `--secret` and `[secrets].store`
- **AND** the exit status is 1, and `characters/alpha/aria.toml` does not exist

### Requirement: The server stores the password of an add
WHEN an add gives a password, the server SHALL check the world first, as for each add. Then it SHALL store the password in the store of `[secrets].store`, and write the reference that the store gives to `login.secret`. IF the store fails, THEN the server SHALL write no file, and the error SHALL name the store and the cause. IF a file write fails after the store, THEN the server SHALL delete the item that it stored.

#### Scenario: A world that does not resolve stores nothing
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --login-name Aria`, with no `--type`, and the stdin `s3cret-pw`
- **THEN** the exit status is 1, and the Keychain in memory holds no item `mu` / `alpha/aria`

#### Scenario: A refused write keeps no password
- **GIVEN** the test runs as a user that is not root, `<dir>/conf/characters/alpha` has mode 0500, and a server with the Keychain in memory serves `<dir>/conf`
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria` and the stdin `s3cret-pw`
- **THEN** the exit status is 1, and the Keychain in memory holds no item `mu` / `alpha/aria`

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

### Requirement: A remove deletes the item that the server made
WHEN `mu world remove` deletes the character file of a world whose secret is an item that the server made, the server SHALL also delete that item. It SHALL NOT delete an item that the server did not make. IF the delete of the item fails, THEN the command SHALL print the line of the remove and write the error to stderr. The exit status SHALL be 1.

#### Scenario: Remove a world with a stored password
- **GIVEN** a server with the Keychain in memory, and the world `alpha/aria` that an add gave a password
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the Keychain in memory holds no item `mu` / `alpha/aria`

#### Scenario: Keep an item of the user
- **GIVEN** a server with the Keychain in memory that holds the item `games` / `aria`, and the world `alpha/aria` with `login.secret = "keychain:games/aria"`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the Keychain in memory holds the item `games` / `aria`

#### Scenario: Keep a 1Password item of the user
- **GIVEN** a service account, a fake `op` that records its arguments, and the world `alpha/aria` with `login.secret = "op://MUSH/aria/password"`
- **AND** the fake `op` shows the item `aria` with no tag `mu`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the fake `op` got no `item delete`
