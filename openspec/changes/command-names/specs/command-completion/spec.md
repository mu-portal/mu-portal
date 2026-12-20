# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Complete accepts the best match`
- TO: `### Requirement: Completion-accept accepts the best match`

- FROM: `### Requirement: Complete-next cycles the ghost text`
- TO: `### Requirement: Completion-next cycles the ghost text`

- FROM: `### Requirement: Complete puts a name in the list`
- TO: `### Requirement: Completion-accept puts a name in the list`

## MODIFIED Requirements

### Requirement: Completion offers names and then values
IF the cursor is in the name of a command, THEN the word under the cursor SHALL be the name. Otherwise it SHALL be the argument. A name SHALL match the entries that run as a command. An argument SHALL match the values of the argument of the named entry: the worlds, the block ids of the layout in use, or the layout names. The client SHALL match them by the rule of `text-match`, and rank them as the palette ranks names.

#### Scenario: Names that run as a command
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/und` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`, because `editor-undo` does not run as a command

#### Scenario: The values of a world argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch be` and presses Tab
- **THEN** the editor holds `/world-switch beta/bryn`

#### Scenario: The values of a block argument
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user types `/block-hide scr` and presses Tab
- **THEN** the editor holds `/block-hide scratch`

#### Scenario: A whole name ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/world-switch` and presses Tab
- **THEN** the editor holds `/world-switch ` with one trailing space, and not `/world-switch-1`

#### Scenario: A prefix ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/se` and presses Ctrl+Space
- **THEN** the first row of the completion menu holds `search-open`, and `editor-send-stop`, which holds `se` after a hyphen, comes later

#### Scenario: No loose match of a name
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/wcn` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

### Requirement: The ghost text shows the best match
WHEN no key came for 250 ms in a command, the editor SHALL show the best match after the cursor in the style of `completion-ghost`. This needs the cursor at the end of the text and at least 2 characters in the word. If the match starts with the word, the ghost text SHALL be the rest of the match. Otherwise it SHALL be ` → ` and the match. The ghost text SHALL NOT be part of the text of the editor.

#### Scenario: The rest of a name
- **GIVEN** the client runs with the fake world `alpha/aria`, on a screen of 80 columns and 24 rows
- **WHEN** the user types `/world-disc` and no key comes for 250 ms
- **THEN** the editor row shows `/world-disc` and then `onnect`, and the cells of `onnect` have the style of `completion-ghost`
- **AND** the editor holds `/world-disc`
- **AND** the terminal cursor is on the cell after `/world-disc`

#### Scenario: A match that is not a prefix
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/isconn` and no key comes for 250 ms
- **THEN** the editor row shows `/isconn → world-disconnect`

#### Scenario: The rest of a value
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch be` and no key comes for 250 ms
- **THEN** the editor row shows `/world-switch be` and then `ta/bryn`

### Requirement: The ghost text waits for a pause
IF the word under the cursor has fewer than 2 characters, THEN the editor SHALL show no match as ghost text. It SHALL also show none until 250 ms passed since the last key. Each change of the text or of the cursor SHALL hide the ghost text until the next pause. This holds for a key, a paste and an edit in the completion menu.

#### Scenario: Before the pause
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc`, and less than 250 ms passed since the `c`
- **THEN** the editor row shows `/disc` and no more

#### Scenario: One character
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/d` and no key comes for 250 ms
- **THEN** the editor row shows `/d` and no more

#### Scenario: A paste hides the ghost text
- **GIVEN** the editor shows `/world-disc` with the ghost text `onnect`
- **WHEN** the terminal sends a bracketed paste of `o`
- **THEN** the editor row shows `/world-disco` and no more, until the next pause

#### Scenario: A key hides the ghost text
- **GIVEN** the editor shows `/world-disc` with the ghost text `onnect`
- **WHEN** the user types `o`
- **THEN** the editor row shows `/world-disco` and no more, until the next pause

### Requirement: No ghost text outside a command
IF the text is not a command and the cursor is in no name list, THEN the editor SHALL show no ghost text. The same SHALL hold with the cursor before the end of the text, or with no match. It SHALL also hold for a word typed as an argument of text, or as an argument of an entry with no argument.

#### Scenario: Text for the game
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `look` and no key comes for 250 ms
- **THEN** the editor row shows `look` and no more

#### Scenario: The cursor inside the text
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc`, presses Left and no key comes for 250 ms
- **THEN** the editor row shows `/disc` and no more

#### Scenario: An entry with no argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/client-quit no` and no key comes for 250 ms
- **THEN** the editor row shows `/client-quit no` and no more

