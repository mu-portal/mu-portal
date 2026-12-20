# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Enter sends the input to the world in focus`
- TO: `### Requirement: Enter sends the input to the current world`

- FROM: `### Requirement: Keys move the focus`
- TO: `### Requirement: Keys change the current world`

- FROM: `### Requirement: Alt and a digit give the focus to a world`
- TO: `### Requirement: Alt and a digit switch to a world`

## MODIFIED Requirements

### Requirement: The screen has three parts
The client SHALL use the alternate screen. With the layout `default`, the top row SHALL list the worlds in order by game part and then by character part. The current world SHALL be in square brackets, and with no world the row SHALL show `no worlds`. The pose editor SHALL be above the statusline, and SHALL take one row with no text. The rows between SHALL show the output pane of the current world, at its bottom at the start. Another layout SHALL place these parts as its plan says.

#### Scenario: The first view
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the top row shows `[alpha/aria]` and then `beta/bryn`
- **AND** the rows between show `Welcome, aria.`
- **AND** the screen shows no line of `beta/bryn`
- **AND** the editor takes only row 22, and row 24 is the statusline

#### Scenario: The order of the worlds
- **GIVEN** a server with the fake worlds `alpha-2/cy`, `alpha/bea` and `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[alpha/aria]`, then `alpha/bea`, then `alpha-2/cy`

#### Scenario: No worlds
- **GIVEN** a server with no world
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `no worlds`
- **AND** the main output shows the hint of no worlds

### Requirement: Enter sends the input to the current world
If the user presses Enter, the client SHALL send the whole text of the editor to the current world and clear the editor. Ctrl+M SHALL do the same as Enter. A line break of the text SHALL go to the server as LF. An empty editor SHALL send an empty line. If the server refuses the text, the client SHALL put the text back in the editor of that world. The requirement "A refused text stops the sends after it" gives the rule. It SHALL show the reason as a warning line.

#### Scenario: A line goes to the world in focus
- **GIVEN** the current world is `beta/bryn`
- **WHEN** the user types `hi` and presses Enter
- **THEN** the server records a player event `hi` for `beta/bryn`
- **AND** the input line is empty

#### Scenario: An empty line
- **GIVEN** the current world is `alpha/aria`, and the input line is empty
- **WHEN** the user presses Enter
- **THEN** the server records a player event with an empty text for `alpha/aria`

#### Scenario: Enter with no world
- **GIVEN** a server with no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the input line still holds `hi`

#### Scenario: A refused line
- **GIVEN** the current world is `alpha/aria`, and it is disconnected
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `not connected`
- **AND** the input line still holds `hi`

#### Scenario: A refused line after more text
- **GIVEN** the user typed `hi` and pressed Enter, and the server did not answer yet
- **WHEN** the user types `next`, and the server refuses `hi`
- **THEN** the editor holds `hi` alone
- **AND** after Up the editor holds `next`

#### Scenario: Ctrl+M sends
- **GIVEN** the current world is `beta/bryn`
- **WHEN** the user types `hi`, and the client gets the key event of Ctrl+M
- **THEN** the server records a player event `hi` for `beta/bryn`
- **AND** the editor is empty

#### Scenario: A pose of two lines
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the screen shows `You say, "one%rtwo"`
- **AND** the editor is empty and takes one row

#### Scenario: A line break that the world refuses
- **GIVEN** the current world is a configured world with no `line_break`, on a scripted game
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the screen shows a warning line that contains `line break`
- **AND** the editor still holds `one` and `two` on 2 rows

### Requirement: Keys change the current world
Alt+Right and Alt+Down SHALL make the next world the current world, and Alt+Left and Alt+Up the one before. Ctrl+N and Ctrl+P SHALL NOT change the current world by default. Each direction SHALL wrap around at the end of the list. A world that is not the current world can have a line that the user did not see. For such a world, the client SHALL show `*` after its id. An anti-idle line SHALL NOT give that mark, whatever the layout shows. If that world becomes the current world, the mark SHALL go.

#### Scenario: Next world
- **GIVEN** the current world is `alpha/aria`, and `beta/bryn` is the next world
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `[beta/bryn]`
- **AND** the rows between show `Welcome, bryn.`

