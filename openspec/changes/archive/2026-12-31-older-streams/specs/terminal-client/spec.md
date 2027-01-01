## MODIFIED Requirements

### Requirement: The client takes back the texts that wait when the stream ends
If the client loses the event stream, or a Reset comes, it SHALL take back each text that waits behind the text with the server. For each world, the first of them SHALL go alone in the editor of that world, with the cursor at its start, and the others and the text that this editor held SHALL go into the input history of that world. The client SHALL show an error line that holds their count and the count of each world. The text with the server SHALL stay, and its reply SHALL act on it alone.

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

#### Scenario: The streams change while a line waits
- **GIVEN** the user sent `one` and `two` to `alpha/aria`, the editor is empty, and the server did not answer `one` yet
- **WHEN** the event stream starts again with the same journal and another version of the streams, and the server then accepts `one`
- **THEN** the client sends `two`, and the editor stays empty

### Requirement: The client draws the replay of the journal once
WHEN a Reset or another version of the streams comes with a last sequence number of 1 or more, the client SHALL start a catch-up. The start of the client begins with a Reset. WHILE the catch-up runs, the client SHALL draw no line of the replay. The catch-up SHALL end at the event with that number. The client SHALL then draw its layout with each pane at its bottom.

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

### Requirement: A catch-up ends an edit on the screen
WHEN a Reset starts a catch-up, the client SHALL close an open modal. It SHALL end arrange mode and a drag of a border with no save. At the live point, a notice SHALL say that the journal loaded again, so arrange mode or the drag ended. The texts that wait SHALL go back to the editor. WHEN another version of the streams starts a catch-up, the client SHALL keep all of these as they are. A catch-up SHALL change no other text of an editor and no other entry of the input history.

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

#### Scenario: The streams change in arrange mode
- **GIVEN** the client is in arrange mode, and the user changed the layout
- **WHEN** the event stream starts again with the same journal, another version of the streams and the last sequence number 3, and the events 1 to 3 come
- **THEN** the client is still in arrange mode, and the screen shows the layout that the user changed
- **AND** no notice contains `ended with no save`

#### Scenario: The streams change with the list of commands open
- **GIVEN** the list of commands is open
- **WHEN** the event stream starts again with the same journal, another version of the streams and the last sequence number 3, and the events 1 to 3 come
- **THEN** the screen shows the list of commands

### Requirement: A catch-up takes only a quit and its answer
WHILE a catch-up runs, only a key or a key sequence of `client-quit`, and then a key of the confirm context, SHALL act. Each other key SHALL only end a key sequence that waits. Each paste and each mouse event SHALL run nothing, but a release of the left button SHALL end a drag that still runs. This SHALL hold also before the first list of the worlds ends. A key that would type a character and that runs no entry SHALL count as dropped text, also while a quit waits for its answer.

#### Scenario: Quit during a catch-up
- **GIVEN** `mu client` runs with the built-in keys, and its stream stopped in the middle of the replay
- **WHEN** the user presses Ctrl+C, and then Enter
- **THEN** after the Ctrl+C the box of the catch-up shows `leave? enter yes, esc no`
- **AND** after the Enter the client exits with status 0

#### Scenario: Keys, a paste and the mouse do nothing
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the user types `hi`, presses Enter, pastes `hello` and turns the mouse wheel, and then the stream goes on to the live point
- **THEN** the editor is empty, and the pane is at its bottom
- **AND** the server records no player event for `hi` or `hello`

#### Scenario: A key sequence of quit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "client-quit"`, Ctrl+G is the leader key, and a catch-up runs
- **WHEN** the user presses Ctrl+G, Q and Enter
- **THEN** the client exits with status 0

#### Scenario: Esc keeps the client
- **GIVEN** a catch-up runs, the server is not lost, and the user pressed Ctrl+C
- **WHEN** the user presses Esc
- **THEN** the box of the catch-up shows no `leave?`, and the catch-up goes on

#### Scenario: A letter while the quit waits
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the user types `x` and presses Esc, and then the catch-up ends
- **THEN** the client still runs, the editor is empty, and a notice contains `typed text was dropped`

#### Scenario: Keys act after the live point
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the event 3 comes, and the user then types `hi`
- **THEN** the editor holds `hi`

#### Scenario: The release of a border when the streams change
- **GIVEN** the user holds the left button on a border and moved it
- **WHEN** the event stream starts again with the same journal and another version of the streams, the user releases the button before the last event of the journal comes, and the catch-up ends
- **THEN** the screen shows the layout with the moved border, and the client saved that layout
