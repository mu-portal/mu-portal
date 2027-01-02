# client-config Specification

## Purpose
Defines the fields of a client layer that the server serves to a client: the keys table and the echo line, and how a bad binding makes its layer bad.

## Requirements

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

### Requirement: The echo field sets the echo line
The field `echo` SHALL be one of `show`, `dim` and `hide`, and its default SHALL be `dim`. With `show`, the client SHALL show the echo line of a send with no dim attribute. With `dim`, it SHALL show it with the dim attribute. With `hide`, it SHALL NOT show it. Each of these SHALL hold in each output that shows the stream `sent`.

#### Scenario: The default dims
- **GIVEN** no client layer holds `echo`, the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the cells of `> hello` are dim

#### Scenario: Show
- **GIVEN** `clients/global.toml` holds `echo = "show"`, the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `> hello`, and its cells are not dim

#### Scenario: Hide
- **GIVEN** `clients/global.toml` holds `echo = "hide"`, the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `You say, "hello"`
- **AND** the screen shows no row that starts with `> `

#### Scenario: A hidden echo gives no notice
- **GIVEN** `clients/global.toml` holds `echo = "hide"`, the layout in use holds the lines `output` and `editor below main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `You say, "hello"`, and no line that contains `sent`

#### Scenario: A bad echo value
- **GIVEN** `clients/global.toml` holds `echo = "loud"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `echo`

### Requirement: The fields of a client layer
A client layer SHALL hold only the fields `echo`, `game-blink` and `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]`, `[seen]`, `[notify]`, `[time-dividers]`, `[world-layouts]`, `[editor-counts]` and `[editor-target]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

#### Scenario: A server table
- **GIVEN** `clients/global.toml` holds `[server]` with `connect_wait_seconds = 2`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `server`

#### Scenario: An unknown field
- **GIVEN** `clients/global.toml` holds `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: Not TOML
- **GIVEN** `clients/global.toml` holds `echo = `, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and line 1

#### Scenario: A file that cannot be read
- **GIVEN** the test runs as a user that is not root, `<dir>/clients/global.toml` exists with mode 000, and a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`
- **AND** the exit status is 0

#### Scenario: The three new fields
- **GIVEN** `clients/global.toml` holds `layout = "bare"`, `[tabs]` with `label = "{character}"`, and `[statusline]` with `left = ["world"]`
- **AND** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty
- **AND** stdout holds `layout = "bare"`, `label = "{character}"` and `left = ["world"]`, each with the source `clients/global.toml`

#### Scenario: A layout table
- **GIVEN** `clients/global.toml` holds `[layout]` with `shape = "wide"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `layout`

#### Scenario: An unknown field of tabs
- **GIVEN** `clients/global.toml` holds `[tabs]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: A world layouts table
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty
- **AND** stdout holds `world-layouts."alpha/aria" = "bare"` with the source `clients/global.toml`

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

### Requirement: The table keys.modal binds the keys of a modal
The keys of the modal context SHALL come from the table `[keys.modal]`, inside `[keys]`. It SHALL map a key to the name of a modal entry, to `help-toggle`, to `commands-toggle`, to `client-quit`, or to `"none"`. Its keys SHALL use the key names of `[keys]`. It SHALL merge key by key, as `[keys]` does. Each binding SHALL replace the default binding of that key in the modal context. A key bound to `"none"` SHALL do nothing in a modal. The keys that no layer names SHALL keep their defaults.

#### Scenario: A rebound key closes the modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f2" = "modal-close"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and then F2
- **THEN** no modal shows

#### Scenario: A removed modal key
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"down" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and then Down
- **THEN** the first entry of the view is still selected

#### Scenario: The source of a modal key
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys.modal]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.modal.q` with the value `modal-close` and the source `clients/devices/<id of laptop>.toml`

