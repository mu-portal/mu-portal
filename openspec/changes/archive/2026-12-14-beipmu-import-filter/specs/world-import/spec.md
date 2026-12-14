## ADDED Requirements

### Requirement: A filter chooses the worlds by their id
WHERE the user gives `--include <REGEX>` or `--exclude <REGEX>`, the import SHALL take only each world whose id matches an include pattern, or each world when no include pattern is given, and whose id matches no exclude pattern. A pattern SHALL match anywhere in the id, with no regard to case. The filter SHALL change no id.

#### Scenario: Exclude
- **WHEN** the file holds the characters `Aria` and `Unnamed` of `Alpha MUSH`, and the user runs the import with `--exclude unnamed`
- **THEN** the import adds `alpha-mush/aria` and not `alpha-mush/unnamed`, and stderr says that it left out 1 world

#### Scenario: Include and exclude
- **WHEN** the file holds the servers `Alpha MUSH` and `Beta MUSH`, each with `Aria` and `Bryn`, and the user gives `--include ^alpha --include /bryn$ --exclude ^beta`
- **THEN** the import adds `alpha-mush/aria` and `alpha-mush/bryn` only

#### Scenario: The case of a pattern
- **WHEN** the user gives `--exclude '/UNNAMED$'`
- **THEN** the import does not add `alpha-mush/unnamed`

#### Scenario: The ids stay
- **WHEN** the servers `Alpha MUSH` and `alpha-mush` each have `Aria`, and the user gives `--exclude '^alpha-mush/'`
- **THEN** the import adds `alpha-mush-2/aria`

#### Scenario: A world that is left out
- **WHEN** the user excludes a world that logs in by hand, and a world that exists
- **THEN** neither stdout nor stderr names either world, and no certificate check reaches their game

#### Scenario: A bad pattern
- **WHEN** the user gives `--exclude '('` or `--include '('`, with a file that does not exist
- **THEN** the command fails, stderr names the flag of the bad pattern, and stderr does not name the file

#### Scenario: A pattern that matches no world
- **WHEN** the user gives `--exclude nobody`
- **THEN** stderr says that `nobody` matches no world, and the import adds each world

#### Scenario: Every world left out
- **WHEN** the user gives `--exclude .`
- **THEN** stderr says that it left out each world, the import reaches no server, and the command succeeds

#### Scenario: A dry run
- **WHEN** the user runs the import with `--dry-run --exclude unnamed`
- **THEN** stdout has no line of `alpha-mush/unnamed`, and stderr says that it left out 1 world

### Requirement: A match that fails takes no world
WHEN the match of a filter pattern fails at run time, the import SHALL count it as no match for an include pattern and as a match for an exclude pattern, and stderr SHALL say that the match failed.

#### Scenario: A match that fails
- **WHEN** the name of a server is 60 `a` letters, and the user gives `--exclude '^(a|aa)+\1b'`, whose match on that id passes the backtrack limit
- **THEN** the import leaves out the world of that server, and stderr says that the match failed and does not say that the pattern matches no world

#### Scenario: A failed include
- **WHEN** an include pattern fails on a world, and another include pattern matches it
- **THEN** the import takes the world

## MODIFIED Requirements

### Requirement: The import makes one world for each character
WHEN the user imports a BeipMU file, the import SHALL add one world for each character of each server, with the host and the port of the server.

#### Scenario: The base file
- **WHEN** the user runs the import
- **THEN** stdout has the line `alpha-mush/aria: added`
- **AND** `mu world show alpha-mush/aria` shows `host = "mux.example.org"`, `port = 4201` and `extends` of the type `tinymux`
- **AND** the exit status is 0

#### Scenario: Two characters of one server
- **WHEN** the server also has the character `Bryn`
- **THEN** the import adds `alpha-mush/aria` and `alpha-mush/bryn`, and one game file

#### Scenario: Another type
- **WHEN** the user runs the import with `--type pennmush`
- **THEN** `games/alpha-mush.toml` sets `extends = "pennmush"`

#### Scenario: Names that are no ids
- **WHEN** the file holds the servers `Alpha MUSH` and `alpha-mush`, and a server `4 Winds`
- **THEN** the games are `alpha-mush`, `alpha-mush-2` and `g-4-winds`

#### Scenario: A long name and a name with no letter
- **WHEN** a server name has 80 letters, and a server is named `!!!`
- **THEN** the first game id is its first 64 letters, and the second is `game`

#### Scenario: A server with no character
- **WHEN** a server has no character
- **THEN** the import adds no world for it, and stderr names it

#### Scenario: A host that the import cannot use
- **WHEN** a server has a `Host` with no port, or with a scheme such as `yarn://`
- **THEN** the import adds no world for it, stderr names it, and the other servers are imported

#### Scenario: Equal names of one server
- **WHEN** the server `Alpha MUSH` has the characters `Aria` and `aria`, in that order
- **THEN** the worlds are `alpha-mush/aria` and `alpha-mush/aria-2`

