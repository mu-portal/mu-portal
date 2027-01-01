# server-process Specification

## Purpose
Defines the life of the `mu` server process: where it listens, how one server owns a socket, how it stops, and how a client starts one.

## Requirements

### Requirement: The server listens on a Unix socket
`mu server` SHALL serve the API on one Unix socket. The flag `--socket <path>` and the environment variable `MU_SOCKET` name the socket, and the flag wins. An empty value of `MU_SOCKET` SHALL count as unset. A relative socket path SHALL be relative to the working directory. The server SHALL write one line to stderr that names the absolute socket path.

#### Scenario: The server serves the API on the named socket
- **WHEN** the user runs `mu server --socket <dir>/s.sock`
- **THEN** stderr gets a line that contains `<dir>/s.sock`
- **AND** stderr does not contain `not implemented`
- **AND** an API call to list the worlds on `<dir>/s.sock` succeeds

#### Scenario: The environment names the socket
- **GIVEN** `MU_SOCKET` is `<dir>/env.sock` and no `--socket` flag is given
- **WHEN** the user runs `mu server`
- **THEN** an API call to list the worlds on `<dir>/env.sock` succeeds

#### Scenario: The flag wins over the environment
- **GIVEN** `MU_SOCKET` is `<dir>/env.sock`
- **WHEN** the user runs `mu server --socket <dir>/flag.sock`
- **THEN** an API call on `<dir>/flag.sock` succeeds
- **AND** no file `<dir>/env.sock` exists

#### Scenario: An empty socket variable
- **GIVEN** `MU_SOCKET` is set to an empty value, and `XDG_RUNTIME_DIR` is `<dir>`
- **WHEN** the user runs `mu server`
- **THEN** an API call on `<dir>/mu/server.sock` succeeds

#### Scenario: A bare socket name
- **GIVEN** the working directory is `<dir>`, a private directory
- **WHEN** the user runs `mu server --socket s.sock`
- **THEN** stderr gets a line that names `<dir>/s.sock`
- **AND** an API call on `<dir>/s.sock` succeeds

### Requirement: The default socket is under the runtime directory
Without the flag `--socket` and the variable `MU_SOCKET`, the socket SHALL be `server.sock` in the directory `mu` under `XDG_RUNTIME_DIR`. If `XDG_RUNTIME_DIR` is not set, empty or relative, the directory SHALL be `mu-<uid>` under the temporary directory of the user.

#### Scenario: The default socket under the runtime directory
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>`, and neither `MU_SOCKET` nor `--socket` is given
- **WHEN** the user runs `mu server`
- **THEN** an API call on `<dir>/mu/server.sock` succeeds

#### Scenario: An empty runtime directory
- **GIVEN** `XDG_RUNTIME_DIR` is set to an empty value, and the working directory is `<dir>`
- **WHEN** the user runs `mu server`
- **THEN** stderr gets a line that names an absolute socket path under the temporary directory of the user
- **AND** no directory `<dir>/mu` exists

### Requirement: Only the owner can reach the socket
The server and the client SHALL create a missing socket directory with mode 0700. The server SHALL create the socket with mode 0600. The server SHALL refuse a socket directory that another user owns, or whose mode gives access to the group or to others. For such a directory, the server SHALL write an error to stderr that names the directory. The exit status SHALL be 1.

#### Scenario: New directory and socket are private
- **GIVEN** the directory `<dir>/run` does not exist
- **WHEN** the user runs `mu server --socket <dir>/run/s.sock`
- **THEN** the mode of `<dir>/run` is 0700
- **AND** the mode of `<dir>/run/s.sock` is 0600

#### Scenario: A directory of another user is refused
- **GIVEN** the directory `<dir>/run` has mode 0700, and the check expects the user id of its owner plus 1
- **WHEN** the private directory check runs for `<dir>/run`
- **THEN** the check fails with an error that names `<dir>/run`

#### Scenario: An open directory is refused
- **GIVEN** the directory `<dir>/run` exists with mode 0755
- **WHEN** the user runs `mu server --socket <dir>/run/s.sock`
- **THEN** stderr contains `<dir>/run`
- **AND** the exit status is 1
- **AND** no file `<dir>/run/s.sock` exists

### Requirement: One server for each socket
Only one server SHALL serve a socket at a time. A second server for a socket that a running server serves SHALL write an error to stderr that names the socket. The exit status of the second server SHALL be 1. The first server SHALL keep serving. If a socket file exists at the path and no server serves it, the new server SHALL replace it and serve. A file at the path can be something other than a socket. Then the server SHALL keep it, write an error that names the path, and exit with status 1.

#### Scenario: A second server is refused
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server --socket <dir>/s.sock` again
- **THEN** the second process writes a line to stderr that contains `<dir>/s.sock` and the text `already`
- **AND** the second process exits with status 1
- **AND** an API call on `<dir>/s.sock` still succeeds