#### Scenario: A modal key that runs the entry run
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"tab" = "modal-run"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`, presses Ctrl+Shift+P, types `world-next` and presses Tab
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

### Requirement: A bad binding of a modal key makes its layer bad
A binding of `[keys.modal]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. IF it names an entry that is not a modal entry, `help-toggle`, `commands-toggle` or `client-quit`, THEN it SHALL also make its layer bad. A binding of `[keys]` that names a modal entry SHALL make its layer bad. A table in `[keys]` other than `modal`, `completion`, `arrange` and `confirm` SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: An entry of the panes in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+n" = "world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+n` and `world-next`

#### Scenario: A modal entry in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+x" = "modal-run"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+x` and `modal-run`

#### Scenario: An unknown key context
- **GIVEN** `clients/global.toml` holds `[keys.editor]` with `"q" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `editor`

### Requirement: The keys table holds the panes context
The table `[keys]` SHALL bind the keys of the panes context. The entries that run in the panes SHALL be each entry of the registry except the modal entries and the arrange entries. `[keys]` SHALL hold no table except `[keys.modal]`, `[keys.completion]`, `[keys.arrange]` and `[keys.confirm]`.

#### Scenario: The palette on a key of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+p" = "commands-toggle"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses Alt+P
- **THEN** a modal with the title `Commands` shows

#### Scenario: An arrange entry in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+s" = "arrange-save"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+s` and `arrange-save`

### Requirement: The table keys.completion binds the keys of the completion menu
The keys of the completion context SHALL come from the table `[keys.completion]`, inside `[keys]`. It SHALL map a key to `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase`, `client-quit` or `"none"`. It SHALL use the key names of `[keys]` and merge key by key. A key bound to `"none"` SHALL do nothing while the menu is open. The menu SHALL stay open, and the editor SHALL NOT change.

#### Scenario: A rebound key of the menu
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"down" = "modal-down"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `/la`, presses Ctrl+Space and then Down
- **THEN** the menu is still open, and its second row is selected

#### Scenario: The source of a completion key
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys.completion]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.completion.q` with the value `modal-close` and the source `clients/devices/<id of laptop>.toml`

#### Scenario: A key of the menu bound to none
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"tab" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `/la`, presses Ctrl+Space and then Tab
- **THEN** the menu is still open, and its first row is selected
- **AND** the editor holds `/la`

### Requirement: A bad binding of a completion key makes its layer bad
IF a binding of `[keys.completion]` names an entry other than `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase` or `client-quit`, THEN it SHALL make its layer bad. Each case that makes a binding of `[keys]` bad SHALL also make it bad. The notice SHALL name the file and the binding.

#### Scenario: A modal entry that the menu does not use
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"home" = "modal-top"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `home` and `modal-top`

### Requirement: The table keys.arrange binds the keys of arrange mode
The keys of the arrange context SHALL come from the table `[keys.arrange]`, inside `[keys]`. It SHALL map a key to the name of an arrange entry, to `editor-undo`, to `client-quit`, or to `"none"`. It SHALL use the key names of `[keys]` and merge key by key. Each binding SHALL replace the default binding of that key in arrange mode. A key bound to `"none"` SHALL do nothing in arrange mode. The keys that no layer names SHALL keep their defaults.

#### Scenario: A rebound save key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"s" = "arrange-save"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Alt+L, `a`, `-` and then `s`
- **THEN** arrange mode is off
- **AND** the tabs do not show, and the client asked the server for a save

#### Scenario: A removed arrange key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"esc" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Alt+L and then Esc
- **THEN** arrange mode is still on

#### Scenario: The source of an arrange key
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys.arrange]` with `"q" = "arrange-cancel"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.arrange.q` with the value `arrange-cancel` and the source `clients/devices/<id of laptop>.toml`

### Requirement: A bad binding of an arrange key makes its layer bad
A binding of `[keys.arrange]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. IF it names an entry that is not an arrange entry, `editor-undo` or `client-quit`, THEN it SHALL also make its layer bad. A binding of `[keys]`, `[keys.modal]` or `[keys.completion]` that names an arrange entry SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: An entry of the panes in the arrange table
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+n" = "world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+n` and `world-next`