#### Scenario: The second pair
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+Down
- **THEN** the top row shows `[beta/bryn]`
- **WHEN** the user presses Alt+Up
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Ctrl+N and Ctrl+P keep the focus
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+N and then Ctrl+P
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Wrap around
- **GIVEN** the current world is `alpha/aria`, the first world
- **WHEN** the user presses Alt+Left
- **THEN** the top row shows the last world in square brackets

#### Scenario: Next world wraps at the end
- **GIVEN** the current world is `beta/bryn`, the last world
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Keys with no world
- **GIVEN** a server with no world
- **WHEN** the user presses Alt+Right and then Alt+Left
- **THEN** the top row shows `no worlds`
- **AND** the client is still running

#### Scenario: One world keeps the focus
- **GIVEN** a server with the one fake world `alpha/aria`
- **WHEN** the user presses Alt+Right and then Alt+Left
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Activity mark
- **GIVEN** the current world is `alpha/aria`
- **WHEN** a test sends `ping` to `beta/bryn` through the API, and the fake world answers `You say, "ping"`
- **THEN** the top row shows `beta/bryn*`
- **AND** after Alt+Right the top row shows `[beta/bryn]` with no `*`

#### Scenario: An anti-idle line gives no mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the top row shows `beta/bryn` with no `*`

#### Scenario: An anti-idle line in a pane of all worlds gives no mark
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main` and `output as sent right of main` with `[outputs.sent]` `all_worlds = true`, the current world is `alpha/aria`, and the tab of `beta/bryn` has no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the pane of `sent` shows `beta/bryn: > @@`
- **AND** the tab of `beta/bryn` has no `*`

#### Scenario: The reply to an anti-idle line gives a mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `IDLE`, and then the game line `Huh?` of `beta/bryn`
- **THEN** the top row shows `beta/bryn*`

#### Scenario: An anti-idle line keeps a mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the top row shows `beta/bryn*`

#### Scenario: A hidden echo gives a mark
- **GIVEN** the client has `echo = "hide"`, the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends a player event of `beta/bryn` with the text `hello`
- **THEN** the top row shows `beta/bryn*`

### Requirement: Ctrl+C quits the client only
By default, Ctrl+C and Ctrl+D SHALL run the entry `client-quit`. The first press of a key of `client-quit` SHALL NOT quit. A second press less than 2000 milliseconds after it, by the clock of the client, SHALL quit. The client SHALL then leave the alternate screen, restore the terminal and exit with status 0. The server and its worlds SHALL keep running. A later press SHALL count as a first press again. Any other key between the two SHALL cancel the quit.

#### Scenario: Quit
- **GIVEN** the client is attached to a server
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client exits with status 0
- **AND** `ListWorlds` on the server still returns each world in the state `connected`

#### Scenario: One press does not quit
- **GIVEN** the client is attached to a server, and no text waits for the server
- **WHEN** the user presses Ctrl+C
- **THEN** the client still runs

#### Scenario: Ctrl+D quits
- **GIVEN** the client is attached to a server, and the editor holds `hi`
- **WHEN** the user presses Ctrl+D
- **THEN** the client still runs, and the editor holds `hi`
- **WHEN** the user presses Ctrl+D again
- **THEN** the client exits with status 0

#### Scenario: A key sequence of quit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "client-quit"`
- **WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds
- **THEN** the client quits

#### Scenario: Two different keys of quit
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+C and then Ctrl+D
- **THEN** the client quits

#### Scenario: The second press just in time
- **GIVEN** the user pressed Ctrl+C at the time 0 of the clock of the client
- **WHEN** the user presses Ctrl+C at the time 1999 milliseconds
- **THEN** the client quits

#### Scenario: The second press too late
- **GIVEN** the user pressed Ctrl+C at the time 0 of the clock of the client
- **WHEN** the user presses Ctrl+C at the time 2000 milliseconds
- **THEN** the client does not quit, and the alert bar shows `press ctrl+c again to quit`
- **WHEN** the user presses Ctrl+C at the time 3000 milliseconds
- **THEN** the client quits

#### Scenario: Quit while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the user presses Ctrl+C
- **THEN** the client does not quit, and the screen shows a warning line that contains `3 lines not sent yet`
- **WHEN** the user presses Ctrl+C again
- **THEN** the client quits

#### Scenario: Quit while only the line with the server waits
- **GIVEN** the user typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user presses Ctrl+C
- **THEN** the client does not quit, and the screen shows a line that contains `1 line not sent yet`

