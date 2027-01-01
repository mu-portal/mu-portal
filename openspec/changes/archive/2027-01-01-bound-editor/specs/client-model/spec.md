# Spec Delta

## MODIFIED Requirements

### Requirement: The entry pane-tab-send writes a page for the tab
WHEN the client runs `pane-tab-send` with a text, the core SHALL take the output of a focused bound editor, or else the one pane on the screen whose block in front has `group = "player"`, and the tab in front of it. It SHALL write the page form of the world of that tab, with `{names}` replaced by the names of the tab joined by `, `, and `{text}` replaced by the text. It SHALL send the result to that world as a typed text, as the editor sends a line. The core SHALL check no part of the text.

#### Scenario: A reply to one person
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/pane-tab-send see you` and presses Enter
- **THEN** the server records the player event `page Bob=see you` for `alpha/aria`
- **AND** the editor is empty

#### Scenario: A reply to two persons
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `To (Aria, Jo Ann), Bob pages: hi`, and the tab `Jo Ann+Bob` is in front
- **WHEN** the user types `/pane-tab-send :waves` and presses Enter
- **THEN** the server records the player event `page "Jo Ann" Bob=:waves` for `alpha/aria`, because the input script `mux-page` of the type writes the list `Jo Ann, Bob` in the form of the game

#### Scenario: A reply goes to the world of the tab
- **GIVEN** the configured worlds `alpha/aria` and `beta/bryn` of the type `tinymux`, the current world is `alpha/aria`, its layout has the output `pages` with `show = ["pages"]`, `worlds = ["*"]` and `group = "player"`, the game of `beta/bryn` sent `Bob pages: hi`, and the tab `bryn:Bob` is in front
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** the server records the player event `page Bob=hi` for `beta/bryn`, and no player event for `alpha/aria`

#### Scenario: A bound editor picks the pane
- **GIVEN** the layout holds two outputs with `group = "player"`, `pages` and `friends`, and the editor `reply` bound to `pages`, whose tab `Bob` is in front, and `reply` has the input focus
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** the server records the player event `page Bob=hi`

### Requirement: The entry pane-tab-send refuses with a reason
IF `pane-tab-send` has no text, if no pane on the screen has a block in front with `group = "player"`, if two such panes are on the screen and the editor with the input focus is not bound, if the tab `all` is in front, if the world of the tab left the list of the worlds, or if that world has no page form, THEN the core SHALL send nothing and give a warning that names the reason, and the text SHALL stay in the editor.

#### Scenario: The tab all
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `all`, the server records no player event, and the editor holds `/pane-tab-send hi`

#### Scenario: No pane of persons
- **GIVEN** the layout `default` is in use with the fake world `alpha/aria`
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `group = "player"`, and the editor holds `/pane-tab-send hi`

#### Scenario: Two panes of persons
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the outputs `pages` and `talk`, each with `show = ["pages"]` and `group = "player"`
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `pages` and `talk`, and the server records no player event

#### Scenario: A world with no page form
- **GIVEN** a configured world `alpha/aria` of the type `tinymux` whose game `alpha` sets `names.reply = ""`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `names.reply`, and the server records no player event

#### Scenario: No text
- **GIVEN** the tab `Bob` of a pane with `group = "player"` is in front
- **WHEN** the user types `/pane-tab-send` and presses Enter
- **THEN** a warning line contains `pane-tab-send`, and the server records no player event

#### Scenario: The world of the tab left the list
- **GIVEN** the current world is `beta/bryn`, the tab `bryn:Bob` is in front of a pane with `worlds = ["*"]` and `group = "player"`, and then a list of the worlds without `beta/bryn` makes `alpha/aria` the current world
- **WHEN** the client gives the text `/pane-tab-send hi`, with what it showed before that list or after it
- **THEN** the core did not take the text, makes no call to send, and gives a warning that contains `beta/bryn`