### Requirement: The login comes from the connect string
WHEN a connect string holds a login with a password, the import SHALL write its login name and its login template, with `{login}` and `{password}` in place of the name and the password. WHEN no line gives a login, stderr SHALL name the world and the reason, and SHALL hold no text of the connect string.

#### Scenario: A template with placeholders
- **WHEN** the user imports the base file
- **THEN** `mu world show alpha-mush/aria` shows `name = "Aria"` and `template = "connect {login} {password}"`
- **AND** a connect of the world sends the game `connect Aria made-up-pw`

#### Scenario: A password in the connect string
- **WHEN** the character has `Connect="connect Aria literal-pw"` and no `Password`
- **THEN** the template is `connect {login} {password}`, the name is `Aria` and the store holds `literal-pw`

#### Scenario: A name with a space
- **WHEN** the character has `Connect="co \"Moth Person\" literal-pw"`
- **THEN** the name is `Moth Person` and the template is `co "{login}" {password}`

#### Scenario: A delayed login
- **WHEN** the character has `Connect="/delay 3s \"connect %NAME% %PASSWORD%\""`
- **THEN** the template is `connect {login} {password}`, and stderr says that the delay is not imported

#### Scenario: More lines than the login
- **WHEN** the connect string is the login, then a line break, then `+who`
- **THEN** the world gets the login, and stderr says that 1 line is not imported, without the text of the line

#### Scenario: A login with no password
- **WHEN** the character has `Connect="connect guest"` and no `Password`
- **THEN** the world has no login, and stderr says that the world logs in by hand

#### Scenario: A guest login
- **WHEN** the character `Guest` has `Connect="connect guest guest"`
- **THEN** the name is `guest`, the store holds the password and the template is `connect {login} {password}`

#### Scenario: A password that the line holds twice
- **WHEN** the connect string holds `%PASSWORD%` and also the password text as a word
- **THEN** the world has no login, and stderr names the world and not the word

#### Scenario: A connect string that the import does not know
- **WHEN** the character has `Connect="hello there my secret words"`
- **THEN** the world has no login, and stderr names the world, says that no line has a form that mu can take, and holds no part of the connect string

#### Scenario: A placeholder with no password
- **WHEN** the connect string holds `%PASSWORD%` and the character has no `Password`
- **THEN** the world has no login, and stderr names the world and says that the character has no stored password

#### Scenario: No connect string
- **WHEN** the character has no `Connect`
- **THEN** the world has no login, and stderr names the world and says that the connect string is empty

#### Scenario: A connect string that the import cannot read
- **WHEN** the character has a `Connect` value that opens a quote and does not close it
- **THEN** the world has no login, and stderr names the world, says that the import cannot read the connect string, and holds no part of it

### Requirement: The import takes the connection settings
The import SHALL write TLS, the character set, the anti-idle line and the connect at start as BeipMU has them. WHEN the import cannot take an anti-idle line, stderr SHALL name the world and the reason, and SHALL hold no text of the line.

#### Scenario: TLS
- **WHEN** the server has `TLS=true`
- **THEN** the game file sets `tls.enabled = true`

#### Scenario: The character set
- **WHEN** one server has `Encoding=UTF8` and another has no `Encoding`
- **THEN** their game files set `charset = "utf-8"` and `charset = "iso-8859-1"`

#### Scenario: A character set that mu cannot use
- **WHEN** a server has `Encoding=CP437`
- **THEN** its game file sets `charset = "iso-8859-1"`, and stderr names the server and `CP437`

#### Scenario: The anti-idle line
- **WHEN** the character has `IdleEnabled=true`, `IdleTimeout=15` and `IdleString="@@"`
- **THEN** the world has `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 900`

#### Scenario: An anti-idle line that mu cannot use
- **WHEN** `IdleEnabled=true` and `IdleString` is empty, has a line break, or holds the password
- **THEN** the world has no anti-idle setting, and stderr names the world and says that the line is empty, has a line break, or holds the password

#### Scenario: The limits of the anti-idle time
- **WHEN** `IdleTimeout` is `0`, `1440` or `1441`
- **THEN** `anti_idle.seconds` is 60, then 86400, and for `1441` the world has no anti-idle setting and stderr names the world and says that its time is no number or over 1440 minutes

#### Scenario: Connect at start
- **WHEN** the character has `ConnectAtStartup=true`
- **THEN** the world has `autoconnect = true`

### Requirement: A dry run writes nothing
WHERE the user gives `--dry-run`, the import SHALL print each world that it can add, with its address, its character set and whether it has a login, and SHALL reach no server, ask nothing and write nothing.

#### Scenario: The plan of the base file
- **WHEN** the user runs the import with `--dry-run` and no server runs
- **THEN** stdout has the line `alpha-mush/aria: mux.example.org:4201, iso-8859-1, login`
- **AND** no server starts, no file is written and the output does not hold `made-up-pw`
