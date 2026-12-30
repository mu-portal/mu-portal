## ADDED Requirements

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
- **GIVEN** `clients/devices/laptop.toml` holds `[keys.confirm]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.confirm.q` with the value `modal-close` and the source `clients/devices/laptop.toml`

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
IF, after the layers merge, no key of the confirm context runs `modal-run`, or none runs `modal-close`, THEN the client SHALL refuse each binding of `[keys.confirm]`, and the confirm box SHALL use its default keys. The client SHALL show a warning notice that names `keys.confirm`, `modal-run` and `modal-close`. The server SHALL NOT make a layer bad for this.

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
- **THEN** the exit status is 0, stdout holds `keys.confirm.esc` with the value `none`, and stderr does not contain `clients/global.toml`

## MODIFIED Requirements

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
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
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