#### Scenario: A stale socket file is replaced
- **GIVEN** `<dir>/s.sock` is a socket file that no process serves
- **WHEN** the user runs `mu server --socket <dir>/s.sock`
- **THEN** an API call on `<dir>/s.sock` succeeds

#### Scenario: A file that is not a socket is kept
- **GIVEN** `<dir>/s.sock` is a regular file that holds the text `keep`
- **WHEN** the user runs `mu server --socket <dir>/s.sock`
- **THEN** stderr contains `<dir>/s.sock`
- **AND** the exit status is 1
- **AND** `<dir>/s.sock` still holds the text `keep`

### Requirement: The server stops on a signal
If the server gets SIGTERM or SIGINT, it SHALL close its connections to the worlds first, so each open event stream gets the disconnected event of each world. From then on it SHALL refuse each connect, from the API and from a handler. Then it SHALL end each open event stream. Then it SHALL remove its socket file and exit with status 0.

#### Scenario: SIGTERM stops the server
- **GIVEN** a server serves `<dir>/s.sock`, and a client reads its event stream
- **WHEN** the server process gets SIGTERM
- **THEN** the event stream of the client ends
- **AND** the server exits with status 0
- **AND** no file `<dir>/s.sock` exists

#### Scenario: The streams get the disconnects
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and a client reads its event stream
- **WHEN** the server process gets SIGTERM
- **THEN** the stream holds a disconnected event for `alpha/aria` and one for `beta/bryn` before it ends

#### Scenario: No world connects during the stop
- **GIVEN** a server with the fake world `alpha/aria` and a handler that connects its world on each disconnect
- **WHEN** the server stops
- **THEN** `alpha/aria` stays disconnected, and the journal holds one connected event for it
- **AND** a `Connect` call for `alpha/aria` fails, and the journal gets no event

#### Scenario: SIGINT stops the server
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the server process gets SIGINT
- **THEN** the server exits with status 0
- **AND** no file `<dir>/s.sock` exists

### Requirement: The client starts a server
If nothing listens on the socket of the server URL of `mu client`, the client SHALL start `mu server` for that socket and then attach to it. Nothing listens if no file is at the socket path, or if the connection is refused. The new server SHALL run in the background, in its own process group. The background server SHALL keep running after the client exits. Its stderr SHALL go to the file `server.log` in the socket directory.

#### Scenario: A client with no server starts one
- **GIVEN** the directory `<dir>/run` does not exist
- **WHEN** the user runs `mu client --server unix://<dir>/run/s.sock` in a terminal and then quits the client
- **THEN** an API call on `<dir>/run/s.sock` succeeds after the client exits
- **AND** the mode of `<dir>/run` is 0700
- **AND** the file `<dir>/run/server.log` exists

#### Scenario: Two clients start at the same time
- **GIVEN** no server serves `<dir>/s.sock`
- **WHEN** `mu client --server unix://<dir>/s.sock` and `mu client --server unix://<dir>/s.sock --surface chat` start at the same time
- **THEN** the screen of each client shows `no worlds` in the top row
- **AND** `<dir>/server.log` holds exactly one line that names `<dir>/s.sock` as the socket it serves

### Requirement: The client waits for a server at most connect_wait
An error of the first list of the worlds of `mu client`, other than nothing that listens on the socket, SHALL stop the client with exit status 1, and stderr SHALL name the socket and the error. The client SHALL wait for the answer to its first list at most the time of `connect_wait` of the URL, and SHALL wait for a server that it started at most the same time. A message about a server that did not answer SHALL name that time.

#### Scenario: No server answers in time
- **GIVEN** a test holds the lock `<dir>/s.sock.lock`, and nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu client --server unix://<dir>/s.sock` in a terminal
- **THEN** after at most 5 seconds stderr contains `<dir>/s.sock` and `server.log`
- **AND** the exit status is 1

