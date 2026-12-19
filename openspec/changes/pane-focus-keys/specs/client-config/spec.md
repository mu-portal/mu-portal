# Spec Delta

## MODIFIED Requirements

### Requirement: The keys table binds a key to an entry
`[keys]` SHALL map a key to the name of an entry that runs in the panes, or to `"none"`. A key SHALL be modifiers from `ctrl`, `alt`, `shift` and `super`, then one key, joined with `+`. That key SHALL be `plus`, `period`, a special key name, or one character other than an uppercase letter, a control character or `+`. `.` and `period` SHALL be one key. A binding SHALL replace the default of its key. A key bound to `"none"` SHALL do nothing. Keys that no layer names SHALL keep their defaults.

#### Scenario: A new binding
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The default keys stay
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A removed binding
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A binding replaces a default
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "focus-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: A layer brings back the old focus keys
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+n" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: None on a key with a modifier
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+enter" = "none"`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hi` and presses Alt+Enter
- **THEN** the server records no player event
- **AND** the editor holds `hi`
