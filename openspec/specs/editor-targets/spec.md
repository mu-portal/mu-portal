# editor-targets Specification

## Purpose

Defines an editor bound to an output of pages: its target, what it sends, its label, and the history and unsent text of each conversation.

## Requirements

### Requirement: A bound editor takes the tab in front as its target
WHERE the table of an editor binds it to an output with `group = "player"`, the target of that editor SHALL be the conversation of the tab in front of that output, also while another block hides the output. IF the layout places no such output, THEN the editor SHALL have no target.

#### Scenario: The target follows a click
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the output `pages` with `show = ["pages"]` and `group = "player"` and the editor `reply` bound to `pages`, whose game sent `Bob pages: hi` and `Joe pages: yo`, and the tab `Bob` is in front
- **WHEN** the user clicks the tab `Joe`
- **THEN** the line below `reply` holds `to Joe`

#### Scenario: A hidden output keeps the target
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the output `pages` with `group = "player"`, the output `talk` in the same stack, and the editor `reply` bound to `pages`, and the tab `Bob` of `pages` is in front
- **WHEN** the user clicks `talk` in the title row, types `yes` in `reply` and presses Enter
- **THEN** the server records the player event `page Bob=yes` for `alpha/aria`

#### Scenario: No output of the binding
- **GIVEN** the layout in use binds the editor `reply` to `pages`, and no line of its plan places `pages`
- **WHEN** the user starts `mu client`
- **THEN** the line below `reply` holds `no target`

### Requirement: A bound editor sends a page to its target
WHEN a send key runs in a bound editor whose target is a conversation, the core SHALL write the page form of the world of that tab, with the names of the tab and the text, and send it to that world. A leading `/` SHALL still mean a client command, and a leading `//` page text that starts with `/`.

#### Scenario: A reply to one person
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the output `pages` with `group = "player"` and the editor `reply` bound to `pages`, and the tab `Bob` is in front
- **WHEN** the user types `yes, one moment` in `reply` and presses Enter
- **THEN** the server records the player event `page Bob=yes, one moment` for `alpha/aria`, and `reply` is empty

#### Scenario: A pose
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Joe` is in front
- **WHEN** the user types `:jumps up and down` in `reply` and presses Enter
- **THEN** the server records the player event `page Joe=:jumps up and down` for `alpha/aria`

#### Scenario: A semipose
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types `;'s hand raises` in `reply` and presses Enter
- **THEN** the server records the player event `page Bob=;'s hand raises` for `alpha/aria`

#### Scenario: A semipose on an Evennia game
- **GIVEN** the current world is a configured world `alpha/aria` of the type `evennia`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types `;'s hand raises` in `reply` and presses Enter
- **THEN** the server records the player event `page Bob = :'s hand raises` for `alpha/aria`

#### Scenario: A reply to two persons
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the output `pages` with `group = "player"` and the editor `reply` bound to `pages`, and the tab `Jo Ann+Bob` is in front
- **WHEN** the user types `:waves` in `reply` and presses Enter
- **THEN** the server records the player event `page "Jo Ann" Bob=:waves` for `alpha/aria`

#### Scenario: A client command in a bound editor
- **GIVEN** the current world is a configured world `alpha/aria`, whose editor `reply` is bound to an output of pages, and the tab `Bob` is in front
- **WHEN** the user types `/search-open dragon` in `reply` and presses Enter
- **THEN** the search view opens, and the server records no player event

#### Scenario: A text with two slashes
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to an output of pages, and the tab `Bob` is in front
- **WHEN** the user types `//me waves` in `reply` and presses Enter
- **THEN** the server records the player event `page Bob=/me waves`

#### Scenario: A world with no page form
- **GIVEN** the current world is a configured world `alpha/aria` whose game sets `names.reply = ""`, whose editor `reply` is bound to an output of pages, and the tab `Bob` is in front
- **WHEN** the user types `hi` in `reply` and presses Enter
- **THEN** the server records no player event, a warning line names `alpha/aria`, and `reply` holds `hi`

### Requirement: A page command goes as typed
IF the first line of the text of a bound editor starts with `p` or `page`, a space, one or more names and `=`, THEN a send key SHALL send it as typed, on any tab, and SHALL add no name of the tab.

