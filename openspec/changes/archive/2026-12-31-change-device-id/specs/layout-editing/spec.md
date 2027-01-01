## MODIFIED Requirements

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and `arrange-save` in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout if its name is free, and SHALL set the choice in use to that layout in the device layer.

#### Scenario: A command that changes nothing
- **GIVEN** the layout `default` is in use on the device `laptop`
- **WHEN** the user runs the command `/block-place tabs above main`
- **THEN** the client asks the server for no save, and the layout in use is still `default`

#### Scenario: A drag back to its start
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags the divider 10 columns to the left and back to its start, and releases
- **THEN** the client asks the server for no save, and the plan holds the same five lines

#### Scenario: A save from a built-in layout
- **GIVEN** `clients/` holds no layout, and `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: A save to a player layout
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and `clients/layouts/mine.toml` holds the lines `output` and `editor below main`
- **WHEN** the user of `mu client` on the device `laptop` runs the command `/block-place tabs at top`
- **THEN** `clients/layouts/mine.toml` holds three lines, and the last is `tabs at top`
- **AND** no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: A second client gets the change
- **GIVEN** two clients show the player layout `mine`
- **WHEN** the user of the first client runs the command `/block-hide tabs`
- **THEN** the second client shows no tabs

### Requirement: A failed save puts the layout of the server back
If the server refuses a save or does not answer, the client SHALL show a notice with the reason. It SHALL put back the layouts that its last configuration gave, with each later save that the server took. It SHALL then ask the server for its configuration again. So the screen shows what the server holds, and the next change saves as a first change does.

#### Scenario: The server refuses
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `echo = `, and `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows a warning line that contains `clients/devices/<id of laptop>.toml`
- **AND** the screen shows the tabs again, and `clients/layouts/laptop.toml` does not exist

#### Scenario: The last good layout comes back
- **GIVEN** the client took the layout `default`, and then a configuration whose layout it cannot read, so `default` stayed
- **WHEN** a save of `/block-hide tabs` fails
- **THEN** the layout in use is `default` with its four lines, and the notice of the bad layout shows one time

#### Scenario: A change after a failed save
- **GIVEN** the layout `default` is in use on the device `laptop`, and a save of `/block-hide tabs` failed
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** the client asks the server to save the layout `laptop`, and to set the field `layout` of the device to it

#### Scenario: A refusal after a save that the server took
- **GIVEN** the client shows the player layout `mine`, the server took a save that hid the tabs, and the client has no newer configuration yet
- **WHEN** the next save of the client fails
- **THEN** the layout on the screen is the one of the save that the server took, with no tabs

### Requirement: The layout commands choose and name a layout
`/layout-use <name>` SHALL set the field `layout` of the device layer. `/layout-save <name>` SHALL save the layout on the screen under that name if the name is free, and SHALL set the choice in use to it. `/layout-list` SHALL show the name of each layout. The entry `layout-next` SHALL set the choice in use to the next layout in the order of the names, and after the last the first. An unknown name and the name of a built-in layout in a save SHALL give a notice and change nothing.

#### Scenario: Use a built-in layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the layout `bare`
- **WHEN** the user runs the command `/layout-use default`
- **THEN** the bottom row is the statusline
- **AND** `mu config show --device laptop` holds `layout = "default"`

#### Scenario: Save under a name
- **GIVEN** `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** `clients/layouts/evening.toml` holds the lines of `default`

#### Scenario: A save over a built-in name
- **GIVEN** `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout-save default`
- **THEN** the screen shows a warning line that contains `default`
- **AND** no file `clients/layouts/default.toml` exists

### Requirement: The name of a layout saved from a built-in layout
If the field `layout` is the choice in use, the new layout SHALL have the name of the device. If an entry of `[world-layouts]` is the choice in use, the name SHALL have three parts: the device name, then `.`, then the key of the entry. Each `/` of the key SHALL become `.`. If that name is not a good name of a layout file, the client SHALL NOT save. Such a name has more than 64 characters, is the name of a built-in layout, or is `.` or `..`. It SHALL show a notice that names `/layout-save`.

#### Scenario: A save from the built-in layout of one world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user of `mu client` on the device `laptop` runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop.alpha.aria.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` with the source `clients/devices/<id of laptop>.toml`
- **AND** it holds `layout = "default"` with the source `default`

#### Scenario: The other world keeps its layout
- **GIVEN** the client of the scenario "A save from the built-in layout of one world", after the command
- **WHEN** the user runs the entry `world-next`
- **THEN** row 1 shows the tab `[beta/bryn]`

#### Scenario: A name that is too long
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and the device name of the client has 60 characters
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout-save`
- **AND** the directory `clients/layouts` holds no file

#### Scenario: A device with a built-in name
- **GIVEN** the device name of the client is `default`, and the client shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout-save`
- **AND** the directory `clients/layouts` holds no file

### Requirement: The layout-use-world and layout-forget commands set the layout of one world
`/layout-use-world <name>` SHALL set the entry of the current world in `[world-layouts]` of the device layer, and the client SHALL draw that layout. `/layout-forget` SHALL remove that entry. `layout-forget` SHALL take no argument. With no current world, and for an unknown name, each command SHALL give a notice and change nothing. If an entry is the choice in use, `/layout-use` SHALL also show a notice that names `/layout-forget`.

