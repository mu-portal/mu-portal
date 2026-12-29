# Spec Delta

## MODIFIED Requirements

### Requirement: The keys table binds a key to an entry
`[keys]` SHALL map a key to `"none"` or to an entry of the panes with its argument. A key SHALL be modifiers from `ctrl`, `alt`, `shift` and `super`, then one key, joined with `+`. That key SHALL be `plus`, `period`, a special key name, or one character other than an uppercase letter, a control character or `+`. `.` and `period` SHALL be one key. A binding SHALL replace the default of its key. A key bound to `"none"` SHALL do nothing. Keys that no layer names SHALL keep their defaults.

#### Scenario: A new binding
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The default keys stay
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A removed binding
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A binding replaces a default
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "world-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: A layer brings back the old focus keys
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+n" = "world-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: None on a key with a modifier
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+enter" = "none"`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hi` and presses Alt+Enter
- **THEN** the server records no player event
- **AND** the editor holds `hi`

### Requirement: A bad binding makes its layer bad
A binding of `[keys]` SHALL make its layer bad in each of these cases:

- an unknown key or an unknown entry
- an entry that needs an argument and gets none
- a repeated modifier
- `shift` with a character that is not lowercase, such as a digit, a sign or a letter with no case
- a control character
- two names of one key in the same layer

The terminal reports Shift and such a character as the shifted character, such as `!`. The notice SHALL name the file and the binding.

#### Scenario: Two names of one key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+z" = "editor-redo"` and `"shift+ctrl+z" = "editor-undo"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+shift+z` and `shift+ctrl+z`

#### Scenario: An uppercase key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+N" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+N`

#### Scenario: A control character
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+\u007f" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`

#### Scenario: Shift with a digit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"shift+1" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `shift+1`

#### Scenario: An unknown entry
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "fly"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+n` and `fly`

#### Scenario: An unknown key name
- **GIVEN** `clients/global.toml` holds `[keys]` with `"hyper+n" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `hyper+n`

#### Scenario: An entry that needs an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+f" = "world-switch"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+f` and `world-switch`

#### Scenario: A binding of Shift+Tab
- **GIVEN** `clients/global.toml` holds `[keys]` with `"shift+tab" = "world-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Shift+Tab
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: A binding of Ctrl+Shift+Z
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+z" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `h`, presses Ctrl+Z, and presses Ctrl+Shift+Z
- **THEN** the editor is empty

### Requirement: A layer with an old entry name is in an old form
IF a binding of `[keys]`, `[keys.modal]`, `[keys.completion]` or `[keys.arrange]` of a client layer names an entry that the change command-names renamed or removed, THEN the layer SHALL be bad, as a layer with an unknown entry is, and its notice SHALL end with `old form, step command-names: run mu migrate --apply`. If another step matches the layer too, the notice SHALL name each step in the order of the steps, joined with `, `.

#### Scenario: An old name in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `step command-names` and `mu migrate --apply`

#### Scenario: An old name in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+a" = "search-worlds"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `step command-names` and `mu migrate --apply`

#### Scenario: An unknown name that was never an entry
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "fly"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+n` and `fly`
- **AND** stderr does not contain `command-names`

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

#### Scenario: A wheel step with an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-down" = "world-switch beta/bryn"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and turns the wheel down one step over the output
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: None with a space after it
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none "`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+Right
- **THEN** the top row shows `[alpha/aria]`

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
A binding SHALL make its layer bad in each of these cases, and the notice SHALL name the file and the binding:

- an argument for an entry that takes none, or for `none`
- an entry that needs an argument, with only spaces after it
- a control character in the value, such as a line feed or a tab
- an empty value, or a value that starts with a space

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

#### Scenario: An empty value
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = ""`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `f8`

#### Scenario: A value that starts with a space
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = " world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `f8`

### Requirement: A layer with a value of before key-arguments is in an old form
IF a binding of `[keys]`, `[keys.modal]`, `[keys.completion]` or `[keys.arrange]` of a client layer has the value `tab-next`, `tab-send`, or `world-switch-<n>` with `<n>` from 1 to 9, THEN the layer SHALL be bad, as a layer with an unknown entry is. Its notice SHALL end with `old form, step key-arguments: run mu migrate --apply`. If the step `command-names` matches the layer too, the notice SHALL name both steps.

#### Scenario: An old place in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch-2"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `step key-arguments` and `mu migrate --apply`

#### Scenario: The old name of the tab step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f7" = "tab-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `step key-arguments` and `mu migrate --apply`

#### Scenario: The first and the last place
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+1" = "world-switch-1"` and `"alt+9" = "world-switch-9"`
- **WHEN** the user runs `mu migrate --apply --config <dir>`
- **THEN** the file holds `"alt+1" = "world-switch 1"` and `"alt+9" = "world-switch 9"`

#### Scenario: A place above nine
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch-12"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+2` and `world-switch-12`
- **AND** stderr does not contain `key-arguments`

#### Scenario: Old values of two steps
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"` and `"f7" = "tab-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `old form, step command-names, key-arguments: run mu migrate --apply`

#### Scenario: The first value past the limit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch-10"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+2` and `world-switch-10`
- **AND** stderr does not contain `key-arguments`

#### Scenario: The place zero
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch-0"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+2` and `world-switch-0`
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
