# Spec Delta

## MODIFIED Requirements

### Requirement: The keys of an entry come from the keymaps in use
The keys of an entry SHALL be every key that binds it in the keymap of its context: the modal context for a modal entry, the arrange context for an arrange entry, and the panes for every other entry. That keymap includes the layers of the player. The keys SHALL show in the row of the help layout and in the detail area, in the key names of the configuration, joined by `, `, in the style of `modal-key`.

#### Scenario: The keys of an entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `send` holds `enter, ctrl+m`
- **AND** the row of `focus-next` holds `alt+right, alt+down`

#### Scenario: The keys of an arrange entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `arrange-save` holds `enter`

#### Scenario: The keys of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `focus-next` holds `alt+right`, `alt+down` and `alt+n`

#### Scenario: A removed key does not show
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `focus-next` holds no `alt+right`

### Requirement: The keys of an entry show its key sequences
The keys of an entry SHALL include each key sequence that binds it, after its single keys. A sequence SHALL show its steps by their key names, joined by one space. Its word `leader` SHALL show as the first key of the panes that runs `leader`: a single key first, then a wheel step. IF no key runs `leader`, THEN the word SHALL show as `leader`.

#### Scenario: A default sequence
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `focus-next` holds `alt+right, alt+down, ctrl+g f n`

#### Scenario: A sequence follows the leader key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o" = "leader"` and `"ctrl+g" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `layout-next` holds `ctrl+o l n`

#### Scenario: A sequence with no leader key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `layout-next` holds `leader l n`