#### Scenario: Several lines
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `x`, presses Ctrl+J, types `/disc` and no key comes for 250 ms
- **THEN** the editor shows no ghost text

### Requirement: A whole name shows its argument and description
WHEN the name of a command is the name of an entry that runs as a command, no argument is typed, and the cursor is at the end, the editor SHALL show an argument hint at once, with no pause. The hint SHALL be the argument as `<word>` or `[word]`, two spaces and the description. For an entry with no argument, it SHALL be the description. It SHALL start one column after the name, use the style `completion-ghost`, and stop at the right edge of the editor.

#### Scenario: A required argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/world-switch `
- **THEN** with no pause the editor row shows `/world-switch <world>  switch to a world`
- **AND** the cells after `/world-switch ` have the style of `completion-ghost`
- **AND** the editor holds `/world-switch `

#### Scenario: An optional argument with no space yet
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/world-connect`
- **THEN** the editor row shows `/world-connect [world]  connect a world, the current world by default`

#### Scenario: No argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/client-quit`
- **THEN** the editor row shows `/client-quit  leave the client; a second quit drops the lines not sent yet`

#### Scenario: A typed argument hides the hint
- **GIVEN** the client runs with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch b`
- **THEN** with no pause the editor row shows `/world-switch b` and no more

#### Scenario: The hint stops at the edge
- **GIVEN** the client runs on a screen of 40 columns with the fake world `alpha/aria`
- **WHEN** the user types `/world-connect`
- **THEN** the editor row shows `/world-connect [world]  connect a world,`, cut at the last column of the editor

#### Scenario: A hint is not part of the text
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `/client-quit` and the editor shows its hint
- **THEN** the editor holds `/client-quit`

### Requirement: Completion-accept accepts the best match
WHEN `completion-accept` runs in a command, the client SHALL put the best match in place of the word under the cursor. It SHALL do so at once, with or without a ghost text. The name SHALL have at least 1 character. After a name whose entry takes an argument, it SHALL add one space. For an empty argument, it SHALL take the first value. IF nothing matches, THEN `completion-accept` SHALL leave the text as it is.

#### Scenario: Tab before the pause
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc` and presses Tab at once
- **THEN** the editor holds `/world-disconnect ` with one trailing space

#### Scenario: A space after a name with an argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/conn` and presses Tab
- **THEN** the editor holds `/world-connect ` with one trailing space

#### Scenario: A match that is not a prefix
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/isconn` and presses Tab
- **THEN** the editor holds `/world-disconnect ` with one trailing space
- **AND** one Ctrl+Z gives back `/isconn`

#### Scenario: An empty argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch ` and presses Tab
- **THEN** the editor holds `/world-switch alpha/aria`

#### Scenario: No match
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/zzz` and presses Tab
- **THEN** the editor holds `/zzz`
- **AND** the server records no player event

### Requirement: Tab outside a command keeps its old effect
IF the text is not a command and the cursor is in no name list, THEN `completion-accept` SHALL give its key to the editor, as if no entry bound the key. The same SHALL hold for a command with no name, such as `/` alone or `/ x`.

#### Scenario: Tab on a slash alone
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/` and presses Tab
- **THEN** the editor holds the same text as after `/` and a Tab with no binding

#### Scenario: Tab in text for the game
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `a`, presses Tab and types `b`
- **THEN** the editor holds the same text as with no binding of Tab

#### Scenario: Tab after the equals sign
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page Ann=bo` and presses Tab
- **THEN** the editor holds the same text as with no binding of Tab

### Requirement: Completion-next cycles the ghost text
WHEN `completion-next` runs in a command with a match, the ghost text SHALL show the next match in rank order, at once and with no pause. It SHALL do so for a word of any length, also an empty argument. After the last match, it SHALL show the first again. `completion-accept` and `completion-next` SHALL keep the cycle. `completion-accept` SHALL then accept the match that the ghost text shows. Each other key SHALL end the cycle.

#### Scenario: The next match
- **GIVEN** the client runs with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch a`, presses Shift+Tab once and presses Tab
- **THEN** after the Shift+Tab the editor row shows `/world-switch a → beta/bryn`
- **AND** after the Tab the editor holds `/world-switch beta/bryn`

#### Scenario: Back to the first
- **GIVEN** the client runs with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user types `/world-switch ` and presses Shift+Tab four times
- **THEN** after the first, second and third Shift+Tab the ghost text holds `beta/bryn`, `gamma/gil` and `alpha/aria`
- **AND** after the fourth it holds `beta/bryn`

