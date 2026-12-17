# client-model Specification

## Purpose

The screen rules that each client of `mu` shares, which the crate `mu-model` holds: the worlds, the focus, the panes, the lines, the commands and the layouts. A client reads them through a snapshot, pages of lines and a listener, and it draws them in its own way.

## Requirements

### Requirement: A snapshot gives the present state
A snapshot SHALL hold a revision number, the worlds, the world in focus, the layout, and the notices that show now. For each pane it SHALL hold the id, the number of the oldest line and the number of the newest line. IF a pane has no line, THEN the snapshot SHALL give no newest number. The oldest number SHALL then be the one of the next line. It SHALL hold no text of a line.

#### Scenario: A world with lines
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the game of `alpha/aria` sends `one` and `two`, and the client takes a snapshot
- **THEN** the snapshot names both worlds and the focus `alpha/aria`
- **AND** the pane of `main` of `alpha/aria` has the oldest line 0 and the newest line 1

#### Scenario: No world
- **GIVEN** a core whose first list of the worlds is empty
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has no world and no focus, and it has the pane of `main` of no world

#### Scenario: A pane with no line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the server sends a Reset to an empty journal, and the client takes a snapshot
- **THEN** the pane has the same id, the oldest number 10 and no newest number

#### Scenario: A pane that the layout hides and shows again
- **GIVEN** the pane of the output `side` has the lines 0 to 4
- **WHEN** the client hides `side` and then places it again
- **THEN** the pane of `side` has the same id and the lines 0 to 4, and no other pane has that id

#### Scenario: A world without the focus gets a line
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line, and the client takes a snapshot
- **THEN** the snapshot marks `beta/bryn` as unseen, and it does not mark `alpha/aria`

### Requirement: A page gives lines by their number
A client SHALL ask for a page of a pane with a count of lines. IF the client also gives the number of a line, THEN the page SHALL hold the lines directly before that line. Otherwise the page SHALL hold the newest lines. The lines SHALL be in order, oldest first, each with its number. A page SHALL hold at most 1000 lines. The core SHALL keep the last 100,000 lines of each pane, and it SHALL NOT use a number again.

#### Scenario: The newest lines
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the client asks for 3 lines and gives no line
- **THEN** the page holds the lines 7, 8 and 9 in that order

#### Scenario: The lines before a line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the client asks for 3 lines before the line 7
- **THEN** the page holds the lines 4, 5 and 6 in that order

#### Scenario: Fewer lines than the client asks for
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the client asks for 5 lines before the line 2
- **THEN** the page holds the lines 0 and 1

#### Scenario: The oldest lines are gone
- **GIVEN** a pane that got 100,010 lines
- **WHEN** the client asks for 5 lines before the line 12
- **THEN** the page holds the lines 10 and 11

#### Scenario: A page before the oldest line
- **GIVEN** a pane that got 100,010 lines, so the oldest line is 10
- **WHEN** the client asks for 5 lines before the line 10, and then for 5 lines before the line 5
- **THEN** each page is empty

#### Scenario: A page before the first line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the client asks for 5 lines before the line 0
- **THEN** the page is empty

#### Scenario: A page with no line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the client asks for 0 lines
- **THEN** the page is empty

#### Scenario: A large page
- **GIVEN** a pane with 2000 lines
- **WHEN** the client asks for 5000 lines
- **THEN** the page holds the newest 1000 lines

#### Scenario: A line number past the end
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the client asks for 3 lines before the line 50
- **THEN** the page holds the lines 7, 8 and 9

#### Scenario: A pane that the core does not hold
- **WHEN** the client asks for a page of a pane that the core does not hold
- **THEN** the page is empty

#### Scenario: The numbers after a reset
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the server sends a Reset, and the game then sends one line
- **THEN** the page of the newest lines holds the line 10 alone

### Requirement: The newest page holds the unfinished line
WHILE a pane has an unfinished line, the page of its newest lines SHALL hold that line apart from the other lines, with no number. WHEN the next line of the pane comes, the unfinished line SHALL go.

#### Scenario: A prompt
- **GIVEN** a pane with the line 0
- **WHEN** the game sends the prompt `HP: 10>`
- **THEN** the newest page holds the line 0 and the unfinished line `HP: 10>`

#### Scenario: The line after a prompt
- **GIVEN** a pane with the unfinished line `HP: 10>`
- **WHEN** the game sends the line `You rest.`
- **THEN** the newest page holds that line, and no unfinished line

### Requirement: A line has a kind and no part of the theme
Each line SHALL have a kind: a line of a game, an echo, a line of the system, or a notice with its level. A line SHALL have its text and the styles that the game gave it. It SHALL hold neither a leader nor a style of the theme. A line in a pane of all worlds SHALL name its owner apart from the text.

#### Scenario: A notice
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest line of the pane of `main` has the kind warning and the text `unknown command /nosuch`

#### Scenario: A line with a color of the game
- **WHEN** the game sends `a`, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A pane of all worlds
- **GIVEN** a layout with an output that shows `pages` of all worlds
- **WHEN** the game of `alpha/aria` sends the line `hi` in the stream `pages`
- **THEN** the line of that pane has the owner `alpha/aria` and the text `hi`

### Requirement: Each change has the next revision number
The core SHALL give each change to the listener with a revision number. The number SHALL be one more than the number of the change before it. A snapshot SHALL hold the number of the last change that it includes. So a snapshot and each change with a higher number SHALL give the present state. An input that changes nothing that a client can read SHALL give no change.

#### Scenario: Two changes
- **GIVEN** a snapshot with the revision 4
- **WHEN** the focus moves, and then the game sends a line
- **THEN** the listener gets a change with the revision 5 and then a change with the revision 6

#### Scenario: A snapshot includes a change that the listener did not get yet
- **GIVEN** the focus moved, and the listener did not get the change yet
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has the new focus, and its revision is the number of that change

#### Scenario: A state from a snapshot and the later changes
- **GIVEN** any order of events of the server and commands of the client
- **WHEN** a client takes one snapshot in between, and then follows each change with a higher number
- **THEN** its worlds, focus, layout and lines are the ones of a new snapshot

#### Scenario: A command that changes nothing
- **GIVEN** the world `alpha/aria` has the focus
- **WHEN** the client runs the command that gives `alpha/aria` the focus
- **THEN** the listener gets no change

### Requirement: New lines come with their text
WHEN a pane gets lines, the core SHALL give the listener one change with the pane and the new lines. Lines of one pane that come with no other change between them, before the listener takes the first one, SHALL be in one change. The core SHALL add no line to a change whose number a snapshot already holds. WHEN a line makes its pane, a change that names the new pane SHALL come before the change with the line. Only a line that an event of a loading journal adds comes with no text.

#### Scenario: A line in two panes
- **GIVEN** a layout with two outputs that show the stream `pages`
- **WHEN** the game sends one line in that stream
- **THEN** the listener gets one change for each of the two panes, each with that line

#### Scenario: The first line of a new pane
- **GIVEN** a layout with two outputs that show the stream `pages`, and the core holds no pane of them yet
- **WHEN** the game sends one line in that stream
- **THEN** the listener gets one change that names the two panes, and then the two changes with the line

#### Scenario: Lines that wait for the listener
- **GIVEN** the listener did not take a change yet
- **WHEN** the game sends `one`, `two` and `three` to one pane
- **THEN** the listener gets one change with the three lines

#### Scenario: Two lines in two panes
- **GIVEN** a layout with two outputs that show the stream `pages`, and the listener did not take a change yet
- **WHEN** the game sends `one` and then `two` in that stream
- **THEN** the listener gets four changes with lines: `one` for each of the two panes, and then `two` for each of them

#### Scenario: A snapshot between two lines
- **GIVEN** the game sent `one`, and the listener did not take the change yet
- **WHEN** the client takes a snapshot, and the game then sends `two`
- **THEN** the listener gets a change with `one` and a change with `two`, and the snapshot has the revision of the first one

### Requirement: Each other change names its parts
WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed. The parts SHALL be the worlds, the focus, the layout, the edit of the layout and the notices that show. They SHALL also be the load of the journal, the configuration of the client, the returned texts, and one pane.

#### Scenario: The focus moves
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, where `beta/bryn` is unseen
- **WHEN** the focus moves from `alpha/aria` to `beta/bryn`
- **THEN** the change names the focus and the worlds, and it names no pane

#### Scenario: A prompt changes
- **WHEN** the game sends a prompt
- **THEN** the change names the pane that shows the prompt

#### Scenario: The theme changes
- **WHEN** the core applies a configuration with another theme
- **THEN** the change names the configuration of the client

#### Scenario: A notice goes after its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 10 seconds pass
- **THEN** the change names the notices, and a new snapshot holds no warning