#### Scenario: A page for another person
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Joe` is in front
- **WHEN** the user types `p bob=hi` in `reply` and presses Enter
- **THEN** the server records the player event `p bob=hi`, and no player event that starts with `page Joe`

#### Scenario: An equals sign on the second line
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types `page 3 is good`, a line break and `x=1` in `reply`, and presses Enter
- **THEN** the server records the player event `page Bob=page 3 is good%rx=1`

#### Scenario: A page command on the tab all
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `page bob=hi` in `reply` and presses Enter
- **THEN** the server records the player event `page bob=hi`

### Requirement: The send keys keep their line breaks
`editor-send` in a bound editor SHALL send the whole text as one page, with each line break as the line break of the world. `editor-send-lines` SHALL send one page for each line. On the tab `all`, and for a page command, each of those pages SHALL go to the names of the first line. IF the text is empty or holds only white space, THEN a send key SHALL send nothing. `editor-send-lines` SHALL send no page for a blank line.

#### Scenario: One page with breaks
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types `one`, two line breaks and `two` in `reply`, and presses Enter
- **THEN** the server records the player event `page Bob=one%r%rtwo`

#### Scenario: A page for each line
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types `one`, a line break and `two` in `reply`, and presses Alt+Enter
- **THEN** the server records the player events `page Bob=one` and then `page Bob=two`

#### Scenario: A blank text
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types a space and two line breaks in `reply`, and presses Enter
- **THEN** the server records no player event

#### Scenario: A blank line between two pages
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Bob` is in front
- **WHEN** the user types `one`, two line breaks and `two` in `reply`, and presses Alt+Enter
- **THEN** the server records the player events `page Bob=one` and then `page Bob=two`, and no other one

#### Scenario: A page for each line of a new page
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `Jo=one`, a line break and `two` in `reply`, and presses Alt+Enter
- **THEN** the server records the player events `page Jo=one` and then `page Jo=two`

#### Scenario: A page command of two lines
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `Joe` is in front
- **WHEN** the user types `p bob=one`, a line break and `two` in `reply`, and presses Alt+Enter
- **THEN** the server records the player events `p bob=one` and then `page bob=two`, and no line `two`

### Requirement: A returned page goes back to its conversation
WHEN the server refuses or loses pages that a bound editor sent, the lines of the typed text that did not go SHALL go back to the unsent text of its conversation, as typed, with a line break between two lines. The first of them SHALL start with the names that the typed text had. IF a line that goes back to a conversation is itself a page command, THEN it SHALL go back as `/pane-tab-send` and the line. No other editor SHALL take a page line.

#### Scenario: A refused page
- **GIVEN** `Bob` paged `alpha/aria`, whose world is then disconnected, and an editor `reply` bound to the output `pages` has the tab `Bob` in front
- **WHEN** the user types `yes` in `reply` and presses Enter
- **THEN** `reply` holds `yes` on the tab `Bob`, and no other editor holds `page Bob=yes`

#### Scenario: A new page lost halfway
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `Jo=one`, a line break and `two` in `reply`, presses Alt+Enter, and the world disconnects after the game took `page Jo=one`
- **THEN** `reply` holds `Jo=two`, and no editor holds `page Jo=two`

#### Scenario: A refused page command
- **GIVEN** `reply` is bound with the tab `Bob` of `alpha/aria` in front, and that world is disconnected
- **WHEN** the user types `/pane-tab-send p al=hi` in `reply` and presses Enter
- **THEN** `reply` holds `/pane-tab-send p al=hi` on the tab `Bob`

### Requirement: A bound send needs the shown tab
IF the layout on the screen has another id than the client showed, or another tab is in front of the output of a bound editor than the client showed, THEN a send key in that editor SHALL send nothing, give the warning `the tab on the screen changed first, so this command sent nothing`, and keep the text.

#### Scenario: Another tab came to the front
- **GIVEN** the client showed the line `to Bob` below `reply`, which holds `yes`, and then the core put the tab `Joe` in front with no new snapshot of the client
- **WHEN** the client sends the text of `reply` with what it showed
- **THEN** the core makes no call to send, the warning comes, and `reply` holds `yes`

