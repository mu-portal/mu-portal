# input-history Specification

## Purpose

Keeps the input history of each world in the journal of the server, so that each client of the player has the same history after a start, a reconnect or a restart.

## Requirements

### Requirement: The core records each typed text
WHEN the core adds a text that the player sent or ran as a client command to the history of a world, the core SHALL call `RecordTyped` for that world with the text exactly as the editor held it. A text that goes into no history SHALL get no call.

#### Scenario: A sent text with an escaped slash
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `//me waves`
- **THEN** the journal holds a `typed` event `//me waves` and an `input` event `/me waves` for `alpha/aria`

#### Scenario: A sent text with a line break
- **GIVEN** the current world is the fake world `alpha/aria`, whose `line_break` is `%r`
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Enter
- **THEN** the journal holds a `typed` event whose text is `one`, a line feed and `two`, and an `input` event `one%rtwo`

#### Scenario: A client command
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user runs `/search-open dragon`
- **THEN** the journal holds a `typed` event `/search-open dragon` for `alpha/aria` and no `input` event for it

#### Scenario: A command with no world in focus
- **GIVEN** there is no current world
- **WHEN** the user runs `/search-open dragon`
- **THEN** the core calls `RecordTyped` for no world

#### Scenario: A quote is no typed text
- **GIVEN** the world `alpha/aria` has a paced send of two texts
- **WHEN** both texts went to the server
- **THEN** the core called `RecordTyped` for neither text

### Requirement: RecordTyped writes a typed event
WHEN a client calls `RecordTyped` with a world and a text, the server SHALL write one event of the kind `typed`, the source player and the stream `main` with that text, and answer with its sequence number. It SHALL NOT send the text to the game. The world SHALL NOT need to be connected.

#### Scenario: A typed text of a connected world
- **GIVEN** a server with the fake world `alpha/aria`, which is connected
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `look`
- **THEN** the answer holds the sequence number of a `typed` event `look` with the source `player`, which the stream gives
- **AND** the fake world got no line `look`

#### Scenario: A typed text of a disconnected world
- **GIVEN** a server with the fake world `alpha/aria`, which is disconnected
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `/world-connect alpha/aria`
- **THEN** the answer holds the sequence number of a `typed` event with that text

### Requirement: RecordTyped refuses a bad request
IF a request of `RecordTyped` holds the id of a world that the server does not list, THEN the call SHALL fail with `not_found`. IF its text is empty, has more than 65,536 bytes, or holds a control character other than LF and tab, THEN the call SHALL fail with `invalid_argument`. A refused call SHALL write no event.

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `RecordTyped` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list, with `look`
- **THEN** the call fails with `not_found`

#### Scenario: An empty text
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with an empty text
- **THEN** the call fails with `invalid_argument`, and the journal holds no new event

#### Scenario: A text at the size limit
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with a text of 65,536 bytes, and then with a text of 65,537 bytes
- **THEN** the first call writes a `typed` event, and the second call fails with `invalid_argument`

#### Scenario: A carriage return
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `one`, CR and `two`
- **THEN** the call fails with `invalid_argument`

#### Scenario: A tab is kept
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `a`, a tab and `b`
- **THEN** the journal holds a `typed` event with that text, tab included

### Requirement: A typed text shows in no pane
WHEN the stream gives a `typed` event, the core SHALL add no line to a pane, SHALL NOT mark its world as unseen, and SHALL NOT change the names, the state or the times of its world.

#### Scenario: A typed text of another client
- **GIVEN** the panes of `alpha/aria` show the line `Bob waves.`
- **WHEN** the stream gives a `typed` event `look` for `alpha/aria`
- **THEN** the panes of `alpha/aria` show the same lines, and `alpha/aria` is not marked as unseen

### Requirement: The core fills the history from the journal
WHEN the list of the worlds first gives a world after a start of the client or after a Reset, the core SHALL read the `typed` events of that world through `SearchLines`, newest first, up to the end of the replay of the stream or the last event that it read, whichever is later. When the read ends, the core SHALL put the texts before each entry of the history in one step.

#### Scenario: A start of the client
- **GIVEN** the journal holds the `typed` events `one` and then `two` for `alpha/aria`
- **WHEN** the client starts, the fill ends and the user presses Up two times
- **THEN** the first Up gives `two`, and the second Up gives `one`

#### Scenario: A text sent before the fill ends
- **GIVEN** the journal holds the `typed` event `one` for `alpha/aria`, and the client started
- **WHEN** the user sends `two` before the answer of the fill comes, and then the answer comes
- **THEN** the history of `alpha/aria` holds `one` and then `two`, each one time