#### Scenario: A notice shows until its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 1 millisecond less than 10 seconds pass
- **THEN** the listener gets no change, and a new snapshot holds the warning

### Requirement: The load of a journal gives one change for its lines
WHILE a journal loads, the core SHALL give the listener no change for an event of the journal. A change from a command of the client or from an answer of the server SHALL go out at once. WHEN the load ends, the core SHALL give one change that names each pane that changed. A snapshot SHALL give the count of the events that the core read and the count of all events of the load. It SHALL also count the loads that started.

#### Scenario: A journal with 3 events
- **GIVEN** a client that is attached to the server
- **WHEN** the server sends a Reset to a journal with 3 lines of `alpha/aria`, and then the 3 lines
- **THEN** the listener gets a change that names the load, and then one change that names the load and the pane of `alpha/aria`
- **AND** the listener gets no change with a line

#### Scenario: A refused text during the load
- **GIVEN** the client sent `one` to `alpha/aria`, and a journal loads
- **WHEN** the server refuses `one` before the load ends
- **THEN** the listener gets a change that names the returned texts before the change of the end of the load

#### Scenario: A snapshot during the load
- **GIVEN** a journal with 3 lines loads, and the core read 2 of them
- **WHEN** the client takes a snapshot
- **THEN** the snapshot gives 2 of 3 events

#### Scenario: A load between two snapshots
- **GIVEN** the client took a snapshot, and no journal loads
- **WHEN** a journal with one event loads to its end, and the client takes a new snapshot
- **THEN** the new snapshot gives no load, and its count of the loads is one more

#### Scenario: The first line after the load
- **GIVEN** the load of a journal ended
- **WHEN** the game sends a line
- **THEN** the listener gets a change with that line

### Requirement: The cause of a notice decides when it comes during a load
WHILE a journal loads, a notice that an event of the journal causes SHALL wait for the end of the load together with that event. Each other notice SHALL come at once, with its text. WHEN the end of the load itself adds a notice, the change with its text SHALL come after the change of the end.

#### Scenario: A hint about a line of the journal
- **GIVEN** a journal with 2 lines loads, and no output shows the stream `pages`
- **WHEN** the core reads a line in the stream `pages`, and then the last line
- **THEN** the listener gets no change for the first line, and then one change that names the load, the notices and the pane of the hint

#### Scenario: A command during the load
- **GIVEN** a journal with 3 lines loads, and the core read one line of `alpha/aria`
- **WHEN** the user runs the command `/nosuch` in `alpha/aria`
- **THEN** the listener gets a change that names the notices and the pane of `alpha/aria`, and then a change with the line of the warning

#### Scenario: An edit that the load ended
- **GIVEN** arrange mode ran in `alpha/aria`, and a journal with one line started to load
- **WHEN** the core reads that line
- **THEN** the listener gets one change that names the load, the notices and the pane of `alpha/aria`
- **AND** the listener then gets a change with the notice that arrange mode ended with no save

### Requirement: A call does not wait for the listener
The core SHALL give the changes to the listener one at a time and in the order of their numbers. WHILE the listener handles a change, a call to the core from another thread SHALL return. The listener SHALL be able to call the core.

#### Scenario: A listener that does not return
- **GIVEN** a listener that handles a change and does not return
- **WHEN** another thread takes a snapshot
- **THEN** it gets the snapshot

#### Scenario: A listener that takes a snapshot
- **GIVEN** a listener that takes a snapshot for each change
- **WHEN** the focus moves
- **THEN** the listener gets the snapshot, and its focus is the new one

### Requirement: A text runs a command or goes to the world in focus
A client SHALL give the core a typed text. A text that is a command SHALL run, with the rules of the client commands. Any other text SHALL go to the world in focus. The core SHALL tell the client whether it took the text. The client then clears its editor. A text that the core took SHALL go into the history of the world in focus.

#### Scenario: A line for the game
- **GIVEN** the world `alpha/aria` has the focus
- **WHEN** the client gives the text `look`
- **THEN** the core took the text, it sends `look` to `alpha/aria`, and the history of `alpha/aria` ends with `look`

#### Scenario: A command that every client has
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the client gives the text `/focus beta/bryn`
- **THEN** the core took the text, and `beta/bryn` has the focus

#### Scenario: A bad command
- **WHEN** the client gives the text `/nosuch`
- **THEN** the core did not take the text, and a warning has the text `unknown command /nosuch`

