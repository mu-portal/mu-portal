# Spec Delta

## MODIFIED Requirements

### Requirement: The keys of an entry come from the keymaps in use
The keys of an entry SHALL be every key that binds it in the keymap of its context: the modal context for a modal entry, the arrange context for an arrange entry, and the panes for every other entry. That keymap includes the layers of the player. The keys SHALL show in the row of the help layout and in the detail area, in the key names of the configuration, joined by `, `, in the style of `modal-key`. A key with an argument SHALL show it in parentheses after the key name.

#### Scenario: The keys of an entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `editor-send` holds `enter, ctrl+m`
- **AND** the row of `world-next` holds `alt+right, alt+down`

#### Scenario: The keys of an arrange entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `arrange-save` holds `ctrl+s`

#### Scenario: The keys of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `world-next` holds `alt+right`, `alt+down` and `alt+n`

#### Scenario: A removed key does not show
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `world-next` holds no `alt+right`

#### Scenario: A key with an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch beta/bryn"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` on a screen of 200 columns and presses F1
- **THEN** the row of `world-switch` holds `f8 (beta/bryn)`

#### Scenario: The default keys of a place
- **GIVEN** the client runs with the built-in keys on a screen of 200 columns
- **WHEN** the user presses F1
- **THEN** the row of `world-switch` holds `ctrl+g w 1 (1), ctrl+g w 2 (2)`, and the view shows no row of `world-switch-1`

### Requirement: A name that is nearer to the filter ranks first
Among the entries whose name matches the filter, a name equal to the filter SHALL rank first, then each name that starts with it, then each other name. Among the other names, a word of the filter at the start of a word of the name SHALL rank before a word in its middle. The entries of which only the name with the description matches SHALL have the same order of ranks among them.

#### Scenario: A name that starts with the filter
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `sear`
- **THEN** the row of `search-open` is above the row of `history-search`

#### Scenario: An equal name
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `layout-use`
- **THEN** the first row of entries starts with `layout-use` and a space, and the row of `layout-use-world` is below it

## ADDED Requirements

### Requirement: The keys column of the help has a largest width
In the help layout, the keys column SHALL be as wide as the widest keys text of the rows, and at most 32 cells. A keys text wider than the column SHALL be cut to the column, with `…` as its last cell. The detail area SHALL NOT cut the keys text of the selected entry to the column. It SHALL show the text as far as its two rows hold it.

#### Scenario: A description shows beside the nine keys of a place
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the row of `world-connect` holds `connect a world`

#### Scenario: A long keys text is cut
- **GIVEN** the client runs with the built-in keys on a screen of 200 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the row of `world-switch` holds `ctrl+g w 1 (1), ctrl+g w 2 (2),…`, and no `ctrl+g w 9 (9)`

#### Scenario: The detail area holds each key
- **GIVEN** the client runs with the built-in keys on a screen of 200 columns and 60 rows
- **WHEN** the user presses F1 and types `world-switch`
- **THEN** the detail area holds `ctrl+g w 9 (9)`