#### Scenario: The list comes before the replay
- **GIVEN** the journal holds the sent line `one%rtwo` and no `typed` event for `alpha/aria`, whose `line_break` is `%r`
- **WHEN** the client starts, and the list of the worlds comes before any event of the replay
- **THEN** after the fill the history of `alpha/aria` holds the text `one`, a line feed and `two`

#### Scenario: A world that joins the list later
- **GIVEN** the client runs and the journal holds the `typed` event `look` for `beta/bryn`, a world that the list does not give
- **WHEN** a reload of the server adds `beta/bryn` and the list gives it
- **THEN** the core reads the `typed` events of `beta/bryn`, and its history holds `look`

### Requirement: The fill keeps the rules of the history
The fill SHALL keep at most 1000 texts, the newest ones. It SHALL drop an empty text, and a text equal to the text that the read kept last for the same destination. It SHALL stop at 1000 kept texts or at the oldest event of the world.

#### Scenario: More than 1000 texts
- **GIVEN** the journal holds 1001 `typed` events `t1` to `t1001` for `alpha/aria`
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds `t2` to `t1001`

#### Scenario: A repeated text
- **GIVEN** the journal holds the `typed` events `a`, `a` and `b` for `alpha/aria`, in this order
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds `a` and then `b`

#### Scenario: The same text to two persons
- **GIVEN** the journal holds the `typed` events `yes` with the destination `Bob` and then `yes` with the destination `Joe`, and a bound editor has the tab `Bob` in front
- **WHEN** the client starts, the fill ends, and the user presses Up, then clicks the tab `Joe` and presses Up
- **THEN** that editor holds `yes` each time

### Requirement: A journal with no typed text fills from the sent lines
IF the journal holds no `typed` event of a world, THEN the fill SHALL read its sent lines with the rules of the fill. It SHALL replace each `line_break` of the world with LF, and SHALL put a second `/` before a text of one line that starts with `/`. A world with one `typed` event or more SHALL get no sent line.

#### Scenario: A line break comes back
- **GIVEN** the world `alpha/aria` has the `line_break` `%r`, and the journal holds the sent line `one%rtwo` and no `typed` event for it
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds the text `one`, a line feed and `two`

#### Scenario: A sent slash comes back escaped
- **GIVEN** the journal holds the sent line `/me waves` and no `typed` event for `alpha/aria`
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds `//me waves`

#### Scenario: A world with a typed text reads no sent line
- **GIVEN** the journal holds the sent line `old` and then the `typed` event `new` for `alpha/aria`
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds only `new`

### Requirement: A typed text of another client joins the history
WHEN the stream gives a `typed` event that this client did not write, of a world whose fill started, the core SHALL add its text to the history of that world as the newest entry. A `typed` event that this client wrote SHALL NOT enter the history a second time. The one exception is an event whose `RecordTyped` call failed at the client after the server wrote the event. The client cannot know the number of that event, so the event joins as a text of another client.

#### Scenario: A text from another client
- **GIVEN** the history of `alpha/aria` holds `one`, and its fill ended
- **WHEN** another client calls `RecordTyped` for `alpha/aria` with `+who`
- **THEN** the history of `alpha/aria` holds `one` and then `+who`

#### Scenario: An own text comes back from the stream
- **GIVEN** the fill of `alpha/aria` ended
- **WHEN** the user sends `look`, and the stream gives its `typed` event before the answer of `RecordTyped` comes
- **THEN** the history of `alpha/aria` holds `look` one time

### Requirement: A new entry keeps an open walk
WHILE a walk of the history of a world is open, WHEN texts join that history from the fill or from another client, the walk SHALL stay on its entry, and its draft SHALL stay.

#### Scenario: A text of another client during a walk
- **GIVEN** the history of `alpha/aria` holds `one`, the user typed `draft` and pressed Up, and the editor holds `one`
- **WHEN** another client records `+who` for `alpha/aria`, and the user presses Down two times
- **THEN** the first Down gives `+who`, and the second Down gives `draft`

#### Scenario: The fill lands during a walk
- **GIVEN** the user sent `two` to `alpha/aria`, typed `draft` and pressed Up, and the journal holds the `typed` event `one` from before the start
- **WHEN** the fill ends, and the user presses Up
- **THEN** the editor holds `one`, and after Down two times it holds `draft`

### Requirement: A resume needs no fill
WHEN the event stream resumes on the same journal, the core SHALL NOT read the journal for the history again. The `typed` events that the stream gives after the resume SHALL join the history.

