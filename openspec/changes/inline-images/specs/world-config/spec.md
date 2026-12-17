# Spec Delta

## ADDED Requirements

### Requirement: The images of a world are off by default
The table `images` of a layer SHALL have the one field `mode`, with the value `"off"` or `"fetch"`. A world that no layer gives the field SHALL have `images.mode = "off"`, and `mu world show` SHALL name the source `default` for it. No built-in type SHALL set the field.

#### Scenario: The default
- **GIVEN** a world `alpha/aria` whose layers do not set `images.mode`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `mode = "off"` under `images`, with the source `default`

#### Scenario: The global layer
- **GIVEN** `global.toml` sets `images.mode = "fetch"`, and the character file of `beta/bryn` sets `images.mode = "off"`
- **WHEN** the user runs `mu world show` for `alpha/aria` and for `beta/bryn`
- **THEN** stdout shows `mode = "fetch"` with the source `global.toml` for the first, and `mode = "off"` with its character file for the second

#### Scenario: A bad value
- **GIVEN** a game file with `images.mode = "on"`
- **WHEN** the user runs `mu world show` for a world of that game
- **THEN** stderr names the file and `images.mode`, and the exit status is 1

### Requirement: A shared plugin layer cannot turn on the images
IF a layer from a shared plugin source sets `images.mode`, THEN the resolution SHALL fail with an error that names the source and the field.

#### Scenario: A plugin sets the mode
- **GIVEN** a layer from a shared plugin source named `colors` that sets `images.mode = "fetch"`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and `images.mode`

### Requirement: A reload applies the images to an open session
WHEN a reload changes `images.mode` of a connected world, the server SHALL use the new value for each event that it sends after the reload and for each later call of `GetImage`, with no new connect.

#### Scenario: The images turn on
- **GIVEN** `alpha/aria` is connected with `images.mode = "off"`
- **WHEN** the user sets `images.mode = "fetch"`, runs `mu config reload`, and the game sends `https://example.com/a.png`
- **THEN** the event of that line names the picture, and the game saw no new connection