#### Scenario: No world has the focus
- **GIVEN** no world has the focus
- **WHEN** the client gives the text `look`
- **THEN** the core did not take the text, and a warning contains `the line goes nowhere`

### Requirement: A client adds its own commands
A client SHALL be able to give the core a list of its own commands. The core SHALL check the text of such a command as it checks its own commands. It SHALL then give the name and the argument back to the client, and it SHALL run nothing. The matches for a command SHALL hold the commands of the client and the commands of the core.

#### Scenario: A command of the client
- **GIVEN** a client with the command `scroll-top` of its own
- **WHEN** the client gives the text `/scroll-top`
- **THEN** the core took the text, and it gives `scroll-top` back with no argument

#### Scenario: An argument that a command of the client does not take
- **GIVEN** a client with the command `scroll-top` of its own, which takes no argument
- **WHEN** the client gives the text `/scroll-top 3`
- **THEN** the core did not take the text, and a warning has the text `/scroll-top takes no argument`

#### Scenario: A command that another client has
- **GIVEN** a client with no command of its own
- **WHEN** the client gives the text `/scroll-top`
- **THEN** the core did not take the text, and a warning has the text `unknown command /scroll-top`

#### Scenario: The matches of a command
- **GIVEN** a client with the command `editor-next` of its own
- **WHEN** the client asks for the matches of `/next`
- **THEN** the matches hold `editor-next` and `focus-next`

### Requirement: A refused text waits for the client
WHEN the server refuses a send, or the stream ends while sends wait, the core SHALL keep each text until the client takes it. A snapshot SHALL name each world with such a text, with the editors of its layout. The world can be one that left the list. The client SHALL take the texts with the text that its editor holds for each of these worlds. The core SHALL give one text for the editor of each world. The history of that world SHALL take the other texts and the text that the editor held.

#### Scenario: The server refuses a line
- **GIVEN** the client sent `one` and `two` to `alpha/aria`, and its editor holds `three`
- **WHEN** the server refuses `one` with the reason `down`, and the client takes the texts
- **THEN** the client gets `one` for the editor of `alpha/aria`
- **AND** the history of `alpha/aria` holds `two` and `three`, and a warning has the text `down (2 in history)`

#### Scenario: A client that missed the change
- **GIVEN** the server refused a text of `alpha/aria`, and the client did not see the change
- **WHEN** the client takes a new snapshot
- **THEN** the snapshot names `alpha/aria` as a world with a returned text

#### Scenario: A refused text of a world that left the list
- **GIVEN** the layout has only the editor `notes`, the client sent `hi` to `alpha/aria`, and a new list of the worlds does not hold that world
- **WHEN** the server refuses `hi`, and a later list holds `alpha/aria` again
- **THEN** the editor `notes` of `alpha/aria` holds `hi`

#### Scenario: A second take
- **GIVEN** the client took the returned texts
- **WHEN** the client takes them again
- **THEN** it gets no text, and no notice comes

#### Scenario: Two refusals before one take
- **GIVEN** the server refused `one` of `alpha/aria` and `b1` of `beta/bryn`, and the client did not take a text yet
- **WHEN** the client takes the texts
- **THEN** it gets `one` for `alpha/aria` and `b1` for `beta/bryn`, and one warning comes for each of the two worlds

### Requirement: The core walks the history of a world
The core SHALL hold the history of each world, with the limit and the rules of the input history. A client SHALL get the next older text and the next newer text of the world that it names. It SHALL give the text of its editor with the first step, and the last newer step SHALL give that text back.

#### Scenario: One step back and forward
- **GIVEN** the history of `alpha/aria` holds `one` and `two`, and the editor holds `draft`
- **WHEN** the client asks for the older text with `draft`, and then for the newer text
- **THEN** it gets `two` and then `draft`

#### Scenario: No older text
- **GIVEN** the history of `alpha/aria` is empty
- **WHEN** the client asks for the older text
- **THEN** it gets no text

### Requirement: A text and a walk name their world
The focus of the core can move before the client takes the change. So a client SHALL name the world whose editor it means with each text and with each step of the history. The core SHALL use the named world in these calls, also if another world has the focus. IF the named world does not show, THEN the core SHALL NOT take a text for a game.

#### Scenario: The focus moved before the line came
- **GIVEN** the editor of `alpha/aria` holds `look`, and `beta/bryn` has the focus in the core
- **WHEN** the client gives the text `look` of `alpha/aria`
- **THEN** the core sends `look` to `alpha/aria`, and the history of `beta/bryn` does not change

