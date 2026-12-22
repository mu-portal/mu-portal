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

#### Scenario: A tab stays
- **GIVEN** `comms` has `group = "stream"`, and its tab `chan-public` is in front with a line
- **WHEN** the user runs `/block-rename comms talk`, and then takes it back in arrange mode with a second rename and `ctrl+z`
- **THEN** after each step the pane keeps the tab, its line and its place in front

#### Scenario: The front of a stack
- **GIVEN** a stack of `main` and `main-2` with `main-2` in front
- **WHEN** the user renames `main-2`, and then `main`
- **THEN** the same pane is still in front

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

#### Scenario: A later save with no rename
- **GIVEN** two clients show `mine`, and the pane of `main-2` of the second holds a line
- **WHEN** the first renames `main-2` and then sets a size, and the second gets one configuration for both
- **THEN** the renamed pane of the second shows the line

#### Scenario: A layout that the client did not show
- **GIVEN** a client on the built-in layout `default`, and another client saved `default` as a new layout with a rename of `main`
- **WHEN** the first client later chooses that layout from `mine`
- **THEN** no pane of `mine` loses its lines

### Requirement: A renamed block joins a shared pane
The layouts in use that have an output with the same id and the same list of `worlds` share one pane. WHEN one of these layouts renames that output, the lines of the pane SHALL move to the new name. IF another layout in use already has the new name with the same list, and that pane holds a line, THEN no lines SHALL move, and the renamed block SHALL show that pane as it is. A rename that arrange mode or a failed save takes back SHALL undo what that rename did.

#### Scenario: The same rename in two layouts
- **GIVEN** `alpha/aria` uses `mine` and `beta/bryn` uses `other`, both have the output `main-2` with `worlds = ["*"]`, and its pane holds a line
- **WHEN** the user renames `main-2` to `channels` in `mine`, and then in `other`
- **THEN** the pane of `channels` shows the line for both worlds

#### Scenario: Esc after the block joined
- **GIVEN** the same two layouts, where `mine` already has the name `channels`
- **WHEN** the user renames `main-2` to `channels` in arrange mode in `other`, and presses Esc two times
- **THEN** the pane of `channels` shows the line for `alpha/aria`

## MODIFIED Requirements

### Requirement: A tab lasts until the layout on the screen changes
The tabs of a pane SHALL stay until the client stops or the layout on the screen gets a new id. WHEN the layout on the screen gets a new id by more than renames, the core SHALL drop each tab beside `all` with its lines, and the tab `all` SHALL be in front. Later lines SHALL make new tabs. WHEN a client starts, the lines that the core loads from the journal SHALL make the tabs, as new lines do.

#### Scenario: A new layout drops the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`
- **WHEN** a configuration gives the current world another layout with the same output `comms`, and the core gives a snapshot
- **THEN** the pane of `comms` has no tab beside `all`

#### Scenario: A new client makes the tabs from the journal
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `[Public] Bob: hi`, and a layout with the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** a second client starts
- **THEN** its title row of `comms` shows `[comms] | [all] chan-public`