#### Scenario: A server that closes the connection
- **GIVEN** a test listens on `<dir>/s.sock`, and closes each connection as soon as it accepts it
- **WHEN** the user runs `mu client --server unix://<dir>/s.sock` in a terminal
- **THEN** the exit status is 1, and stderr contains `<dir>/s.sock`
- **AND** no file `<dir>/server.log` exists

#### Scenario: A server that does not answer
- **GIVEN** a test listens on `<dir>/s.sock`, accepts each connection and never answers
- **WHEN** the user runs `mu client --server "unix://<dir>/s.sock?connect_wait=0.2"` in a terminal
- **THEN** the exit status is 1, and stderr contains `<dir>/s.sock` and `0.2`

### Requirement: A started server finds its own configuration
The client SHALL NOT pass `--config` to a server that it starts. The new server finds its directory from the environment that it inherits.

#### Scenario: The started server finds the default directory
- **GIVEN** `XDG_CONFIG_HOME` is `<dir>/xdg`, `<dir>/xdg/mu` does not exist, `MU_CONFIG` is not set, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu client --server unix://<dir>/run/s.sock` in a terminal and then quits the client
- **THEN** `<dir>/run/server.log` holds no line that contains `<dir>/xdg`

#### Scenario: The started server inherits MU_CONFIG
- **GIVEN** `MU_CONFIG` is `<dir>/conf`, `<dir>/conf` holds the world `alpha/aria`, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu client --server unix://<dir>/run/s.sock` in a terminal
- **THEN** the top row shows `alpha/aria`

#### Scenario: No notice about another directory
- **GIVEN** `MU_CONFIG` is `<dir>/a`, and a server started with `--config <dir>/b` serves `<dir>/s.sock` with the fake world `alpha/aria`
- **WHEN** the user runs `mu client --server unix://<dir>/s.sock` in a terminal
- **THEN** the top row shows `alpha/aria`
- **AND** the screen shows no notice that contains `<dir>/b`

### Requirement: The client needs a terminal
If stdin or stdout of `mu client` is not a terminal, the client SHALL start no server. It SHALL write an error to stderr that contains the text `terminal`, and exit with status 1.

#### Scenario: No terminal
- **GIVEN** `<dir>` is an empty directory, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu client --server unix://<dir>/s.sock` with stdin on a terminal and stdout as a pipe
- **THEN** stderr contains the text `terminal`
- **AND** stderr does not contain `not implemented`
- **AND** the exit status is 1
- **AND** the directory `<dir>` is still empty

#### Scenario: No terminal on stdin
- **GIVEN** `<dir>` is an empty directory
- **WHEN** the user runs `mu client --server unix://<dir>/s.sock` with stdout on a terminal and stdin as a pipe
- **THEN** stderr contains the text `terminal`
- **AND** the exit status is 1
- **AND** the directory `<dir>` is still empty

### Requirement: The server reports its configuration directory
`ListWorlds` SHALL return `config_dir`: the configuration directory that the server read its worlds from, as an absolute path with each symbolic link resolved. A server with no directory SHALL return no value.

#### Scenario: The server names its directory
- **GIVEN** `<dir>/link` is a symbolic link to `<dir>/a`, and `mu server --config <dir>/link --socket <dir>/s.sock` serves the worlds of `<dir>/a`
- **WHEN** a client calls `ListWorlds`
- **THEN** `config_dir` is the absolute path of `<dir>/a`

### Requirement: The server verbs find the server by its URL
`mu server start`, `stop`, `restart` and `status` SHALL take the server URL from `--server`, then `MU_SERVER`, then the default socket. A URL SHALL follow the rules of `client-bootstrap`. A joined server SHALL NOT change the default of these verbs. `MU_SOCKET` SHALL NOT change it. A flag of `mu server` before one of these verbs SHALL be a usage error with exit status 2. `mu server` with no verb SHALL serve in the foreground.

#### Scenario: The server flag names the server
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and stdout contains `<dir>/s.sock`

#### Scenario: The socket variable does not count
- **GIVEN** a server serves `<dir>/other.sock`, nothing serves the default socket, and `MU_SOCKET` is `<dir>/other.sock`
- **WHEN** the user runs `mu server status`
- **THEN** the exit status is 3

#### Scenario: No verb serves in the foreground
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with no verb
- **THEN** that process serves `<dir>/s.sock` and does not exit

#### Scenario: A flag before a verb
- **WHEN** the user runs `mu server --socket <dir>/s.sock stop`
- **THEN** the exit status is 2
- **AND** no file `<dir>/s.sock` exists