#### Scenario: An arrange entry in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"q" = "arrange-cancel"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `q` and `arrange-cancel`

### Requirement: A wheel name binds a step of the mouse wheel
The key names SHALL include `wheel-up` and `wheel-down`, one for each step of the mouse wheel. `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]` SHALL each take them, with the entries of that table. A binding of a wheel name SHALL replace the default of that step in its context. A wheel name bound to `"none"` SHALL make that step do nothing. A wheel step with a modifier held SHALL run the binding of the step.

#### Scenario: The wheel focuses the next world
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-down" = "world-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and turns the wheel down one step
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A removed wheel step in a modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"wheel-down" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and turns the wheel down one step
- **THEN** the first entry of the view is still selected

#### Scenario: The source of a wheel binding
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys]` with `"wheel-up" = "scroll-page-up"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.wheel-up` with the value `scroll-page-up` and the source `clients/devices/<id of laptop>.toml`

### Requirement: A wheel name takes no modifier
A key name that joins a modifier and `wheel-up` or `wheel-down` SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: Ctrl with the wheel
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+wheel-up" = "scroll-top"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+wheel-up`

### Requirement: A key of the keys table can be a key sequence
A key of `[keys]` SHALL be a key name or a key sequence. A sequence SHALL be two to four steps with one space between them. Each step SHALL be a key name. The first step can also be the word `leader`. A sequence SHALL bind its entry as a key name does. `"none"` SHALL remove the sequence of that name, so that it shows in no list of keys. The canonical name of a sequence SHALL be the canonical name of each step, joined by one space.

#### Scenario: A sequence in a layer
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys]` with `"leader x n" = "layout-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the line `"leader x n" = "layout-next" # clients/devices/<id of laptop>.toml`

#### Scenario: The canonical name of a sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"shift+ctrl+o w" = "world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `"ctrl+shift+o w" = "world-next"`

#### Scenario: None removes a default sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader w n" = "none"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+G, W and N
- **THEN** the top row shows `[alpha/aria]`

### Requirement: A bad key sequence makes its layer bad
A key sequence SHALL make its layer bad in each case that makes a key name bad, for any of its steps. The notice SHALL name the file and the binding. These cases SHALL also make the layer bad:
- the word `leader` alone, or after the first step
- `esc` after the first step
- a wheel name in a sequence
- more than four steps, a space at an end, or two spaces in a row
- a sequence bound to `leader-start`
- a sequence in `[keys.modal]`, `[keys.completion]`, `[keys.arrange]` or `[keys.confirm]`

#### Scenario: Too many steps
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o a b c d" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o a b c d`

#### Scenario: Two names of one sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+o w" = "client-quit"` and `"shift+ctrl+o w" = "help-toggle"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+shift+o w` and `shift+ctrl+o w`

#### Scenario: Four steps are a sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o a b c" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stdout holds `"ctrl+o a b c" = "client-quit"`
- **AND** stderr is empty

#### Scenario: The leader after the first step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o leader" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o leader`

#### Scenario: Esc as a later step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader esc" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `leader esc`

#### Scenario: A wheel step in a sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader wheel-up" = "scroll-top"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `leader wheel-up`

#### Scenario: A sequence that binds the leader
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o x" = "leader-start"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o x`

#### Scenario: A sequence in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+o x" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o x`

#### Scenario: A bad step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o hyper+x" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `hyper+x`

#### Scenario: A sequence in the confirm table
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"ctrl+o x" = "modal-run"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o x`

### Requirement: A key is not both a binding and the start of a sequence
IF one layer binds a key, and also a sequence whose first steps are that key, THEN the layer SHALL be bad. The notice SHALL name the file and both bindings. IF a binding of a later layer clashes in this way with an earlier binding, THEN only the later binding SHALL apply. An earlier binding is a binding of an earlier layer or of the defaults. The word `leader` SHALL clash only with the word `leader`.

#### Scenario: A clash in one layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o" = "client-quit"` and `"ctrl+o w" = "world-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o and ctrl+o w clash`

