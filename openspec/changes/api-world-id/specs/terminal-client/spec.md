# Spec Delta

## ADDED Requirements

### Requirement: The screen follows a rename of a world
WHEN a list gives a shown world another name, the client SHALL show the new name on the tab and on each label of that world, and SHALL keep its lines, the text of its editor and its history. The client SHALL show no id of a world.

#### Scenario: A renamed world keeps its screen
- **GIVEN** the client shows `alpha/aria` as the current world, its pane holds the line `hello`, and its editor holds `draft`
- **WHEN** a list gives that world the name `alpha/cara`
- **THEN** the screen shows a tab of `alpha/cara` and no tab of `alpha/aria`, the line `hello`, and `draft` in the editor

#### Scenario: A rename by a verb while a client is attached
- **GIVEN** `mu client` shows the disconnected worlds `alpha/aria` and `beta/bryn`, and the pane of `alpha/aria` holds the line `hello`
- **WHEN** the user runs `mu world rename alpha/aria alpha/cara` in another terminal, and then makes `alpha/cara` the current world
- **THEN** the screen shows a tab of `alpha/cara` and no tab of `alpha/aria`, and it shows the line `hello`

### Requirement: The screen keeps a world whose name gets another id
WHEN the core moves a shown world to another id, the client SHALL keep the tab of that world, its place as the current world and the text of its editor.

#### Scenario: A world with another id keeps its typed text
- **GIVEN** the client shows `alpha/aria` as the current world, and its editor holds `draft`
- **WHEN** a Reset comes, and then a list gives `alpha/aria` another id
- **THEN** the screen shows the tab of `alpha/aria` as the current world, and `draft` in the editor