### Requirement: The completion menu lists the matches
WHEN `completion-menu` runs in a name list, or in a command with a name of at least 1 character, the client SHALL open a modal of the kind `completion`. The modal SHALL list at most 8 matches of the word under the cursor, in rank order, with the first selected. Its title SHALL be `command`, the word of the argument kind, or `name` in a name list. With no match, it SHALL show `no match`. Otherwise `completion-menu` SHALL do nothing.

#### Scenario: The menu of the names
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/layo` and presses Ctrl+Space
- **THEN** a modal shows with the title `command`, and each of its rows holds the name of an entry that starts with `layout-`

#### Scenario: The menu of the worlds
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch ` and presses Ctrl+Space
- **THEN** a modal shows with the title `world`, and its rows hold `alpha/aria` and `beta/bryn`

#### Scenario: Only a slash
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/` and presses Ctrl+Space
- **THEN** no modal shows

#### Scenario: No name
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/ x` and presses Ctrl+Space
- **THEN** no modal shows

#### Scenario: At most 8 rows
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/la` and presses Ctrl+Space
- **THEN** the modal shows 8 rows of names

#### Scenario: The menu of the names of players
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page ` and presses Ctrl+Space
- **THEN** a modal shows with the title `name`, and its rows are `Ann` and `Bob`

#### Scenario: Text for the game with no name list
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `look` and presses Ctrl+Space
- **THEN** no modal shows

### Requirement: Typing in the menu edits the command
WHILE the completion menu is open, a printable character SHALL go to the editor, and the menu SHALL list the new matches. `modal-erase` SHALL delete the character before the cursor of the editor. `modal-run` SHALL put the selected match in place of the word, as `completion-accept` does, and close the menu. `modal-close` SHALL close the menu and keep the text. The menu SHALL close if an edit leaves no command and no name list, or if the current world changes. No key in it SHALL send a text.

#### Scenario: Typing filters the menu
- **GIVEN** the client runs with the fake world `alpha/aria`, the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user types `you` and then `t-u`
- **THEN** the editor holds `/layout-u`
- **AND** the first row of the menu holds `layout-use`

#### Scenario: Enter accepts and does not run
- **GIVEN** the client runs with the fake world `alpha/aria`, the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Enter
- **THEN** no modal shows, and the editor holds `/world-disconnect ` with one trailing space
- **AND** `alpha/aria` is still connected

#### Scenario: Esc keeps the text
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Esc
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: Backspace over the slash closes the menu
- **GIVEN** the user typed `/d` and pressed Ctrl+Space
- **WHEN** the user presses Backspace twice
- **THEN** after the second Backspace no modal shows, and the editor is empty

#### Scenario: The world of the menu leaves the list
- **GIVEN** the current world is `alpha/aria`, the client holds its player name `Bob`, and the user typed `page ` and pressed Ctrl+Space
- **WHEN** a new list of the worlds holds `beta/bryn` and not `alpha/aria`
- **THEN** `beta/bryn` is the current world, and no modal shows

#### Scenario: A send key in the menu sends nothing
- **GIVEN** the current world is the fake world `alpha/aria`, the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the client gets the key event of Ctrl+M
- **THEN** no modal shows, and the editor holds `/disc`
- **AND** the server records no player event, and `alpha/aria` is still connected

#### Scenario: Backspace edits the command
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Backspace
- **THEN** the editor holds `/dis`, and the menu is still open

#### Scenario: Enter accepts a name and sends nothing
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`, the user typed `page b` and pressed Ctrl+Space
- **WHEN** the user presses Enter
- **THEN** no modal shows, and the editor holds `page Bob`
- **AND** the server records no new player event

#### Scenario: An equals sign closes the menu
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`, the user typed `page Bob` and pressed Ctrl+Space
- **WHEN** the user types `=`
- **THEN** no modal shows, and the editor holds `page Bob=`

### Requirement: The completion entries
The registry SHALL hold the entries `completion-accept`, `completion-next` and `completion-menu` in the group `Completion`. They act on the text of the editor, so none of them SHALL run as a command. By default, `[keys]` SHALL bind Tab to `completion-accept`, Shift+Tab to `completion-next` and Ctrl+Space to `completion-menu`. A layer SHALL be able to bind each one to another key.

#### Scenario: Not a command
- **WHEN** the user types `/completion-accept` and presses Enter
- **THEN** the screen shows a warning line that contains `not a command`
- **AND** the editor holds `/completion-accept`

#### Scenario: Another key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+/" = "completion-accept"` and `tab = "none"`
- **WHEN** the user types `/disc` and presses Alt+/
- **THEN** the editor holds `/world-disconnect ` with one trailing space

