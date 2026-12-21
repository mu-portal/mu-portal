# Spec Delta

## ADDED Requirements

### Requirement: A command says which tab the client showed
With each command and each typed text, a client SHALL give the tab that it showed in front of each pane with a group, beside the values of the requirement "A command says what the client showed".

#### Scenario: The shown tabs in a snapshot
- **GIVEN** a core with the world `alpha/aria`, whose layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`, and the client ran `tab-next`
- **WHEN** the client takes a snapshot and reads what it showed from it
- **THEN** that value names the tab `chan-public` of the pane of `comms`

### Requirement: A snapshot gives the tabs of a pane
For each pane whose output has a `group`, a snapshot SHALL give its tabs in their order, with the tab `all` first. Each tab SHALL give its name, whether it is in front, and the id of a pane that holds its lines. In a pane of an output with `worlds`, each tab SHALL also give the world of its key. A client SHALL read the lines of a tab by that id, as it reads the lines of any pane. A pane of an output with no `group` SHALL give no tabs.

#### Scenario: The tabs of a pane
- **GIVEN** a core with the world `alpha/aria`, whose layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** the game sends `[Public] Bob: hi`, `[Weather] Rain` and `[Public] Ann: yo`, and the client takes a snapshot
- **THEN** the pane of `comms` gives the tabs `all`, `chan-public` and `chan-weather`, with `all` in front
- **AND** the lines of the tab `chan-public` are `[Public] Bob: hi` and `[Public] Ann: yo`

#### Scenario: A new tab gives a change
- **GIVEN** a core with the world `alpha/aria`, whose layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and a listener
- **WHEN** the game sends `[Public] Bob: hi`
- **THEN** the listener gets a change that names the pane of `comms`, and the next snapshot holds the tab `chan-public`

### Requirement: A step of a tab needs the shown tab
IF another world is the current world in the core than the client showed, if the layout on the screen has another id, or if another tab is in front of the pane than the client showed, THEN the entry `tab-next` and the command that shows a named tab SHALL change nothing, with no notice.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a pane of `group = "stream"` and two tabs beside `all`, and then a configuration gave another layout
- **WHEN** the client runs `tab-next`, or the command that shows a named tab of the first pane
- **THEN** no tab changes, and the listener gets no change from the command

#### Scenario: Two steps from one snapshot
- **GIVEN** the client showed a pane of `group = "stream"` with the tab `all` in front and two tabs beside it, and the client ran `tab-next` and took no new snapshot
- **WHEN** the client runs `tab-next` again with the same shown value
- **THEN** the first tab beside `all` stays in front

### Requirement: The entry tab-send writes a page for the tab
WHEN the client runs `tab-send` with a text, the core SHALL take the one pane on the screen whose block in front has `group = "player"`, and the tab in front of it. It SHALL write the page form of the world of that tab, with `{names}` replaced by the names of the tab joined by `, `, and `{text}` replaced by the text. It SHALL send the result to that world as a typed text, as the editor sends a line. The core SHALL check no part of the text.

#### Scenario: A reply to one person
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/tab-send see you` and presses Enter
- **THEN** the server records the player event `page Bob=see you` for `alpha/aria`
- **AND** the editor is empty

#### Scenario: A reply to two persons
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `To (Aria, Jo Ann), Bob pages: hi`, and the tab `Jo Ann+Bob` is in front
- **WHEN** the user types `/tab-send :waves` and presses Enter
- **THEN** the server records the player event `page "Jo Ann" Bob=:waves` for `alpha/aria`, because the input script `mux-page` of the type writes the list `Jo Ann, Bob` in the form of the game

#### Scenario: A reply goes to the world of the tab
- **GIVEN** the configured worlds `alpha/aria` and `beta/bryn` of the type `tinymux`, the current world is `alpha/aria`, its layout has the output `pages` with `show = ["pages"]`, `worlds = ["*"]` and `group = "player"`, the game of `beta/bryn` sent `Bob pages: hi`, and the tab `bryn:Bob` is in front
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** the server records the player event `page Bob=hi` for `beta/bryn`, and no player event for `alpha/aria`

### Requirement: The entry tab-send refuses with a reason
IF `tab-send` has no text, if no pane on the screen has a block in front with `group = "player"`, if two such panes are on the screen, if the tab `all` is in front, or if the world of the tab has no page form, THEN the core SHALL send nothing and give a warning that names the reason, and the text SHALL stay in the editor.

#### Scenario: The tab all
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `all`, the server records no player event, and the editor holds `/tab-send hi`

#### Scenario: No pane of persons
- **GIVEN** the layout `default` is in use with the fake world `alpha/aria`
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `group = "player"`, and the editor holds `/tab-send hi`

#### Scenario: Two panes of persons
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the outputs `pages` and `talk`, each with `show = ["pages"]` and `group = "player"`
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `pages` and `talk`, and the server records no player event

#### Scenario: A world with no page form
- **GIVEN** a configured world `alpha/aria` of the type `tinymux` whose game `alpha` sets `names.reply = ""`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `names.reply`, and the server records no player event

#### Scenario: No text
- **GIVEN** the tab `Bob` of a pane with `group = "player"` is in front
- **WHEN** the user types `/tab-send` and presses Enter
- **THEN** a warning line contains `tab-send`, and the server records no player event

### Requirement: The entry tab-send needs the shown tab
IF another world is the current world in the core than the client showed, if the layout on the screen has another id, or if another tab is in front of the pane than the client showed, THEN `tab-send` SHALL send nothing. A warning SHALL have the text `the tab on the screen changed first, so this command sent nothing`, and the core SHALL answer that it did not take the text.

#### Scenario: Another tab in front
- **GIVEN** the client showed the tab `Bob` in front of the pane of `group = "player"`, and then the core put the tab `Carol` in front with no new snapshot of the client
- **WHEN** the client gives the text `/tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning
