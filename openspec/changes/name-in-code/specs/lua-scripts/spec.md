## MODIFIED Requirements

### Requirement: A script knows its world and the origin of a line
A script SHALL read the table `mu.world`. It SHALL hold exactly these keys: `name`, `id`, `game`, `character`, `types` and `login`. `name` SHALL hold the name of the world. `id` SHALL hold the same text as `name`. `types` SHALL list the type chain, from the type of the game to the last type. `login` SHALL be the login name, or `nil` for a world with none. The input function SHALL get the line and its origin: `player`, `script` or `system`. No value of a secret SHALL reach a script.

#### Scenario: The fields of the world
- **GIVEN** the game `alpha` extends `pennmush`, and the character `aria` has the login name `Aria`
- **AND** a script returns the fields `name`, `game`, `character`, `types` and `login` of `mu.world` with `|` between them
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `alpha/aria|alpha|aria|pennmush,tinymux|Aria`

#### Scenario: The old key of the name of the world
- **GIVEN** a script returns `mu.world.id`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `alpha/aria`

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
