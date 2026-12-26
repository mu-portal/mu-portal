## RENAMED Requirements

- FROM: `### Requirement: A world id names one character on one game`
- TO: `### Requirement: The name of a world names one character on one game`

## MODIFIED Requirements

### Requirement: The name of a world names one character on one game
Each world SHALL have a name of the form `<game>/<character>`. Each name SHALL have exactly one slash. Each part SHALL hold 1 to 64 characters, only the ASCII letters `a` to `z`, the digits and hyphens, and SHALL start with a letter. Each command to a world SHALL give its name, and each event SHALL carry one.

#### Scenario: A bad world id is refused
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world Alpha_1=env:PW`
- **THEN** stderr contains `Alpha_1`
- **AND** the exit status is 2

#### Scenario: Ids outside the rule
- **WHEN** the engine parses `-alpha/aria`, `alpha`, `alpha/b/c`, `alpha/`, `1alpha/aria`, `alpha/arïa`, `Alpha/aria` and `alpha/a_b`
- **THEN** each parse fails

#### Scenario: Ids inside the rule
- **WHEN** the engine parses `alpha/aria`, `alpha-2/bea` and `a/b-9`
- **THEN** each parse succeeds, and the display of each name is the text it came from

#### Scenario: A part of 65 characters
- **WHEN** the engine parses a name whose game part has 65 characters, and a name whose two parts have 64 characters each
- **THEN** the first parse fails, and the second succeeds

### Requirement: The fake world stands in for a game
The hidden flag `--fake-world <world>=env:<NAME>` of `mu server` SHALL add a fake world. The flag can repeat. The fake world SHALL take the password from the environment variable `<NAME>` and the login name from the character part of the name. A fake world SHALL send its login as soon as it connects. It SHALL have no keepalive, SHALL NOT reconnect, and SHALL have `line_break = "%r"` and the `names` of the type `tinymux`. `mu server --help` SHALL NOT list the flag.

#### Scenario: The flag is hidden
- **WHEN** the user runs `mu server --help`
- **THEN** stdout does not contain `fake-world`

#### Scenario: A missing password variable
- **GIVEN** the environment variable `ALPHA_PW` is not set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria=env:ALPHA_PW`
- **THEN** stderr contains `ALPHA_PW`
- **AND** the exit status is 1

#### Scenario: A fake world does not reconnect
- **GIVEN** a server with the fake world `alpha/aria`, connected
- **WHEN** a client sends `@drop` to `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no new connection

#### Scenario: The fake world gets a joined line
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `one` followed by LF and `two` to `alpha/aria`
- **THEN** the stream holds a game event with the text `You say, "one%rtwo"`

### Requirement: ListWorlds gives the state of each world
The API call `ListWorlds` SHALL return each world with its name and its state, one of `connecting`, `connected`, `reconnecting` and `disconnected`. A world in the state `reconnecting` SHALL also carry the time of its next attempt. A world with a `line_break` SHALL also carry that text, and a world with none SHALL carry no such field. Each world SHALL also carry its `names.commands`. **BREAKING**: the state `reconnecting` is new, so a client that refuses an unknown state fails on it.

#### Scenario: A world that waits to reconnect
- **GIVEN** a configured world `alpha/aria` in the state `reconnecting`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` in the state `reconnecting`, with a time of the next attempt that is after the call

#### Scenario: The line break of a world
- **GIVEN** a server with the fake world `alpha/aria`, and a configured world `beta/bryn` with no `line_break`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the line break `%r`
- **AND** the reply holds `beta/bryn` with no line break

#### Scenario: The name commands of a world
- **GIVEN** a server with the fake world `alpha/aria`, and a configured world `beta/bryn` whose user type sets no `names`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the name commands `p`, `page`, `w` and `whisper`
- **AND** the reply holds `beta/bryn` with no name command

### Requirement: A reload leaves a fake world alone
A reload SHALL NOT change or remove a fake world. IF a new configured world has the name of a fake world, THEN the server SHALL ignore that world, and the command SHALL print a line to stderr that names the world and exit with status 1.

#### Scenario: A configured world with a fake id
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW`
- **WHEN** the user adds the files of a world `alpha/aria` and runs `mu config reload`
- **THEN** stderr holds a line that contains `alpha/aria`, and the exit status is 1
- **AND** `ListWorlds` holds one `alpha/aria`
- **AND** a second `mu config reload` exits with status 1 and names `alpha/aria` again