#### Scenario: A restart of the server
- **GIVEN** the fill of `alpha/aria` ended, and the server restarts with the same journal
- **WHEN** another client records `+who` for `alpha/aria` before this client resumes, and this client resumes
- **THEN** the history of `alpha/aria` ends with `+who`, and the core made no call of `SearchLines` for the history

### Requirement: A new journal fills the history again
WHEN the stream gives a Reset, with the same journal id or another, the core SHALL drop each running fill and the answers of its calls, drop each entry and the walk of each history, add the texts that the Reset gives back, and fill each history again from the new journal.

#### Scenario: A Reset to the same journal during a fill
- **GIVEN** the journal holds the `typed` event `one` for `alpha/aria`, and a call of its fill runs
- **WHEN** the stream gives a Reset with the same journal id, the answer of the old call comes, and the new fill ends
- **THEN** the history of `alpha/aria` holds `one` one time

#### Scenario: An answer of RecordTyped after a Reset
- **GIVEN** the user sent `look` to `alpha/aria`, and the answer of its `RecordTyped` did not come
- **WHEN** the stream gives a Reset, then the answer comes with the number of a `typed` event `+who` of another client in the new journal, and the fill ends
- **THEN** the history of `alpha/aria` holds `+who`

#### Scenario: Another journal
- **GIVEN** the history of `alpha/aria` holds `old`, and the new journal holds the `typed` event `new` for it
- **WHEN** the stream gives a Reset, and the fill ends
- **THEN** the history of `alpha/aria` holds only `new`

### Requirement: A failed fill gives a warning and runs again
IF a call of the fill of a world fails while the event stream is up, THEN the core SHALL show the warning `the input history of <world> did not load: <reason>`. IF the stream is lost when the call fails, THEN the core SHALL show no warning for it. In both cases the core SHALL keep the entries of the history, and SHALL run the fill of that world again after the next resume or Reset of the stream. That fill SHALL NOT add a `typed` event that the history already took.

#### Scenario: The server refuses the read
- **GIVEN** the history of `alpha/aria` holds `two`, which the user sent after the start
- **WHEN** the call of the fill of `alpha/aria` fails with the reason `unavailable`
- **THEN** a warning has the text `the input history of alpha/aria did not load: unavailable`, and the history holds `two`

#### Scenario: A fill call fails when the stream is lost
- **GIVEN** the fill of `alpha/aria` waits for the answer of its call
- **WHEN** the client loses the stream, and the call then fails
- **THEN** no warning names the input history, and after the resume the core reads the `typed` events of `alpha/aria` again

#### Scenario: The fill runs again after a resume
- **GIVEN** the fill of `alpha/aria` failed
- **WHEN** the stream resumes
- **THEN** the core reads the `typed` events of `alpha/aria` again

#### Scenario: A fill that runs again adds no text twice
- **GIVEN** the fill of `alpha/aria` failed, the user then sent `two`, and another client then recorded `+who`, and the stream gave both `typed` events
- **WHEN** the stream resumes, and the fill that runs again ends
- **THEN** the history of `alpha/aria` holds `two` one time and `+who` one time

### Requirement: The fill waits behind a search
WHILE a request of the search view or of the lines around a line waits, the core SHALL send it before the next call of a fill. The fills of the worlds SHALL run one after the other.

#### Scenario: A search fails during a fill
- **GIVEN** a call of the search runs, and the fill of `alpha/aria` waits
- **WHEN** the call of the search fails
- **THEN** the search shows its failure, and the next call is the call of the fill

#### Scenario: A search during a fill
- **GIVEN** a call of the fill of `alpha/aria` runs, and the fill of `beta/bryn` waits
- **WHEN** the user starts a search, and the call of the fill ends
- **THEN** the next call is the call of the search

### Requirement: A typed record keeps the destination
WHEN the core records a text of a bound editor, the call SHALL give the target of the editor: the names of the conversation, or the tab `all`. The server SHALL keep it with the `typed` event and give it back with that event. It SHALL change no `input` event and no line of the game. A `typed` event with no destination SHALL belong to the history of the editors with no binding.

#### Scenario: A reply leaves two records
- **GIVEN** an editor bound to an output of pages of `alpha/aria` has the tab `Bob` in front
- **WHEN** the user sends `yes` from it
- **THEN** the journal holds the `input` event `page Bob=yes`, and a `typed` event `yes` with the destination `Bob`

#### Scenario: The history after a restart
- **GIVEN** the journal holds a `typed` event `look` with no destination, and after it a `typed` event `yes` with the destination `Bob`
- **WHEN** the client starts, the fill ends and the user presses Up in an editor with no binding
- **THEN** that editor holds `look`