#### Scenario: Another key between the two
- **GIVEN** the user pressed Ctrl+C, and the client did not quit
- **WHEN** the user types `x` and presses Ctrl+C
- **THEN** the client does not quit

### Requirement: Keys and the mouse scroll the pane
PageUp SHALL scroll the pane of the current world back by its height less one row, which the requirement "The pane of a world" of the capability client-layout gives, and PageDown SHALL scroll it forward by the same amount. The step SHALL be at least one row. Each step of the mouse wheel SHALL scroll it by 3 rows. If the user presses Enter, the pane of the current world SHALL return to the bottom.

#### Scenario: Back and forward
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user presses PageUp
- **THEN** the pane shows older lines, and the newest line is not on the screen
- **WHEN** the user presses PageDown
- **THEN** the pane shows the newest line on its last row

#### Scenario: A new line while scrolled back
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** a test sends `ping` to `alpha/aria` through the API
- **THEN** the rows of the pane do not change

#### Scenario: Enter returns to the bottom
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane shows `You say, "hi"` on its last row

#### Scenario: The mouse wheel
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user turns the mouse wheel up by one step
- **THEN** the pane shows the rows 3 rows older

#### Scenario: A pane of one row
- **GIVEN** a terminal of 80 columns and 3 rows, and the world `alpha/aria` has 30 lines
- **WHEN** the user presses PageUp, and then the terminal becomes 80 columns and 24 rows
- **THEN** the pane of `alpha/aria` shows the newest line on its last row

#### Scenario: A pane of no rows
- **GIVEN** a terminal of 80 columns and 2 rows
- **WHEN** the user presses PageUp and then PageDown
- **THEN** row 1 shows `need 40x8, have 80x2`, and the client is still running

#### Scenario: PageUp in a layout with no main
- **GIVEN** the layout in use holds the lines `output as side`, `editor below side` and `output as chat right of side`, with `[outputs.side]` `show = ["main", "notices"]` and `[outputs.chat]` `show = ["main"]`
- **AND** the client shows `alpha/aria`, and the world has more lines than each pane shows
- **WHEN** the user presses PageUp
- **THEN** the pane of `side` shows older lines, and the pane of `chat` shows the newest line on its last row

#### Scenario: Enter returns the pane of the world to the bottom in a layout with no main
- **GIVEN** the layout of the scenario "PageUp in a layout with no main", and the pane of `side` is scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `side` shows `You say, "hi"` on its last row

### Requirement: Alt+Enter sends each line as a command
If the user presses Alt+Enter, the client SHALL send each line of the editor to the current world as its own text. It SHALL send the lines in order and clear the editor. An empty line SHALL go as an empty text. If the terminal reports the Ctrl modifier with Enter, Ctrl+Enter SHALL do the same. The client SHALL send a line only after the server answered the line before it. Each line SHALL go to the current world of the Alt+Enter, also after a later change.

#### Scenario: Each line is a command
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one`, Ctrl+J and `two`, and the client gets the key event of Alt+Enter or of Ctrl+Enter
- **THEN** the screen shows `You say, "one"` and then `You say, "two"`
- **AND** the editor is empty and takes one row

#### Scenario: The focus moves between two lines
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, `alpha/aria` as the current world, and the editor with the lines `one` and `two`
- **WHEN** the user presses Alt+Enter, and presses Alt+Right before the server answers `one`
- **THEN** the server gets `one` and `two` for `alpha/aria`
- **AND** the server gets no line for `beta/bryn`

### Requirement: A refusal changes only its world
After a refusal, the client SHALL NOT change the editor or the history of another world. It SHALL show the reason as a warning line in the pane of the refused world. If texts went into the history, the line SHALL also hold their count, as `(<n> in history)`. A key that sends after that SHALL send at once.

#### Scenario: A refusal out of focus
- **GIVEN** the current world is `alpha/aria`, and the line `b2` waits behind the send `b1` in `beta/bryn`
- **WHEN** the user types `typed`, and the server refuses `b1`
- **THEN** the editor holds `typed`
- **AND** after Alt+Right to `beta/bryn`, the editor holds `b1` alone
- **AND** after Up the editor holds `b2`

### Requirement: Alt+R joins the lines in place
If the user presses Alt+R, the client SHALL replace each line break of the editor with the `line_break` of the current world. It SHALL send nothing. If that world has no `line_break`, or there is no current world, the client SHALL NOT change the editor. A `line_break` from the server that is empty or holds a control character SHALL count as no `line_break`. It SHALL then show a warning line that contains `line break`.

#### Scenario: The lines become one line
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor holds the one line `one%rtwo`
- **AND** the server records no event

#### Scenario: A world with no line break
- **GIVEN** the current world is a configured world with no `line_break`
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two` on 2 rows
- **AND** the screen shows a warning line that contains `line break`

