# Spec Delta

## MODIFIED Requirements

### Requirement: The default sequences of the panes
By default, the panes SHALL bind these sequences, and no other:
- `leader f n` `focus-next`, `leader f p` `focus-prev` and `leader f e` `editor-next`
- `leader w c` `connect` and `leader w d` `disconnect`
- `leader p n` `pane-next`
- `leader l n` `layout-next`, `leader l l` `layout-list`, `leader l p` `layout-plan` and `leader l a` `arrange`
- `leader s t` `scroll-top` and `leader s b` `scroll-bottom`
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