#### Scenario: A later layer replaces a clashing sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o w" = "world-next"`, and `clients/devices/<id of laptop>.toml` holds `[keys]` with `"ctrl+o" = "world-prev"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the line `"ctrl+o" = "world-prev" # clients/devices/<id of laptop>.toml`
- **AND** stdout holds no `ctrl+o w`

#### Scenario: A layer replaces a clashing default
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader w" = "world-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Ctrl+G and W
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: A sequence on the leader key replaces the default leader
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g x" = "world-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+G and X
- **THEN** the top row shows `[beta/bryn]`

### Requirement: The guide of the client names the stream of the echo
The part "The echo line" of `docs/src/content/docs/guides/client.md` SHALL say that the echo line is in the stream `sent`, and that the layout `default` shows it in no pane. It SHALL show a line that places an output for `sent`.

#### Scenario: The echo in the guide of the client
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the part "The echo line"
- **THEN** it names the stream `sent` and holds the line `output as sent right of main`

### Requirement: A modified key does not take none in the completion menu
WHILE the completion menu is open, a key with a modifier SHALL NOT take `"none"` from the same key with no modifier in `[keys.completion]`. Such a key SHALL close the menu, as any other key does.

#### Scenario: A modified key of a menu key bound to none
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"tab" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `/la`, presses Ctrl+Space and then Alt+Tab
- **THEN** the menu is closed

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

### Requirement: The step command-names rewrites old entry names
The configuration migration step `command-names` SHALL find a client layer whose `[keys]` tables name an old entry, and SHALL replace each old name with its new name from the table of the change. It SHALL write `none` for `ignore` and `search-worlds`. It SHALL change no key, no other value, and no comment.

#### Scenario: The migration rewrites the names
- **GIVEN** `clients/global.toml` holds a comment line `# my keys`, `[keys]` with `"alt+n" = "focus-next"`, `"ctrl+o" = "send-lines"` and `"f5" = "ignore"`, and `[keys.modal]` with `"ctrl+a" = "search-worlds"` and `"tab" = "search-kinds"`
- **WHEN** the user runs `mu migrate --apply --config <dir>`
- **THEN** the file holds `"alt+n" = "world-next"`, `"ctrl+o" = "editor-send-lines"`, `"f5" = "none"`, `"ctrl+a" = "none"`, `"tab" = "search-kind-next"` and the line `# my keys`
- **AND** `clients/global.toml.before-command-names` holds the old bytes

#### Scenario: A leader sequence keeps its keys
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys]` with `"leader f n" = "focus-next"`
- **WHEN** the user runs `mu migrate --apply --config <dir>`
- **THEN** the file holds `"leader f n" = "world-next"`

#### Scenario: A layer with new names only
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"`
- **WHEN** the user runs `mu migrate --config <dir>`
- **THEN** stdout lists no step for `clients/global.toml`

#### Scenario: The layer loads after the migration
- **GIVEN** the configuration directory of the scenario "The migration rewrites the names", after the run, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty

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

### Requirement: The table seen sets when a line counts as seen
`[seen]` SHALL hold `idle-minutes`, a whole number from 0 to 1440, and `terminal-focus`, true or false. Both SHALL be optional. The defaults SHALL be 10 and true. Each field SHALL come from the last layer that sets it. Another value or an unknown field SHALL make the layer bad. A running client SHALL use new values after a reload.

#### Scenario: The defaults
- **GIVEN** a server serves an empty configuration directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `idle-minutes = 10` and `terminal-focus = true`, each with the source `default`