#### Scenario: A line of a world that left the list
- **GIVEN** the last list of the worlds does not hold `alpha/aria`
- **WHEN** the client gives the text `look` of `alpha/aria`
- **THEN** the core did not take the text, and a warning has the text `no world is named alpha/aria, so the line goes nowhere`

#### Scenario: The focus moved before a step of the history
- **GIVEN** the editor of `alpha/aria` holds `draft`, and `beta/bryn` has the focus in the core
- **WHEN** the client asks for the older text of `alpha/aria` with `draft`
- **THEN** no walk starts in the history of `beta/bryn`

### Requirement: An edit of the layout has one owner
A client SHALL be able to begin an edit of the layout and to show steps of it with no save. It SHALL end the edit with a save or with no save. The core SHALL end a running edit with no save for each of these events: the focus moves, a configuration applies, a journal loads, or the server refuses a change of the layout. A notice SHALL then give the cause. A step of an edit that ended SHALL change nothing.

#### Scenario: An edit that the client saves
- **GIVEN** an edit that showed a layout with the pane `side`
- **WHEN** the client ends the edit with a save
- **THEN** the core saves that layout on the server

#### Scenario: An edit that the client gives up
- **GIVEN** an edit that showed a layout with the pane `side`
- **WHEN** the client ends the edit with no save
- **THEN** the snapshot has the layout from before the edit, and the core saves nothing

#### Scenario: The focus moves during an edit
- **GIVEN** an edit of the kind arrange mode runs in the layout of `alpha/aria`
- **WHEN** the focus moves to `beta/bryn`
- **THEN** the snapshot holds no edit, and the layout of `alpha/aria` is the one from before the edit
- **AND** a notice has the text `the focus moved, so arrange mode ended with no save`

#### Scenario: A late step during a new edit
- **GIVEN** the focus moved and ended an edit, and the client began a second edit
- **WHEN** the client shows a step of the first edit and ends the first edit with a save
- **THEN** the layout and the second edit do not change, and the core saves nothing

#### Scenario: A late step
- **GIVEN** the focus moved and ended an edit
- **WHEN** the client shows one more step of that edit
- **THEN** the layout does not change

### Requirement: The interface holds only owned values
Each argument and each result of a call of the core and of the listener SHALL be an owned value of a type with no type parameter of its own. None SHALL be a stream, a future, a borrowed value or a type of `mu-proto` or `mu-client`. The test of the source rules SHALL read the files of `mu-model` that hold the interface, with the fields of each type in them.

#### Scenario: A borrowed argument
- **GIVEN** the text `impl Core { pub fn send(&self, text: &str) {} }` as the file `src/core.rs` of `mu-model`
- **WHEN** the source rule check reads the text
- **THEN** it reports the argument

#### Scenario: A generic call
- **GIVEN** the text `impl Core { pub fn send<T: Into<String>>(&self, text: T) {} }` as the file `src/core.rs` of `mu-model`
- **WHEN** the source rule check reads the text
- **THEN** it reports the type parameter

#### Scenario: A stream as a result
- **GIVEN** the text `impl Core { pub fn changes(&self) -> impl Stream<Item = Change> {} }` as the file `src/core.rs` of `mu-model`
- **WHEN** the source rule check reads the text
- **THEN** it reports the result

#### Scenario: A field with a type of the API
- **GIVEN** the text `pub struct Snapshot { pub plan: mu_proto::Plan }` as the file `src/edge.rs` of `mu-model`
- **WHEN** the source rule check reads the text
- **THEN** it reports `mu_proto`

#### Scenario: The interface as it is
- **WHEN** the source rule check reads the files of the interface in the repository
- **THEN** it finds the type `Core` and the trait `Listener`, and it reports nothing

### Requirement: The core counts the changes for the listener
The core SHALL add 1 to the sum `mu.client.changes` for each change that the listener gets, with `mu.change` equal to `lines` or `parts`. It SHALL record the time that the listener took in the histogram `mu.client.listener.duration`, in milliseconds. No field SHALL hold a text of a line, a command or the name of a world.

#### Scenario: A line and a move of the focus
- **WHEN** the listener gets one change with lines and one change with parts
- **THEN** the sum `mu.client.changes` holds 1 for `lines` and 1 for `parts`
- **AND** the histogram `mu.client.listener.duration` holds 2 values

#### Scenario: The text of a line stays out
- **WHEN** the listener gets a change with the line `a secret word`
- **THEN** no field of a metric holds `secret`
