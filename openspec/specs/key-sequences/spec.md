# key-sequences Specification

## Purpose

Defines how the client runs a key sequence: the entry `leader-start`, the wait for the next key, the end of a sequence, and the default sequences of the panes.

## Requirements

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
- **THEN** the client still runs, and no box with the title `leave the client?` shows
- **AND** a second Ctrl+C opens that box

#### Scenario: Ctrl+D ends the sequence and does not disconnect
- **GIVEN** the client runs with the built-in keys, and `alpha/aria` is the current world and is connected
- **WHEN** the user presses Ctrl+G, W and Ctrl+D
- **THEN** the client still runs, `alpha/aria` is still connected, and no box with the title `leave the client?` shows

### Requirement: Other input ends a waiting sequence
WHILE a sequence waits, a press of a mouse button, a wheel step or a paste SHALL end the wait. It SHALL then act as it does with no wait. A client configuration with a new revision SHALL also end the wait. A mouse move, a release of a button and output from a world SHALL NOT end it.

#### Scenario: A paste ends the sequence
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G, pastes `hi`, and types `n`
- **THEN** the editor holds `hin`

#### Scenario: A mouse move does not end the sequence
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G and F, moves the mouse with no button, and presses N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A click ends the sequence
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G and F, clicks the output pane, and types `n`
- **THEN** the editor holds `n`
- **AND** the top row shows `[alpha/aria]`

#### Scenario: Output does not end the sequence
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G and F, the world `alpha/aria` sends a line, and the user presses N
- **THEN** the top row shows `[beta/bryn]`

### Requirement: The default sequences of the panes
By default, `leader` SHALL bind only:
- `w n` `world-next`, `w p` `world-prev`, `w c` `world-connect`, `w d` `world-disconnect`
- `w 1` to `w 9` `world-switch` 1 to 9
- `e n` `editor-next`, `e s` `editor-send-stop`, `p n` `pane-next`, `t n` `pane-tab-next`, `t p` `pane-tab-prev`
- `l n` `layout-next`, `l l` `layout-list`, `l p` `plan-show`, `l a` `arrange-start`
- `s n` `scroll-next`, `s t` `scroll-top`, `s b` `scroll-bottom`, `s q` `search-quote-open`, `h` `help-toggle`, `c` `commands-toggle`

#### Scenario: The leader opens the help
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G and H
- **THEN** the entry view is open in the help layout

#### Scenario: The leader starts arrange mode
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G, L and A
- **THEN** the last row of the screen holds `ctrl+s save`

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

#### Scenario: The leader steps a tab
- **GIVEN** the client runs with the built-in keys, the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`
- **WHEN** the user presses Ctrl+G, T and N
- **THEN** the title row of `comms` shows `[comms] | all [chan-public]`

#### Scenario: The leader gives the scroll keys to the next pane
- **GIVEN** the client runs with the built-in keys and the layout of the scenario "The next output pane" of the capability terminal-client
- **WHEN** the user presses Ctrl+G, S and N
- **THEN** the cells of `[chat]` in the title row are in reverse

#### Scenario: The leader switches to a place
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`, with `alpha/aria` as the current world
- **WHEN** the user presses Ctrl+G, W and 3
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: The leader steps a tab back
- **GIVEN** the client runs with the built-in keys, the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user presses Ctrl+G, T and P
- **THEN** the title row of `comms` shows `[comms] | all chan-public [chan-weather]`