#### Scenario: A joined server does not count
- **GIVEN** the device joined the server `desk`, nothing serves the default socket, and neither `--server` nor `MU_SERVER` is given
- **WHEN** the user runs `mu server status`
- **THEN** the exit status is 3, and stdout names the default socket path

### Requirement: mu server status reports the server
WHEN a server answers, `mu server status` SHALL write its process id and socket path, its version line and the version line of `mu`, its configuration directory and the count of connected worlds, one line each with no control character, and exit 0. IF nothing listens on the socket, THEN it SHALL write that no server runs and exit 3. IF something listens and gives no good answer, THEN it SHALL write an error to stderr and exit 1.

#### Scenario: A running server
- **GIVEN** a server with the configuration directory `<dir>/conf` and two fake worlds serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout contains `running`, the process id of the server, `<dir>/s.sock`, the version line twice, `<dir>/conf` and `2 connected of 2`
- **AND** the exit status is 0

#### Scenario: No server
- **GIVEN** no file `<dir>/s.sock` exists
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout contains `not running` and `<dir>/s.sock`
- **AND** the exit status is 3

#### Scenario: A stale socket file
- **GIVEN** `<dir>/s.sock` is a socket file that no process serves
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** the exit status is 3

#### Scenario: A listener that does not answer
- **GIVEN** a test listens on `<dir>/s.sock`, accepts each connection and never answers
- **WHEN** the user runs `mu server status --server "unix://<dir>/s.sock?connect_wait=0.2"`
- **THEN** stderr contains `<dir>/s.sock`
- **AND** the exit status is 1

### Requirement: Status says if the server runs this build
`mu server status` SHALL write `same` when the binary file of the server at its start and the binary file of `mu` have the same size and modification time, `different` if not, and `unknown` if either file could not be read.

#### Scenario: The same binary
- **GIVEN** a server and `mu` run from the same file
- **WHEN** the user runs `mu server status`
- **THEN** stdout holds a line that contains `build` and `same`

#### Scenario: A file that cannot be read
- **WHEN** `status` renders with no size and time for a binary
- **THEN** the line `build` holds `unknown`

#### Scenario: A newer binary
- **GIVEN** a server runs from a copy of `mu`, and the user then runs a copy with a later modification time
- **WHEN** the newer copy runs `server status`
- **THEN** stdout holds a line that contains `build` and `different`

### Requirement: mu server start starts a background server
WHEN nothing listens on the socket, `mu server start` SHALL start `mu server` for it in the background, with its `--config` if given, wait until it answers, write its process id and exit 0. The new server SHALL write to `server.log` next to the socket. IF it does not answer in the `connect_wait` time, THEN `start` SHALL name the log on stderr and exit 1.

#### Scenario: Start with no server
- **GIVEN** nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/run/s.sock`
- **THEN** the exit status is 0, and stdout contains the process id of the new server
- **AND** an API call on `<dir>/run/s.sock` succeeds after `start` exits
- **AND** the file `<dir>/run/server.log` exists

#### Scenario: Start with a configuration directory
- **GIVEN** `<dir>/conf` holds the world `alpha/aria`, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/run/s.sock --config <dir>/conf`
- **THEN** an API call on `<dir>/run/s.sock` lists `alpha/aria`

#### Scenario: The new server cannot start
- **GIVEN** `<dir>/conf` holds a world file with a bad value
- **WHEN** the user runs `mu server start --server unix://<dir>/run/s.sock --config <dir>/conf`
- **THEN** stderr contains `<dir>/run/server.log`
- **AND** the exit status is 1

### Requirement: Start leaves a running server alone
IF a server already answers on the socket, THEN `mu server start` SHALL start nothing, write that a server is already running, with its process id, and exit 0. WHERE the command gave `--config`, the message SHALL also say that the flag was not applied.

#### Scenario: A server is already running
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/s.sock`
- **THEN** stdout contains `already running` and the process id of that server
- **AND** the exit status is 0

#### Scenario: A flag that is not applied
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/s.sock --config <dir>/other`
- **THEN** stdout contains `--config` and `not applied`

### Requirement: mu server stop stops the server
WHEN a server answers, `mu server stop` SHALL ask it to stop, wait until it released its socket, write the process id of the stopped server and exit 0. The server SHALL stop as it does on a signal. IF nothing listens on the socket, THEN `stop` SHALL write that no server runs and exit 0.