#### Scenario: One field for one device
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = 5` and `terminal-focus = false`, `clients/devices/<id of tablet>.toml` holds `[seen]` with `idle-minutes = 30`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device tablet`
- **THEN** stdout holds `idle-minutes = 30` with the source `clients/devices/<id of tablet>.toml`
- **AND** stdout holds `terminal-focus = false` with the source `clients/global.toml`

#### Scenario: The lowest and the highest number
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = 1440`, `clients/devices/<id of tablet>.toml` holds `[seen]` with `idle-minutes = 0`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock` with `--device laptop`, and then with `--device tablet`
- **THEN** the first stdout holds `idle-minutes = 1440`, the second one holds `idle-minutes = 0`, and both stderr are empty

#### Scenario: A number below 0
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = -1`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `idle-minutes`

#### Scenario: A number that is too high
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = 1441`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `idle-minutes`

#### Scenario: An unknown field of seen
- **GIVEN** `clients/global.toml` holds `[seen]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: A reload
- **GIVEN** a core whose configuration has `terminal-focus = true`, whose window has no focus, and whose visible pane holds an unseen line
- **WHEN** the core gets a configuration with `terminal-focus = false`
- **THEN** the core reports the position of the line

### Requirement: One file holds the default keys
The client SHALL take each default key, key sequence and wheel step of each key context from one TOML file of the source, in the order of that file. The file SHALL have the form of the table `[keys]` of a client layer, and SHALL follow the same rules.

#### Scenario: The client binds what the file holds
- **WHEN** the client makes the default keymap of a key context
- **THEN** the keymap binds each key of the table of that context to its entry, in the order of the file, and no other key

#### Scenario: The first key of an entry
- **GIVEN** the file binds `enter` and then `ctrl+m` to `editor-send`
- **WHEN** the client lists the default keys of `editor-send`
- **THEN** the list is `enter` and then `ctrl+m`

#### Scenario: The file follows the rules of a layer
- **WHEN** the check of a client layer reads each table of the file
- **THEN** it accepts each key and each entry
- **AND** the file binds no key to `none`, and it holds no other table

#### Scenario: A file that breaks a rule
- **GIVEN** a text that binds a key to `none`, holds a table `[keys.other]`, holds a key beside `[keys]` or has no table `[keys]`
- **WHEN** the reader of the default keys reads it
- **THEN** it refuses the text and names what is wrong

### Requirement: The documentation check compares the tables of the default keys
The repository SHALL provide a command that writes one table of default keys for each key context into the client guide, from the file of the default keys. IF a table of the guide differs from the file, THEN `docs:check` SHALL fail, and SHALL name the table and the command. The check SHALL need no Rust.

#### Scenario: A guide that is current
- **GIVEN** a guide whose tables the command wrote
- **WHEN** the check compares it with the same file of the default keys
- **THEN** the check passes, and a second run of the command changes nothing

#### Scenario: A key that the guide does not have
- **GIVEN** a file of the default keys with one key more than the guide
- **WHEN** the check compares the two
- **THEN** it fails, and names the table of the key context and the command

#### Scenario: A row that somebody wrote by hand
- **GIVEN** a guide with one row more than the file of the default keys
- **WHEN** the check compares the two
- **THEN** it fails, and names the table of the key context

#### Scenario: Text around a table
- **WHEN** the command writes the tables
- **THEN** each other line of the guide is unchanged

#### Scenario: A guide with no place for a table
- **GIVEN** a guide that has no place, or two places, for the table of a key context, or a place that does not end before the next one starts
- **WHEN** the command or the check runs
- **THEN** it fails, names the key context and changes no file

#### Scenario: A table that is no key context
- **GIVEN** a file of the default keys with a table `[keys.other]`
- **WHEN** the command or the check runs
- **THEN** it fails and names the table

#### Scenario: A key with a mark of Markdown
- **GIVEN** a file of the default keys that binds the key `|`
- **WHEN** the command writes the tables
- **THEN** the row still has two cells, and the first one shows `|`

### Requirement: The field game-blink sets the blink of game text
The field `game-blink` SHALL be `true` or `false`, and its default SHALL be `false`. With `false`, no text of a game SHALL blink. With `true`, text that the game sends with SGR 5 or SGR 6 SHALL blink. A change of the field SHALL act on the lines that come after it.

#### Scenario: The default with its source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `game-blink = false` with the source `default`

#### Scenario: No blink by default
- **GIVEN** no client layer holds `game-blink`, and the client shows `alpha/aria`
- **WHEN** the game sends a line with SGR 5, SGR 31 and the text `alarm`
- **THEN** the cells of `alarm` are red, and they do not blink

#### Scenario: Blink on
- **GIVEN** `clients/global.toml` holds `game-blink = true`, and the client shows `alpha/aria`
- **WHEN** the game sends a line with SGR 5 and the text `alarm`
- **THEN** the cells of `alarm` have slow blink

#### Scenario: A reload
- **GIVEN** no client layer holds `game-blink`, and the client shows the line `one` of the game, which came with SGR 5
- **WHEN** the user writes `game-blink = true` to `clients/global.toml`, runs `mu config reload`, and the game then sends the line `two` with SGR 5
- **THEN** the cells of `two` have slow blink, and the cells of `one` do not blink

#### Scenario: A device sets the field
- **GIVEN** `clients/global.toml` holds `game-blink = true`, and `clients/devices/<id of laptop>.toml` holds `game-blink = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `game-blink = false` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: A bad value
- **GIVEN** `clients/global.toml` holds `game-blink = "slow"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `game-blink`

### Requirement: The table time-dividers turns each kind of time divider off
`[time-dividers]` SHALL hold `date` and `reconnect`, each true or false. Both SHALL be optional, and both defaults SHALL be true. Each field SHALL come from the last layer that sets it. Another value or an unknown field SHALL make the layer bad. With `date = false`, no time divider SHALL show a date, and with `reconnect = false`, none SHALL show a reconnect. A running client SHALL use new values after a reload, also for the lines on the screen.

#### Scenario: The defaults of the time dividers
- **GIVEN** a server serves an empty configuration directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `time-dividers.date = true` and `time-dividers.reconnect = true`, each with the source `default`

#### Scenario: One kind off for one device
- **GIVEN** `clients/global.toml` holds `[time-dividers]` with `date = false` and `reconnect = false`, `clients/devices/<id of tablet>.toml` holds `[time-dividers]` with `date = true`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device tablet`
- **THEN** stdout holds `time-dividers.date = true` with the source `clients/devices/<id of tablet>.toml`
- **AND** stdout holds `time-dividers.reconnect = false` with the source `clients/global.toml`