#### Scenario: The help lists them
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** `completion-accept`, `completion-next` and `completion-menu` show under `Completion`

### Requirement: A name list is the part of a line that takes names
A name list SHALL be the text of the editor after a name command and one or more spaces, up to the first `=` or the end. The text SHALL be one line for the current world. The name commands SHALL be those that `ListWorlds` gives for that world, in any case. The word SHALL start after the last comma before the cursor, or after the last space if the list holds no comma. The cursor is in no name list if it is after the `=` or in the command, or if the list holds a double quote.

#### Scenario: Each name command of the fake world
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `p bo`, `PAGE bo`, `w bo` or `whisper  bo` and presses Tab
- **THEN** the editor holds `p Bob`, `PAGE Bob`, `w Bob` or `whisper  Bob`

#### Scenario: The word inside a list
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page Ann, b=hi`, moves the cursor to the place after the `b` and presses Tab
- **THEN** the editor holds `page Ann, Bob=hi`

#### Scenario: Text that has no name list
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `pages bo`, `say bo` or `page "bo` and presses Tab
- **THEN** the editor holds the same text as with no binding of Tab

#### Scenario: A world with no name commands
- **GIVEN** a configured world `alpha/aria` with `names.commands = []`, whose game sent `Bob pages: hi`, is the current world
- **WHEN** the user types `page bo` and presses Tab
- **THEN** the editor holds the same text as with no binding of Tab

### Requirement: Completion offers the names that start with the word
In a name list, the matches SHALL be the names of the current world that start with the word in any case, in the order of the list of the world. An empty word SHALL match each name. There SHALL be no fuzzy match. A name that the name list holds outside the word SHALL NOT be a match. IF the name list holds no comma, and a name before the word or two names after it, THEN a name with a space SHALL NOT be a match.

#### Scenario: No loose match
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page ob` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A name that the list holds
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page ann ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Bob`

#### Scenario: A name with a space after a name with no comma
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the user types `page Bob jo` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A name with a space before other names
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the editor holds `page jo Bob Carl=hi` with the cursor after `jo`, and the user presses Tab
- **THEN** the editor still holds `page jo Bob Carl=hi`
- **AND** with `page jo Bob=hi` in its place, the editor then holds `page Jo Ann, Bob=hi`

### Requirement: The ghost text shows a name
WHEN no key came for 250 ms in a name list, the editor SHALL show the first match after the cursor, in the style of `completion-ghost`. This needs the cursor at the end of the text and at least 2 characters in the word. If the name starts with the word in the same case, the ghost text SHALL be the rest of the name. Otherwise it SHALL be ` → ` and the name. The ghost text SHALL NOT be part of the text of the editor.

#### Scenario: The rest of a name
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page Bo` and no key comes for 250 ms
- **THEN** the editor row shows `page Bob`, and the cell of the last `b` has the style of `completion-ghost`
- **AND** the editor holds `page Bo`

#### Scenario: A name in another case
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page bo` and no key comes for 250 ms
- **THEN** the editor row shows `page bo → Bob`

#### Scenario: One character of a name
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page B` and no key comes for 250 ms
- **THEN** the editor row shows `page B` and no more

### Requirement: Completion-accept puts a name in the list
WHEN `completion-accept` runs in a name list, the client SHALL at once put the first match, or the match that the ghost text shows, in place of the word. For a name with a space in a list with no comma, it SHALL add a comma after the name. IF nothing matches, THEN the text SHALL stay as it is. One undo SHALL take the name back. `completion-next` SHALL cycle the matches as in a command. An accepted name SHALL NOT change the order of the names.

#### Scenario: Tab at once
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page bo` and presses Tab at once
- **THEN** the editor holds `page Bob`
- **AND** one Ctrl+Z gives back `page bo`

#### Scenario: Tab with no character
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page ` and presses Tab
- **THEN** the editor holds `page Ann`

#### Scenario: The next name
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page `, presses Shift+Tab once and presses Tab
- **THEN** after the Shift+Tab the ghost text holds `Bob`
- **AND** after the Tab the editor holds `page Bob`

#### Scenario: A name with a space
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the user types `page jo`, presses Tab and types `=hi`
- **THEN** the editor holds `page Jo Ann,=hi`

#### Scenario: A name with a space after a comma
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the user types `page Bob, jo` and presses Tab
- **THEN** the editor holds `page Bob, Jo Ann`

#### Scenario: No name matches
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page zz`, presses Tab and types `x`
- **THEN** the editor holds `page zzx`