#### Scenario: A layout for this world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `mu client` on the device `laptop` shows the fake worlds `alpha/aria` and `beta/bryn` with the layout `default`, and `alpha/aria` is the current world
- **WHEN** the user runs the command `/layout-use-world bare`
- **THEN** row 1 shows no tab
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: Remove the layout of this world
- **GIVEN** the client of the scenario "A layout for this world", after the command
- **WHEN** the user runs the command `/layout-forget`
- **THEN** row 1 shows `[alpha/aria]`
- **AND** `mu config show --device laptop` holds no line that starts with `world-layouts`

#### Scenario: No world in focus
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` on a server with no world
- **WHEN** the user runs the command `/layout-use-world bare`
- **THEN** the screen shows a warning line that contains `world`
- **AND** no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: An unknown layout for this world
- **GIVEN** `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-use-world gone`
- **THEN** the screen shows a warning line that contains `gone`
- **AND** no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: The old command is unknown
- **GIVEN** `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-here bare`
- **THEN** the screen shows a warning line that contains `layout-here`
- **AND** no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: A use behind an entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-use default`
- **THEN** `mu config show --device laptop` holds `layout = "default"` with the source `clients/devices/<id of laptop>.toml`
- **AND** the screen shows a warning line that contains `/layout-forget`
- **AND** row 1 shows no tab

#### Scenario: The next layout of a world entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, the server holds only the layout file `bare`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the entry `layout-next`
- **THEN** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` and `layout = "default"`

### Requirement: A change of an older layout is not saved
IF the server holds another version of a player layout than the one that a save started from, THEN the client SHALL show the warning `the layout <name> changed on the server first, so this change is not saved`. The screen SHALL then show the layout of the server. The client SHALL NOT make the change again by itself.

#### Scenario: A hand edit came first
- **GIVEN** `mu client` on the device `laptop` shows the player layout `mine` with the lines `output`, `tabs above main` and `editor below main`, and then the user writes only `output` and `editor below main` to the file and runs no reload
- **WHEN** the user of the client runs the command `/block-place output as side right of main`
- **THEN** the screen shows a warning that contains `the layout mine changed on the server first`
- **AND** the screen shows no tabs and no pane `side`, and the file holds the two lines of the user

#### Scenario: The change again
- **GIVEN** the client of the scenario "A hand edit came first", after the screen shows no tabs
- **WHEN** the user runs the same command again
- **THEN** the file holds the two lines of the user and the line `output as side right of main`

#### Scenario: The layout is gone
- **GIVEN** `mu client` on the device `laptop` shows the player layout `mine`, and then the user deletes its file and runs no reload
- **WHEN** the user of the client runs the command `/block-hide tabs`
- **THEN** the screen shows a warning that contains `mine`, and the layout `default`
- **AND** the file does not exist

### Requirement: A new layout with a taken name waits for a confirmation
IF a save makes a new layout, and a layout with that name exists on the server, THEN the server SHALL keep that layout and the choice of the device. The client SHALL put its layouts back, and SHALL show the warning `a layout named <name> exists. Do the same again to replace it, or use /layout-save <name>`. This SHALL hold for a change of a built-in layout, and for `/layout-save` with a name that is not the one of the layout on the screen.

#### Scenario: A change of a built-in layout
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows the tabs, and a warning that contains `a layout named laptop exists`
- **AND** `clients/layouts/laptop.toml` still holds its two lines, and no file `clients/devices/<id of laptop>.toml` exists

#### Scenario: A save under a taken name
- **GIVEN** the server has the layout file `evening`, and the client shows the layout `default`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** a warning contains `a layout named evening exists`, and the file is as before
- **AND** the layout of the screen is still `default`

#### Scenario: A save under the name on the screen
- **GIVEN** the client shows the player layout `evening`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** the server takes the save, and no warning comes

#### Scenario: The end of arrange mode
- **GIVEN** the server has the layout file `laptop`, the client of the device `laptop` shows `default`, and arrange mode is on with a moved block
- **WHEN** the user presses Ctrl+S
- **THEN** arrange mode is off, the layout `default` holds its own lines, and the warning names `laptop`

### Requirement: Before the warning, a choice counts and a save does not
The server refuses a first save whose name is taken, and the client then warns. A choice that the user makes after the first save and before its warning shows SHALL count as one between the first save and the next one, so the next save SHALL wait for a confirmation again. A save that the user makes in that time is dropped and SHALL NOT count.

#### Scenario: A choice before the warning shows
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client` on the device `laptop` shows the layout `default`
- **AND** the user ran the command `/block-hide tabs`, then ran `/layout-use default` before the server answered, and then got the warning `a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** the same warning comes again
- **AND** `clients/layouts/laptop.toml` still holds its two lines

#### Scenario: A save before the warning shows
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client` on the device `laptop` shows the layout `default`
- **AND** the user ran the command `/block-hide tabs`, then ran `/block-hide statusline` before the server answered, and then got the warning `a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