#### Scenario: A line break that the editor cannot hold
- **GIVEN** the list of the worlds gives `alpha/aria` an empty `line_break`, or one with ESC or LF
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two`

#### Scenario: No world in focus
- **GIVEN** the first list of the worlds failed, and no world sent an event
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two`
- **AND** the screen shows a warning line that contains `line break`
- **AND** the client asks the server for no list

### Requirement: Alt+R on a world that no list held
If no list of the worlds held the current world yet, Alt+R SHALL NOT change the editor. The client SHALL show a warning line that contains `does not know the line break`, and ask the server for the list of the worlds. If the last list failed, that line SHALL also hold the reason of that failure. With no current world, the client SHALL ask for no list.

#### Scenario: A world that the first list did not hold
- **GIVEN** the first list of the worlds failed, and the first event of `alpha/aria` came
- **WHEN** the list of the worlds that the client asks for gives `alpha/aria` the `line_break` `%r`, and the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor holds the one line `one%rtwo`

#### Scenario: A list that failed
- **GIVEN** the last list of the worlds failed with the reason `unavailable: no server`, and no list held the current world
- **WHEN** the user presses Alt+R
- **THEN** the screen shows `the last list of the worlds failed (unavailable: no server)`
- **AND** the client asks the server for the list of the worlds

#### Scenario: A line break that the client does not know
- **GIVEN** the first list of the worlds failed, the first event of `alpha/aria` came, and the list after it failed too
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two`
- **AND** the screen shows a warning line that contains `does not know the line break`
- **AND** the client asks the server for the list of the worlds

### Requirement: Each world keeps an input history
The client SHALL keep an input history for each world, in memory. Each key that sends SHALL add its whole text to the history of the world that it goes to. The client SHALL NOT add an empty text, or a text equal to the newest entry. A history SHALL keep at most 1000 entries, and drop the oldest first. A command of the client SHALL go into the history of the current world.

#### Scenario: A send enters the history
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one` and presses Enter, then presses Up
- **THEN** the editor holds `one`

#### Scenario: A pose is one entry
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `a`, Ctrl+J and `b`, presses Alt+Enter, then presses Up
- **THEN** the editor holds the lines `a` and `b`

#### Scenario: No empty entry
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `one` and then an empty line, and presses Up
- **THEN** the editor holds `one`

#### Scenario: Each world has its own history
- **GIVEN** the user sent `one` to `alpha/aria`
- **WHEN** the user presses Alt+Right to `beta/bryn` and presses Up
- **THEN** the editor is empty

#### Scenario: No repeat
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `one`, `one` and `two`, then presses Up twice
- **THEN** the editor holds `one`
- **AND** after a third Up the editor still holds `one`

#### Scenario: An escaped slash in the history
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `//me waves`, then presses Up and Enter
- **THEN** the server records the player event `/me waves` twice for `alpha/aria`

#### Scenario: Down with no walk
- **GIVEN** the current world is the fake world `alpha/aria`, and its history holds `one`
- **WHEN** the user types `draft` and presses Down
- **THEN** the editor holds `draft`

### Requirement: Up and Down walk the history
A line here is a line between line breaks, not a wrapped row. If the cursor is on the first line of the editor, Up SHALL replace the text with the next older entry of the current world. If the cursor is on the last line, Down SHALL replace it with the next newer entry. Past the newest entry, Down SHALL bring back the text that the editor held before the first Up. On other lines, Up and Down SHALL move the cursor. With no older entry, Up SHALL NOT change the text.

#### Scenario: Back to the draft
- **GIVEN** the user sent `one` to `alpha/aria`, and typed `draft`
- **WHEN** the user presses Up and then Down
- **THEN** the editor holds `draft`

