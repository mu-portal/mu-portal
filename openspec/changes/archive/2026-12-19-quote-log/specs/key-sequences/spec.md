# Spec Delta

## MODIFIED Requirements

### Requirement: The default sequences of the panes
By default, the panes SHALL bind these sequences, and no other:
- `leader f n` `focus-next`, `leader f p` `focus-prev` and `leader f e` `editor-next`
- `leader w c` `connect`, `leader w d` `disconnect` and `leader w s` `send-stop`
- `leader p n` `pane-next`
- `leader l n` `layout-next`, `leader l l` `layout-list`, `leader l p` `layout-plan` and `leader l a` `arrange`
- `leader s t` `scroll-top`, `leader s b` `scroll-bottom` and `leader s q` `quote`
- `leader h` `help` and `leader c` `commands`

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
- **GIVEN** the client runs with the built-in keys and the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+G, S and Q
- **THEN** a modal with the title `Search` shows, and the top row of its frame holds `IC lines`

#### Scenario: The leader stops a send
- **GIVEN** the client runs with the built-in keys and the fake world `alpha/aria` in focus, and no paced send runs
- **WHEN** the user presses Ctrl+G, W and S
- **THEN** a warning line holds `no send runs for alpha/aria`
