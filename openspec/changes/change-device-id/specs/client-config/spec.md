## MODIFIED Requirements

### Requirement: The fields of a client layer
A client layer SHALL hold only the fields `echo`, `game-blink` and `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]`, `[seen]`, `[time-dividers]` and `[world-layouts]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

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
