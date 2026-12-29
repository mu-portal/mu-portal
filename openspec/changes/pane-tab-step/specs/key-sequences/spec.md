# Spec Delta

## MODIFIED Requirements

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