#### Scenario: Up inside a pose moves the cursor
- **GIVEN** the editor holds the lines `a` and `b`, the cursor on `b`, and the history holds `one`
- **WHEN** the user presses Up
- **THEN** the editor still holds `a` and `b`, and the cursor is on `a`

### Requirement: Each world keeps its own editor
The client SHALL keep a pose editor for each world, with its text, its cursor and its walk of the history. The editor on screen SHALL be the editor of the current world. A change of the current world SHALL NOT change the text of an editor, and SHALL NOT end a walk. A send or a command during a walk SHALL end it, and the draft SHALL go into the history before the sent text. The text typed while there is no current world SHALL go into the editor of the first world that becomes the current world.

#### Scenario: A send during a walk
- **GIVEN** the user sent `one` to `alpha/aria`, typed `draft` and pressed Up
- **WHEN** the user presses Enter, and then presses Up twice
- **THEN** the server records the player event `one` twice for `alpha/aria`
- **AND** the editor holds `draft`

#### Scenario: A focus change keeps each editor
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `draft` and presses Alt+Right to `beta/bryn`
- **THEN** the editor is empty
- **WHEN** the user types `other` and presses Alt+Left to `alpha/aria`
- **THEN** the editor holds `draft`
- **AND** after Alt+Right the editor holds `other`

#### Scenario: A walk stays with its world
- **GIVEN** the user sent `one` to `alpha/aria`, typed `draft` and pressed Up
- **WHEN** the user presses Alt+Right to `beta/bryn` and Alt+Left to `alpha/aria`
- **THEN** the editor holds `one`
- **AND** after Down the editor holds `draft`

### Requirement: Alt and a digit switch to a world
Alt+1 to Alt+9 SHALL make the world at that place in the top row the current world. If no world is at that place, the key SHALL do nothing.

#### Scenario: The second world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+2
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: No world at that place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+3
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Back to the first world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `beta/bryn`
- **WHEN** the user presses Alt+1
- **THEN** the top row shows `[alpha/aria]`

### Requirement: The echo line shows each line of a pose
The client SHALL split the echo line of a send at each `line_break` of its world, and show each part on its own row. The first row SHALL have the prefix `> ` and each other row two spaces. A world with no known `line_break` SHALL show the text in one row.

#### Scenario: The echo of a pose of two lines
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **AND** the current world is the fake world `alpha/aria`, whose `line_break` is `%r`
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the pane of `sent` shows a row `> one` and the next row `  two`
- **AND** the screen shows no row that holds `one%rtwo` and starts with `> `

### Requirement: A hint with no world
WHILE the server has no world, the pane of no world, which the requirement "The pane of a world" of the capability client-layout gives, SHALL show a hint in the style `hint` of the theme. The hint SHALL say that the server has no worlds, how to add one, and that `/help-toggle` lists the commands. After the first world arrives, the hint SHALL go.

#### Scenario: The hint
- **GIVEN** a server with no world, and `COLORTERM` is `truecolor`
- **WHEN** the user starts `mu client`
- **THEN** the main output shows a row that contains `No worlds yet` and a row that contains `/help-toggle`
- **AND** the cells of those rows are italic, with the foreground color red 127, green 132 and blue 142

#### Scenario: The hint goes
- **GIVEN** a model with no world, whose screen shows the hint
- **WHEN** the model gets a list of worlds that holds `alpha/aria`
- **THEN** the screen shows no row that contains `No worlds yet`

#### Scenario: The hint in a layout with no main
- **GIVEN** a server with no world, and the field `layout` names a layout with the lines `output as side`, `editor below side` and `output as chat right of side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the user starts `mu client`
- **THEN** the pane of `side` shows a row that contains `No worlds yet`, and the pane of `chat` does not

### Requirement: The first press of a quit shows a hint
The first press of a key of `client-quit` SHALL show the hint `press <key> again to quit` in the alert bar, with the key name or the key sequence of that press. IF texts wait for the server, THEN the hint SHALL be `<count> not sent yet; press <key> again to quit and drop them`. The hint SHALL show only while the quit is armed. It SHALL replace no notice, and it SHALL add no line to the notices output. When it goes, the alert bar SHALL show what it showed before.

#### Scenario: The hint names the key
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+D
- **THEN** the alert bar shows `press ctrl+d again to quit`

#### Scenario: The hint names a key sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "client-quit"`
- **WHEN** the user presses Ctrl+G and then Q
- **THEN** the alert bar shows `press leader q again to quit`

