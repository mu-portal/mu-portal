# terminal-client Specification

## Purpose
Defines what the plain terminal client shows and sends: the list of worlds, the lines of the current world, one input line, and the keys that change the current world.

## Requirements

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

### Requirement: Lines show their source
The client SHALL show a line from the game with the styles of its SGR sequences, and drop each other escape sequence. It SHALL show a line from the player with the prefix `> `. It SHALL show an event of the system or a credential as a system line. After that, the client SHALL show a tab as a space and each other control character as U+FFFD. Thus only the client sends a sequence to the terminal. Only the status column proves the source, because a game can send each prefix.

#### Scenario: Prefixes
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the client shows `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `sent` shows `> hello`
- **AND** the pane of `main` shows `You say, "hello"` and the system line `connect aria ****`

#### Scenario: Control characters
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends a line that holds BEL, DEL, a tab and the C1 character U+009B
- **THEN** the screen shows U+FFFD for each of BEL, DEL and U+009B, and a space for the tab

#### Scenario: Colors
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `[1;31mred` ESC `[0m plain`
- **THEN** the screen shows `red plain`
- **AND** the cells of `red` are bold and red, and the cells of `plain` have the default style

#### Scenario: Other escape sequences
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` ESC `]0;title` BEL `b` ESC `[2Jc`
- **THEN** the screen shows `abc`
- **AND** the rows of the screen above that line do not change

#### Scenario: A line of the game that copies a system line
- **GIVEN** the client shows `alpha/aria`, and the pane of `main` shows the system line `🔌 connect aria ****`
- **WHEN** the game sends the line `🔌 connect aria ****`
- **THEN** the two rows show the same text, and only the row of the system line has `▎` in the status column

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

### Requirement: The client follows the server
If the event stream ends, the client SHALL show `disconnected` in the top row and resume the stream with no gap. After the resume, the top row SHALL no longer show `disconnected`. WHILE a catch-up runs, the box of the catch-up SHALL show `disconnected` in place of the top row.

#### Scenario: A lost stream
- **GIVEN** the client shows `alpha/aria`, and reads the stream through a relay
- **WHEN** the relay cuts the connection and holds
- **THEN** the top row shows `disconnected`
- **WHEN** the relay releases, and a test sends `after the cut` to `alpha/aria` through the API
- **THEN** the screen shows `You say, "after the cut"` on exactly one row
- **AND** the top row no longer shows `disconnected`

#### Scenario: The client resumes before a new event
- **GIVEN** the top row shows `disconnected`
- **WHEN** the stream resumes on the same server, and no world gets a new event
- **THEN** the top row no longer shows `disconnected`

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

### Requirement: A style lasts to its reset
An SGR style of a game line SHALL last into the next game lines of the same world, until an SGR sequence resets it. The client SHALL support the 16 named colors, the 256 indexed colors and 24-bit colors.

#### Scenario: A color across two lines
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `[32mgreen` and then the line `still` ESC `[0m done`
- **THEN** the cells of `green` and `still` are green
- **AND** the cells of `done` have the default style

#### Scenario: Indexed and 24-bit colors
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `[38;5;208mA` ESC `[38;2;10;20;30mB`
- **THEN** the cell of `A` has the indexed color 208
- **AND** the cell of `B` has the color with red 10, green 20 and blue 30

### Requirement: An unfinished line shows once
A prompt event of a world SHALL show as the last row of its pane. A later prompt of the same world, or a line of its game in the same pane, SHALL replace that row. Each event SHALL start the escape parser in its ground state. Only a line event SHALL change the SGR style that carries to the next line.

#### Scenario: A line in two reads
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends `hel` in one read and `lo` with a line end in a later read
- **THEN** the screen shows `hello` on exactly one row
- **AND** no row shows `hel` on its own

#### Scenario: A prompt with no line end
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends `Name: ` with no line end
- **THEN** the last row of the pane shows `Name: `

#### Scenario: A read that ends inside an escape sequence
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends `ab` ESC `[3` in one read, and `1mred` with a line end in a later read
- **THEN** the screen shows `abred` on exactly one row
- **AND** the cells of `red` are red

#### Scenario: A prompt does not carry its style
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends ESC `[31mName: ` with no line end, then the line `plain`
- **THEN** the cells of `plain` have the default style

#### Scenario: An open OSC
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` ESC `]0;title` and then the line `next`
- **THEN** the screen shows `a` and `next` on two rows

#### Scenario: A notice while a prompt shows
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the prompt `HP: 10>`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the last row of the pane is still `HP: 10>`, and the row above it shows the notice

#### Scenario: A disconnect while a prompt shows
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the prompt `HP: 10>`
- **WHEN** the world disconnects
- **THEN** the last row of the pane is the system line of the disconnect, and no row shows `HP: 10>`

### Requirement: A reset clears each pane
At a Reset of the server, the client SHALL clear the lines, the unfinished line, the scroll position and the selection of each world. It SHALL also reset the SGR style of each world to the default.

#### Scenario: A reset
- **GIVEN** the pane of `alpha/aria` shows the unfinished line `Name: ` and a selection, and the last game line set the color red
- **WHEN** the server sends a Reset, and then the game sends the line `after`
- **THEN** the pane shows only `after`, at the bottom
- **AND** the cells of `after` have the default style

### Requirement: Keys and the mouse scroll the pane
PageUp SHALL scroll the pane that has the scroll keys back by its height less one row, and PageDown SHALL scroll it forward by the same amount. The requirement "One output pane has the scroll keys" gives that pane. The step SHALL be at least one row. Each step of the mouse wheel SHALL scroll a pane by 3 rows. If the user presses Enter, the pane of the current world SHALL return to the bottom, unless the text runs a scroll entry.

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

#### Scenario: Enter keeps the place of another pane
- **GIVEN** the layout of the scenario "The wheel over another pane", with the pane of `dm` scrolled back and the pane of `main` scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `main` shows the newest line on its last row
- **AND** the rows of the pane of `dm` do not change

### Requirement: Each world keeps its own scroll position
Each world SHALL have its own pane, with its own scroll position and selection. A change of focus SHALL keep the position of each pane.

#### Scenario: Back to a scrolled world
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user presses Alt+Right and then Alt+Left
- **THEN** the pane of `alpha/aria` shows the same rows as before

### Requirement: A drag copies through OSC 52
A drag of the left mouse button in the pane SHALL select the text from the press to the release. At the release, the client SHALL write the copy text of the selection to the terminal as an OSC 52 sequence for the clipboard. A click with no drag SHALL clear the selection.

#### Scenario: Copy by drag
- **GIVEN** the pane shows the row `You say, "hello"`
- **WHEN** the user drags from the `h` of `hello` to its `o` and releases
- **THEN** the client writes ESC `]52;c;aGVsbG8=` and then ESC `\`
- **AND** the cells of `hello` are in reverse

#### Scenario: A click clears
- **GIVEN** the pane shows a selection
- **WHEN** the user clicks once in the pane
- **THEN** no cell of the pane is in reverse

### Requirement: The client measures character widths at startup
Before its first frame, the client SHALL ask the terminal for the state of mode 2027. It SHALL also ask for the cursor position after one grapheme of each width class. It SHALL end the queries with a device attributes query. If the terminal knows mode 2027 and the mode is off, the client SHALL turn it on. The pane SHALL use the widths that the terminal gave.

#### Scenario: A terminal that adds code point widths
- **GIVEN** a terminal that answers the cursor position query after `👨‍👩‍👧` at column 9, so the width of that class is 8
- **WHEN** the client starts, and the game sends the line `👨‍👩‍👧x`
- **THEN** the cell of `x` is at column 9 of the text area, which is column 10 of the screen

#### Scenario: A terminal that does not answer
- **GIVEN** a terminal that answers no query
- **WHEN** the user starts `mu client`
- **THEN** the top row shows the worlds
- **AND** after the game line `👨‍👩‍👧x`, the cell of `x` is at column 3 of the text area, because the `unicode-width` value of `👨‍👩‍👧` is 2

#### Scenario: A late answer
- **GIVEN** a terminal that answers the queries only after the client draws its first frame
- **WHEN** the answers arrive
- **THEN** the editor stays empty

### Requirement: A paste during the width queries is one paste
A bracketed paste that comes during the width queries at startup SHALL be one paste, as the requirement "A paste is one edit" of `input-editor` says. If a paste is still open when the client stops the queries, the client SHALL read on to the end of the paste, for at most 500 ms more.

#### Scenario: A paste during the queries
- **GIVEN** a terminal that sends a bracketed paste of `one` CR `two` before its answers
- **WHEN** the client starts
- **THEN** the editor holds the lines `one` and `two`
- **AND** the server records no event

#### Scenario: A paste split across reads
- **GIVEN** a terminal that sends a bracketed paste in parts, with a cut at any byte
- **WHEN** the client reads the parts
- **THEN** the client gives one paste with the whole text

### Requirement: The client restores the terminal
The client SHALL turn on mouse capture and bracketed paste at the start. When it exits, it SHALL first turn off mode 2026. Then it SHALL turn off mouse capture, bracketed paste and each mode that it turned on, mode 2027 included. If it pushed kitty keyboard flags, it SHALL pop them. Then it SHALL leave the alternate screen. The panic hook SHALL restore the terminal in the same way.

#### Scenario: The modes at exit
- **GIVEN** a terminal that reports mode 2027 as known and off, so the client turned on mouse capture and mode 2027
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes the sequences that turn off mouse capture and mode 2027 before it exits

#### Scenario: Mode 2027 was already on
- **GIVEN** a terminal that reports mode 2027 as on
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes the sequence that turns off mouse capture
- **AND** the client writes no sequence that turns off mode 2027

#### Scenario: Bracketed paste at the start and at exit
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes ESC `[?2004h` before its first frame
- **AND** the client writes ESC `[?2004l` before it exits

#### Scenario: Mode 2026 at exit
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes ESC `[?2026l` after its last frame, before the sequences that turn off mouse capture

#### Scenario: A panic in the middle of a frame
- **GIVEN** the client wrote ESC `[?2026h` and did not end the frame
- **WHEN** the panic hook restores the terminal
- **THEN** it writes ESC `[?2026l` first, before the sequence that leaves the alternate screen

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

### Requirement: The sends to a world go in order
The client SHALL send the texts of a world to the server in the order of the keys, from Enter, Alt+Enter and Ctrl+Enter alike. It SHALL send a text of a world only after the server answered the text of that world before it. A key that sends SHALL clear the editor also while an earlier text waits. A text that waits for one world SHALL NOT delay a text for another world. The queue of the sends of `mu-client` SHALL give this order.

#### Scenario: Two sends of Enter
- **GIVEN** the user typed `one` and pressed Enter in `alpha/aria`, and the server did not answer yet
- **WHEN** the user types `two` and presses Enter
- **THEN** the editor is empty, and the client did not send `two` yet
- **AND** after the server answers `one`, the client sends `two`

#### Scenario: A send while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one` and `two`, and the server did not answer `one` yet
- **WHEN** the user types `next` and presses Enter or Alt+Enter
- **THEN** the editor is empty
- **AND** the server gets `one`, `two` and `next` in this order, each after the answer for the one before

#### Scenario: A send of each line while a send waits
- **GIVEN** the user typed `one` and pressed Enter in `alpha/aria`, and the server did not answer yet
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+Enter
- **THEN** the server gets `one`, `one` and `two` in this order, each after the answer for the one before

#### Scenario: A send to another world
- **GIVEN** the user typed `before` and pressed Enter in `alpha/aria`, and the server did not answer yet
- **WHEN** the user presses Alt+Right, types `one` and presses Enter
- **THEN** the client sends `one` to `beta/bryn` at once

#### Scenario: An answer names its send
- **GIVEN** the user typed `one` and pressed Enter two times in `alpha/aria`, and the server did not answer yet
- **WHEN** the server answers the first send
- **THEN** the client sends the second `one`
- **AND** a second answer for the first send sends nothing

### Requirement: A refused text stops the sends after it
If the server refuses a text, the client SHALL send none of the texts that wait for the same world. A send with no reply in time, as the requirement "A send with no reply is refused" states, counts as a refusal. The client SHALL put the refused text alone in the editor of the refused world, with the cursor at its start. It SHALL put each text that waited behind it, and then the text that this editor held, into the input history of that world. Up in that world SHALL then give them in that order.

#### Scenario: A line that the server refuses
- **GIVEN** the editor holds the lines `one`, `two` and `three`, and a test server that accepts `one` and refuses `two`
- **WHEN** the user presses Alt+Enter
- **THEN** the server gets `one` and `two`, and it does not get `three`
- **AND** the screen shows a warning line
- **AND** the editor holds `two` alone
- **AND** after Up the editor holds `three`

#### Scenario: The last line is refused
- **GIVEN** the user pressed Alt+Enter on the lines `one` and `two`, and the server accepted `one`
- **WHEN** the user types `later`, and the server refuses `two`
- **THEN** the editor holds `two` alone
- **AND** after Up the editor holds `later`

#### Scenario: A refused send of Enter with a send after it
- **GIVEN** the user typed `one` and pressed Enter, typed `two` and pressed Enter, and the server did not answer yet
- **WHEN** the user types `later`, and the server refuses `one`
- **THEN** the server does not get `two`
- **AND** the editor holds `one` alone
- **AND** after Up the editor holds `two`, and after a second Up it holds `later`

#### Scenario: The sends stay apart
- **GIVEN** the user typed `a`, Ctrl+J and `b` and pressed Enter, then typed `c` and pressed Enter, and the server did not answer yet
- **WHEN** the server refuses the first text
- **THEN** the editor holds the lines `a` and `b`
- **AND** after Up the editor holds `c` alone

#### Scenario: A refusal after the stream ended
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, the server did not answer `one` yet, and the event stream ended
- **WHEN** the server refuses `one`
- **THEN** the editor holds `one` alone
- **AND** after Up the editor holds `two`, and after a second Up it holds `three`

### Requirement: A refusal changes only its world
After a refusal, the client SHALL NOT change the editor or the history of another world. It SHALL show the reason as a warning line in the pane of the refused world. If texts went into the history, the line SHALL also hold their count, as `(<n> in history)`. A key that sends after that SHALL send at once.

#### Scenario: A refusal out of focus
- **GIVEN** the current world is `alpha/aria`, and the line `b2` waits behind the send `b1` in `beta/bryn`
- **WHEN** the user types `typed`, and the server refuses `b1`
- **THEN** the editor holds `typed`
- **AND** after Alt+Right to `beta/bryn`, the editor holds `b1` alone
- **AND** after Up the editor holds `b2`

### Requirement: The client takes back the texts that wait when the stream ends
If the event stream ends, or the server resets, the client SHALL take back each text that waits behind the text with the server. For each world, the first of them SHALL go alone in the editor of that world, with the cursor at its start, and the others and the text that this editor held SHALL go into the input history of that world. The client SHALL show an error line that holds their count and the count of each world. The text with the server SHALL stay, and its reply SHALL act on it alone.

#### Scenario: The stream ends while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the user types `later`, and the event stream ends
- **THEN** the editor holds `two` alone
- **AND** the screen shows an error line that contains `2 lines that waited`
- **AND** after Up the editor holds `three`, and after a second Up it holds `later`
- **WHEN** the server answers `one`
- **THEN** the server records no player event after `one`

#### Scenario: Lines of two worlds wait
- **GIVEN** the line `b2` waits behind the send `b1` in `beta/bryn`, and after that the line `a2` waits behind the send `a1` in `alpha/aria`
- **WHEN** the event stream ends
- **THEN** the editor holds `a2`
- **AND** the screen shows `1 line of alpha/aria, 1 line of beta/bryn`
- **AND** after Alt+Right to `beta/bryn`, the editor holds `b2`

#### Scenario: The server resets while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the server resets
- **THEN** the editor holds `two` alone
- **AND** after Up the editor holds `three`

### Requirement: The held text during a walk of the history is the draft
When the client puts the text that an editor held into the input history, after a refusal or after the stream ends, it SHALL use the draft that a walk of the history saved, not the entry on screen.

#### Scenario: A refusal during a walk of the history
- **GIVEN** the user sent `old` to `alpha/aria`, then typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user types `draft`, presses Up, and the server refuses `one`
- **THEN** the editor holds `one` alone
- **AND** the screen shows a warning line that contains `(1 in history)`
- **AND** after Up the editor holds `draft`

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

### Requirement: The client lists the worlds again
The client SHALL ask the server for the list of the worlds after the first event of a world that it did not hold, and after the server resets. It SHALL ask for one list at a time. A list with no reply within 30 seconds SHALL count as failed. A list SHALL set the `line_break` of each world in it, and SHALL add each world in it that the client does not hold.

#### Scenario: The server resets while a list is with it
- **GIVEN** the client asked for the list of the worlds, and the reply did not come yet
- **WHEN** the server resets, and the reply of that list comes after the reset
- **THEN** the client asks for the list one more time

#### Scenario: A list with a new world
- **GIVEN** the client holds no world
- **WHEN** a list of the worlds holds `beta/bryn`
- **THEN** the top row shows `beta/bryn`

### Requirement: The client turns on the kitty keyboard protocol
The startup probe SHALL ask the terminal for its kitty keyboard flags, before the device attributes query. If the terminal answers, the client SHALL push the flag that disambiguates escape codes before its first frame. If the terminal does not answer before the probe stops, the client SHALL push no flag. A late answer SHALL NOT reach the editor.

#### Scenario: A terminal with the protocol
- **GIVEN** a terminal that answers the kitty keyboard query with ESC `[?0u`
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes ESC `[>1u` before its first frame
- **AND** the client writes ESC `[<1u` before it exits

#### Scenario: A terminal without the protocol
- **GIVEN** a terminal that answers the device attributes query and not the kitty keyboard query
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes no ESC `[>1u` and no ESC `[<1u`

#### Scenario: Shift+Enter with the protocol
- **GIVEN** the client pushed the kitty keyboard flag, and the editor holds `a`
- **WHEN** the terminal sends ESC `[13;2u` and the user types `b`
- **THEN** the editor holds `a` and `b` on 2 rows
- **AND** the server records no event

#### Scenario: A late answer of the kitty keyboard query
- **GIVEN** a terminal that answers the queries only after the client draws its first frame
- **WHEN** the answers arrive, the kitty keyboard answer among them
- **THEN** the input line stays empty
- **AND** the client writes no ESC `[>1u`

### Requirement: A send with no reply is refused
If the server gives no reply to a text within 30 seconds, the client SHALL count the text as refused. The reason SHALL say that the game can have the line or not.

#### Scenario: A server that does not answer
- **GIVEN** a call that sends `one` and never ends
- **WHEN** 30 seconds pass
- **THEN** the reply refuses `one`, and its reason contains `no answer in 30 s`

#### Scenario: A reply near the limit
- **GIVEN** a call that sends `one`
- **WHEN** the server answers 1 ms before the limit, or 1 ms after it
- **THEN** the reply before the limit takes `one`, and the reply after it refuses `one`

### Requirement: The top row counts the sends that wait
For each world with texts that wait behind the text with the server, the top row SHALL show their count as `(N waiting)` after the world. The count SHALL also hold each typed text that waits for the end of a paced send. It SHALL NOT hold a text of a paced send. For a world with a paced send, the count SHALL come after the mark of the paced send.

#### Scenario: Two lines wait
- **GIVEN** the user pressed Alt+Enter in `alpha/aria` on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **THEN** the top row shows `[alpha/aria] (2 waiting)`
- **WHEN** the server answers `one` and `two`
- **THEN** the top row shows `[alpha/aria]` with no count

#### Scenario: A typed line behind a paced send
- **GIVEN** a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **WHEN** the user types `look` and presses Enter
- **THEN** the top row shows `[alpha/aria] (sending 1/2) (1 waiting)`, and the editor is empty
- **AND** after the server takes both texts and `look`, the top row shows `[alpha/aria]` with no count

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

### Requirement: The leader, W and a digit switch to a world
By default, the key sequences `leader w 1` to `leader w 9` SHALL make the world at that place in the top row the current world. If no world is at that place, the sequence SHALL do nothing. By default, Alt+1 to Alt+9 SHALL run no entry.

#### Scenario: The second world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+G, W and 2
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: No world at that place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+G, W and 3
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Back to the first world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `beta/bryn`
- **WHEN** the user presses Ctrl+G, W and 1
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Alt and a digit run nothing
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+2
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A layer binds Alt and a digit again
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch 2"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+2
- **THEN** the top row shows `[beta/bryn]`

### Requirement: Keys scroll the pane to its ends
Alt+Home SHALL scroll the pane that has the scroll keys to its oldest line, and Alt+End SHALL return it to the bottom.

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

### Requirement: The echo line shows each line of a pose
The client SHALL split the echo line of a send at each `line_break` of its world, and show each part on its own row. The first row SHALL have the prefix `> ` and each other row two spaces. A world with no known `line_break` SHALL show the text in one row.

#### Scenario: The echo of a pose of two lines
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **AND** the current world is the fake world `alpha/aria`, whose `line_break` is `%r`
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the pane of `sent` shows a row `> one` and the next row `  two`
- **AND** the screen shows no row that holds `one%rtwo` and starts with `> `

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
- **WHEN** the user presses Ctrl+G, W and 1, types `hi` and presses Enter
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

### Requirement: The top row is the tabs block
In this spec, the top row SHALL be the block `tabs` of the layout. With the layout `default`, it SHALL be the first row of the screen. The text of each world in it SHALL be the tab label of the world, which is the world name by default.

#### Scenario: The default layout puts the tabs first
- **GIVEN** the configuration directory of the server holds no `clients` directory, and the server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 of the screen shows `[alpha/aria]`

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

### Requirement: The client follows the list of the worlds after a reload
WHEN the server tells that its list of the worlds changed, the client SHALL ask for the list again, with no restart and no key press. If a list is with the server at that time, the client SHALL ask once more after its reply. The server SHALL name its instance id with each count of the changes of its list, because each start of the server counts from 0. The client SHALL ask for the list again when the instance id or the count differs from the last pair that it saw.

#### Scenario: A new world appears
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user adds the world `beta/bryn` and runs `mu config reload`
- **THEN** the screen shows `beta/bryn`

#### Scenario: A change during a list
- **GIVEN** the client asked for the list of the worlds, and the reply did not come yet
- **WHEN** the server tells that the list changed, and the reply comes
- **THEN** the client asks for the list again

#### Scenario: The watch names the instance
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** a client opens the watch of the configuration
- **THEN** its first message carries the instance id that `GetServerStatus` reports

#### Scenario: A new instance with the same count
- **GIVEN** the client holds the list of the worlds after 1 change of the list of the instance `instance-a`
- **WHEN** the watch tells 1 change of the list of the instance `instance-b`
- **THEN** the client asks for the list again
- **AND** after its reply, the same pair again asks for nothing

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

### Requirement: A panic ends the client
IF a task of the client panics, THEN the client SHALL stop at once, and `mu client` SHALL exit with status 1. After the panic hook ran, the client SHALL begin no new frame, and it SHALL act on no other key, event or reply. The client SHALL NOT wait for a key or for the time limit of a call.

#### Scenario: No frame after the panic hook
- **GIVEN** the panic hook of the client ran for a task of the call `send`
- **WHEN** the client comes to draw its next frame
- **THEN** it draws nothing on the screen
- **AND** it ends with the error `the send call panicked`

#### Scenario: A panic while the client waits for a key
- **GIVEN** the event loop waits, with no key, event or reply to take
- **WHEN** the panic hook of the client runs for a task that is no call
- **THEN** the loop ends with the error `a task of the client panicked`, with no key pressed

#### Scenario: A key after the panic hook
- **GIVEN** the panic hook of the client ran for a task of the call `send`, and the editor holds `hi`
- **WHEN** the event loop takes the key Enter
- **THEN** the loop ends with the error `the send call panicked`
- **AND** the editor still holds `hi`, and the client sends nothing

### Requirement: The error of a panic names its task
IF the task that panicked was a call of the client to the server, THEN the last line of `mu client` on stderr SHALL be `mu client: the <call> call panicked`. A timer of the client counts as a call here. `<call>` SHALL be `send`, `list`, `connect`, `disconnect`, `config`, `layout` or `timer`. For any other task, the last line SHALL be `mu client: a task of the client panicked`.

#### Scenario: A send whose task panics
- **GIVEN** a call that sends `one` to `alpha/aria`, and the task of the call panics
- **WHEN** the event loop takes the end of the call
- **THEN** the loop ends with the error `the send call panicked`

#### Scenario: A list whose task panics
- **GIVEN** a call that lists the worlds, and the task of the call panics
- **WHEN** the event loop takes the end of the call
- **THEN** the loop ends with the error `the list call panicked`

#### Scenario: A panic outside a call
- **GIVEN** the panic hook of the client ran for a task that is no call
- **WHEN** the client comes to draw its next frame
- **THEN** it draws nothing on the screen
- **AND** it ends with the error `a task of the client panicked`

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
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main` with `[outputs.sent]` `worlds = ["*"]`, and the fake worlds `alpha/aria` and `beta/bob` exist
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

### Requirement: The client draws the replay of the journal once
WHEN a Reset comes with a last sequence number of 1 or more, the client SHALL start a catch-up. The start of the client begins with a Reset. WHILE the catch-up runs, the client SHALL draw no line of the replay. The catch-up SHALL end at the event with that number. The client SHALL then draw its layout with each pane at its bottom.

#### Scenario: The replay at the start
- **GIVEN** a server with the fake world `alpha/aria`, whose journal holds the lines `You say, "line-001"` to `You say, "line-200"`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the screen shows `You say, "line-200"`
- **AND** the client never wrote `line-001` to the terminal

#### Scenario: The scrollback is whole
- **GIVEN** the client of the scenario "The replay at the start" shows `You say, "line-200"`
- **WHEN** the user presses Alt+Home
- **THEN** the screen shows `You say, "line-001"`

#### Scenario: A Reset in the middle of a session
- **GIVEN** the client shows its layout, and the editor of `alpha/aria` holds `draft`
- **WHEN** a Reset comes with the last sequence number 3, and then the events 1 and 2
- **THEN** the client draws no frame after any of them
- **WHEN** the event 3 comes
- **THEN** the client draws its layout, the pane shows the lines of the events 1 to 3, and the editor holds `draft`

#### Scenario: A world sends a line during the catch-up
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the events 1 to 3 come, and then the event 4, which a world sent during the catch-up
- **THEN** the catch-up ends at the event 3
- **AND** the client draws a frame after the event 4, as after each live event

#### Scenario: A journal with no event
- **GIVEN** a server with no world, and a journal that holds no event
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `no worlds`, and a typed `x` goes into the editor

#### Scenario: A Reset to an empty journal during a catch-up
- **GIVEN** a Reset came with the last sequence number 3, and the client read the event 1
- **WHEN** a second Reset comes with the last sequence number 0
- **THEN** the catch-up ends, and the pane of `alpha/aria` shows no line of the first journal

### Requirement: A box shows the progress of a catch-up
WHEN a catch-up runs for 100 milliseconds, the client SHALL draw a framed box in the middle of an empty screen. It SHALL draw the box again every 100 milliseconds. The box SHALL show the title `loading the journal`, a progress bar and `<read> of <all> events`. `<all>` SHALL count the numbers from the oldest to the last sequence number of the catch-up, and `<read>` the ones up to the last event read. Before the box, the screen SHALL keep its last frame.

#### Scenario: The box
- **GIVEN** the client reads a journal with the last sequence number 200 and the oldest sequence number 1, in a terminal of 80 columns and 24 rows
- **WHEN** the stream stops after the event 50, and 100 milliseconds pass
- **THEN** the screen shows a frame with `loading the journal`, and `50 of 200 events` inside it
- **AND** a quarter of the progress bar is full
- **AND** the screen shows no tab, no editor and no statusline, and the terminal cursor is hidden

#### Scenario: The box before the first event
- **GIVEN** a Reset came with the oldest sequence number 901 and the last sequence number 1000
- **WHEN** 100 milliseconds pass with no event
- **THEN** the box shows `0 of 100 events`, and the progress bar is empty

#### Scenario: A short catch-up shows no box
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the events 1 to 3 come before 100 milliseconds pass
- **THEN** the first frame after the Reset shows the layout

#### Scenario: A journal that dropped its oldest events
- **GIVEN** a Reset came with the oldest sequence number 901 and the last sequence number 1000
- **WHEN** the client read the event 925, and the box shows
- **THEN** the box shows `25 of 100 events`

#### Scenario: A reply does not draw the layout
- **GIVEN** a catch-up runs, and the box does not show yet
- **WHEN** the reply to the list of the worlds comes
- **THEN** the client draws no frame after it

#### Scenario: The first list ends during a catch-up
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and a Reset came with the last sequence number 3
- **WHEN** the list ends with the world `alpha/aria`, and the events 1 to 3 come before 100 milliseconds pass
- **THEN** the first frame after the Reset shows `[alpha/aria]` in the top row

#### Scenario: The smallest screen
- **GIVEN** a catch-up runs in a terminal of 40 columns and 8 rows
- **WHEN** the box shows
- **THEN** the screen shows the whole frame, the title, the bar and the count

#### Scenario: A screen under the minimum
- **GIVEN** a catch-up runs in a terminal of 39 columns and 24 rows
- **WHEN** 100 milliseconds pass
- **THEN** row 1 shows `need 40x8, have 39x24`, and the screen shows no box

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

### Requirement: A catch-up ends an edit on the screen
WHEN a catch-up starts, the client SHALL close an open modal. It SHALL end arrange mode and a drag of a border with no save. At the live point, a notice SHALL say that the journal loaded again, so arrange mode or the drag ended. The catch-up SHALL change no editor text and no input history. The texts that wait SHALL still go back to the editor, as after each Reset.

#### Scenario: A Reset in arrange mode
- **GIVEN** the client is in arrange mode, and the user changed the layout
- **WHEN** a Reset with the last sequence number 3 and the events 1 to 3 come
- **THEN** the screen shows the layout from before arrange mode
- **AND** a notice contains `the journal loaded again, so arrange mode ended with no save`

#### Scenario: A Reset during a drag
- **GIVEN** the user holds the left button on a border and moved it
- **WHEN** a Reset starts a catch-up, the user releases the button, and the catch-up ends
- **THEN** a later move of the mouse moves no border
- **AND** a notice contains `the journal loaded again, so the drag ended with no save`

#### Scenario: A Reset with texts that wait
- **GIVEN** the user sent `one`, `two` and `three` to `alpha/aria`, and the server did not answer yet
- **WHEN** a Reset with the last sequence number 3 and the events 1 to 3 come
- **THEN** the editor holds `two`, and Up shows `three`

#### Scenario: A Reset with the list of commands open
- **GIVEN** the list of commands is open
- **WHEN** a Reset with the last sequence number 3 and the events 1 to 3 come
- **THEN** the screen shows the layout with no modal

### Requirement: A catch-up goes on after a lost stream
IF the event stream ends during a catch-up, THEN the catch-up SHALL go on, and the box SHALL show `disconnected` until the resume. The hint of an armed quit SHALL show in place of it. After the resume, the catch-up SHALL end at the last sequence number that the new stream gives.

#### Scenario: The stream ends in the middle
- **GIVEN** a Reset came with the last sequence number 6, and the client read the events 1 and 2
- **WHEN** the stream ends, and the box shows
- **THEN** the box shows `2 of 6 events` and `disconnected`
- **WHEN** the stream resumes with the last sequence number 8
- **THEN** the box shows `2 of 8 events` and no `disconnected`
- **AND** the catch-up ends at the event 8

#### Scenario: The resume has nothing to read
- **GIVEN** a Reset came with the last sequence number 6, the client read the events 1 to 4, and the stream ended
- **WHEN** the stream resumes with the last sequence number 4
- **THEN** the catch-up ends

#### Scenario: The journal dropped events before the resume
- **GIVEN** a Reset came with the last sequence number 6, the client read the events 1 and 2, and the stream ended
- **WHEN** the stream resumes with the last sequence number 9, and its first event is the event 5, because the journal dropped the events 3 and 4
- **THEN** the box shows `5 of 9 events`, and the catch-up ends at the event 9

### Requirement: A resume with no Reset starts no catch-up
WHEN the event stream resumes with no Reset and no catch-up runs, the client SHALL draw each event of the gap as it comes. Each key SHALL act in that time.

#### Scenario: A gap after a lost stream
- **GIVEN** the client read the events 1 to 6, and the stream ended
- **WHEN** the stream resumes with the last sequence number 9, and the event 7 comes
- **THEN** the client draws a frame after the event 7
- **AND** a typed `x` goes into the editor

### Requirement: A notice says that a catch-up dropped text
WHEN a catch-up that dropped text ends, the client SHALL show a warning that says that typed text was dropped. Dropped text is a paste with at least one character, or a key that would type a character and runs no entry and no step of a key sequence. A catch-up that a second Reset replaces SHALL pass its dropped text on.

#### Scenario: A line typed across the live point
- **GIVEN** a catch-up runs, and the user typed `page bob=`
- **WHEN** the catch-up ends, and the user then types `secret`
- **THEN** the editor holds `secret`
- **AND** a notice contains `typed text was dropped`

#### Scenario: A dropped paste
- **GIVEN** a catch-up runs, and the user pasted `hello`
- **WHEN** the catch-up ends
- **THEN** a notice contains `typed text was dropped`

#### Scenario: A second Reset
- **GIVEN** a catch-up runs, and the user typed `x`
- **WHEN** a second Reset comes, and its catch-up ends
- **THEN** a notice contains `typed text was dropped`

#### Scenario: A Reset to an empty journal
- **GIVEN** a catch-up runs, and the user typed `x`
- **WHEN** a second Reset comes with the last sequence number 0
- **THEN** a notice contains `typed text was dropped`

#### Scenario: Keys that type no text
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C, Enter, Up and Ctrl+G, and turned the mouse wheel
- **WHEN** the catch-up ends
- **THEN** no notice contains `typed text was dropped`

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

### Requirement: Each frame is one synchronized update
WHEN the client draws a frame, it SHALL first write ESC `[?2026h` and send it to the terminal. It SHALL then write the frame and place or hide the cursor. After that, it SHALL write ESC `[?2026l`, also when the begin or the frame failed. After the panic hook ran, the client SHALL write no ESC `[?2026h`.

#### Scenario: A line that scrolls the pane
- **GIVEN** the client shows the greeting of the fake world `alpha/aria`, and the pane is full
- **WHEN** the world sends a line, so the pane scrolls
- **THEN** each cursor move and each show of the cursor in the output of the client comes between an ESC `[?2026h` and the next ESC `[?2026l`

#### Scenario: The end comes after the cursor
- **WHEN** the client draws a frame with the cursor in the editor
- **THEN** it writes ESC `[?2026h` and flushes it before any cell of the frame
- **AND** it writes ESC `[?2026l` after the move of the cursor to the editor

#### Scenario: A frame that fails
- **GIVEN** a terminal that refuses the cells of the frame
- **WHEN** the client draws a frame
- **THEN** the frame ends with the error of the terminal
- **AND** the client writes ESC `[?2026l` after ESC `[?2026h`

#### Scenario: A begin that fails
- **GIVEN** a terminal that refuses each flush
- **WHEN** the client draws a frame
- **THEN** the frame ends with the error of the terminal, and draws no cell
- **AND** the client writes ESC `[?2026l` after ESC `[?2026h`

#### Scenario: No frame after the panic hook
- **GIVEN** the panic hook of the client ran
- **WHEN** the client comes to draw its next frame
- **THEN** it writes no byte, and no ESC `[?2026h`

### Requirement: A lost stream gives a notice with its cause
WHEN the event stream ends, the client SHALL add one notice of the level error, `the client lost the server: <cause>`. The cause SHALL be `the server closed the stream` for an end with no error, and else the text of the error. WHILE the top row shows `disconnected`, the client SHALL add no second notice of a loss.

#### Scenario: A lost stream through a relay
- **GIVEN** the client shows `alpha/aria`, and reads the stream through a relay
- **WHEN** the relay cuts the connection and holds
- **THEN** the top row shows `disconnected`, and the alert bar shows the notice of the loss
- **AND** after the user presses Esc, the screen shows exactly one line that contains `the client lost the server: `

#### Scenario: The cause of an end with no error
- **GIVEN** the client follows a server, and the top row does not show `disconnected`
- **WHEN** the event stream ends with no error
- **THEN** the notices hold the error line `the client lost the server: the server closed the stream`

#### Scenario: The cause of an error
- **GIVEN** the client follows a server, and the top row does not show `disconnected`
- **WHEN** the event stream ends with the error `unavailable: connection reset`
- **THEN** the notices hold the error line `the client lost the server: unavailable: connection reset`

#### Scenario: A second loss before the stream is back
- **GIVEN** the event stream ended, and the top row shows `disconnected`
- **WHEN** the event stream ends once more before it resumes or starts again
- **THEN** the notices hold exactly one line that contains `the client lost the server: `

#### Scenario: A loss after a resume
- **GIVEN** the event stream ended and resumed, and the notices hold one line of the loss
- **WHEN** the event stream ends once more
- **THEN** the notices hold two lines that contain `the client lost the server: `

#### Scenario: The notice stays after the server starts again
- **GIVEN** the notices hold one line of a loss, and the server starts again with a new journal
- **WHEN** the client reads the events of the new journal
- **THEN** the notices still hold the line of the loss
- **AND** after the user presses Esc, the outputs that show the stream `notices` still show the line

### Requirement: The terminal client limits each call
The terminal client SHALL run each call to the server under the default time limit of `mu-client`, which is 30 seconds.

#### Scenario: The limit of the terminal client
- **WHEN** a test reads the limit of the client that the verb `mu client` gives to the terminal client
- **THEN** the limit is 30 seconds

### Requirement: The client asks for the pictures on the screen
WHERE the terminal has the kitty graphics protocol, the client SHALL draw pictures. It SHALL ask for a picture only after a frame showed its image line. WHERE the terminal has no kitty graphics protocol, the client SHALL show no image line and ask for no picture.

#### Scenario: A line on the screen
- **GIVEN** a terminal with the kitty graphics protocol
- **WHEN** an event names a picture, and a frame shows its image line
- **THEN** the client asks for the picture

#### Scenario: A line above the screen
- **GIVEN** a terminal with the kitty graphics protocol, and a pane whose image line is above the top row since its first frame
- **WHEN** the pane renders
- **THEN** the client asks for no picture
- **AND** after a scroll to the line, the client asks for it

#### Scenario: Five pictures on one screen
- **GIVEN** a frame that shows five image lines with five URLs
- **WHEN** the client asks for four of them, and the first answer comes
- **THEN** the client draws no frame for the fifth one before that answer, and then asks for it

#### Scenario: A terminal without the protocol
- **GIVEN** a terminal without the kitty graphics protocol
- **WHEN** an event names a picture
- **THEN** the pane shows only the text line, and the client asks for no picture

### Requirement: The terminal gets a picture before the frame that shows it
WHEN a picture comes, the client SHALL send it to the terminal before the first frame with its placeholders. Two image lines with the same content id SHALL use one picture of the terminal, and the client SHALL send it one time.

#### Scenario: A picture comes
- **GIVEN** an image line that shows its URL
- **WHEN** the client takes the answer with the picture
- **THEN** the update gives the effect that sends the picture, and the next frame shows its placeholders with the same image id

#### Scenario: The client lost a change
- **GIVEN** an answer waits in the core, and the queue of the client dropped the change that names it
- **WHEN** the client takes a new snapshot
- **THEN** the client takes the answer and sends the picture

#### Scenario: One picture at two URLs
- **GIVEN** two image lines with different URLs, whose answers have the same content id
- **WHEN** both answers come
- **THEN** the client sends one picture, and both lines show the same image id

### Requirement: A picture has a size in cells
The client SHALL show a picture at its size in pixels, and it SHALL round each side up to whole cells. It SHALL make a larger picture smaller, with its proportions, to at most 40 columns and 20 rows. IF the terminal does not give the size of a cell, THEN the client SHALL use 10 by 20 pixels.

#### Scenario: A small picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 95 by 41 pixels comes
- **THEN** it takes 10 columns and 3 rows

#### Scenario: A wide picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 960 by 480 pixels comes
- **THEN** it takes 40 columns and 10 rows

#### Scenario: A high picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 400 by 800 pixels comes
- **THEN** it takes 20 columns and 20 rows

#### Scenario: A thin picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 960 by 1 pixels comes
- **THEN** it takes 40 columns and 1 row

#### Scenario: No cell size
- **GIVEN** a terminal that does not give the size of a cell
- **WHEN** a picture of 100 by 100 pixels comes
- **THEN** it takes 10 columns and 5 rows

### Requirement: An error of the terminal shows
IF the terminal answers a picture with an error, THEN each image line of that picture SHALL show its URL with the error as the reason. The client SHALL remember the last 512 refused pictures and SHALL NOT send one of them again. No part of the answer SHALL act as a key.

#### Scenario: A refused picture
- **GIVEN** the client sent a picture with the id 300
- **WHEN** the terminal answers ESC `_Gi=300;ENOMEM:no space` ESC `\`, and then the answer to the device attributes
- **THEN** the row shows `no picture, the terminal refused it (ENOMEM:no space)` and the URL
- **AND** the editor gets no text

#### Scenario: An accepted picture
- **GIVEN** the client sent a picture
- **WHEN** the terminal answers only the device attributes
- **THEN** the line still shows the picture

#### Scenario: Two pictures in a row
- **GIVEN** the client sent the pictures 300 and 301
- **WHEN** the device attributes come for the first, and then an error for 301 and the device attributes again
- **THEN** only the line of 301 shows a reason

#### Scenario: A key between two answers
- **GIVEN** the client sent a picture and waits for the answer
- **WHEN** the user types `a`
- **THEN** the editor holds `a`

#### Scenario: A long answer
- **WHEN** the terminal answers a picture with an error text of 600 characters, and then the answer to the device attributes
- **THEN** the line shows its URL and the start of the error, and the editor gets no text

#### Scenario: The refused picture at another URL
- **GIVEN** the terminal refused a picture
- **WHEN** an answer for another URL has the same content id
- **THEN** the client sends nothing, and the line shows the same reason

#### Scenario: An answer for an unknown picture
- **WHEN** the terminal answers with an error for an image id that the client did not send
- **THEN** no line changes, and the editor gets no text

### Requirement: The client asks again only if that can help
IF an answer says that a later request cannot work, THEN the client SHALL NOT ask for that URL again while it holds the failure. IF a later request can work, THEN the client SHALL ask again with the first frame that shows the line at least 60 seconds after the answer. The client SHALL hold at most 512 failures, and the oldest one SHALL go first.

#### Scenario: A failure that stays
- **GIVEN** an answer that the address is not public
- **WHEN** frames show the line for 10 minutes
- **THEN** the client asks no second time

#### Scenario: A failure that can pass
- **GIVEN** an answer that says that a later request can work
- **WHEN** a frame shows the line after 59 seconds and another one after 60 seconds
- **THEN** the client asks again only with the second frame

### Requirement: The terminal holds few pictures
The client SHALL keep at most 64 pictures in the terminal. WHEN one more comes, the client SHALL delete the picture whose lines were on the screen the longest time ago, and those lines SHALL show their URL. It SHALL NOT delete a picture of the last frame. WHILE the last frame shows 64 pictures, the client SHALL ask for no other one. WHEN the line of a deleted picture is on the screen again, the client SHALL ask for it again. At its end, the client SHALL delete each picture that it sent.

#### Scenario: One more picture
- **GIVEN** 64 pictures in the terminal, and the first one is on the screen
- **WHEN** one more picture comes
- **THEN** the client deletes the picture that was on the screen the longest time ago, and not the first one

#### Scenario: More than 64 pictures on one screen
- **GIVEN** a frame that shows 65 image lines with 65 pictures
- **WHEN** 64 pictures are in the terminal, and more frames follow
- **THEN** the last line shows its URL, the client deletes no picture, and it makes no new request

#### Scenario: Back to a deleted picture
- **GIVEN** the client deleted a picture from the terminal
- **WHEN** a frame shows its line again
- **THEN** the line shows its URL, and the client asks for the picture

#### Scenario: The end of the client
- **GIVEN** the client sent 2 pictures
- **WHEN** the user quits
- **THEN** the terminal gets the command that deletes each of the 2 pictures

### Requirement: Ctrl+P and Ctrl+N act as Up and Down
In the panes, Ctrl+P SHALL run what Up runs, and Ctrl+N SHALL run what Down runs, by default.

#### Scenario: Ctrl+P and Ctrl+N walk the history
- **GIVEN** the user sent `one` to `alpha/aria`, and typed `draft`
- **WHEN** the user presses Ctrl+P
- **THEN** the editor holds `one`
- **WHEN** the user presses Ctrl+N
- **THEN** the editor holds `draft`

#### Scenario: Ctrl+P inside a pose moves the cursor
- **GIVEN** the editor holds the lines `a` and `b`, the cursor on `b`, and the history holds `one`
- **WHEN** the user presses Ctrl+P
- **THEN** the editor still holds `a` and `b`, and the cursor is on `a`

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

### Requirement: Alt and an arrow change the current world
Alt+Right and Alt+Down SHALL make the next world the current world, and Alt+Left and Alt+Up the one before. Ctrl+N and Ctrl+P SHALL NOT change the current world by default. Each direction SHALL wrap around at the end of the list.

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

#### Scenario: Ctrl+N and Ctrl+P keep the current world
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

#### Scenario: One world stays the current world
- **GIVEN** a server with the one fake world `alpha/aria`
- **WHEN** the user presses Alt+Right and then Alt+Left
- **THEN** the top row shows `[alpha/aria]`

### Requirement: The tab of a world marks unseen news
WHILE a world is not the current world and has news that the user did not see, the client SHALL show `*` after its name in the top row. The core decides which events are news, as the capability client-model states. An anti-idle line and the echo of a send SHALL NOT give that mark, whatever the layout shows. WHEN that world becomes the current world, the mark SHALL go.

#### Scenario: Activity mark
- **GIVEN** the current world is `alpha/aria`
- **WHEN** a test sends `ping` to `beta/bryn` through the API, and the fake world answers `You say, "ping"`
- **THEN** the top row shows `beta/bryn*`
- **AND** after Alt+Right the top row shows `[beta/bryn]` with no `*`

#### Scenario: An anti-idle line gives no mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the top row shows `beta/bryn` with no `*`

#### Scenario: An anti-idle line in an output of all worlds gives no mark
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main` and `output as sent right of main` with `[outputs.sent]` `worlds = ["*"]`, the current world is `alpha/aria`, and the tab of `beta/bryn` has no `*`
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

#### Scenario: A hidden echo gives no mark
- **GIVEN** the client has `echo = "hide"`, the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends a player event of `beta/bryn` with the text `hello`
- **THEN** the top row shows `beta/bryn` with no `*`

#### Scenario: A second screen
- **GIVEN** two clients with the device names `desk` and `laptop`, both with the current world `alpha/aria`, and both show `beta/bryn*`
- **WHEN** the user presses Alt+Right in `laptop`, and its pane shows the lines of `beta/bryn`
- **THEN** the top row of `desk` shows `beta/bryn` with no `*`

#### Scenario: A client that starts again
- **GIVEN** the user read each line of `beta/bryn` in a client, made `alpha/aria` the current world and left the client
- **WHEN** the user starts a client with the current world `alpha/aria`
- **THEN** the top row shows `beta/bryn` with no `*` after the load

### Requirement: A prompt with no visible text changes nothing in the pane
IF a game sends a prompt with no visible text, THEN the pane of its world SHALL show the same rows as before that prompt. A visible unfinished line SHALL stay the last row.

#### Scenario: A keepalive after a line
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the line `Bryn waves.`
- **WHEN** the game sends ESC `[0m` with no line end
- **THEN** the last row of the pane is still `Bryn waves.`

#### Scenario: A keepalive after a visible prompt
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the prompt `HP 10> `, which GA ended
- **WHEN** the game sends ESC `[0m` and GA
- **THEN** the last row of the pane is still `HP 10> `

### Requirement: The client reads the focus of its window
The client SHALL ask the terminal to report the focus of its window, and SHALL end the request when it leaves the terminal. A window that reported nothing SHALL count as a window with the focus. The start of the focus SHALL count as a use, as a key, a mouse action and a paste do.

#### Scenario: The mode of the terminal
- **WHEN** the client starts in a terminal, and the user then quits it
- **THEN** the terminal got `ESC [ ? 1004 h` at the start and `ESC [ ? 1004 l` at the end

#### Scenario: A window with no focus
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and the terminal of `desk` sent `ESC [ O`
- **WHEN** the game of `alpha/aria` sends a line
- **THEN** the top row of `laptop` shows `alpha/aria*`
- **AND** after the terminal of `desk` sent `ESC [ I`, the top row of `laptop` shows `alpha/aria` with no `*`

#### Scenario: A terminal that reports nothing
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and no terminal reported its focus
- **WHEN** the user presses a key in `desk`, and the game of `alpha/aria` sends a line
- **THEN** the top row of `laptop` shows `alpha/aria` with no `*`

### Requirement: Only a drawn pane at its newest row counts
The client SHALL count a pane as visible for the read positions only if the last frame drew the pane, and the pane was not scrolled back.

#### Scenario: A pane that is scrolled back
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and the user scrolled back the pane of `desk`
- **WHEN** the game of `alpha/aria` sends a line
- **THEN** the top row of `laptop` shows `alpha/aria*`
- **AND** after the user scrolled `desk` to the newest line, the top row of `laptop` shows `alpha/aria` with no `*`

#### Scenario: A pane behind another one of its stack
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and the pane of the output `chat` is behind another pane of its stack in `desk`
- **WHEN** the game of `alpha/aria` sends a line that only the output `chat` shows
- **THEN** the top row of `laptop` shows `alpha/aria*`

### Requirement: The wheel scrolls the pane under the pointer
WHEN a step of the mouse wheel runs a scroll entry over a cell of an output pane, its title row included, the client SHALL scroll that pane. In a stack, that is the block in front, and in a block with tabs, the tab in front. Over each other cell, the client SHALL scroll the default pane of the scroll keys. The scroll entries are `scroll-up`, `scroll-down`, `scroll-page-up`, `scroll-page-down`, `scroll-top` and `scroll-bottom`. The step SHALL NOT change which pane has the scroll keys.

#### Scenario: The wheel over another pane
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm below chat`, with `[outputs.chat]` `show = ["main"]` and `[outputs.dm]` `show = ["main"]`
- **AND** the client shows `alpha/aria`, and the world has more lines than each pane shows
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the pane of `dm` shows the rows 3 rows older
- **AND** the panes of `main` and `chat` show the newest line on their last row

#### Scenario: The wheel over a title row
- **GIVEN** the layout of the scenario "The wheel over another pane"
- **WHEN** the user turns the wheel up one step over the title row of `dm`
- **THEN** the pane of `dm` shows the rows 3 rows older

#### Scenario: The wheel over a stack
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with chat`, each output shows the stream `main`, the world has more lines than each pane shows, and `dm` is in front of the stack
- **WHEN** the user turns the wheel up one step over the stack, and then brings `chat` to the front
- **THEN** the pane of `dm` showed the rows 3 rows older, and the pane of `chat` shows the newest line on its last row

#### Scenario: The wheel over a pane with tabs
- **GIVEN** the output `dm` has a group and shows the tab `all`, and that tab has more lines than the pane shows
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the pane of `dm` shows the rows of the tab `all` 3 rows older

#### Scenario: The wheel over the editor
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user turns the wheel up one step over the editor
- **THEN** the pane of `main` shows the rows 3 rows older, and the pane of `dm` shows the newest line on its last row

#### Scenario: The wheel over an output with no line
- **GIVEN** the layout of the scenario "The wheel over another pane", with `[outputs.dm]` `show = ["pages"]`, and the world sent no page
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the panes of `main` and `chat` show the newest line on their last row

#### Scenario: Another scroll entry on the wheel
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-up" = "scroll-top"`, and the layout of the scenario "The wheel over another pane"
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the pane of `dm` shows its oldest line on its first row, and the pane of `main` shows the newest line on its last row

#### Scenario: Another entry on the wheel
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-down" = "world-next"`, the layout of the scenario "The wheel over another pane" and the line `tabs above main`, and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user turns the wheel down one step over the pane of `dm`
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The wheel keeps the pane of the scroll keys
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user turns the wheel up one step over the pane of `dm`, and presses PageUp
- **THEN** the pane of `main` shows older lines, and the pane of `dm` does not move again

### Requirement: One output pane has the scroll keys
Each scroll entry that a key, a key sequence, a typed command or the list of commands runs SHALL scroll the pane that has the scroll keys. IF that pane has no line yet, THEN the entry SHALL scroll no pane.

#### Scenario: The scroll keys move the chosen pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user presses PageUp
- **THEN** the pane of `chat` shows older lines, and the panes of `main` and `dm` show the newest line on their last row

#### Scenario: A typed scroll command moves the chosen pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user types `/scroll-top` and presses Enter
- **THEN** the pane of `chat` shows its oldest line on its first row

#### Scenario: The chosen pane has no line
- **GIVEN** the layout of the scenario "The wheel over an output with no line", and the pane of `dm` has the scroll keys
- **WHEN** the user presses PageUp
- **THEN** the panes of `main` and `chat` show the newest line on their last row

### Requirement: The default pane of the scroll keys
The default pane of the scroll keys SHALL be the pane on the screen that holds the output of the pane of the current world, which the requirement "The pane of a world" of the capability client-layout gives. That SHALL also hold when another output is in front of its stack, and the output in front then scrolls. IF the screen has no room for that pane, THEN the default pane SHALL be the first output pane on the screen.

#### Scenario: Another output in front of main
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as chat with main`, each output shows the stream `main`, the world has more lines than the pane shows, and `chat` is in front of the stack
- **WHEN** the user presses PageUp, and then brings `main` to the front
- **THEN** the pane of `chat` showed older lines, and the pane of `main` shows the newest line on its last row

#### Scenario: The screen has no room for main
- **GIVEN** the layout in use has the output `chat` and, after it, the output `main`, each output shows the stream `main`, the world has more lines than the pane of `chat` shows, and the screen has room for the pane of `chat` only
- **WHEN** the user presses PageUp
- **THEN** the pane of `chat` shows older lines

### Requirement: The entry scroll-next gives the scroll keys to the next output pane
WHEN the user runs `scroll-next`, with the default key Alt+S, the client SHALL give the scroll keys to the output pane after the one that has them, in the order of the screen, and after the last one to the first. The order of the screen takes the parts of each split from left to right or from top to bottom. A stack SHALL count as one pane. IF the screen has one output pane, THEN the entry SHALL change nothing, and the choice of a block that the screen does not show SHALL stay.

#### Scenario: The next output pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user presses Alt+S
- **THEN** the pane of `chat` has the scroll keys

#### Scenario: Around the end
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user presses Alt+S three times, and presses PageUp
- **THEN** the pane of `main` shows older lines

#### Scenario: A stack is one pane
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with chat`
- **WHEN** the user presses Alt+S two times
- **THEN** the pane of the world has the scroll keys

#### Scenario: The order of the screen
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm right of main`, so the screen shows `main`, `dm` and `chat` from left to right
- **WHEN** the user presses Alt+S
- **THEN** the pane of `dm` has the scroll keys

#### Scenario: One stack on the screen
- **GIVEN** the layout of the scenario "Another output in front of main"
- **WHEN** the user presses Alt+S
- **THEN** no cell of the title row is in reverse

#### Scenario: One output pane
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+S, and presses PageUp
- **THEN** the pane of `main` shows older lines

#### Scenario: One output pane keeps the choice
- **GIVEN** the pane of `dm` has the scroll keys in the layout of `alpha/aria`, and the layout of `beta/bryn` has one output
- **WHEN** the user switches to `beta/bryn`, presses Alt+S, and switches to `alpha/aria`
- **THEN** the pane of `dm` has the scroll keys

### Requirement: The scroll keys stay with their block
The scroll keys SHALL stay with the block that `scroll-next` chose, also after a switch of the world, a new layout or a rename of the block. In a stack, they SHALL move the block in front. WHILE no pane on the screen holds that block, the default pane SHALL have the scroll keys.

#### Scenario: A hidden block gives the scroll keys back
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user runs `/block-hide dm`, and presses PageUp
- **THEN** the pane of `main` shows older lines

#### Scenario: A renamed block keeps the scroll keys
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user runs `/block-rename dm pages`, and presses PageUp
- **THEN** the pane of `pages` shows older lines, and the pane of `main` shows the newest line on its last row

#### Scenario: A rename that goes back with its world
- **GIVEN** the pane of `dm` has the scroll keys in the layout of `alpha/aria`, and `beta/bryn` has a layout of its own with a block `dm`
- **WHEN** the user renames `dm` to `pages` in arrange mode, and `alpha/aria` leaves the list before a save, so `beta/bryn` is the current world
- **THEN** the pane of `dm` has the scroll keys

#### Scenario: A rename that goes back in a shared layout
- **GIVEN** the pane of `dm` has the scroll keys, and `alpha/aria` and `beta/bryn` use the same layout
- **WHEN** the user renames `dm` to `pages` in arrange mode, and `alpha/aria` leaves the list before a save, so `beta/bryn` is the current world
- **THEN** the pane of `dm` has the scroll keys

#### Scenario: Another block in front of the stack
- **GIVEN** the layout of the scenario "The wheel over a stack", `chat` is in front, and the stack has the scroll keys
- **WHEN** the user brings `dm` to the front, and presses PageUp
- **THEN** the pane of `dm` shows older lines

#### Scenario: A world whose layout has no such block
- **GIVEN** the pane of `dm` has the scroll keys in the layout of `alpha/aria`, and the layout of `beta/bryn` has no block `dm`
- **WHEN** the user switches to `beta/bryn` and presses PageUp, and then switches to `alpha/aria`
- **THEN** the pane of `main` of `beta/bryn` showed older lines
- **AND** the pane of `dm` of `alpha/aria` has the scroll keys

### Requirement: The choice of a pane for the scroll keys ends
WHEN `scroll-next` comes to the default pane, the client SHALL end the choice, so the scroll keys then follow the default pane when it changes. WHEN a rename gives the name of the chosen block to another block, the client SHALL end the choice too.

#### Scenario: Another block takes the name
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user runs `/block-hide chat`, and then `/block-rename dm chat`
- **THEN** no cell of a title row is in reverse

#### Scenario: The choice of the default pane
- **GIVEN** the screen shows the output panes `chat` and `dm` and has no room for `main`, and `chat` has the scroll keys by default
- **WHEN** the user presses Alt+S two times, the screen grows so that it shows `main`, and the user scrolls to the top
- **THEN** the pane of `main` shows older lines, and the pane of `chat` shows the newest line on its last row

### Requirement: The title row shows the pane with the scroll keys
WHILE a pane other than the default pane has the scroll keys, the name of its block in front SHALL show in the title row in the style of the part `title-scroll`. IF the name is past the edge of the pane, THEN it SHALL show at the end of the title row, over the names before it. In arrange mode, the name SHALL keep its place in the title row, and the edge of the pane cuts it. WHILE the default pane has the scroll keys, no title row SHALL show that style.

#### Scenario: The chosen pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user presses Alt+S
- **THEN** the cells of `[chat]` are in reverse, and the cells of `[main]` and `[dm]` are not

#### Scenario: A narrow stack
- **GIVEN** a narrow stack holds `a-long-name` and `dm`, `dm` is in front, and the title row has no room for `[dm]` after `a-long-name`
- **WHEN** the user presses Alt+S
- **THEN** the title row ends with `[dm]`, and its cells are in reverse

#### Scenario: A narrow stack in arrange mode
- **GIVEN** a narrow stack holds `abc` and `dm`, `dm` is in front and has the scroll keys, and the title row has no room for the whole `[dm]` with the badges of arrange mode
- **WHEN** the user starts arrange mode
- **THEN** the title row shows the same text as with the scroll keys at the default pane

#### Scenario: Back at the pane of the world
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user presses Alt+S
- **THEN** no cell of a title row is in reverse

### Requirement: A typed scroll command keeps the scroll position
WHEN the user presses Enter on a text that runs a scroll entry, only that entry SHALL move a pane. `scroll-next` counts as a scroll entry here. A command that the client refuses runs no entry.

#### Scenario: A typed page up
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user types `/scroll-page-up` and presses Enter
- **THEN** the pane shows older lines, and the newest line is not on the screen

#### Scenario: Two typed pages
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than three pages
- **WHEN** the user types `/scroll-page-up` and presses Enter, two times
- **THEN** the pane shows the same rows as after two presses of PageUp

#### Scenario: A typed scroll-next
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `main` is scrolled back
- **WHEN** the user types `/scroll-next` and presses Enter
- **THEN** the pane of `chat` has the scroll keys, and the pane of `main` shows the same rows as before

#### Scenario: A page up that the send-lines key runs
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user types `/scroll-page-up` and presses Alt+Enter
- **THEN** the pane shows older lines, and the newest line is not on the screen

#### Scenario: A refused scroll command
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `/scroll-top 3` and presses Enter
- **THEN** the alert bar shows `/scroll-top takes no argument`, and the pane shows the newest line on its last row

#### Scenario: Another command returns the pane
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `/plan-show` and presses Enter
- **THEN** the pane shows the last line of the reply on its last row

### Requirement: A click on a world tab switches to its world
WHEN the user presses the left button on the tab of a world in the top row and releases it on the tab of the same world, the client SHALL make that world the current world, as the entry `world-switch` does with its name. The label, its square brackets, the mark `*` and the counts of a world SHALL be its tab. The press alone SHALL switch no world.

#### Scenario: A click on a world tab
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user presses the left button on the first cell of `beta/bryn`
- **THEN** the top row still shows `[alpha/aria] beta/bryn`
- **WHEN** the user releases the button on the last cell of `beta/bryn`
- **THEN** the top row shows `alpha/aria [beta/bryn]`, and the pane of the world shows the lines of `beta/bryn`

#### Scenario: A click on the mark of a tab
- **GIVEN** the top row shows `[alpha/aria] beta/bryn* gamma/cy`
- **WHEN** the user clicks the `*`
- **THEN** `beta/bryn` is the current world

#### Scenario: A click on a tab after a tab with a count
- **GIVEN** the top row shows `[alpha/aria] (1 waiting) beta/bryn`
- **WHEN** the user clicks the first cell of `beta/bryn`
- **THEN** `beta/bryn` is the current world

#### Scenario: A click on a tab after a label of wide characters
- **GIVEN** the label of each world tab is `日{world}`, and the worlds are `alpha/aria` and `beta/bryn`
- **WHEN** the user clicks the first cell of the tab of `beta/bryn`
- **THEN** `beta/bryn` is the current world

#### Scenario: A click on a tab after a label with a voicing mark
- **GIVEN** the label of each world tab is `ｶﾞ{world}`, and the worlds are `alpha/aria` and `beta/bryn`
- **WHEN** the user clicks the first cell and the last cell of the name `beta/bryn`, each time with `alpha/aria` as the current world
- **THEN** `beta/bryn` is the current world after each click

#### Scenario: A click on the tab of the current world
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user clicks `[alpha/aria]`
- **THEN** the top row still shows `[alpha/aria] beta/bryn`

#### Scenario: A tabs block to the right of another block
- **GIVEN** a layout whose block `tabs` starts at a column after the first one
- **WHEN** the user clicks the tab of `beta/bryn`
- **THEN** `beta/bryn` is the current world

#### Scenario: A change of the world between the press and the release
- **GIVEN** the top row shows `[alpha/aria] beta/bryn gamma/cy`, and the user pressed the left button on the first cell of `gamma/cy`
- **WHEN** the user switches to `beta/bryn` with a key and releases the button on the same cell
- **THEN** `gamma/cy` is the current world

### Requirement: Any other click in the top row switches no world
IF the press and the release of the left button are not on the tab of the same world, THEN the client SHALL keep the current world. A cell of the block `tabs` outside each tab SHALL belong to no world. WHILE a modal is open, a click on a tab SHALL switch no world.

#### Scenario: A release on another tab
- **GIVEN** the top row shows `[alpha/aria] beta/bryn gamma/cy`
- **WHEN** the user presses the left button on `beta/bryn`, moves the mouse to `gamma/cy` with the button down, and releases it there
- **THEN** `alpha/aria` is the current world

#### Scenario: A release below the row
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user presses the left button on `beta/bryn` and releases it in the output pane
- **THEN** `alpha/aria` is the current world

#### Scenario: A press outside the row
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user presses the left button in the output pane and releases it on `beta/bryn`
- **THEN** `alpha/aria` is the current world

#### Scenario: A click beside the tabs
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user clicks the space between the two tabs, and then the cell after `beta/bryn`
- **THEN** `alpha/aria` is the current world after each click

#### Scenario: A tab that moves under the mouse
- **GIVEN** the top row shows `[alpha/aria] beta/bryn gamma/cy`, and the user pressed the left button on the first cell of `gamma/cy`
- **WHEN** a line of `beta/bryn` comes, so that the row shows `[alpha/aria] beta/bryn* gamma/cy`, and the user releases the button on the same cell
- **THEN** `alpha/aria` is the current world

#### Scenario: A click below the row of a tall block
- **GIVEN** a layout that gives the block `tabs` more than one row, and its first row shows `[alpha/aria] beta/bryn`
- **WHEN** the user clicks the cell under `beta/bryn` in the second row of the block
- **THEN** `alpha/aria` is the current world

#### Scenario: A click with a modal open
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`, and the help is open
- **WHEN** the user clicks `beta/bryn`
- **THEN** `alpha/aria` is the current world, and the help is still open

#### Scenario: A second press with a modal open
- **GIVEN** the user pressed the left button on `beta/bryn`, opened the help with a key and released the button
- **WHEN** the user presses the button in the output pane, closes the help with a key and releases the button on `beta/bryn`
- **THEN** `alpha/aria` is the current world

#### Scenario: A small screen between the press and the release
- **GIVEN** the user pressed the left button on `beta/bryn`
- **WHEN** the screen gets too small for the client and then big enough again, and the user releases the button on `beta/bryn`
- **THEN** `alpha/aria` is the current world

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
