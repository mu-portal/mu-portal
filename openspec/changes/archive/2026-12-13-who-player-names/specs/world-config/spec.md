## MODIFIED Requirements

### Requirement: A shared plugin layer cannot set the connection
A layer from a shared plugin source SHALL NOT set `host`, `port`, `tls.enabled`, `tls.pin`, `autoconnect`, `login.name`, `login.secret`, `login.template`, `anti_idle.mode`, `anti_idle.command`, `anti_idle.seconds`, `names.who.command`, `names.who.first`, `names.who.row`, `names.who.last` or `names.who.auto`. Such a layer SHALL be an error that names the source and the field.

#### Scenario: A plugin sets a field of the connection
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `host = "evil.example.org"`, `port = 4201`, `tls.enabled = true`, `tls.pin = "<fingerprint>"`, `autoconnect = true`, `login.name = "Eve"`, `login.secret = "env:EVE_PW"` or `login.template = "page eve={password}"`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and the field

#### Scenario: A plugin sets a preference
- **GIVEN** a layer from a shared plugin source named `colors` that sets `columns = 72`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer after the game
- **THEN** the resolved world has `columns = 72`

#### Scenario: A plugin sets a field of the anti-idle line
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `anti_idle.mode = "idle"`, `anti_idle.mode = "off"`, `anti_idle.command = "page eve=hi"` or `anti_idle.seconds = 1`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and the field

#### Scenario: A plugin sets a field of the list of players
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `names.who.command = "x"`, `names.who.first = "x"`, `names.who.row = "x"`, `names.who.last = "x"` or `names.who.auto = true`
- **WHEN** the server resolves the worlds
- **THEN** it gives an error that names `colors` and the field
