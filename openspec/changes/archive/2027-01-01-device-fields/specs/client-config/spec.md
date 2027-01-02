# Spec Delta

## ADDED Requirements

### Requirement: The server sends each key in effect
The configuration that the server sends to a client SHALL hold each key that the client has in each key context, also each default key. A default key SHALL have the source `default`. The server SHALL leave out a default key that clashes with a key of a layer. `mu config show` SHALL print these keys.

#### Scenario: The default keys show
- **GIVEN** no client layer exists, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the line `"alt+right" = "world-next" # default` in the table `[keys]`, and the line `"esc" = "arrange-cancel" # default` in the table `[keys.arrange]`

#### Scenario: A layer binds a default key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the line `"alt+right" = "none" # clients/global.toml`, and no other line for `alt+right` in the table `[keys]`

#### Scenario: A default key that clashes
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g x" = "world-next"`, whose first step is the default key `ctrl+g`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** the table `[keys]` of stdout holds `"ctrl+g x"`, and no line that starts with `"ctrl+g" =`

## MODIFIED Requirements

### Requirement: An arrange keymap with no key to leave the mode is refused
IF, after the layers merge, no key and no wheel step of the arrange context runs `arrange-save`, `arrange-cancel` or `client-quit`, THEN the server SHALL leave out each binding of `[keys.arrange]`, and send the default keys of arrange mode. It SHALL send a notice that names `keys.arrange` and the three entries, and the client SHALL show it as a warning notice. The server SHALL NOT make a layer bad for this.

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
- **THEN** the exit status is 0, and stdout holds the line `"ctrl+s" = "arrange-save" # default` in the table `[keys.arrange]`
- **AND** stderr contains `keys.arrange`, and does not contain `clients/global.toml`

#### Scenario: A new configuration with a good keymap
- **GIVEN** the client of the scenario "No key leaves the mode"
- **WHEN** the file changes to hold `[keys.arrange]` with only `"x" = "arrange-hide"`, and the client gets the new configuration
- **AND** the user presses Alt+L, `a` and `x`
- **THEN** the tabs do not show

### Requirement: A confirm keymap with no answer is refused
IF, after the layers merge, no key of the confirm context runs `modal-run`, or none runs `modal-close`, THEN the server SHALL leave out each binding of `[keys.confirm]`, and send the default keys of the confirm box. It SHALL send a notice that names `keys.confirm`, `modal-run` and `modal-close`, and the client SHALL show it as a warning notice. The server SHALL NOT make a layer bad for this.

#### Scenario: No key cancels
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"esc" = "none"` and `"y" = "modal-run"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the screen shows a warning line that contains `keys.confirm`, `modal-run` and `modal-close`
- **WHEN** the user presses Ctrl+C, `y` and then Esc
- **THEN** after the `y` the box with the title `leave the client?` still shows, and after the Esc it does not show

#### Scenario: No key confirms
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"enter" = "none"` and `"space" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Ctrl+C and then Enter
- **THEN** the client exits with status 0

#### Scenario: One key for each answer is enough
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"space" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the screen shows no warning line that contains `keys.confirm`

#### Scenario: The layer stays good
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"esc" = "none"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** the exit status is 0, and stdout holds the line `"esc" = "modal-close" # default` in the table `[keys.confirm]`
- **AND** stderr contains `keys.confirm`, and does not contain `clients/global.toml`