#### Scenario: The hint with a text that waits
- **GIVEN** the user typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user presses Ctrl+C
- **THEN** the alert bar shows `1 line not sent yet; press ctrl+c again to quit and drop them`

#### Scenario: The hint goes after 2 seconds
- **GIVEN** the user pressed Ctrl+C at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 1999 milliseconds
- **THEN** the alert bar still shows `press ctrl+c again to quit`
- **WHEN** the clock of the client reaches 2000 milliseconds
- **THEN** the top row of the pane of `main` shows no alert bar

#### Scenario: Another key removes the hint
- **GIVEN** the user pressed Ctrl+C
- **WHEN** the user types `x`
- **THEN** the top row of the pane of `main` shows no alert bar, and the editor holds `x`

#### Scenario: The hint adds no line
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Ctrl+C
- **THEN** no output that shows the stream `notices` holds `press ctrl+c`

#### Scenario: The hint keeps an error of the world
- **GIVEN** the alert bar shows an error of `alpha/aria`, which is the current world
- **WHEN** the user presses Ctrl+C, and then types `x`
- **THEN** after the Ctrl+C the alert bar shows `press ctrl+c again to quit`
- **AND** after the `x` the alert bar shows the error

#### Scenario: The count follows the lines that wait
- **GIVEN** the user typed `one` and pressed Enter, the server did not answer yet, and the user pressed Ctrl+C
- **WHEN** the server takes the line
- **THEN** the alert bar shows `press ctrl+c again to quit`

### Requirement: The echo of a send is in the stream sent
The client SHALL give the echo line of each player event the one stream `sent`, whatever streams the event carries. So the echo SHALL show only in an output that shows `sent`.

#### Scenario: The default layout shows no echo
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows `You say, "hello"`
- **AND** the screen shows no row that starts with `> `, and no line that contains `sent`

#### Scenario: An output for the echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `sent` shows `> hello`
- **AND** the pane of `main` shows `You say, "hello"` and no row that starts with `> `

#### Scenario: An output for the echo of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main` with `[outputs.sent]` `all_worlds = true`, and the fake worlds `alpha/aria` and `beta/bob` exist
- **WHEN** the user sends `one` to `alpha/aria` and `two` to `beta/bob`
- **THEN** the pane of `sent` shows `alpha/aria: > one` and `beta/bob: > two`

### Requirement: The echo of an anti-idle line
The client SHALL show an `input` event of the source `system` in the stream `sent`, whatever streams its event carries. It SHALL show the text as an echo line, with the prefix `> `, in the style of a system line. The `echo` field of the client configuration SHALL NOT hide it. The layout `default` shows no output of `sent`, so it SHALL show no such line.

#### Scenario: An anti-idle line in a pane of sent
- **GIVEN** a layout with the line `output as sent right of main`, and the connected fake world `alpha/aria` as the current world
- **WHEN** the server sends an `input` event of `alpha/aria` with the source `system` and the text `@@`
- **THEN** the pane of `sent` shows a row `> @@`
- **AND** the pane of `main` shows no row that holds `@@`

#### Scenario: An anti-idle line in the default layout
- **GIVEN** the layout `default` is in use, and the connected fake world `alpha/aria` as the current world
- **WHEN** the server sends an `input` event of `alpha/aria` with the source `system` and the text `@@`
- **THEN** the screen shows no row that holds `@@`
- **AND** the screen shows no notice of a stream with no output

### Requirement: Only quit acts during a catch-up
WHILE a catch-up runs, a key or a key sequence of the entry `client-quit` SHALL run it with its two presses. Each other key SHALL only cancel an armed quit, and end a key sequence that waits. Each paste and each mouse event SHALL run nothing. This SHALL hold also before the first list of the worlds ends. In place of the alert bar, the box SHALL show the hint `press <key> again to quit`. If texts wait for the server, the hint SHALL be `<count> unsent; <key> again quits`.

#### Scenario: Quit during a catch-up
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `press ctrl+c again to quit`
- **WHEN** the user presses Ctrl+C again
- **THEN** the client exits with status 0