#### Scenario: A value that is no boolean
- **GIVEN** `clients/global.toml` holds `[time-dividers]` with `date = "no"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `date`

#### Scenario: An unknown field of time dividers
- **GIVEN** `clients/global.toml` holds `[time-dividers]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: The date goes off on the screen
- **GIVEN** a client shows a row `── Sat 26 Dec · reconnected 09:41, away 13 h ─` and a row `── Fri 25 Dec ─`
- **WHEN** the client gets a configuration with `date = false`
- **THEN** the first row starts with `── reconnected 09:41, away 13 h ─`, and the second row is gone
- **AND** both rows are back after a configuration with `date = true`

#### Scenario: Both kinds off
- **GIVEN** a client shows a row `── Sat 26 Dec · reconnected 09:41, away 13 h ─`
- **WHEN** the client gets a configuration with `date = false` and `reconnect = false`
- **THEN** no time divider shows, and each line stays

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
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty

#### Scenario: A wrong argument shows at the run
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch nowhere"`, and a server serves that directory on `<dir>/s.sock` with the fake world `alpha/aria`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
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
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty

### Requirement: The table keys.confirm binds the keys of the confirm box
The keys of the confirm context SHALL come from the table `[keys.confirm]`, inside `[keys]`. It SHALL map a key to `modal-run`, which confirms, to `modal-close`, which cancels, or to `"none"`. It SHALL use the key names of `[keys]` and merge key by key. A key bound to `"none"` SHALL do nothing while the confirm box is open. By default, the context SHALL bind Enter and Space to `modal-run`, Esc to `modal-close`, and no other key.