#### Scenario: Stop a running server
- **GIVEN** a server with no worlds serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** stdout contains the process id of the server, and the exit status is 0
- **AND** the server process exits with status 0
- **AND** no file `<dir>/s.sock` exists

#### Scenario: Stop with no server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and stdout contains `no server`

### Requirement: Stop and restart protect live worlds
IF a world is not disconnected and the command has no `--force`, THEN `mu server stop` and `mu server restart` SHALL change nothing, name each such world and `--force` on stderr, and exit 1. WHERE the command has `--force`, it SHALL go ahead. A server SHALL accept one stop or restart, and SHALL refuse a later one. A refused request SHALL NOT count.

#### Scenario: Stop with a connected world
- **GIVEN** a server with the connected fake world `alpha/aria` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** stderr contains `alpha/aria` and `--force`, and the exit status is 1
- **AND** `alpha/aria` stays connected

#### Scenario: Restart with a connected world
- **GIVEN** a server with the connected fake world `alpha/aria` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** stderr contains `alpha/aria` and `--force`, and the exit status is 1
- **AND** the server instance id does not change

#### Scenario: A world that waits to reconnect
- **GIVEN** a world of the server waits for its next attempt
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** stderr names that world, and the exit status is 1

#### Scenario: A second request during a restart check
- **GIVEN** the check of a restart still runs
- **WHEN** a client asks the server to stop
- **THEN** the server refuses the stop

#### Scenario: Stop with force
- **GIVEN** a server with the connected fake world `alpha/aria` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --force --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and no file `<dir>/s.sock` exists

### Requirement: mu server restart runs the server again
WHEN a restart is accepted, the server SHALL stop as on a signal and then run its command name again, with the same arguments, environment, working directory, process id and stderr. `mu server restart` SHALL wait until the new server answers, write its process id and exit 0. IF nothing listens on the socket, THEN it SHALL start nothing, write an error that names `mu server start`, and exit 1.

#### Scenario: A restart keeps the process and the flags
- **GIVEN** a foreground server with `--fake-world alpha/aria=env:PW` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server restart --force --server unix://<dir>/s.sock`
- **THEN** the exit status is 0
- **AND** the server instance id changes, and the process id does not
- **AND** the stderr of the first server gets a second serving line
- **AND** the new server lists `alpha/aria`

#### Scenario: A restart reads the configuration again
- **GIVEN** a server serves `<dir>` with no worlds, and the user then adds the world `alpha/aria` to `<dir>`
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** an API call lists `alpha/aria`

#### Scenario: Restart with no server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** stderr contains `mu server start`, and the exit status is 1
- **AND** no file `<dir>/s.sock` exists

#### Scenario: A started server follows its link
- **GIVEN** `mu server start` ran from the link `<dir>/mu`, and the user then points the link at a newer copy
- **WHEN** the user runs `mu server restart`
- **THEN** the new run is the newer copy, and `mu server status` from it shows `same`

#### Scenario: The command is gone after the check
- **GIVEN** a server accepted a restart, and the file at its command name is then removed
- **WHEN** the server tries to run it
- **THEN** the server writes the command name to its log and exits 1

### Requirement: A signal wins over a restart
IF SIGTERM or SIGINT arrives after a restart is accepted and before the server runs its command again, THEN the server SHALL exit 0 and not run again.

#### Scenario: A signal during a restart
- **GIVEN** a server accepted a restart and did not yet run its command again
- **WHEN** the server process gets SIGTERM
- **THEN** the server exits with status 0 and does not run again

### Requirement: A restart checks before it drops anything
BEFORE it stops anything, the server SHALL run its command name with its arguments in a check mode that reads the configuration and opens no socket and no world. The check SHALL fail if a configuration directory that the server read at its start is gone. IF the check fails or takes 4 seconds, THEN the server SHALL keep running unchanged, and `mu server restart` SHALL write the reason to stderr and exit 1.

#### Scenario: A bad world file refuses the restart
- **GIVEN** a server serves `<dir>`, and the user then writes a bad value to a world file of `<dir>`
- **WHEN** the user runs `mu server restart --force --server unix://<dir>/s.sock`
- **THEN** stderr names the file, and the exit status is 1
- **AND** the server instance id does not change

#### Scenario: A bad program at the command path refuses the restart
- **GIVEN** a server runs from the link `<dir>/mu`, and the user then points the link at a program that exits 1
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** the exit status is 1, and the server keeps serving