#### Scenario: Keys, a paste and the mouse do nothing
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the user types `hi`, presses Enter, pastes `hello` and turns the mouse wheel, and then the stream goes on to the live point
- **THEN** the editor is empty, and the pane is at its bottom
- **AND** the server records no player event for `hi` or `hello`

#### Scenario: A key sequence of quit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "client-quit"`, and a catch-up runs
- **WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds
- **THEN** the client quits

#### Scenario: Another key cancels the quit
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the user types `x` and presses Ctrl+C
- **THEN** the client does not quit

#### Scenario: The hint with a text that waits
- **GIVEN** the user sent `one`, the server did not answer yet, and a Reset started a catch-up
- **WHEN** the user presses Ctrl+C, and the box shows
- **THEN** the box shows `1 unsent; ctrl+c again quits`

#### Scenario: Keys act after the live point
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the event 3 comes, and the user then types `hi`
- **THEN** the editor holds `hi`

### Requirement: The client reads its input during a catch-up
WHILE a catch-up runs, the client SHALL read each key, each paste and each mouse report from the terminal when it arrives. No input of the catch-up SHALL act after the live point. Dropped text only sets the notice and the held send of the two requirements on dropped text. WHEN a catch-up starts or ends, the client SHALL end a key sequence that waits and cancel an armed quit.

#### Scenario: A key sequence does not cross the live point
- **GIVEN** a catch-up runs, and the user pressed Ctrl+G
- **WHEN** the catch-up ends, and the user then types `hi`
- **THEN** the editor holds `hi`

#### Scenario: A quit does not cross the live point
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the catch-up ends, and the user presses Ctrl+C within 2 seconds of the first press
- **THEN** the client does not quit, and the alert bar shows `press ctrl+c again to quit`

#### Scenario: A quit armed before the Reset
- **GIVEN** the user ran `/client-quit` while lines wait, so the quit waits for its second run
- **WHEN** a Reset starts a catch-up, and the user presses Ctrl+C one time
- **THEN** the client does not quit

#### Scenario: More mouse reports than the terminal holds
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the terminal sends 1,000 reports of the mouse wheel and then Ctrl+C
- **THEN** the box shows `press ctrl+c again to quit`
- **WHEN** the stream goes on to the live point
- **THEN** the editor is empty, and the pane is at its bottom

### Requirement: The first send after dropped text is held
WHEN the user first sends the editor that had the focus at the end of a catch-up that dropped text, the client SHALL send nothing and keep the editor and the history. A warning SHALL say that the line was not sent and how to send it. The next send SHALL go. A command and a send of another editor SHALL run as usual and leave the hold. With no current world at that end, the first send of any editor SHALL be held.

#### Scenario: The first Enter
- **GIVEN** a catch-up dropped `page bob=`, and the editor holds `secret`
- **WHEN** the user presses Enter
- **THEN** no text goes to a world, and the editor holds `secret`
- **AND** a warning contains `not sent` and `press enter again`
- **WHEN** the user presses Enter again
- **THEN** `secret` goes to the current world

#### Scenario: Send as lines
- **GIVEN** a catch-up dropped text, and the editor holds two lines
- **WHEN** the user runs `editor-send-lines`
- **THEN** no line goes to a world, and the editor holds the two lines

#### Scenario: A command before the send
- **GIVEN** a catch-up dropped text
- **WHEN** the user runs a command, and then types `look` and presses Enter
- **THEN** the command runs, and `look` does not go to a world

#### Scenario: A send in another world
- **GIVEN** a catch-up dropped text with `alpha/aria` as the current world, and its editor holds `secret`
- **WHEN** the user makes `beta/bryn` the current world and sends `hi`
- **THEN** `hi` goes to `beta/bryn`
- **AND** the first Enter after `alpha/aria` is the current world again sends nothing

#### Scenario: A catch-up with no world in focus
- **GIVEN** the first list of the worlds did not end, and a catch-up dropped text
- **WHEN** the list ends, and the user types `look` and presses Enter
- **THEN** no text goes to a world

#### Scenario: A catch-up that dropped nothing
- **GIVEN** a catch-up ended, and the user typed nothing during it
- **WHEN** the user types `look` and presses Enter
- **THEN** `look` goes to the current world

