# Spec Delta

## ADDED Requirements

### Requirement: A renamed block keeps its lines
WHEN a block of the layout on the screen is renamed, its panes SHALL keep their lines, unfinished line and tabs under the new name, and an editor SHALL keep its text for each world and the input focus. WHEN the old layout comes back, after an undo, `arrange-cancel` or a failed save, they SHALL go back too.

#### Scenario: The lines stay
- **GIVEN** the pane of `main-2` shows `[Public] Bob: hi`
- **WHEN** the user renames `main-2` to `channels`
- **THEN** the pane of `channels` shows `[Public] Bob: hi`

#### Scenario: The text stays
- **GIVEN** the editor `scratch` has the input focus and holds `draft`
- **WHEN** the user runs `/block-rename scratch notes`
- **THEN** the editor `notes` holds `draft` and has the input focus

#### Scenario: A failed save
- **GIVEN** the pane of `main-2` holds a line, and the server refuses the next save
- **WHEN** the user runs `/block-rename main-2 channels`
- **THEN** the pane of `main-2` shows the line again

#### Scenario: Esc in the mode
- **GIVEN** arrange mode renamed `main-2`, which holds a line, to `channels`
- **WHEN** the user presses Esc two times
- **THEN** the pane of `main-2` shows the line

### Requirement: Other clients follow a rename
WHEN a client takes a configuration in which the server names renames of its layout, the client SHALL apply each one that it has not applied, in their order, as for its own rename.

#### Scenario: A second client
- **GIVEN** two clients show the player layout `mine`, and the pane of `main-2` of the second holds a line
- **WHEN** the first client renames `main-2` to `channels`
- **THEN** the pane of `channels` of the second client shows the line

#### Scenario: Two renames in one save
- **GIVEN** two clients show `mine` with the outputs `main-2` and `main-3`, each with a line
- **WHEN** the first client renames both in one session of arrange mode and saves
- **THEN** each renamed pane of the second client shows its own line

#### Scenario: From the shell
- **GIVEN** a client shows `mine`, and the pane of `main-2` holds a line
- **WHEN** the user runs `mu layout block-rename mine main-2 channels`
- **THEN** the pane of `channels` shows the line