#### Scenario: A check that does not end
- **GIVEN** a server runs from the link `<dir>/mu`, and the user then points the link at a program that does not exit
- **WHEN** the user runs `mu server restart --server "unix://<dir>/s.sock?connect_wait=20"`
- **THEN** the exit status is 1, and the server keeps serving

#### Scenario: The configuration directory is gone
- **GIVEN** a server read the directory `<dir>/conf`, and the user then moved it away
- **WHEN** the user runs `mu server restart --force`
- **THEN** stderr says that the directory is gone, and the exit status is 1
- **AND** the server instance id does not change

#### Scenario: A restart after a refused one
- **GIVEN** a restart was refused for a bad world file, and the user then repaired the file
- **WHEN** the user runs `mu server restart`
- **THEN** the exit status is 0, and the server instance id changes

#### Scenario: A reason with control characters
- **GIVEN** a world file whose bad value holds ESC
- **WHEN** the user runs `mu server restart`
- **THEN** stderr holds no ESC byte

#### Scenario: The check opens nothing
- **GIVEN** a server serves `<dir>/s.sock` with a world that connects at the start
- **WHEN** the check mode runs with the same arguments
- **THEN** it exits 0, the game gets no new connection, and the first server keeps serving

### Requirement: A restart brings the worlds back
AFTER a restart, each world that was not disconnected SHALL connect again, and each world that was disconnected SHALL stay disconnected, whatever its `autoconnect` says. A world that the server already started to connect by itself SHALL count as not disconnected. A world that is new to the server SHALL follow its `autoconnect`. A world that the configuration no longer holds SHALL be ignored. IF the record of the worlds does not parse, THEN the server SHALL warn and follow `autoconnect`.

#### Scenario: A world connected by hand comes back
- **GIVEN** a world without `autoconnect` that the user connected
- **WHEN** the user restarts the server with `--force`
- **THEN** the world connects again

#### Scenario: A world that waits comes back
- **GIVEN** a world that waits for its next attempt
- **WHEN** the user restarts the server with `--force`
- **THEN** the new server tries to connect that world

#### Scenario: A world disconnected by hand stays down
- **GIVEN** a world with `autoconnect` that the user disconnected
- **WHEN** the user restarts the server
- **THEN** the world stays disconnected

#### Scenario: A new world follows autoconnect
- **GIVEN** the user adds a world with `autoconnect` to the directory of a running server
- **WHEN** the user restarts the server
- **THEN** the new world connects

#### Scenario: A bad record
- **WHEN** the server starts with `MU_RESTART_WORLDS` set to `alpha/aria=sideways`
- **THEN** stderr holds a warning that names `MU_RESTART_WORLDS`
- **AND** `alpha/aria` follows its `autoconnect`

#### Scenario: A removed world
- **GIVEN** a connected world whose file the user removes
- **WHEN** the user restarts the server with `--force`
- **THEN** the server starts and does not list that world

#### Scenario: A restart while the server reads the password of a world
- **GIVEN** a world with `autoconnect = true` and a password in a secret store, and a server that just started and still waits for the secret store to give the password, so the world is disconnected
- **WHEN** the user runs `mu server restart`
- **THEN** the new server connects the world

### Requirement: The server host uses the parts that its caller gives
The server host SHALL record each event in the journal that its caller gives. It SHALL run each server handler that its caller gives, in the order of the calls. It SHALL read the password of a configured world from the secret store that its caller gives. A configured world SHALL get the same setup at the start, at a reload and at an add through the API.

#### Scenario: The given journal holds the events
- **GIVEN** a host with a given journal and one configured world on a TCP port that the test listens on
- **WHEN** the host serves and the world connects
- **THEN** the given journal holds the event of the connect

#### Scenario: Each given handler runs
- **GIVEN** a host with two given handlers that count the events they get
- **WHEN** the host serves and a world connects
- **THEN** each handler counted the event of the connect

#### Scenario: The given secret store gives the password
- **GIVEN** a host with a given secret store that holds the password of a configured world with a login
- **WHEN** the world connects to a TCP port that the test listens on
- **THEN** the listener reads the login line with that password

#### Scenario: A reload and an add use the recipe of the start
- **GIVEN** a host that serves
- **WHEN** a reload adds a configured world, or the API adds one, on a TCP port that the test listens on
- **THEN** the world connects to that port