### Requirement: The top row shows the first list
The client SHALL open the screen before its first list of the worlds for the screen. Before that, `mu client` can list the worlds once to decide whether to start a server, and it gets its client configuration from the server. Until that list ends, the top row SHALL show `listing worlds`, and no world SHALL be the current world, also if events of a world arrive. Keys typed in that time SHALL edit an editor of no world, and a key that sends SHALL show that there is no current world.

#### Scenario: Before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the client draws the screen
- **THEN** the top row shows `listing worlds`
- **WHEN** the list ends with the world `alpha/aria`
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A send before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the server records no player event, and the editor holds `hi`

#### Scenario: Text typed before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the user types `hi`, and the list ends with the world `alpha/aria`
- **THEN** the editor holds `hi`
- **WHEN** the user presses Enter
- **THEN** the server records a player event `hi` for `alpha/aria`

#### Scenario: An event before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** an event of `alpha/aria` arrives, and the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the server records no player event for `alpha/aria`

#### Scenario: A focus key before the first list
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and an event of `alpha/aria` arrived
- **WHEN** the user presses Alt+1, types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`

#### Scenario: A failed first list after an event
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and an event of `alpha/aria` arrived
- **WHEN** the reply to the list is the error `boom`
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A notice before the first list
- **GIVEN** the terminal does not answer the probe of its width, and the first list of the worlds did not end yet
- **WHEN** the list ends with the world `alpha/aria`
- **THEN** the pane of `alpha/aria` shows a warning line that contains `the terminal gave no character widths`

#### Scenario: The first list fails
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the reply to the list is the error `boom`
- **THEN** the top row shows `no worlds`, not `listing worlds`
- **AND** the screen shows an error line that contains `boom`

### Requirement: A world that leaves the list leaves the screen
WHEN a successful list does not hold a world, the client SHALL hide that world and its tab, and make the next world the current world. It SHALL keep the lines, the editor text and the history of the world, and SHALL show them if a later list holds the world again.

#### Scenario: A removed world leaves
- **GIVEN** `mu client` shows `alpha/aria` and `beta/bryn`, with `beta/bryn` as the current world
- **WHEN** the user removes the character file of `beta/bryn` and runs `mu config reload`
- **THEN** the screen shows no tab of `beta/bryn`, and `alpha/aria` is the current world

#### Scenario: A world comes back
- **GIVEN** the client hid `beta/bryn`, which had the line `hello` in its pane
- **WHEN** a later list holds `beta/bryn`, and the user makes it the current world
- **THEN** the screen shows `hello`

#### Scenario: Old events of a removed world
- **GIVEN** the journal holds events of `beta/bryn`, and the server no longer lists it
- **WHEN** the user starts `mu client`
- **THEN** the screen shows no tab of `beta/bryn`

#### Scenario: The last world leaves
- **GIVEN** the client shows only `alpha/aria`
- **WHEN** a list holds no world
- **THEN** there is no current world, and a send shows that there is no current world

### Requirement: The top row shows a paced send
For each world with a paced send, the top row SHALL show `(sending K/N)` after the world, where N is the count of the texts of the paced send and K is the number of the text that is with the server or goes next. WHEN the paced send ends, the top row SHALL show the world with no such mark.

#### Scenario: The steps of a quote of two texts
- **GIVEN** a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **THEN** the top row shows `[alpha/aria] (sending 1/2)`
- **WHEN** the server takes the first text
- **THEN** the top row shows `[alpha/aria] (sending 2/2)`
- **WHEN** the server takes the second text
- **THEN** the top row shows `[alpha/aria]` with no mark

#### Scenario: A world that is not in focus
- **GIVEN** the client shows the fake worlds `alpha/aria` and `beta/bryn`, a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `alpha/aria (sending 1/2)` and `[beta/bryn]`

### Requirement: Keys scroll the pane to its ends
Alt+Home SHALL scroll the pane of the current world, which the requirement "The pane of a world" of the capability client-layout gives, to its oldest line, and Alt+End SHALL return it to the bottom.

#### Scenario: Top and bottom
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user presses Alt+Home
- **THEN** the pane shows the oldest line of the world on its first row
- **WHEN** the user presses Alt+End
- **THEN** the pane shows the newest line on its last row

#### Scenario: Top in a layout with no main
- **GIVEN** the layout of the scenario "PageUp in a layout with no main", and the world has more lines than each pane shows
- **WHEN** the user presses Alt+Home
- **THEN** the pane of `side` shows the oldest line of the world on its first row
