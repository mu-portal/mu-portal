# Spec Delta

## ADDED Requirements

### Requirement: The key id of mu.world holds the id of the world
WHILE the server runs a script, the key `id` of `mu.world` SHALL hold the id of the world of the script, as text of 26 upper-case characters. WHEN a restore gives the world another id, the script SHALL read the new id from its next line on. A script that froze `mu.world` SHALL read the new id too, and the table SHALL stay frozen. WHERE a verb runs the script with no server, `id` SHALL hold `00000000000000000000000000`.

#### Scenario: The id of the world in a script of the server
- **GIVEN** a connected world `alpha/aria` with a handler that sends the value of `mu.world.id` for the game line `go`
- **WHEN** the game sends the line `go`
- **THEN** the game gets one line, which is the field `id` of `alpha/aria` in `ListWorlds`

#### Scenario: The id of the world after a restore
- **GIVEN** a server that waits for a restore, with the world `alpha/aria` and a handler that sends the value of `mu.world.id` for the game line `go`
- **WHEN** the user restores a backup that holds `alpha/aria` with the `world_key` `<key>`, the world connects, and the game sends the line `go`
- **THEN** the game gets the line `<key>`

#### Scenario: A frozen table follows the cell
- **GIVEN** a script that calls `table.freeze(mu.world)`, with a handler that gives the value of `mu.world.id` and whether `mu.world` is frozen for each typed line
- **WHEN** the world gets another id, and the user types a line
- **THEN** the handler gives the new id, and the table is frozen

#### Scenario: A verb with no server
- **GIVEN** a script returns `mu.world.id`, and no server runs
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `00000000000000000000000000`, and the exit status is 0

## MODIFIED Requirements

### Requirement: A script knows its world and the origin of a line
A script SHALL read the table `mu.world`. It SHALL hold exactly these keys: `name`, `id`, `game`, `character`, `types` and `login`. `name` SHALL hold the name of the world. `id` SHALL hold the id of the world. `types` SHALL list the type chain, from the type of the game to the last type. `login` SHALL be the login name, or `nil` for a world with none. The input function SHALL get the line and its origin: `player`, `script` or `system`. No value of a secret SHALL reach a script.

#### Scenario: The fields of the world
- **GIVEN** the game `alpha` extends `pennmush`, and the character `aria` has the login name `Aria`
- **AND** a script returns the fields `name`, `game`, `character`, `types` and `login` of `mu.world` with `|` between them
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `alpha/aria|alpha|aria|pennmush,tinymux|Aria`

#### Scenario: The old key of the name of the world
- **GIVEN** a script returns `mu.world.id`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `00000000000000000000000000`

#### Scenario: A world with no login
- **GIVEN** the character `aria` has no login, and a script returns `tostring(mu.world.login)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `nil`

#### Scenario: The keys of the world table
- **GIVEN** the character `aria` has `login.secret = "env:MU_TEST_SECRET"`, the variable holds `hunter2`, and a script returns the sorted keys of `mu.world`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `character,game,id,login,name,types`

#### Scenario: The origin of a line from a client
- **GIVEN** a script that returns its second argument
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `player`

#### Scenario: The origin of a line from a handler
- **GIVEN** a connected world with a handler that sends `x` for the game line `go`, and a script that returns its second argument
- **WHEN** the game sends the line `go`
- **THEN** the game gets the line `script`
