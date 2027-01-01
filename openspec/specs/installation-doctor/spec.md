# installation-doctor Specification

## Purpose

Defines `mu doctor`, the verb that finds what is wrong with an installation of mu, and its fix mode, which fixes what it can.

## Requirements

### Requirement: mu doctor prints one line for each check
`mu doctor` SHALL run the checks `journal`, `pictures`, `configuration`, `socket` and `server`, in this order. For each finding, it SHALL print one line to stdout that starts with the name of the check, then `ok`, `note` or `problem`, then the text of the finding. Each `problem` line SHALL name the command that fixes it, or say that no command fixes it.

#### Scenario: An installation with no fault
- **GIVEN** `<dir>` holds the configuration directory `<dir>/conf` with the world `alpha/aria`, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --config <dir>/conf --journal-file <dir>/j.db`
- **THEN** stdout holds a line that starts with `journal`, one with `pictures`, one with `configuration`, one with `socket` and one with `server`, in this order
- **AND** no line of stdout holds `problem`

### Requirement: The exit status of mu doctor
The exit status of `mu doctor` SHALL be 0 for a run with no `problem` line, 1 for a run with a `problem` line, and 2 for a usage error.

#### Scenario: No problem
- **GIVEN** an installation with no fault, as in the scenario "An installation with no fault"
- **WHEN** the user runs `mu doctor` on it
- **THEN** the exit status is 0

#### Scenario: One problem
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 1

#### Scenario: An unknown flag
- **WHEN** the user runs `mu doctor --no-such-flag`
- **THEN** the exit status is 2

### Requirement: mu doctor changes nothing
WHERE the user gives no `--fix`, `mu doctor` SHALL write no file, make no directory and change no mode.

#### Scenario: An old journal stays as it is
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** `<dir>/j.db` holds the same bytes as before the run
- **AND** no file `<dir>/j.db.format-1` exists

#### Scenario: An open socket directory stays as it is
- **GIVEN** the directory `<dir>/run` has the mode 0755, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/run/s.sock`
- **THEN** the mode of `<dir>/run` is 0755

### Requirement: mu doctor starts no server
`mu doctor` SHALL NOT start a server. IF no server answers on the socket, THEN the line of the check `server` SHALL be a `note` that says that no server runs.

#### Scenario: No server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock`
- **THEN** the line of `server` holds `note` and `<dir>/s.sock`
- **AND** no file `<dir>/s.sock` exists after the run

### Requirement: The check of the journal reports its migration state
The check `journal` SHALL report the format of the journal file. A current file or a missing one SHALL be `ok`, and a memory journal SHALL be `ok`. A file of an older format SHALL be a `problem` that names `mu migrate --apply`. A file of a later format, or a file that is not a journal, SHALL be a `problem` that names the file and says that no command fixes it.

#### Scenario: A journal of an older format
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the line of `journal` holds `problem`, `<dir>/j.db`, `format 2` and `mu migrate --apply`

#### Scenario: A journal of a later format
- **GIVEN** `<dir>/j.db` is a journal file of the format 5, and a test set its format to 6
- **WHEN** the user runs `mu doctor --journal-file <dir>/j.db` with no server
- **THEN** the line of `journal` holds `problem`, `<dir>/j.db` and `format 6`

#### Scenario: A file that is not a journal
- **GIVEN** `<dir>/j.db` holds the text `keep`
- **WHEN** the user runs `mu doctor --journal-file <dir>/j.db` with no server
- **THEN** the line of `journal` holds `problem` and `<dir>/j.db`

#### Scenario: A current journal
- **GIVEN** `<dir>/j.db` is a journal file of the format 5
- **WHEN** the user runs `mu doctor --journal-file <dir>/j.db` with no server
- **THEN** the line of `journal` holds `ok` and `format 5`

#### Scenario: A server with a memory journal
- **GIVEN** a server with the journal kind `memory` serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock`
- **THEN** the line of `journal` holds `ok` and `memory`

#### Scenario: A memory journal with no server
- **WHEN** the user runs `mu doctor --journal-kind memory` with no server
- **THEN** the line of `journal` holds `ok` and `memory`

### Requirement: The check of the pictures file reports and asks nothing
The check `pictures` SHALL report the state of the file of the pictures as a `note` or `ok`, and never as a `problem`, because the server replaces a damaged file or a file of a later format.

#### Scenario: A pictures file that is not a database
- **GIVEN** `XDG_CACHE_HOME` is `<dir>/cache`, and `<dir>/cache/mu/images.db` holds the text `keep`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock` with no server
- **THEN** the line of `pictures` holds `note` and `<dir>/cache/mu/images.db`
- **AND** no line of `pictures` holds `problem`

### Requirement: The check of the configuration reports each bad file and each old form
The check `configuration` SHALL load the configuration directory as the server does, with no write. It SHALL print one `problem` line for each bad file, with the path of the file and the reason that the server gives. A bad file SHALL NOT hide another: each world file, each client layer and `server.toml` SHALL get a line of its own. A file in an old form SHALL be a `problem` that names the step and `mu migrate --apply`. A missing directory SHALL be `ok`.

#### Scenario: A bad world file
- **GIVEN** `<dir>/conf/characters/alpha/aria.toml` holds `port = 0`, and `<dir>/conf/games/alpha.toml` is a good game
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** a line holds `configuration`, `problem`, `characters/alpha/aria.toml` and `port`

