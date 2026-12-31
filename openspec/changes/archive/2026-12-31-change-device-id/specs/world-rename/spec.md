## MODIFIED Requirements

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
