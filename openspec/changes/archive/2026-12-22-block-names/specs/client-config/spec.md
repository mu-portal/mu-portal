# Spec Delta

## MODIFIED Requirements

### Requirement: An arrange keymap with no key to leave the mode is refused
IF, after the layers merge, no key and no wheel step of the arrange context runs `arrange-save`, `arrange-cancel` or `client-quit`, THEN the client SHALL refuse each binding of `[keys.arrange]`, and arrange mode SHALL use its default keys. The client SHALL show a warning notice that names `keys.arrange` and the three entries. The server SHALL NOT make a layer bad for this.

#### Scenario: No key leaves the mode
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+s" = "none"`, `"esc" = "none"`, `"ctrl+c" = "none"`, `"ctrl+d" = "none"` and `"x" = "arrange-hide"`
- **AND** a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the screen shows a warning line that contains `keys.arrange`, `arrange-save`, `arrange-cancel` and `client-quit`
- **WHEN** the user presses Alt+L, `a` and `x`
- **THEN** the tabs still show
- **WHEN** the user presses Esc two times
- **THEN** arrange mode is off

#### Scenario: One key is enough
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+s" = "none"` and `"esc" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Alt+L and then Esc
- **THEN** arrange mode is still on
- **AND** the screen shows no warning line that contains `keys.arrange`

#### Scenario: A wheel step is enough
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+s" = "none"`, `"esc" = "none"`, `"ctrl+c" = "none"`, `"ctrl+d" = "none"` and `"wheel-down" = "arrange-cancel"`
- **AND** a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Alt+L and turns the wheel down one step
- **THEN** arrange mode is off
- **AND** the screen shows no warning line that contains `keys.arrange`

#### Scenario: The layer stays good
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+s" = "none"`, `"esc" = "none"`, `"ctrl+c" = "none"` and `"ctrl+d" = "none"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** the exit status is 0, and stdout holds `keys.arrange.ctrl+s` with the value `none`
- **AND** stderr does not contain `clients/global.toml`

#### Scenario: A new configuration with a good keymap
- **GIVEN** the client of the scenario "No key leaves the mode"
- **WHEN** the file changes to hold `[keys.arrange]` with only `"x" = "arrange-hide"`, and the client gets the new configuration
- **AND** the user presses Alt+L, `a` and `x`
- **THEN** the tabs do not show