#### Scenario: A key that confirms
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"y" = "modal-run"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Ctrl+C and then `y`
- **THEN** the client exits with status 0

#### Scenario: Space bound to none
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"space" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Ctrl+C and then Space
- **THEN** the client still runs, and the box with the title `leave the client?` shows `enter leaves, esc stays`

#### Scenario: The source of a confirm key
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[keys.confirm]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.confirm.q` with the value `modal-close` and the source `clients/devices/<id of laptop>.toml`

### Requirement: A bad binding of a confirm key makes its layer bad
IF a binding of `[keys.confirm]` names an entry other than `modal-run` or `modal-close`, THEN it SHALL make its layer bad. A binding of `wheel-up` or `wheel-down` in that table SHALL also make its layer bad, because the mouse does not answer the box. Each case that makes a binding of `[keys]` bad SHALL do the same. The notice SHALL name the file and the binding.

#### Scenario: Another entry
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"ctrl+c" = "client-quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+c` and `client-quit`

#### Scenario: A wheel step
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"wheel-down" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `wheel-down`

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

### Requirement: The table notify turns each way off
`[notify]` SHALL hold `notice`, `bell` and `desktop`, each true or false. Each SHALL be optional, and the default of each SHALL be true. Each field SHALL come from the last layer that sets it. Another value or an unknown field SHALL make the layer bad. A running client SHALL use new values after a reload.

#### Scenario: The defaults of notify
- **GIVEN** a server serves an empty configuration directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `notify.notice = true`, `notify.bell = true` and `notify.desktop = true`, each with the source `default`

#### Scenario: One way off for one device
- **GIVEN** `clients/global.toml` holds `[notify]` with `bell = false`, `clients/devices/<id of tablet>.toml` holds `[notify]` with `bell = true` and `desktop = false`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device tablet`
- **THEN** stdout holds `notify.bell = true` and `notify.desktop = false` with the source `clients/devices/<id of tablet>.toml`
- **AND** stdout holds `notify.notice = true` with the source `default`

#### Scenario: A bad value of notify
- **GIVEN** `clients/global.toml` holds `[notify]` with `bell = "loud"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `bell`

#### Scenario: An unknown field of notify
- **GIVEN** `clients/global.toml` holds `[notify]` with `phone = true`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `phone`

#### Scenario: A reload turns a way off
- **GIVEN** a running client whose configuration has `notify.bell = true`, and a line of `alpha/aria` with the one way `bell` that the client got 1 second ago and that nobody saw
- **WHEN** the client gets a configuration with `notify.bell = false`, and 1 more second passes
- **THEN** the client rings no bell for the line

### Requirement: The table editor-target sets the label and the mark
`[editor-target]` SHALL hold `label`, `new-page`, `no-target` and `draft-mark`, each optional, from the last layer that sets it. The defaults SHALL be `to {tab}`, `no target · name=text starts a page`, `no target` and `~`. Each SHALL have at most 64 characters and no control character, and `label` SHALL hold `{tab}` one time. An empty `draft-mark` SHALL show no mark. Another value or field SHALL make the layer bad.

#### Scenario: Other words and a mark
- **GIVEN** `clients/global.toml` holds `[editor-target]` with `label = "> {tab}"` and `draft-mark = "✎"`
- **WHEN** an editor bound to an output of pages holds unsent text for the tab `Bob`, and the user clicks the tab `Joe`
- **THEN** the line below that editor holds `> Joe`, and the title row holds `Bob✎`

#### Scenario: A label with no tab name
- **GIVEN** `clients/global.toml` holds `[editor-target]` with `label = "reply"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `editor-target.label`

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