### Requirement: The tab all starts a new page
WHILE the tab `all` is in front of the output of a bound editor, or that output has no tab yet, a send key SHALL read the text as `<names>=<text>`, with the names and the `=` on the first line, with a comma between two names, and send it as a page of the current world. IF the text has no `=`, no name, no text or a name that starts with `:` or `;`, THEN the core SHALL send nothing, give a warning that holds `name=text`, and keep the text. The tab `all` SHALL stay in front.

#### Scenario: A new page
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `Jo=meet at the inn` in `reply` and presses Enter
- **THEN** the server records the player event `page Jo=meet at the inn`, and the tab `all` is still in front

#### Scenario: A new page to two persons
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to an output of pages with no tab yet
- **WHEN** the user types `Jo Ann, Bob=hi` in `reply` and presses Enter
- **THEN** the server records the player event `page "Jo Ann" Bob=hi`

#### Scenario: A new page with a pose
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `Joe=:jumps up and down` in `reply` and presses Enter
- **THEN** the server records the player event `page Joe=:jumps up and down` for `alpha/aria`

#### Scenario: A pose with no name
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `:smiles =)` in `reply` and presses Enter
- **THEN** the server records no player event, a warning line holds `name=text`, and `reply` holds `:smiles =)`

#### Scenario: An equals sign after the first line
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to the output `pages` with `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `Jo`, a line break and `x=1` in `reply`, and presses Enter
- **THEN** the server records no player event, a warning line holds `name=text`, and `reply` keeps the text

#### Scenario: No name
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose editor `reply` is bound to an output of pages, and the tab `all` is in front
- **WHEN** the user types `look` in `reply` and presses Enter
- **THEN** the server records no player event, a warning line holds `name=text`, and `reply` holds `look`

### Requirement: A bound editor with no target sends nothing
WHILE a bound editor has no target, a send key SHALL send no line, SHALL give a warning that holds `no target`, and SHALL keep the text. A client command SHALL still run.

#### Scenario: Enter with no target
- **GIVEN** the current world is the fake world `alpha/aria`, and the layout in use binds the editor `reply` to `pages`, which no line of the plan places
- **WHEN** the user types `secret` in `reply` and presses Enter
- **THEN** the server records no player event, a warning line holds `no target`, and `reply` holds `secret`

### Requirement: The label names the target
The client SHALL show the label of a bound editor at the left end of the line below it, with one blank cell on each side and one cell of the line to its left. It SHALL read `to <tab name>` for a conversation, `no target · name=text starts a page` for the tab `all`, and `no target` for none. It SHALL take its cells before the counts.

#### Scenario: The line of a bound editor
- **GIVEN** an editor `reply` is bound to an output of pages whose tab `Bob` is in front, in a terminal of 120 columns
- **WHEN** the user types `yes` in `reply`
- **THEN** the line below `reply` starts with `─ to Bob ─` and ends with ` 3 chars · 1 word · 1 line · <1% of 1 MiB ─`

#### Scenario: The tab all
- **GIVEN** an editor `reply` 60 columns wide is bound to an output of pages whose tab `Bob` is in front
- **WHEN** the user clicks the tab `all`
- **THEN** the line below `reply` holds `no target · name=text starts a page`

### Requirement: A long label still counts the persons
IF the label of a conversation with several names does not fit, THEN it SHALL read `to <first name>+<n>`, where `<n>` counts the other names. A label that still does not fit SHALL end with `…`.

#### Scenario: A long group of names
- **GIVEN** an editor `reply` 20 columns wide is bound to an output of pages whose tab `Bartholomew+Anastasia+Bob` is in front
- **WHEN** the client draws the screen
- **THEN** the line below `reply` holds `to Bartholomew+2`

### Requirement: Each conversation has its own unsent text
The unsent text of a bound editor SHALL belong to its target: a conversation, the tab `all`, or no target. WHEN the target changes, for any reason, the editor SHALL keep the text for the old target and show the text for the new one. WHEN a binding comes or goes, the editor SHALL NOT show the text of the other kind.

#### Scenario: A step to another tab and back
- **GIVEN** an editor `reply` bound to an output of pages holds `yes, one mom` while the tab `Bob` is in front, and nothing was typed for `Joe`
- **WHEN** the user clicks the tab `Joe`, and then the tab `Bob`
- **THEN** `reply` is empty on `Joe`, and holds `yes, one mom` again on `Bob`

#### Scenario: The binding goes
- **GIVEN** an editor `reply` bound to the output `pages` holds `secret` for the tab `Bob`
- **WHEN** the user runs `/editor-set reply to none` from another editor
- **THEN** `reply` does not hold `secret`
- **AND** after `/editor-set reply to pages`, `reply` holds `secret` while the tab `Bob` is in front

### Requirement: A tab with unsent text shows a mark
WHILE a bound editor holds unsent text for a tab that is not in front of its output, the title row SHALL show the draft mark, `~` by default, after the name of that tab.

#### Scenario: A waiting reply
- **GIVEN** an editor `reply` bound to an output of pages holds `yes, one mom` while the tab `Bob` is in front
- **WHEN** the user clicks the tab `Joe`
- **THEN** the title row holds `Bob~`, and holds `[Joe]` with no `~`

#### Scenario: The mark after a restart
- **GIVEN** an editor `reply` bound to an output of pages holds the saved draft `yes` for the tab `Bob`
- **WHEN** the user quits, starts `mu client` again and visits no tab of `pages`
- **THEN** the title row holds `Bob~`

#### Scenario: The mark goes with the text
- **GIVEN** the title row holds `Bob~` for the unsent text of the editor `reply`
- **WHEN** the user clicks the tab `Bob` and deletes the whole text, and then clicks the tab `Joe`
- **THEN** the title row holds `Bob` with no `~`

### Requirement: Each conversation has its own history
The text that a bound editor sends or runs SHALL go into the history of its target, as the editor held it. Up, Down and the history search of a bound editor SHALL take only that history. An editor with no binding SHALL NOT offer them. The page line SHALL go into no history, and neither SHALL a text run with no target, and neither SHALL a command from an editor whose layout or tab changed after the client showed it.

#### Scenario: Up in the conversation
- **GIVEN** the user sent `yes` from the editor `reply` while the tab `Bob` was in front, and then `sure` while the tab `Joe` was in front
- **WHEN** the user clicks the tab `Bob` and presses Up in `reply`
- **THEN** `reply` holds `yes`

#### Scenario: The same text to two persons
- **GIVEN** the user sent `yes` from the editor `reply` while the tab `Bob` was in front, and then `yes` while the tab `Joe` was in front
- **WHEN** the user presses Up in `reply`, then clicks the tab `Bob` and presses Up
- **THEN** `reply` holds `yes` each time

#### Scenario: A walk stays with its conversation
- **GIVEN** the user sent `yes` to `Bob` from `reply`, typed `half` in `reply` with the tab `Bob` in front, and pressed Up
- **WHEN** the user clicks the tab `Joe` and presses Down
- **THEN** `reply` is empty

#### Scenario: A command with no target
- **GIVEN** an editor `reply` is bound to `pages`, which no line of the plan places, and the user ran `/search-open dragon` from `reply`
- **WHEN** the user presses Up in the main editor, which has no binding
- **THEN** the main editor does not hold `/search-open dragon`

#### Scenario: A command after another tab came to the front
- **GIVEN** the client showed `reply` with the tab `Bob` in front, and then the core put the tab `Joe` in front with no new snapshot of the client
- **WHEN** the client runs `/layout-list` from `reply` with what it showed
- **THEN** the command runs, and neither the history of `Bob` nor that of `Joe` holds `/layout-list`

#### Scenario: Up in an editor with no binding
- **GIVEN** the user sent `look` from the main editor, and then `yes` from the editor `reply`, bound to an output of pages with the tab `Bob` in front
- **WHEN** the user presses Up in the main editor
- **THEN** the main editor holds `look`

### Requirement: The pane tab keys step the output of a bound editor
WHILE a bound editor has the input focus and its output is on the screen with tabs, `pane-tab-next` and `pane-tab-prev` with no name SHALL step the tabs of that output.

#### Scenario: Two outputs of pages
- **GIVEN** the layout holds two outputs with `group = "player"`, `pages` with the editor `reply` and `friends` with the editor `answer`, each editor bound to its output, the tab `Bob` is in front of `pages`, and `answer` has the input focus
- **WHEN** the user presses Alt+.
- **THEN** the tab in front of `friends` changes, and `Bob` is still in front of `pages`
