# Spec Delta

## ADDED Requirements

### Requirement: A binding gives its entry an argument
The value of a binding of `[keys]` or of its tables SHALL be `none`, an entry, or an entry, a space and an argument. The argument SHALL be the text after the first space, with no space at its ends. An empty argument SHALL count as none. A binding SHALL take an argument for each entry that takes one as a command. WHEN the key runs, the client SHALL run the entry with the argument. The entry SHALL check the argument at each run, and not at the load of the layer.

#### Scenario: A key switches to a named world
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch beta/bryn"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses F8
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A key sequence with an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader x 2" = "world-switch 2"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+G, X and 2
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: Spaces around the argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch   beta/bryn "`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses F8
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A key sends a text
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f6" = "pane-tab-send see you"`, a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user presses F6
- **THEN** the server records the player event `page Bob=see you` for `alpha/aria`

#### Scenario: An argument for an entry that can run with none
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-connect beta/bryn"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty

#### Scenario: A wrong argument shows at the run
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch nowhere"`, and a server serves that directory on `<dir>/s.sock` with the fake world `alpha/aria`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty
- **WHEN** the user starts `mu client` and presses F8
- **THEN** a warning line contains `no world is named nowhere`, and the top row shows `[alpha/aria]`

### Requirement: A wrong argument of a binding makes its layer bad
IF a binding gives an argument to an entry that takes none, or to `none`, THEN its layer SHALL be bad, and the notice SHALL name the file and the binding. IF a binding names an entry that needs an argument and gives only spaces after it, THEN its layer SHALL be bad in the same way. IF the value of a binding holds a control character, such as a line feed or a tab, THEN its layer SHALL be bad in the same way.

#### Scenario: An argument for an entry that takes none
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f5" = "world-next 2"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `f5` and `world-next`

#### Scenario: An argument for none
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f5" = "none 2"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `f5`

#### Scenario: Only spaces after an entry that needs an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f5" = "world-switch  "`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `f5` and `world-switch`

#### Scenario: A line feed in the argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f6" = "pane-tab-send a\nb"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `f6`

#### Scenario: A tab between the entry and the argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch\tbeta/bryn"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `f8`

### Requirement: A layer with a value of before key-arguments is in an old form
IF a binding of `[keys]`, `[keys.modal]`, `[keys.completion]` or `[keys.arrange]` of a client layer has the value `tab-next`, `tab-send`, or `world-switch-<n>` with `<n>` from 1 to 9, THEN the layer SHALL be bad, as a layer with an unknown entry is, and its notice SHALL end with `old form, step key-arguments: run mu migrate --apply`.

#### Scenario: An old place in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch-2"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `step key-arguments` and `mu migrate --apply`

#### Scenario: The old name of the tab step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f7" = "tab-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `step key-arguments` and `mu migrate --apply`

#### Scenario: A place above nine
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch-12"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+2` and `world-switch-12`
- **AND** stderr does not contain `key-arguments`

### Requirement: The step key-arguments rewrites the old values
The list of configuration steps SHALL hold the step `key-arguments`, after the step `output-worlds`. It SHALL read client layers, and find a layer whose `[keys]` tables hold the value `tab-next`, `tab-send`, or `world-switch-<n>` with `<n>` from 1 to 9. It SHALL write `pane-tab-next`, `pane-tab-send` and `world-switch <n>` in their place. It SHALL change no key, no other value, and no comment.

#### Scenario: The migration rewrites the values
- **GIVEN** `clients/global.toml` holds a comment line `# my keys`, and `[keys]` with `"alt+2" = "world-switch-2"`, `"f7" = "tab-next"`, `"f9" = "tab-send"` and `"leader g 3" = "world-switch-3"`
- **WHEN** the user runs `mu migrate --apply --config <dir>`
- **THEN** the file holds `"alt+2" = "world-switch 2"`, `"f7" = "pane-tab-next"`, `"f9" = "pane-tab-send"`, `"leader g 3" = "world-switch 3"` and the line `# my keys`
- **AND** `clients/global.toml.before-key-arguments` holds the old bytes

#### Scenario: A name of before both steps
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "focus-2"`
- **WHEN** the user runs `mu migrate --apply --config <dir>`
- **THEN** the file holds `"alt+2" = "world-switch 2"`
- **AND** `clients/global.toml.before-command-names` holds the old bytes, and `clients/global.toml.before-key-arguments` holds `"alt+2" = "world-switch-2"`

#### Scenario: A layer with new values only
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch 2"` and `"f7" = "pane-tab-next"`
- **WHEN** the user runs `mu migrate --config <dir>`
- **THEN** stdout lists no step for `clients/global.toml`

#### Scenario: A value outside the keys tables stays
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f7" = "tab-next"`, and `[world-layouts]` with `"alpha/aria" = "tab-next"`
- **WHEN** the user runs `mu migrate --apply --config <dir>`
- **THEN** the file holds `"f7" = "pane-tab-next"` and `"alpha/aria" = "tab-next"`

#### Scenario: The layer loads after the migration
- **GIVEN** the configuration directory of the scenario "The migration rewrites the values", after the run, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty
