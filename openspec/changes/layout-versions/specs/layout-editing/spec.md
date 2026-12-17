# Spec Delta

## ADDED Requirements

### Requirement: A change of an older layout is not saved
IF the server holds another version of a player layout than the one that a save started from, THEN the client SHALL show the warning `the layout <name> changed on the server first, so this change is not saved`. The screen SHALL then show the layout of the server. The client SHALL NOT make the change again by itself.

#### Scenario: A hand edit came first
- **GIVEN** `mu client --device laptop` shows the player layout `mine` with the lines `output`, `tabs above main` and `editor below main`, and then the user writes only `output` and `editor below main` to the file and runs no reload
- **WHEN** the user of the client runs the command `/place output as side right of main`
- **THEN** the screen shows a warning that contains `the layout mine changed on the server first`
- **AND** the screen shows no tabs and no pane `side`, and the file holds the two lines of the user

#### Scenario: The change again
- **GIVEN** the client of the scenario "A hand edit came first", after the screen shows no tabs
- **WHEN** the user runs the same command again
- **THEN** the file holds the two lines of the user and the line `output as side right of main`

#### Scenario: The layout is gone
- **GIVEN** `mu client --device laptop` shows the player layout `mine`, and then the user deletes its file and runs no reload
- **WHEN** the user of the client runs the command `/pane hide tabs`
- **THEN** the screen shows a warning that contains `mine`, and the layout `default`
- **AND** the file does not exist

### Requirement: A new layout with a taken name waits for a confirmation
IF a save makes a new layout, and a layout with that name exists on the server, THEN the server SHALL keep that layout and the choice of the device. The client SHALL put its layouts back, and SHALL show the warning `a layout named <name> exists. Do the same again to replace it, or use /layout save <name>`. This SHALL hold for a change of a built-in layout, and for `/layout save` with a name that is not the one of the layout on the screen.

#### Scenario: A change of a built-in layout
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows the tabs, and a warning that contains `a layout named laptop exists`
- **AND** `clients/layouts/laptop.toml` still holds its two lines, and no file `clients/devices/laptop.toml` exists

#### Scenario: A save under a taken name
- **GIVEN** the server has the layout file `evening`, and the client shows the layout `default`
- **WHEN** the user runs the command `/layout save evening`
- **THEN** a warning contains `a layout named evening exists`, and the file is as before
- **AND** the layout of the screen is still `default`

#### Scenario: A save under the name on the screen
- **GIVEN** the client shows the player layout `evening`
- **WHEN** the user runs the command `/layout save evening`
- **THEN** the server takes the save, and no warning comes

#### Scenario: The end of arrange mode
- **GIVEN** the server has the layout file `laptop`, the client of the device `laptop` shows `default`, and arrange mode is on with a moved block
- **WHEN** the user presses Enter
- **THEN** arrange mode is off, the layout `default` holds its own lines, and the warning names `laptop`

### Requirement: The same save again replaces the layout
WHEN the next save after that warning has the same name, the same content and the same choice, the client SHALL replace the layout that exists. IF another save or another choice of a layout comes between the two, THEN the next save SHALL wait for a confirmation again. IF the layout that exists changed after the warning, THEN the server SHALL keep it, and the warning SHALL come again.

#### Scenario: The same change again
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/pane hide tabs` on the layout `default`
- **WHEN** the user runs the command `/pane hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: The same name with another content
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/pane hide tabs` on the layout `default`
- **WHEN** the user runs the command `/pane hide statusline`
- **THEN** the layout `laptop` is as before, and the warning comes again

#### Scenario: A choice in between
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/pane hide tabs` on the layout `default`
- **WHEN** the user runs the command `/layout use default` and then the command `/pane hide tabs` again
- **THEN** the layout `laptop` is as before, and the warning comes again

#### Scenario: The layout changed after the warning
- **GIVEN** the client warned that the layout `laptop` exists, and then another device saved another content of `laptop`
- **WHEN** the user makes the same change again
- **THEN** the layout `laptop` has the content of the other device, and the warning comes again
- **AND** the same change a third time replaces it

### Requirement: A choice that fails changes nothing on the screen
IF the server does not take a choice of a layout, THEN the client SHALL show a warning with the reason and SHALL ask the server for its configuration again. It SHALL leave the layout on the screen, and SHALL still send each save and each choice that waits.

#### Scenario: A refused choice with a save behind it
- **GIVEN** the client shows the player layout `mine`, the command `/layout use evenig` runs, and a save of `mine` waits
- **WHEN** the server refuses the choice
- **THEN** a warning holds the reason, and the layout on the screen holds the change that waits
- **AND** the client sends the save

### Requirement: The saves of one client go in their order
The client SHALL send its saves and its choices of a layout to the server one after the other, in the order in which the user made them. Each save of a player layout SHALL name the version that the last save of that layout gave. IF the server does not take a save, THEN the client SHALL drop each save that waits, and SHALL still send each choice that waits. One warning SHALL come for the save and the dropped ones.

#### Scenario: Two quick changes
- **GIVEN** the client shows the player layout `mine`
- **WHEN** the user runs two commands that change `mine` before the server answers the first save
- **THEN** the client sends the second save after that answer, with the version of that answer
- **AND** `clients/layouts/mine.toml` holds both changes

#### Scenario: Two quick changes of a built-in layout
- **GIVEN** the client of the device `laptop` shows the layout `default`, and no layout `laptop` exists
- **WHEN** the user runs two commands that change the layout before the server answers the first save
- **THEN** the first save names no version, and the second one names the version of the first answer
- **AND** no warning comes

#### Scenario: A choice after a change
- **GIVEN** the client shows the player layout `mine`
- **WHEN** the user changes the layout and runs `/layout use default` before the server answers the save
- **THEN** the client sends the choice after that answer

#### Scenario: A refusal with a save and a choice behind it
- **GIVEN** a save runs, and one more save and one choice of the layout `bare` wait
- **WHEN** the server does not take the save that runs
- **THEN** the client sends the choice and does not send the save that waited
- **AND** one warning comes

#### Scenario: A change in another world
- **GIVEN** `alpha/aria` and `beta/bryn` each have an entry that names the layout `mine`
- **WHEN** the user changes the layout in `alpha/aria`, moves the focus to `beta/bryn` and changes the layout there before the server answers
- **THEN** the second save holds both changes

## MODIFIED Requirements

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and Enter in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout if its name is free, and SHALL set the choice in use to that layout in the device layer.

#### Scenario: A command that changes nothing
- **GIVEN** the layout `default` is in use on the device `laptop`
- **WHEN** the user runs the command `/place tabs above main`
- **THEN** the client asks the server for no save, and the layout in use is still `default`

#### Scenario: A drag back to its start
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags the divider 10 columns to the left and back to its start, and releases
- **THEN** the client asks the server for no save, and the plan holds the same five lines

#### Scenario: A save from a built-in layout
- **GIVEN** `clients/` holds no layout, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"` with the source `clients/devices/laptop.toml`

#### Scenario: A save to a player layout
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and `clients/layouts/mine.toml` holds the lines `output` and `editor below main`
- **WHEN** the user of `mu client --device laptop` runs the command `/place tabs at top`
- **THEN** `clients/layouts/mine.toml` holds three lines, and the last is `tabs at top`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: A second client gets the change
- **GIVEN** two clients show the player layout `mine`
- **WHEN** the user of the first client runs the command `/pane hide tabs`
- **THEN** the second client shows no tabs

### Requirement: A failed save puts the layout of the server back
If the server refuses a save or does not answer, the client SHALL show a notice with the reason. It SHALL put back the layouts that its last configuration gave, with each later save that the server took. It SHALL then ask the server for its configuration again. So the screen shows what the server holds, and the next change saves as a first change does.

#### Scenario: The server refuses
- **GIVEN** `clients/devices/laptop.toml` holds `echo = `, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows a warning line that contains `clients/devices/laptop.toml`
- **AND** the screen shows the tabs again, and `clients/layouts/laptop.toml` does not exist

#### Scenario: The last good layout comes back
- **GIVEN** the client took the layout `default`, and then a configuration whose layout it cannot read, so `default` stayed
- **WHEN** a save of `/pane hide tabs` fails
- **THEN** the layout in use is `default` with its four lines, and the notice of the bad layout shows one time

#### Scenario: A change after a failed save
- **GIVEN** the layout `default` is in use on the device `laptop`, and a save of `/pane hide tabs` failed
- **WHEN** the user runs the command `/pane hide tabs` again
- **THEN** the client asks the server to save the layout `laptop`, and to set the field `layout` of the device to it

#### Scenario: A refusal after a save that the server took
- **GIVEN** the client shows the player layout `mine`, the server took a save that hid the tabs, and the client has no newer configuration yet
- **WHEN** the next save of the client fails
- **THEN** the layout on the screen is the one of the save that the server took, with no tabs

### Requirement: The layout commands choose and name a layout
`/layout use <name>` SHALL set the field `layout` of the device layer. `/layout save <name>` SHALL save the layout on the screen under that name if the name is free, and SHALL set the choice in use to it. `/layout list` SHALL show the name of each layout. The entry `layout-next` SHALL set the choice in use to the next layout in the order of the names, and after the last the first. An unknown name and the name of a built-in layout in a save SHALL give a notice and change nothing.

#### Scenario: Use a built-in layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the layout `bare`
- **WHEN** the user runs the command `/layout use default`
- **THEN** the bottom row is the statusline
- **AND** `mu config show --device laptop` holds `layout = "default"`

#### Scenario: Save under a name
- **GIVEN** `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout save evening`
- **THEN** `clients/layouts/evening.toml` holds the lines of `default`

#### Scenario: A save over a built-in name
- **GIVEN** `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout save default`
- **THEN** the screen shows a warning line that contains `default`
- **AND** no file `clients/layouts/default.toml` exists