#### Scenario: Each bad file at once
- **GIVEN** the games `alpha` and `beta` are good, `<dir>/conf/characters/alpha/aria.toml` and `<dir>/conf/characters/beta/bob.toml` each hold `port = 0`, `<dir>/conf/clients/devices/<id of laptop>.toml` holds `echo = "loud"`, and `<dir>/conf/server.toml` holds `colour = 1`
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** four lines hold `configuration` and `problem`, one for each of the four files

#### Scenario: A bad client layer
- **GIVEN** `<dir>/conf/clients/devices/<id of laptop>.toml` holds `echo = "loud"`
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** a line holds `configuration`, `problem` and `clients/devices/<id of laptop>.toml`

#### Scenario: A file in an old form
- **GIVEN** the list of steps holds the step `echo-mode`, which writes `echo` in place of `echo_mode` in a client layer
- **AND** `<dir>/conf/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** the check of the configuration runs on `<dir>/conf`
- **THEN** its line holds `problem`, `clients/global.toml`, `echo-mode` and `mu migrate --apply`

### Requirement: The check of the socket directory
The check `socket` SHALL report the directory of the socket. A missing directory, or one that the user owns with no access for the group and for others, SHALL be `ok`. A directory that another user owns, or that gives access to the group or to others, SHALL be a `problem` that names the directory and its mode.

#### Scenario: An open socket directory
- **GIVEN** the directory `<dir>/run` has the mode 0755, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/run/s.sock`
- **THEN** the line of `socket` holds `problem`, `<dir>/run` and `0755`
- **AND** the exit status is 1

#### Scenario: A private socket directory
- **GIVEN** the directory `<dir>/run` has the mode 0700
- **WHEN** the user runs `mu doctor --server unix://<dir>/run/s.sock`
- **THEN** the line of `socket` holds `ok`

### Requirement: The check of the server
WHEN a server answers, the check `server` SHALL be `ok` if the server runs the same build as `mu`, and a `problem` that names `mu server restart` if it runs another build. IF something listens on the socket and gives no good answer, THEN the check SHALL be a `problem` that names the socket.

#### Scenario: A server of the same build
- **GIVEN** a server of the same binary as `mu` serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock`
- **THEN** the line of `server` holds `ok`

#### Scenario: A server of another build
- **GIVEN** a server runs from a copy of `mu` and serves `<dir>/s.sock`, and the user then runs a copy with a later modification time
- **WHEN** the newer copy runs `doctor --server unix://<dir>/s.sock`
- **THEN** the line of `server` holds `problem` and `mu server restart`

#### Scenario: A listener that does not answer
- **GIVEN** a test listens on `<dir>/s.sock`, accepts each connection and never answers
- **WHEN** the user runs `mu doctor --server "unix://<dir>/s.sock?connect_wait=0.2"`
- **THEN** the line of `server` holds `problem` and `<dir>/s.sock`

### Requirement: mu doctor checks the files of a running server
WHEN a server answers, `mu doctor` SHALL check the directory and the journal of that server, and SHALL ignore the variables of the paths. WHERE no server answers, it SHALL choose the paths as `mu server` does. IF a flag on the command line names another path than the server uses, after each link is resolved, THEN `mu doctor` SHALL exit with status 2 and name both.

#### Scenario: The directory of the server
- **GIVEN** a server serves `<dir>/s.sock` with the configuration directory `<dir>/conf`, where `characters/alpha/aria.toml` holds `port = 0` after the start
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock` with `MU_CONFIG` set to the empty directory `<dir>/other`
- **THEN** a line holds `configuration`, `problem` and `characters/alpha/aria.toml`

#### Scenario: A flag that names another directory
- **GIVEN** a server serves `<dir>/s.sock` with the configuration directory `<dir>/conf`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --config <dir>/other`
- **THEN** the exit status is 2, and stderr holds `<dir>/conf` and `<dir>/other`

#### Scenario: A flag that names the same directory
- **GIVEN** a server serves `<dir>/s.sock` with the configuration directory `<dir>/conf`, and `<dir>/link` is a symbolic link to `<dir>/conf`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --config <dir>/link`
- **THEN** the exit status is not 2, and the line of `configuration` holds `ok`

### Requirement: mu doctor --fix runs each fix that it can
WHERE the user gives `--fix`, `mu doctor` SHALL run the pending migrations as `mu migrate --apply` does, and SHALL set the mode 0700 on a socket directory that the user owns. It SHALL then run each check again and print the lines of the second run. IF a line of the second run is a `problem`, THEN the exit status SHALL be 1.

#### Scenario: A fix of an old journal
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --fix --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` has the format 5, and `<dir>/j.db.format-1` exists

#### Scenario: A fix of an open socket directory
- **GIVEN** the directory `<dir>/run` has the mode 0755, the user owns it, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu doctor --fix --server unix://<dir>/run/s.sock`
- **THEN** the mode of `<dir>/run` is 0700, and the line of `socket` holds `ok`

#### Scenario: A problem that no fix solves
- **GIVEN** `<dir>/j.db` holds the text `keep`
- **WHEN** the user runs `mu doctor --fix --journal-file <dir>/j.db` with no server
- **THEN** the exit status is 1, and `<dir>/j.db` holds the text `keep`
