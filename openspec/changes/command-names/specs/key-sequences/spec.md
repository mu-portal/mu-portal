# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The entry leader starts a leader sequence`
- TO: `### Requirement: The entry leader-start starts a leader sequence`

## MODIFIED Requirements

### Requirement: The entry leader-start starts a leader sequence
The registry SHALL hold the entry `leader-start` in the group `Client`. It SHALL take no argument and SHALL run only in the panes. It SHALL start a wait whose first step is the word `leader`. A sequence of `[keys]` that starts with `leader` SHALL then go on with its next keys. Each key that runs `leader-start` SHALL start the same wait. By default, Ctrl+G SHALL run `leader-start`.

#### Scenario: The default leader
- **GIVEN** a server serves the fake worlds `alpha/aria` and `beta/bryn`, and no layer binds a key
- **WHEN** the user starts `mu client` and presses Ctrl+G, W and N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A layer moves the leader
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o" = "leader-start"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+O, W and N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A removed leader starts no sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g" = "none"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+G, W and N
- **THEN** the top row shows `[alpha/aria]`
- **AND** the editor holds `wn`

#### Scenario: The leader from the palette
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user opens the palette, runs `leader-start`, and presses W and N
- **THEN** the top row shows `[beta/bryn]`

### Requirement: A sequence waits for its next key
After the first step of a sequence, the client SHALL wait for the next key, with no timeout. A key that a binding of the sequence holds as its next step SHALL go on with it. A key that ends a binding SHALL run its entry and end the wait. A key SHALL match a step as a single chord matches: the exact chord first, then the same key with no modifier. While the client waits, no key SHALL reach the editor or a world.

#### Scenario: A sequence of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o w n" = "world-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+O, W and N
- **THEN** the top row shows `[beta/bryn]`
- **AND** the editor is empty

#### Scenario: A later step with a modifier
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G, Ctrl+W and Ctrl+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: No timeout
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G and W, 2 seconds of the clock of the client pass, and the user presses N
- **THEN** the top row shows `[beta/bryn]`

### Requirement: The default sequences of the panes
By default, the panes SHALL bind only these sequences, as prefix, then each last key and its entry:
- `leader w`: `n` `world-next`, `p` `world-prev`, `c` `world-connect`, `d` `world-disconnect`
- `leader e`: `n` `editor-next`, `s` `editor-send-stop`
- `leader p`: `n` `pane-next`
- `leader l`: `n` `layout-next`, `l` `layout-list`, `p` `plan-show`, `a` `arrange-start`
- `leader s`: `t` `scroll-top`, `b` `scroll-bottom`, `q` `search-quote-open`
- `leader`: `h` `help-toggle`, `c` `commands-toggle`

#### Scenario: The leader opens the help
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G and H
- **THEN** the entry view is open in the help layout

#### Scenario: The leader starts arrange mode
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G, L and A
- **THEN** the last row of the screen starts with `enter save`

#### Scenario: Each default key of an entry still works
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The leader opens a quote
- **GIVEN** the client runs with the built-in keys and the fake world `alpha/aria` as the current world
- **WHEN** the user presses Ctrl+G, S and Q
- **THEN** a modal with the title `Search` shows, and the top row of its frame holds `IC lines`

#### Scenario: The leader stops a send
- **GIVEN** the client runs with the built-in keys and the fake world `alpha/aria` as the current world, and no paced send runs
- **WHEN** the user presses Ctrl+G, E and S
- **THEN** a warning line holds `no send runs for alpha/aria`

#### Scenario: The leader changes the world
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`, with `alpha/aria` as the current world
- **WHEN** the user presses Ctrl+G, W and N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The old focus letter does nothing
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`, with `alpha/aria` as the current world
- **WHEN** the user presses Ctrl+G, F and N
- **THEN** the top row shows `[alpha/aria]`

### Requirement: A key that is not a next key ends the sequence
WHILE a sequence waits, a key that is not one of its next steps SHALL end the wait. That key SHALL do nothing else. This SHALL hold for Esc, for Ctrl+C, for Ctrl+D and for a printable key. So Esc SHALL end the wait and SHALL NOT dismiss the alert bar. The next key after the end SHALL act as usual.

#### Scenario: Esc ends the sequence and keeps the alert
- **GIVEN** the client runs with the built-in keys, and the alert bar shows an error
- **WHEN** the user presses Ctrl+G and Esc
- **THEN** the alert bar still shows the error
- **AND** a second Esc removes the alert bar

#### Scenario: A wrong key does nothing
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G, Q and then types `hi`
- **THEN** the editor holds `hi`
- **AND** the top row shows `[alpha/aria]`

#### Scenario: Ctrl+C ends the sequence and does not quit
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G and Ctrl+C
- **THEN** the client still runs, and no alert bar shows
- **AND** two more presses of Ctrl+C quit it

#### Scenario: Ctrl+D ends the sequence and does not disconnect
- **GIVEN** the client runs with the built-in keys, and `alpha/aria` is the current world and has is connected
- **WHEN** the user presses Ctrl+G, W and Ctrl+D
- **THEN** the client still runs, `alpha/aria` is still connected, and no alert bar shows
