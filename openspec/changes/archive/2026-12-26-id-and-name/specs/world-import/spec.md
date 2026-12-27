## RENAMED Requirements

- FROM: `### Requirement: A filter chooses the worlds by their id`
- TO: `### Requirement: A filter chooses the worlds by their name`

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
- **THEN** the first game name is its first 64 letters, and the second is `game`

#### Scenario: A server with no character
- **WHEN** a server has no character
- **THEN** the import adds no world for it, and stderr names it

#### Scenario: A host that the import cannot use
- **WHEN** a server has a `Host` with no port, or with a scheme such as `yarn://`
- **THEN** the import adds no world for it, stderr names it, and the other servers are imported

#### Scenario: Equal names of one server
- **WHEN** the server `Alpha MUSH` has the characters `Aria` and `aria`, in that order
- **THEN** the worlds are `alpha-mush/aria` and `alpha-mush/aria-2`

### Requirement: The import changes no world that exists
IF a world of an imported name exists, THEN the import SHALL leave it as it is and report it.

#### Scenario: A second import
- **WHEN** the user runs the import two times
- **THEN** the second run prints `alpha-mush/aria: exists, not changed`, writes no file, stores no password and exits with status 0

#### Scenario: A game that exists with its own settings
- **GIVEN** `games/alpha-mush.toml` with the same host and port, `extends = "pennmush"` and no `charset`
- **WHEN** the user runs the import
- **THEN** the import adds `alpha-mush/aria`, asks no pin question and leaves the game file as it is

#### Scenario: A game that exists with another address
- **GIVEN** `games/alpha-mush.toml` with another `host`
- **WHEN** the user runs the import
- **THEN** stderr names `games/alpha-mush.toml` and `host`, the world is not added and the exit status is 1

### Requirement: A filter chooses the worlds by their name
WHERE the user gives `--include <REGEX>` or `--exclude <REGEX>`, the import SHALL take only each world whose name matches an include pattern, or each world when no include pattern is given, and whose name matches no exclude pattern. A pattern SHALL match anywhere in the name, with no regard to case. The filter SHALL change no name.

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
- **WHEN** the name of a server is 60 `a` letters, and the user gives `--exclude '^(a|aa)+\1b'`, whose match on that name passes the backtrack limit
- **THEN** the import leaves out the world of that server, and stderr says that the match failed and does not say that the pattern matches no world

#### Scenario: A failed include
- **WHEN** an include pattern fails on a world, and another include pattern matches it
- **THEN** the import takes the world