### Requirement: mu server status reports the journal
`mu server status` SHALL write one line that holds `journal` and the journal of the server. For a journal file, the line SHALL hold its absolute path. For a memory journal, it SHALL hold `memory`.

#### Scenario: A server with a journal file
- **GIVEN** a server with the journal file `<dir>/j.db` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout holds a line that contains `journal` and `<dir>/j.db`
- **AND** the exit status is 0

#### Scenario: A server with a memory journal
- **GIVEN** a server with `--journal-kind memory` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout holds a line that contains `journal` and `memory`

### Requirement: A server stops with the process of MU_STOP_WITH_PID
WHERE the environment of `mu server` sets `MU_STOP_WITH_PID` to the id of a process, the server SHALL stop as on SIGTERM when that process ends, and a pending restart SHALL NOT run. An empty value SHALL count as unset. A value that is not a positive whole number SHALL be a usage error with exit status 2. If no process has that id at the start, the server SHALL exit with status 1, and stderr SHALL name the variable. `mu server --help` SHALL NOT name the variable.

#### Scenario: The server stops when its owner ends
- **GIVEN** a process runs, and a server serves `<dir>/s.sock` with `MU_STOP_WITH_PID` set to the id of that process
- **WHEN** the process ends
- **THEN** the server exits with status 0
- **AND** no file `<dir>/s.sock` exists

#### Scenario: A background server stops with the owner of the verb that started it
- **GIVEN** a process runs, and `mu server start --server unix://<dir>/run/s.sock` with `MU_STOP_WITH_PID` set to the id of that process started a server
- **WHEN** the process ends
- **THEN** the process of that server ends
- **AND** no file `<dir>/run/s.sock` exists

#### Scenario: A restarted server still stops with its owner
- **GIVEN** a process runs, and a server serves `<dir>/s.sock` with `MU_STOP_WITH_PID` set to the id of that process
- **WHEN** `mu server restart` restarts the server, and then the process ends
- **THEN** the server exits with status 0

#### Scenario: A value that is not a process id
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with `MU_STOP_WITH_PID=abc`
- **THEN** the exit status is 2
- **AND** stderr names `MU_STOP_WITH_PID`

#### Scenario: An owner that is gone at the start
- **GIVEN** a process ended
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with `MU_STOP_WITH_PID` set to the id of that process
- **THEN** the exit status is 1
- **AND** stderr names `MU_STOP_WITH_PID`
- **AND** no file `<dir>/s.sock` exists

#### Scenario: An empty value is unset
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with `MU_STOP_WITH_PID` set to an empty value
- **THEN** the server serves `<dir>/s.sock`

#### Scenario: The help does not name the variable
- **WHEN** the user runs `mu server --help`
- **THEN** stdout does not contain `MU_STOP_WITH_PID`

### Requirement: The verbs of the host refuse a joined server
`mu server start`, `stop`, `restart` and `status`, `mu doctor`, `mu migrate` and `mu pair` SHALL act only on a server of this machine. IF `--server` or `MU_SERVER` names a joined server, THEN each of them SHALL change nothing, exit with status 1 and say that it works only on the host of the server.

#### Scenario: A stop of a joined server
- **GIVEN** the device joined the server `desk` with the scope `owner`
- **WHEN** the user runs `mu server stop --server mu://desk`
- **THEN** the exit status is 1, stderr says that the command works only on the host, and `desk` still runs

#### Scenario: A variable that names a joined server
- **GIVEN** `MU_SERVER` is `mu://desk`
- **WHEN** the user runs `mu pair`
- **THEN** the exit status is 1, and stderr contains `mu://desk`

### Requirement: mu server status reports iroh
`mu server status` SHALL print one line that starts with `iroh:`. Its value SHALL be `off` if `server.toml` turns iroh off or the journal is in memory, `idle` if no device is paired and no pairing is open, `failed` if iroh could not start or `<journal>.devices` cannot be used, and else `on` with the number of the paired devices and of the connected ones.

#### Scenario: One paired device
- **GIVEN** the device `laptop` is paired and not connected
- **WHEN** the user runs `mu server status` on the host
- **THEN** stdout holds the line `iroh:    on, 1 paired device, 0 connected`

#### Scenario: A journal in memory
- **GIVEN** a server that runs with `--journal-kind memory`
- **WHEN** the user runs `mu server status`
- **THEN** stdout holds the line `iroh:    off`
