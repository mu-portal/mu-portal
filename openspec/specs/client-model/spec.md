# client-model Specification

## Purpose

The screen rules that each client of `mu` shares, which the crate `mu-model` holds: the worlds, the current world, the panes, the lines, the commands and the layouts. A client reads them through a snapshot, pages of lines and a listener, and it draws them in its own way.

## Requirements

### Requirement: A snapshot gives the present state
A snapshot SHALL hold a revision number, the worlds, the current world, the layout, and the notices that show now. For each pane it SHALL hold the id, the number of the oldest line and the number of the newest line. IF a pane has no line, THEN the snapshot SHALL give no newest number. The oldest number SHALL then be the one of the next line. It SHALL hold no text of a line.

#### Scenario: A world with lines
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the game of `alpha/aria` sends `one` and `two`, and the client takes a snapshot
- **THEN** the snapshot names both worlds and the current world `alpha/aria`
- **AND** the pane of `main` of `alpha/aria` has the oldest line 0 and the newest line 1

#### Scenario: No world
- **GIVEN** a core whose first list of the worlds is empty
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has no world and no current world, and it has the pane of `main` of no world

#### Scenario: A pane with no line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the server sends a Reset to an empty journal, and the client takes a snapshot
- **THEN** the pane has the same id, the oldest number 10 and no newest number

#### Scenario: A pane that the layout hides and shows again
- **GIVEN** the pane of the output `side` has the lines 0 to 4
- **WHEN** the client hides `side` and then places it again
- **THEN** the pane of `side` has the same id and the lines 0 to 4, and no other pane has that id

#### Scenario: A world without the focus gets a line
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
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
WHILE a pane has an unfinished line, the page of its newest lines SHALL hold that line apart from the other lines, with no number. WHEN the next line of the game comes to the pane, the unfinished line SHALL go.

#### Scenario: A prompt
- **GIVEN** a pane with the line 0
- **WHEN** the game sends the prompt `HP: 10>`
- **THEN** the newest page holds the line 0 and the unfinished line `HP: 10>`

#### Scenario: The line after a prompt
- **GIVEN** a pane with the unfinished line `HP: 10>`
- **WHEN** the game sends the line `You rest.`
- **THEN** the newest page holds that line, and no unfinished line

### Requirement: A line has a kind and no part of the theme
Each line SHALL have a kind: a line of a game, an echo, a line of the system, a notice with its level, or an image with the number of its event. A line SHALL have its text and the styles of the game and of the line rules, but blink only with the setting `game-blink`. It SHALL hold neither a leader nor a style of the theme. A line in the pane of an output with `worlds` SHALL name its owner apart from the text.

#### Scenario: A notice
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest line of the pane of `main` has the kind warning and the text `unknown command /nosuch`

#### Scenario: A line with a color of the game
- **WHEN** the game sends `a`, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A pane of all worlds
- **GIVEN** a layout with an output that shows `pages` and has `worlds = ["*"]`
- **WHEN** the game of `alpha/aria` sends the line `hi` in the stream `pages`
- **THEN** the line of that pane has the owner `alpha/aria` and the text `hi`

#### Scenario: A line with a color of a rule
- **GIVEN** the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { fg = "yellow" }`
- **WHEN** the game sends `Hi Aria`
- **THEN** the change with the new line and the newest page both have one style with the color yellow, from the byte 3 to the byte 7

### Requirement: Each change has the next revision number
The core SHALL give each change to the listener with a revision number. The number SHALL be one more than the number of the change before it. A snapshot SHALL hold the number of the last change that it includes. So a snapshot and each change with a higher number SHALL give the present state. An input that changes nothing that a client can read SHALL give no change.

#### Scenario: Two changes
- **GIVEN** a snapshot with the revision 4
- **WHEN** the current world changes, and then the game sends a line
- **THEN** the listener gets a change with the revision 5 and then a change with the revision 6

#### Scenario: A snapshot includes a change that the listener did not get yet
- **GIVEN** the current world changed, and the listener did not get the change yet
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has the new current world, and its revision is the number of that change

#### Scenario: A state from a snapshot and the later changes
- **GIVEN** any order of events of the server and commands of the client
- **WHEN** a client takes one snapshot in between, and then follows each change with a higher number
- **THEN** its worlds, current world, layout and lines are the ones of a new snapshot

#### Scenario: A command that changes nothing
- **GIVEN** the world `alpha/aria` is the current world
- **WHEN** the client runs the command that makes `alpha/aria` the current world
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
WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed. The parts SHALL be the worlds, the focus, the layout, the edit of the layout and the notices that show. They SHALL also be the load of the journal, the configuration of the client, the returned texts, the pictures that wait for the client, the search, the lines around a line, the history of the worlds, the drafts, and one pane.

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

#### Scenario: A picture comes
- **GIVEN** the client asked for a picture
- **WHEN** the server answers with it
- **THEN** the change names the pictures, and it names no pane

#### Scenario: The lines of a search come
- **GIVEN** the client started a search
- **WHEN** the server answers with a line
- **THEN** the change names the search, and it names no pane

#### Scenario: The fill of a history ends
- **GIVEN** the core reads the `typed` events of `alpha/aria`
- **WHEN** the last answer of the fill comes
- **THEN** the change names the history, and it names no pane

#### Scenario: A typed text of another client comes
- **GIVEN** the fill of `alpha/aria` ended
- **WHEN** the stream gives a `typed` event of another client for `alpha/aria`
- **THEN** the change names the history, and it names no pane

#### Scenario: A Reset empties a history
- **GIVEN** the history of `alpha/aria` holds `old`
- **WHEN** a Reset to another journal comes, and that journal holds no typed or sent event of `alpha/aria`
- **THEN** the change names the history, and the history of `alpha/aria` is empty

#### Scenario: A draft comes
- **GIVEN** the client asked for the draft of an editor
- **WHEN** the core found the answer
- **THEN** the change names the drafts, and it names no pane

### Requirement: The load of a journal gives one change for its lines
WHILE a journal loads, the core SHALL give the listener no change for an event of the journal. A change from a command of the client or from an answer of the server SHALL go out at once. WHEN the load ends, the core SHALL give one change that names each pane that changed. A snapshot SHALL give the count of the events that the core read and the count of all events of the load. It SHALL also count the loads that a Reset started.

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
- **WHEN** a Reset comes, its journal with one event loads to its end, and the client takes a new snapshot
- **THEN** the new snapshot gives no load, and its count of the loads is one more

#### Scenario: The first line after the load
- **GIVEN** the load of a journal ended
- **WHEN** the game sends a line
- **THEN** the listener gets a change with that line

#### Scenario: Other streams of the same journal
- **GIVEN** a snapshot that counts 1 load, and a journal with 1 event
- **WHEN** the event stream starts again with the same journal and another version of the streams, the event comes, and the client takes a new snapshot
- **THEN** the new snapshot gives no load, and it still counts 1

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

### Requirement: A text runs a command or goes to the current world
A client SHALL give the core a typed text. A text that is a command SHALL run, with the rules of the client commands. Any other text SHALL go to the current world. The core SHALL tell the client whether it took the text. The client then clears its editor. A text that the core took SHALL go into the history of the current world.

#### Scenario: A line for the game
- **GIVEN** the world `alpha/aria` is the current world
- **WHEN** the client gives the text `look`
- **THEN** the core took the text, it sends `look` to `alpha/aria`, and the history of `alpha/aria` ends with `look`

#### Scenario: A command that every client has
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the client gives the text `/world-switch beta/bryn`
- **THEN** the core took the text, and `beta/bryn` is the current world

#### Scenario: A bad command
- **WHEN** the client gives the text `/nosuch`
- **THEN** the core did not take the text, and a warning has the text `unknown command /nosuch`

#### Scenario: No world has the focus
- **GIVEN** there is no current world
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
- **THEN** the matches hold `editor-next` and `world-next`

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
The current world of the core can change before the client takes the change. So a client SHALL name the world whose editor it means with each text and with each step of the history. The core SHALL use the named world in these calls, also if another world is the current world. IF the named world does not show, THEN the core SHALL NOT take a text for a game.

#### Scenario: The focus moved before the line came
- **GIVEN** the editor of `alpha/aria` holds `look`, and `beta/bryn` is the current world in the core
- **WHEN** the client gives the text `look` of `alpha/aria`
- **THEN** the core sends `look` to `alpha/aria`, and the history of `beta/bryn` does not change

#### Scenario: A line of a world that left the list
- **GIVEN** the last list of the worlds does not hold `alpha/aria`
- **WHEN** the client gives the text `look` of `alpha/aria`
- **THEN** the core did not take the text, and a warning has the text `no world is named alpha/aria, so the line goes nowhere`

#### Scenario: The focus moved before a step of the history
- **GIVEN** the editor of `alpha/aria` holds `draft`, and `beta/bryn` is the current world in the core
- **WHEN** the client asks for the older text of `alpha/aria` with `draft`
- **THEN** no walk starts in the history of `beta/bryn`

### Requirement: An edit of the layout has one owner
A client SHALL be able to begin an edit of the layout and to show steps of it with no save. It SHALL end the edit with a save or with no save. The core SHALL end a running edit with no save for each of these events: the current world changes, a configuration applies, a Reset starts the load of a journal, or the server refuses a change of the layout. A notice SHALL then give the cause. A step of an edit that ended SHALL change nothing.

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
- **WHEN** the current world changes to `beta/bryn`
- **THEN** the snapshot holds no edit, and the layout of `alpha/aria` is the one from before the edit
- **AND** a notice has the text `the current world changed, so arrange mode ended with no save`

#### Scenario: A late step during a new edit
- **GIVEN** the current world changed and ended an edit, and the client began a second edit
- **WHEN** the client shows a step of the first edit and ends the first edit with a save
- **THEN** the layout and the second edit do not change, and the core saves nothing

#### Scenario: A late step
- **GIVEN** the current world changed and ended an edit
- **WHEN** the client shows one more step of that edit
- **THEN** the layout does not change

#### Scenario: The streams change during an edit
- **GIVEN** an edit of the kind arrange mode runs in the layout of `alpha/aria`
- **WHEN** the event stream starts again with the same journal and another version of the streams, and the journal loads to its end
- **THEN** the snapshot holds the same edit, and no notice shows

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

### Requirement: The alert and the layout have an id
A snapshot SHALL give an id to the alert that shows, and an id to the layout on the screen. Two alerts SHALL NOT have the same id, also if their texts are the same. Two layouts with another name or another content SHALL NOT have the same id. WHILE the alert or the layout stays the same, its id SHALL stay the same.

#### Scenario: Two alerts with one text
- **GIVEN** a warning with the text `unknown command /nosuch` shows, and the client took a snapshot
- **WHEN** the user runs the command `/nosuch` again, and the client takes a snapshot
- **THEN** the listener gets a change that names the notices
- **AND** the alert of the new snapshot has the same text and another id

#### Scenario: A layout changes
- **GIVEN** the client took a snapshot
- **WHEN** a command puts the output `side` on the screen, and the client takes a snapshot
- **THEN** the layout of the new snapshot has another id

#### Scenario: The same content under another name
- **GIVEN** the client took a snapshot with the layout `mine`
- **WHEN** a configuration gives the same plan under the name `other`, and the client takes a snapshot
- **THEN** the layout of the new snapshot has another id

#### Scenario: Alerts of two worlds
- **GIVEN** a warning of `alpha/aria` and a warning of `beta/bryn` with the same text
- **WHEN** the client takes a snapshot with each of the two current worlds
- **THEN** the alerts of the two snapshots have two ids

#### Scenario: A line comes
- **GIVEN** an alert shows, and the client took a snapshot
- **WHEN** the game sends a line, and the client takes a snapshot
- **THEN** the alert and the layout of the new snapshot have the same ids as before

### Requirement: A command says what the client showed
With each command and each typed text, a client SHALL give the world that it showed as the current world, the worlds in the order that it showed, and the ids of the alert and of the layout that it showed. A command that can name a world and names none SHALL act on the world that the client showed as the current world, also if another world is the current world in the core. IF that world does not show in the core, THEN the command SHALL change nothing, and a warning SHALL name the world.

#### Scenario: The focus moved before a connect
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` is the current world in the core
- **WHEN** the client runs the command `world-connect`, `world-disconnect` or `players-refresh` with no world
- **THEN** the core makes that call to the server for `alpha/aria`, and no call for `beta/bryn`

#### Scenario: The shown world left the list
- **GIVEN** the client showed `alpha/aria` as the current world, and a new list of the worlds does not hold it
- **WHEN** the client runs the command `world-connect`, `world-disconnect` or `players-refresh` with no world
- **THEN** the core makes no call to the server, and a warning has the text `no world is named alpha/aria`

#### Scenario: The client showed no world
- **GIVEN** the client showed no world, and then the first world came and is the current world in the core
- **WHEN** the client runs the command `world-connect` with no world
- **THEN** the core makes no call to the server, and a warning contains `there is no current world`

#### Scenario: A command that names its world
- **GIVEN** the client showed `alpha/aria` as the current world
- **WHEN** the client runs the command `world-connect` for `beta/bryn`
- **THEN** the core asks the server to connect `beta/bryn`

### Requirement: A change of the current world counts in the shown list
The command `world-switch` with a place from 1 to 9 SHALL make the world at that place of the list that the client showed the current world. `world-next` and `world-prev` SHALL start at the world that the client showed as the current world, and SHALL take the next world of that list that still shows in the core. IF the world at the place left the list, THEN the current world SHALL stay, and a warning SHALL name the world. With no world to take, the current world SHALL stay with no warning.

#### Scenario: A new world before the place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client runs the command `world-switch 2`
- **THEN** `beta/bryn` is the current world

#### Scenario: A typed place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client gives the text `/world-switch 2`
- **THEN** the core took the text, and `beta/bryn` is the current world

#### Scenario: The world at the place left the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-switch 2`
- **THEN** `alpha/aria` is still the current world, and a warning has the text `no world is named beta/bryn`

#### Scenario: A place past the end of the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `gamma/gil` came after them
- **WHEN** the client runs the command `world-switch 3`
- **THEN** the current world stays, and the listener gets no change

#### Scenario: The focus moved before a step
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and `beta/bryn` is the current world in the core
- **WHEN** the client runs the command `world-next`
- **THEN** `beta/bryn` is the current world

#### Scenario: The next world left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-next`
- **THEN** `gamma/gil` is the current world

#### Scenario: The shown world in focus left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `alpha/aria`, so `beta/bryn` is the current world in the core
- **WHEN** the client runs the command `world-prev`
- **THEN** `gamma/gil` is the current world

#### Scenario: A step back over the start
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `gamma/gil`
- **WHEN** the client runs the command `world-prev`
- **THEN** `beta/bryn` is the current world

#### Scenario: No other shown world is left
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn` with `alpha/aria` as the current world, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-next`
- **THEN** `alpha/aria` is still the current world, and the listener gets no change

### Requirement: A dismiss removes the shown alert
The command `alert-dismiss` SHALL remove the alert that the client showed, also if a newer alert hides it in the core. It SHALL remove no other alert. IF the alert that the client showed is gone, or if the client showed none, THEN the command SHALL change nothing, with no notice.

#### Scenario: The client showed the newest alert
- **GIVEN** an error shows, and the client took a snapshot
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds no alert

#### Scenario: A newer alert of the same world
- **GIVEN** the client showed a warning of `alpha/aria`, and then an error of `alpha/aria` took its place
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the error, and the listener gets no change from the command

#### Scenario: A newer alert with the same text
- **GIVEN** the client showed a warning of `alpha/aria`, and then a second warning with the same text took its place
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the second warning

#### Scenario: A newer alert hides the shown one
- **GIVEN** the client showed an error of `alpha/aria`, and then a warning of no world came
- **WHEN** the client runs the command `alert-dismiss`, and then the time of the warning ends
- **THEN** a snapshot before the end of that time holds the warning, and a snapshot after it holds no alert

#### Scenario: The world of the shown alert lost the focus
- **GIVEN** the client showed an error of `alpha/aria`, and then the current world changed to `beta/bryn` in the core
- **WHEN** the client runs the command `alert-dismiss`, and then `alpha/aria` is the current world again
- **THEN** a new snapshot holds no alert

#### Scenario: The client showed no alert
- **GIVEN** the client showed no alert, and then a warning came
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the warning

### Requirement: A change of the layout needs the shown layout
IF another world is the current world in the core than the client showed, or if the layout on the screen has another id, THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing. A warning SHALL have the text `the layout on the screen changed first, so this command changed nothing`. The command `layout-use` sets the layout of the surface, so it SHALL run in each case.

#### Scenario: Each command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world`, `layout-forget` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: Each command after a move of the focus
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` is the current world in the core with the same layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world`, `layout-forget` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: A typed command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client gives the text `/plan-delete 2`
- **THEN** the core did not take the text, the layout stays, and no history holds the text

#### Scenario: A bad argument after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs the command `plan-delete` with `0`
- **THEN** the layout stays, and the warning is the one about the layout on the screen

#### Scenario: A layout of the device after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs the command `layout-use` with `mine`
- **THEN** the core asks the server to set `mine` for the layout of the surface, and no warning about the layout on the screen comes

#### Scenario: The layout is the shown one
- **GIVEN** the client took a snapshot, and then the game sent a line and another world got the unseen mark
- **WHEN** the client runs the command `block-place` with the sentence `output as side right of main`
- **THEN** the layout holds `side`, and the core saves it

#### Scenario: The shown layout came back
- **GIVEN** the client took a snapshot, and then a configuration gave another layout and the next one gave the first layout again, with no snapshot between them
- **WHEN** the client runs the command `block-hide` for a block of that layout
- **THEN** the layout does not hold the block

#### Scenario: A command that only prints
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs `plan-show`, `quiet-set` with no value, or `output-set` with the name of an output alone
- **THEN** the core prints the answer for the layout that it holds now, and no warning comes

### Requirement: A step of a stack needs the shown layout
IF another world is the current world in the core than the client showed, or if the layout on the screen has another id, THEN the command `pane-next` and the command that shows a named block of a stack SHALL change nothing, with no notice.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a stack of two blocks, and then a configuration gave another layout with a stack
- **WHEN** the client runs `pane-next` or the command that shows a named block of the first stack
- **THEN** the same blocks are in front, and the listener gets no change from the command

#### Scenario: The layout is the shown one
- **GIVEN** the client showed a layout with a stack of two blocks
- **WHEN** the client runs the command `pane-next`
- **THEN** the second block of the stack is in front

### Requirement: The next layout starts at the key press
The command `layout-next` SHALL ask the server for the names of the layouts. WHEN the names come, the core SHALL set the layout after the one that the screen had at the command, for the choice that the screen had at the command. A later change of the current world or a later change of the layout SHALL NOT change that.

#### Scenario: The focus moves before the names come
- **GIVEN** `alpha/aria` is the current world and has an entry of its own with the layout `default`, `beta/bryn` has no entry, and the client ran the command `layout-next`
- **WHEN** the current world changes to `beta/bryn`, and then the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the entry of `alpha/aria`, and it makes no other call for a layout

#### Scenario: The layout changes before the names come
- **GIVEN** the settings of the surface hold `layout = "default"`, which is on the screen, and the client ran the command `layout-next`
- **WHEN** a configuration puts the layout `mine` on the screen, and then the server gives the names `default`, `mine` and `wide`
- **THEN** the core asks the server to set `mine` for the layout of the surface, and not `wide`

#### Scenario: The names come at once
- **GIVEN** the settings of the surface hold `layout = "default"`, which is on the screen, and the client ran the command `layout-next`
- **WHEN** the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the layout of the surface

### Requirement: A picture gets an image line under its text line
WHERE the client said that it draws pictures, the core SHALL add one image line for each picture that an event names. The image lines SHALL come directly after the text line, in the order of the event, in each pane that shows the text line. The text of an image line SHALL be the URL. An image line SHALL NOT mark its world as unseen a second time.

#### Scenario: Two pictures
- **GIVEN** a client that draws pictures
- **WHEN** an event with the number 7 names the pictures `https://example.com/a.png` and `https://example.com/b.png`
- **THEN** the pane gets the text line, an image line with the first URL and one with the second, and both have the event number 7

#### Scenario: A client that draws no pictures
- **GIVEN** a client that did not say that it draws pictures
- **WHEN** an event names a picture
- **THEN** the pane gets only the text line

#### Scenario: Two panes
- **GIVEN** a client that draws pictures, and a layout with two outputs that show the stream `pages`
- **WHEN** an event in that stream names a picture
- **THEN** each of the two panes gets the text line and directly after it the image line

#### Scenario: A line that no pane shows
- **GIVEN** a client that draws pictures
- **WHEN** an event in a stream that no pane shows names a picture
- **THEN** no pane gets a line

#### Scenario: A load of the journal
- **GIVEN** a client that draws pictures
- **WHEN** the journal loads with an event that names a picture
- **THEN** a page of the pane holds the text line and directly after it the image line

### Requirement: The core asks for a picture only when the client asks
WHEN the client asks for the picture of an event and a URL, the core SHALL call the server for it. While a call for that URL runs, or its answer waits for the client, a second request for the URL SHALL make no call. The core SHALL have at most 4 such calls and waiting answers. A request past that SHALL make no call, and the core SHALL say so to the client.

#### Scenario: No request
- **WHEN** an event names a picture, and the client does not ask for it
- **THEN** the server gets no call for a picture

#### Scenario: Two requests for one URL
- **WHEN** the client asks for one URL two times before the answer
- **THEN** the server gets one call

#### Scenario: Five requests
- **WHEN** the client asks for five URLs before the first answer
- **THEN** the server gets four calls, and the core refuses the fifth request

#### Scenario: A request after an answer
- **GIVEN** four calls run
- **WHEN** one answer comes, the client takes it, and the client asks for the fifth URL
- **THEN** the server gets a call for the fifth URL

### Requirement: The client takes each answer one time
The core SHALL keep the answer for a picture until the client takes it, and then it SHALL keep no part of it. An answer SHALL be the picture with its content id and its size in pixels, or a reason and whether a later request can work. A call that failed SHALL give a reason, and a later request can work.

#### Scenario: A picture
- **WHEN** the server answers with a picture, and the client takes the answers two times
- **THEN** the first time gives the picture, and the second time gives nothing

#### Scenario: A failure
- **WHEN** the server answers that the address is not public
- **THEN** the client gets that reason, and that a later request cannot work

#### Scenario: The server is gone
- **WHEN** the call for a picture fails because the server is gone
- **THEN** the client gets a reason, and that a later request can work

#### Scenario: A snapshot before the client reads the change
- **GIVEN** the server answered with a picture, and the listener did not get the change yet
- **WHEN** the client takes a snapshot, and then takes the answers
- **THEN** the snapshot says that one answer waits, and the client gets the picture

### Requirement: No configuration applies while a save runs
WHILE a save or a choice of a layout runs or waits, the core SHALL apply no configuration. It SHALL also apply no configuration that it asked for before the last of them began. WHEN the last one ends, the core SHALL ask for the configuration again. The core SHALL apply the first configuration after a save that the server took, also if it has the revision of the last one.

#### Scenario: The configuration of the first of two changes
- **GIVEN** the user made two changes of the layout `mine`, the server took the first save, and the second one runs
- **WHEN** the server announces the new configuration
- **THEN** the core asks for no configuration, and the layout on the screen holds both changes
- **AND** after the answer to the second save, the core asks for the configuration

#### Scenario: A configuration from before a save
- **GIVEN** the core asked for the configuration, and then the user changed the layout, and the server took the save
- **WHEN** the reply comes with the layout from before the change
- **THEN** the layout on the screen holds the change, and the core asks for the configuration again

#### Scenario: A configuration that fails while a save runs
- **GIVEN** the core asked for the configuration, and then a save began
- **WHEN** the call for the configuration fails
- **THEN** no notice comes, and the core asks for the configuration after the answer to the save

#### Scenario: Another device took the change back
- **GIVEN** the server took a save of the client, and then another device saved the content from before it
- **WHEN** the core gets the configuration, which has the revision of the last applied one
- **THEN** the layout on the screen is the one of the configuration

#### Scenario: The wait for a new try ends while a save runs
- **GIVEN** a call for the configuration failed, the core waits for a new try, and then a save began
- **WHEN** the wait ends
- **THEN** the core asks for no configuration before the answer to the save

#### Scenario: No save runs
- **GIVEN** no save and no choice of a layout runs or waits
- **WHEN** the server announces a new configuration
- **THEN** the core asks for it at once, and applies it

### Requirement: The core searches the journal for a client
WHEN a client starts a search with a scope, a search text and the kinds of line, the core SHALL call `SearchLines` of the server. The scope SHALL be one world or all worlds. The core SHALL keep the lines of the answer, and it SHALL give the listener a change that names the search. The core SHALL hold one search, and a new search SHALL replace it.

#### Scenario: A search
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon`
- **THEN** the server gets one call of `SearchLines` for `alpha/aria` with the query `dragon` and the limit 100
- **AND** after the answer, the listener gets a change that names the search

#### Scenario: A search of all worlds
- **WHEN** the client starts a search of all worlds with the text `dragon`
- **THEN** the server gets one call of `SearchLines` with the scope of each world

#### Scenario: A new search replaces the one before it
- **GIVEN** a search with the text `dragon` holds the line `a dragon`
- **WHEN** the client starts a search with the text `cave`, and the server answers with no line
- **THEN** a page of the search gives no line

### Requirement: A page gives the lines of a search
A client SHALL read the lines of a search in pages, with the newest line last. Each line SHALL hold the sequence number of its event, its world, its time, whether the player sent it, its text with no code of a color, the runs of its colors, and the matched characters. The text of a line that the player sent SHALL hold a line feed in place of each line break of its world.

#### Scenario: The fields of a line
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon`, and the server answers with the line `a dragon` of the game
- **THEN** a page of the search gives one line with the text `a dragon`, the world `alpha/aria`, the sequence number and the time of the event
- **AND** the line has the characters 3 to 8 as matched, and it says that the game sent it

#### Scenario: The newest line last
- **WHEN** the client starts a search, and the server answers with the events 9, 7 and 4, in this order
- **THEN** a page of the search gives the lines of the events 4, 7 and 9, in this order

#### Scenario: A sent line
- **WHEN** the client starts a search, and the server answers with an event of the kind `input` from the player
- **THEN** the line of the page says that the player sent it

#### Scenario: A line with a color
- **WHEN** the client starts a search, and the server answers with a line that holds the code for red and the text `a dragon`
- **THEN** the text of the line of the page is `a dragon`, and its runs give red for each character

#### Scenario: A sent text of two lines
- **GIVEN** the world `alpha/aria` has the line break `%r`
- **WHEN** the client starts a search with the text `sits`, and the server answers with an event of the kind `input` from the player with the text `Aria waves.%rShe sits down.`
- **THEN** the text of the line of the page is `Aria waves.`, a line feed and `She sits down.`
- **AND** the matched characters are the characters of `sits`

### Requirement: The newest search wins
The core SHALL have at most one call of a search open. WHEN a client starts a search while a call runs, the core SHALL make no second call. WHEN that call ends, the core SHALL drop its answer, and it SHALL call the server for the newest search only.

#### Scenario: Three quick texts
- **WHEN** the client starts a search with the text `d`, then with `dr`, and then with `dra`, before the first answer
- **THEN** the server gets one call, with the query `d`
- **AND** after the answer to it, the server gets one call with the query `dra`, and no call with the query `dr`
- **AND** no page of the search holds a line of the answer for `d`

### Requirement: A search reads on to 100 lines
A search SHALL ask the server for 100 lines. IF an answer says that the read did not reach the end, and the search holds fewer than 100 lines of this step, THEN the core SHALL call again from the place that the answer names, with the count of lines that the step still needs as the limit. After each answer the core SHALL give a change. The search SHALL say whether it still reads, whether older lines can match, and the time of the oldest line that it read.

#### Scenario: A read in two calls
- **WHEN** the client starts a search, and the server answers with no line, the next number 7 and a time
- **THEN** the server gets a second call with `before` equal to 7
- **AND** the search says that it still reads, and it gives that time

#### Scenario: A step in two calls asks for the rest
- **WHEN** the client starts a search, and the server answers with 30 lines and the next number 7
- **THEN** the server gets a second call with `before` equal to 7 and the limit 70

#### Scenario: The end of the journal
- **WHEN** the client starts a search, and the server answers with 3 lines and the next number 0
- **THEN** the search says that it does not read, and that no older line can match

### Requirement: A client asks for more lines of a search
WHEN the client asks for more lines of a search, the core SHALL read 100 more lines in the same way. A search SHALL hold at most 1000 lines. A call SHALL ask for no more lines than the search can still hold, and a request for more with 1000 lines SHALL make no call.

#### Scenario: More lines
- **GIVEN** a search holds 100 lines, and the last answer named the next number 40
- **WHEN** the client asks for more lines
- **THEN** the server gets one call with `before` equal to 40 and the limit 100

#### Scenario: More lines near the limit
- **GIVEN** a search holds 950 lines, and the last answer named the next number 40
- **WHEN** the client asks for more lines
- **THEN** the server gets one call with `before` equal to 40 and the limit 50

#### Scenario: The limit of a search
- **GIVEN** a search holds 1000 lines, and older lines can match
- **WHEN** the client asks for more lines
- **THEN** the server gets no call

### Requirement: The core reads the lines around a line
WHEN a client opens the lines around an event of a world, the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it. Each call SHALL have an empty query and the kinds of these lines. The core SHALL give a change that names the lines around a line. The core SHALL hold the lines around one line, and they SHALL NOT end a search. IF the world does not show, THEN the core SHALL make no call and SHALL keep the lines around a line as they are.

#### Scenario: The two calls
- **WHEN** the client opens the lines around the event 50 of `alpha/aria` with both kinds
- **THEN** the server gets a call for `alpha/aria` with an empty query, both kinds, `before` equal to 51 and the limit 100
- **AND** after its answer, the server gets a call with `after` equal to 50 and the limit 100

#### Scenario: A world that does not show
- **GIVEN** the server no longer lists `beta/bryn`
- **WHEN** the client opens the lines around the event 50 of `beta/bryn`
- **THEN** the server gets no call, and the snapshot holds no lines around a line

#### Scenario: The search stays
- **GIVEN** a search holds 3 lines
- **WHEN** the client opens the lines around the event of one of them, and then closes them
- **THEN** a page of the search still gives the 3 lines

### Requirement: A page gives the lines around a line
A client SHALL read the lines around a line in pages, in the order of the journal. Each line SHALL hold what a line of a search holds. Its matched characters SHALL be those of the search text of the lines around a line, and with no such text it SHALL have none.

#### Scenario: The order of the journal
- **WHEN** the client opens the lines around the event 50, the server answers the first call with the events 50 and 49, and the second call with the event 51
- **THEN** a page gives the lines of the events 49, 50 and 51, in this order, and no line has a matched character

### Requirement: A client asks for older or newer lines
WHEN the client asks for older or for newer lines around a line, the core SHALL read 100 more lines on that side. The core SHALL hold at most 1000 of these lines, and it SHALL drop lines of the other side past that.

#### Scenario: Newer lines
- **GIVEN** the lines around a line hold the events 1 to 50, and the last answer for the newer side held no line
- **WHEN** the client asks for newer lines
- **THEN** the server gets a call with `after` equal to 50

#### Scenario: The limit of the lines
- **GIVEN** the lines around a line hold 1000 lines
- **WHEN** the client asks for older lines, and the server answers with 100 lines
- **THEN** the lines around a line hold 1000 lines, and the 100 newest of before are gone

### Requirement: A new journal ends a search
WHEN the core loads a journal with another journal id, it SHALL close the search and the lines around a line, and the change SHALL name them. IF an answer of a search names another journal id than the one that the core holds, THEN the core SHALL drop the answer and close them too. WHEN a world leaves the list of the worlds, the core SHALL close a search of that world and the lines around a line of that world.

#### Scenario: A restored journal
- **GIVEN** a search holds 3 lines
- **WHEN** the stream gives a first message with another journal id
- **THEN** the change names the search, and a new snapshot says that no search is open

#### Scenario: An answer of another journal
- **GIVEN** a search holds 3 lines, and the client asked for more
- **WHEN** the server answers with another journal id
- **THEN** a new snapshot says that no search is open

### Requirement: A failed call of a search gives its reason
IF a call of a search, of the lines around a line or of a find fails, THEN the core SHALL keep the lines that it holds and stop the read. It SHALL give the client the reason one time. It SHALL make no call again until the client starts a search, opens the lines around a line, asks for more, or asks for a find.

#### Scenario: The server is gone
- **GIVEN** a search holds 3 lines
- **WHEN** the client starts a search with another text, and the call fails because the server is gone
- **THEN** the client gets a reason, and a page of the search still gives the 3 lines
- **AND** the server gets no further call

#### Scenario: A find that fails
- **GIVEN** the lines around a line hold the events 40 to 60, with the search text `dragon`
- **WHEN** the client asks for a find, and the call fails because the server is gone
- **THEN** the client gets a reason, and a page still gives the lines of the events 40 to 60
- **AND** the snapshot says that no find runs

### Requirement: A snapshot says what a search holds
A snapshot SHALL say whether a search is open and whether the lines around a line are open. For each, it SHALL hold the count of its lines. For the lines around a line, it SHALL also say whether a find runs, and what the last find gave: the event of a line, or no line and the side of that find. It SHALL hold no text of a line.

#### Scenario: An open search
- **GIVEN** a search holds 3 lines
- **WHEN** the client takes a snapshot
- **THEN** the snapshot says that a search is open with 3 lines, and that no lines around a line are open

#### Scenario: Open lines with no find
- **GIVEN** the client opened the lines around an event, and asked for no find
- **WHEN** the client takes a snapshot
- **THEN** the snapshot says that no find runs, and it names no event and no side of a find

### Requirement: A search can ask for the IC lines
A client SHALL be able to start a search for the IC lines, in place of a search for kinds of line. The core SHALL then call the server with the field `ic` set and no kind, for the first call and for each later call for more lines. A page of such a search SHALL give lines of the game only.

#### Scenario: The call of a search for IC lines
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon` and the IC lines
- **THEN** the server gets a call for `alpha/aria` with the query `dragon`, `ic` set and no kind

#### Scenario: The next page
- **GIVEN** a search for the IC lines of `alpha/aria`, whose first answer names where the next call goes on
- **WHEN** the client asks for more lines of the search
- **THEN** the server gets a call with `ic` set, from that place

#### Scenario: A search for kinds stays as it was
- **WHEN** the client starts a search for `alpha/aria` with the kind of the lines of the game
- **THEN** the server gets a call with that kind and no `ic`

### Requirement: The lines around a line have kinds
WHEN a client opens the lines around a line, it SHALL name their kinds: both kinds of line, the lines of the game, the sent lines or the IC lines. Each call for these lines SHALL carry those kinds: the first calls, each call for older or newer lines, and each call of a find. For the IC lines, a call SHALL set `ic` and name no kind. A page of the IC lines SHALL give lines of the game only.

#### Scenario: The IC lines around an event
- **WHEN** the client opens the IC lines around the event 50 of `alpha/aria`
- **THEN** the server gets a call with an empty query, `ic` set, no kind, `before` equal to 51 and the limit 100
- **AND** after its answer, the server gets a call with `ic` set, `after` equal to 50 and the limit 100

#### Scenario: Older IC lines
- **GIVEN** the client opened the IC lines around an event, and they hold the events 40 to 60
- **WHEN** the client asks for older lines
- **THEN** the server gets a call with `ic` set and `before` equal to 40

#### Scenario: The sent lines around an event
- **WHEN** the client opens the sent lines around the event 50 of `alpha/aria`
- **THEN** the server gets a call with the kind of the sent lines, no `ic` and `before` equal to 51

### Requirement: The core opens the newest lines of a world
WHEN a client opens the lines of a world with no event, the core SHALL call the server for the 100 newest lines of the kinds, with an empty query and no start. These lines SHALL be the lines around a line of the core, and each rule of the lines around a line SHALL hold for them. IF the world does not show, THEN the core SHALL make no call.

#### Scenario: The newest lines
- **WHEN** the client opens the newest lines of `alpha/aria` with both kinds
- **THEN** the server gets one call for `alpha/aria` with an empty query, no `before`, no `after` and the limit 100
- **AND** after an answer with the events 9, 8 and 7, a page gives the lines of the events 7, 8 and 9, in this order

#### Scenario: Newer lines after the newest
- **GIVEN** the client opened the newest lines of `alpha/aria`, and they hold the events 1 to 50
- **WHEN** the client asks for newer lines
- **THEN** the server gets a call with `after` equal to 50

#### Scenario: The newest lines of a world that does not show
- **GIVEN** the server no longer lists `beta/bryn`
- **WHEN** the client opens the newest lines of `beta/bryn`
- **THEN** the server gets no call

### Requirement: The lines around a line take a search text
A client SHALL be able to give the open lines around a line a search text, and to change it. The core SHALL make no call for it, and it SHALL give a change that names the lines around a line. Each line of a page SHALL then hold the characters that match the text, by the match rule of a search. A line that does not match SHALL hold none. With an empty text, no line SHALL hold a matched character.

#### Scenario: The matched characters of a held line
- **GIVEN** the lines around a line hold the lines `a dragon` and `two`
- **WHEN** the client gives them the search text `dragon`
- **THEN** the server gets no call, and the listener gets a change that names the lines around a line
- **AND** a page gives the line `a dragon` with the characters 3 to 8 as matched, and the line `two` with no matched character

#### Scenario: An empty search text
- **GIVEN** the lines around a line hold the line `a dragon`, with the search text `dragon`
- **WHEN** the client gives them an empty search text
- **THEN** a page gives the line `a dragon` with no matched character

#### Scenario: The text stays for new lines
- **GIVEN** the lines around a line have the search text `dragon`
- **WHEN** the client asks for older lines, and the server answers with the line `two dragons`
- **THEN** a page gives the line `two dragons` with the characters of `dragon` as matched

### Requirement: The core finds the next line that matches
A find from an event toward older or newer lines SHALL call `SearchLines` with the search text of the lines around a line as the query, their kinds, `before` or `after` equal to that event, and the limit 1. A find with no event SHALL have no start. IF the core does not hold the line of the answer, THEN it SHALL open the lines around it, with the same kinds and text. It SHALL then say which event the find gave, or that it gave none. With an empty search text, a find SHALL make no call.

#### Scenario: A find toward older lines
- **GIVEN** the lines around a line of `alpha/aria` hold the events 40 to 60, with the search text `dragon`
- **WHEN** the client asks for a find from the event 50 toward older lines
- **THEN** the server gets one call for `alpha/aria` with the query `dragon`, `before` equal to 50 and the limit 1

#### Scenario: A find that gives a held line
- **GIVEN** the same lines and the same find
- **WHEN** the server answers with the event 45
- **THEN** the server gets no further call, and the snapshot says that the find gave the event 45

#### Scenario: A find that gives a line far away
- **GIVEN** the same lines and the same find
- **WHEN** the server answers with the event 7
- **THEN** the server gets a call with an empty query, `before` equal to 8 and the limit 100, and after its answer a call with `after` equal to 7
- **AND** after these answers, the snapshot says that the find gave the event 7, and a page gives the line of the event 7 with its matched characters

#### Scenario: A find toward newer lines
- **GIVEN** the lines around a line hold the events 40 to 60, with the search text `dragon`
- **WHEN** the client asks for a find from the event 50 toward newer lines
- **THEN** the server gets one call with the query `dragon`, `after` equal to 50 and the limit 1

#### Scenario: A find that gives no line
- **GIVEN** the same lines, and the client asked for a find from the event 50 toward older lines
- **WHEN** the server answers with no line and the next number 0
- **THEN** the snapshot says that the find toward older lines gave no line, and a page still gives the lines of the events 40 to 60

#### Scenario: A find with no event
- **GIVEN** the client opened the newest lines of `alpha/aria`, with the search text `dragon`
- **WHEN** the client asks for a find with no event toward older lines
- **THEN** the server gets one call with the query `dragon`, no `before`, no `after` and the limit 1

#### Scenario: A find with an empty search text
- **GIVEN** the lines around a line have an empty search text
- **WHEN** the client asks for a find from the event 50 toward older lines
- **THEN** the server gets no call

#### Scenario: A find for the IC lines
- **GIVEN** the client opened the IC lines around an event, with the search text `dragon`
- **WHEN** the client asks for a find from the event 50 toward older lines
- **THEN** the server gets one call with the query `dragon`, `ic` set, no kind and `before` equal to 50

### Requirement: A find reads on and the newest find wins
IF an answer of a find holds no line and says that the read did not reach the end, THEN the core SHALL call again from the place that the answer names. The core SHALL have at most one call of a find open. WHEN a client starts a find while such a call runs, the core SHALL make no second call. WHEN that call ends, the core SHALL drop its answer and call for the newest find only. WHEN the client closes the lines around a line, the core SHALL drop the find.

#### Scenario: A find in two calls
- **GIVEN** the client asked for a find from the event 50 toward older lines
- **WHEN** the server answers with no line and the next number 30
- **THEN** the server gets a second call with the same query, `before` equal to 30 and the limit 1
- **AND** the snapshot says that a find runs

#### Scenario: Three quick finds
- **WHEN** the client changes the search text to `d`, `dr` and `dra`, and asks for a find after each change, before the first answer
- **THEN** the server gets one call, with the query `d`
- **AND** after the answer to it, the server gets one call with the query `dra`, and no call with the query `dr`
- **AND** the snapshot names no event of the answer for `d`

#### Scenario: A closed view drops the find
- **GIVEN** the client asked for a find, and the server did not answer yet
- **WHEN** the client closes the lines around a line, and then the server answers with the event 7
- **THEN** the server gets no further call, and the snapshot says that no lines around a line are open

### Requirement: A snapshot names the pane of a world
A snapshot SHALL name the pane of the current world, or of no world when there is no current world, by the rule of the requirement "The pane of a world" of the capability client-layout. It SHALL give the name of the block of that pane, and the snapshot SHALL hold the pane of that block. The core SHALL make that pane when it starts, when a world comes, and when the layout on the screen or the current world changes, so the snapshot always names a pane that exists.

#### Scenario: A layout with main
- **GIVEN** a core with the layout `default` and the world `alpha/aria`, which is the current world
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `main`, and the snapshot holds the pane of `main` of `alpha/aria`

#### Scenario: A layout with no main
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `alpha/aria`

#### Scenario: No world and a layout with no main
- **GIVEN** a core whose first list of the worlds is empty, and the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of no world

#### Scenario: A hide of main moves the pane of the world
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the client runs the command `/block-hide main`, and takes a snapshot
- **THEN** the snapshot names the block `notices`, and the snapshot holds the pane of `notices` of `alpha/aria`

#### Scenario: A move of the focus to a world with no main
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world and has the layout `default`, and a `[world-layouts]` entry gives `beta/bryn` a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `world-next`, and takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `beta/bryn`

#### Scenario: A new block in front of the stack
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `pane-next`, and takes a snapshot
- **THEN** the snapshot names the block `chat`, and the snapshot holds the pane of `chat` of `alpha/aria`

### Requirement: A shown line gives the unseen mark
WHEN a world that is not the current world gets a line of the game, a prompt with visible text, a custom event or an echo event from a script, and an output of the layout of that world shows it in a stream that is neither quiet nor a stream of mu, and nobody saw it yet, the core SHALL mark that world as unseen. An output of a set of worlds SHALL count for a line and not for a prompt.

#### Scenario: A line in main
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line of another shown stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A shown line of a quiet stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A line of a quiet stream and a stream that is not quiet
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the streams `chat` and `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that only an output of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `all` shows the stream `chat` with `worlds = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt with text
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> `
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt that only an output of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `all` shows the stream `chat` with `worlds = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A custom event of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records a custom event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A custom event that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records a custom event in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records an echo event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that a visible output of all worlds shows
- **GIVEN** the output `all` shows the stream `chat` with `worlds = ["*"]`, `alpha/aria` is the current world, and the client says that the pane of `all` shows its newest row, that its window has the focus and that it was used now
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: Other events give no unseen mark
The core SHALL NOT mark a world as unseen for a connect, a login, a message, a script error, the echo of a send from any client, a send of a script, an echo event of the player, an anti-idle input or a typed text, whatever the layout shows.

#### Scenario: A connect
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** `beta/bryn` connects
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A login
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives the login event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A message
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a message event
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A script error
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives a script error of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The echo of a send
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives the input event of a send of the player to `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The echo of a send that an output shows
- **GIVEN** the output `main` shows the streams `main` and `sent`, no stream is quiet, and `alpha/aria` is the current world
- **WHEN** the stream gives the input event of a send of the player to `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The send of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives an input event of `beta/bryn` with the source `script` in the stream `main`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of the player
- **GIVEN** the output `main` shows the streams `main` and `sent`, no stream is quiet, and `alpha/aria` is the current world
- **WHEN** the stream gives an echo event of `beta/bryn` with the source `player`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A lost connection gives the unseen mark
WHEN a world that is not the current world gets a disconnect event while the core holds it as connected, the core SHALL mark that world as unseen, whatever the layout shows. IF the core does not hold the world as connected, THEN a disconnect event SHALL NOT mark it. A disconnect that the person saw SHALL NOT mark it.

#### Scenario: The connection drops
- **GIVEN** `alpha/aria` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A lost connection that no output shows
- **GIVEN** the output `main` shows only the stream `chat`, `alpha/aria` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn` in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A list that is older than a connect
- **GIVEN** `alpha/aria` is the current world, `beta/bryn` disconnected and has no mark, the list of the worlds that the disconnect asked for is still with the server when `beta/bryn` connects again, and its reply says that `beta/bryn` reconnects
- **WHEN** the next list says that `beta/bryn` is connected, and then the stream gives a disconnect event of `beta/bryn`
- **THEN** the core asked for that next list after the old reply
- **AND** the snapshot marks `beta/bryn` as unseen

#### Scenario: A failed attempt to reconnect
- **GIVEN** `beta/bryn` connected and then disconnected, the user made `beta/bryn` and then `alpha/aria` the current world, and `beta/bryn` has no mark
- **WHEN** the stream gives another disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A world that never connected
- **GIVEN** `alpha/aria` is the current world, and no connect event of `beta/bryn` came
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A disconnect that the person saw on another client
- **GIVEN** `alpha/aria` is the current world, `beta/bryn` connected, and a disconnect event of `beta/bryn` with the number 20 in the stream `main` gave the mark
- **WHEN** the read position of the person for the stream `main` of `beta/bryn` becomes 20
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A returned send gives the unseen mark
WHEN the core keeps a returned text of a world that is not the current world, it SHALL mark that world as unseen.

#### Scenario: A refused send of a world that is not the current world
- **GIVEN** the client sent `look` to `alpha/aria`, and then made `beta/bryn` the current world
- **WHEN** the server refuses `look`
- **THEN** the snapshot marks `alpha/aria` as unseen

### Requirement: The mark reads the streams as the outputs show them
IF an output omits one of the streams of an event, THEN the core SHALL NOT count that output for the unseen mark. The core SHALL read the streams of an event as it routes them to the outputs: a list that is empty or holds a bad name counts as the stream `main`.

#### Scenario: A line that an omit hides
- **GIVEN** the output `main` shows the streams `main` and `chat` and omits `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the streams `main` and `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A line with a bad stream name
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `Bad Name!`
- **THEN** the snapshot marks `beta/bryn` as unseen

### Requirement: A prompt with no visible text gives no unseen mark
IF the text of a prompt holds no character but white space after the core removes the escape codes, THEN that prompt SHALL NOT mark its world as unseen.

#### Scenario: An empty prompt
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a prompt with no text
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt of only a color code
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a prompt whose text is only the escape code of bold
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: The current world never gets the unseen mark
The core SHALL NOT mark the current world as unseen, whatever event the world gets.

#### Scenario: A line of the current world
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `alpha/aria` sends a line in the stream `main`
- **THEN** the snapshot does not mark `alpha/aria` as unseen

#### Scenario: The connection of the current world drops
- **GIVEN** `beta/bryn` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A command says which tab the client showed
With each command and each typed text, a client SHALL give the tab that it showed in front of each pane with a group, beside the values of the requirement "A command says what the client showed".

#### Scenario: The shown tabs in a snapshot
- **GIVEN** a core with the world `alpha/aria`, whose layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`, and the client ran `pane-tab-next`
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
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN the entries `pane-tab-next` and `pane-tab-prev` and the command that shows a named tab SHALL change nothing, with no notice. In each other case they SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a pane of `group = "stream"` and two tabs beside `all`, and then a configuration gave another layout
- **WHEN** the client runs `pane-tab-next`, `pane-tab-prev`, or the command that shows a named tab of the first pane
- **THEN** no tab changes, and the listener gets no change from the command

#### Scenario: Two steps from one snapshot
- **GIVEN** the client showed a pane of `group = "stream"` with the tab `all` in front and two tabs beside it, and the client ran `pane-tab-next` and took no new snapshot
- **WHEN** the client runs `pane-tab-next` again with the same shown value
- **THEN** the first tab beside `all` stays in front

#### Scenario: The first list between a command and its Enter
- **GIVEN** no world is the current world yet, a pane with `worlds = ["*"]` and `group = "player"` shows the tabs `all` and `bryn:Bob` with `all` in front, and the user typed `/pane-tab-next`
- **WHEN** the first list of the worlds makes `alpha/aria` the current world, and the user presses Enter before the client takes that change
- **THEN** the tab `bryn:Bob` is in front, and the editor is empty

#### Scenario: A click on a tab after a change of the current world
- **GIVEN** the client showed a pane with `worlds = ["*"]` and the tab `bryn:Bob` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs the command that shows the tab `bryn:Bob`, with what it showed
- **THEN** the tab `bryn:Bob` is in front

#### Scenario: The pane of another world
- **GIVEN** the client showed the pane of `alpha/aria` of an output with `group = "stream"` and no `worlds`, the pane of `beta/bryn` of that output has a tab beside `all` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs `pane-tab-next`, `pane-tab-prev`, or the command that shows a named tab of the pane of `alpha/aria`, with what it showed
- **THEN** the tab `all` stays in front in the panes of both worlds, and the listener gets no change from the command

#### Scenario: Two steps of a named pane from one snapshot
- **GIVEN** the client showed two panes with a `group`, `chat` and `dm`, each with the tab `all` in front and two tabs beside it, and the client ran `pane-tab-next` for `dm` and took no new snapshot
- **WHEN** the client runs `pane-tab-next` for `dm` again with the same shown value
- **THEN** the first tab beside `all` stays in front in `dm`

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

### Requirement: The entry pane-tab-send needs the shown tab
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN `pane-tab-send` SHALL send nothing. A warning SHALL have the text `the tab on the screen changed first, so this command sent nothing`, and the core SHALL answer that it did not take the text. In each other case the entry SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: Another tab in front
- **GIVEN** the client showed the tab `Bob` in front of the pane of `group = "player"`, and then the core put the tab `Carol` in front with no new snapshot of the client
- **WHEN** the client gives the text `/pane-tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning

#### Scenario: A reply after a change of the current world
- **GIVEN** the client showed the tab `bryn:Bob` in front of a pane with `worlds = ["*"]` and `group = "player"` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client gives the text `/pane-tab-send hi` with what it showed
- **THEN** the core took the text, and it sends the page to `beta/bryn` and nothing to `alpha/aria`

#### Scenario: A reply for the pane of another world
- **GIVEN** the client showed the tab `Bob` in front of the pane of `alpha/aria` of an output with `group = "player"` and no `worlds`, the tab `Bob` is in front of the pane of `beta/bryn` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client gives the text `/pane-tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning

### Requirement: When a line counts as seen
A client SHALL tell the core which panes show their newest row, whether its window has the focus, and each use. WHILE the window has the focus and the last use is within the idle time, the core SHALL count each line of these panes as seen. An idle time of 0 SHALL turn off the rule of the use, and `terminal-focus = false` the rule of the focus. A new core SHALL count as used, in a window with the focus.

#### Scenario: A visible pane
- **GIVEN** `alpha/aria` is the current world, and the client says that the pane of `main` shows its newest row
- **WHEN** the game of `alpha/aria` sends a line with the number 10 in the stream `main`
- **THEN** the core reports the position 10 for the stream `main` of `alpha/aria`

#### Scenario: A pane that is scrolled back
- **GIVEN** the client says that no pane shows its newest row
- **WHEN** the game of `alpha/aria` sends a line in the stream `main`
- **THEN** the core reports no position for it

#### Scenario: A window with no focus
- **GIVEN** the client says that its window has no focus, and that the pane of `main` shows its newest row
- **WHEN** the game sends a line, and the client then says that its window has the focus
- **THEN** the core reports the position of the line only after the window has the focus

#### Scenario: A client that nobody uses
- **GIVEN** the idle time is 10 minutes, and the pane of `main` shows its newest row
- **WHEN** a line comes 9 minutes after the last use, another one comes 11 minutes after it, and then the person presses a key
- **THEN** the core reports the first line when it comes, and the second line only after the key

#### Scenario: Both rules are off
- **GIVEN** the client configuration has `idle-minutes = 0` and `terminal-focus = false`, the window has no focus, and the last use is 60 minutes ago
- **WHEN** a line comes to a pane that shows its newest row
- **THEN** the core reports its position

### Requirement: The lines that a pane shows
The core SHALL count as seen only the lines that the tab in front of a pane shows. For the tab `all`, these are the lines that the output shows. For a tab of a stream, these are the lines of that stream. For a tab of persons, the core SHALL count no line as seen. A pane of an output of several worlds SHALL count for a line of each of its worlds, and SHALL NOT count for a prompt.

#### Scenario: A tab of a stream
- **GIVEN** the output `comms` with `show = ["chan-*"]` and `group = "stream"`, its pane shows its newest row, and the tab `chan-public` is in front
- **WHEN** a line comes in the stream `chan-public`, and one in the stream `chan-weather`
- **THEN** the core reports a position for `chan-public` and none for `chan-weather`

#### Scenario: A tab of persons
- **GIVEN** the output `pages` with `show = ["pages"]` and `group = "player"`, its pane shows its newest row, and the tab of `Bob` is in front
- **WHEN** a page of `Bob` comes in the stream `pages`
- **THEN** the core reports no position for `pages`

#### Scenario: A prompt and an output of all worlds
- **GIVEN** `alpha/aria` is the current world, and only the pane of the output `all` with `worlds = ["*"]` shows its newest row
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in a stream that `all` shows
- **THEN** the core reports no position for `beta/bryn`

### Requirement: A read position stops before an unseen line
The core SHALL report, for each stream of a seen line, the number of the last event before the first unseen line of that stream. If none is unseen, it SHALL report the number of the last line of the stream. It SHALL report no position 0. Only a line, a prompt, a custom event, an echo of a script and a lost connection SHALL count, and only if an output shows it. A quiet stream SHALL have a position too.

#### Scenario: An older line in a hidden output
- **GIVEN** the output `main` shows the stream `main` and is visible, the output `log` shows the stream `combat` and is hidden, and line 10 has the streams `combat` and `main` with an omit of `combat` in the output `main`
- **WHEN** line 11 comes in the stream `main`
- **THEN** the core reports the position 9 for the stream `main`, and none for `combat`

#### Scenario: Each line is seen
- **GIVEN** the pane of `main` shows its newest row
- **WHEN** the lines 10 and 11 come in the stream `main`
- **THEN** the core reports the position 11 for the stream `main`

#### Scenario: A typed text
- **GIVEN** the pane of `main` shows its newest row, and the core reported the position 10
- **WHEN** a `typed` event with the number 11 comes
- **THEN** the core reports no new position

#### Scenario: A line that no output shows
- **GIVEN** no output shows the stream `chat`
- **WHEN** line 10 comes in the stream `chat`
- **THEN** the core reports no position for `chat`

### Requirement: The position of the person clears the mark
WHEN the read position of the person covers each line and each lost connection that gave a world its mark, the core SHALL remove the mark. A position SHALL cover an event if it belongs to one of the streams of the event and is not lower than its number. The order of the positions and the lines SHALL NOT matter. A text that came back SHALL keep its mark.

#### Scenario: The person read the line on another client
- **GIVEN** `alpha/aria` is the current world, and line 10 of `beta/bryn` in the stream `main` gave the mark
- **WHEN** the position of the person for the stream `main` of `beta/bryn` becomes 10
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: One of two lines
- **GIVEN** the lines 10 and 12 of `beta/bryn` in the stream `main` gave the mark
- **WHEN** the position of the person becomes 10
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A client that starts
- **GIVEN** the position of the person for the stream `main` of `beta/bryn` is 10, and the journal holds its line 10
- **WHEN** a new core loads the journal and then gets the positions
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: Positions that come before the journal
- **GIVEN** the position of the person for the stream `main` of `beta/bryn` is 10, and the journal holds its line 10
- **WHEN** a new core gets the positions, and then the id of the journal and the line 10
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: Positions that come between two lines of the load
- **GIVEN** the journal holds the lines 9 and 10 of `beta/bryn` in the stream `main`
- **WHEN** a new core loads line 9, gets the position 10 of the person, and then loads line 10
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A text that came back
- **GIVEN** `beta/bryn` has the mark only for a text that the server gave back
- **WHEN** the position of the person covers each event of `beta/bryn`
- **THEN** the snapshot marks `beta/bryn` as unseen

### Requirement: A visit clears the mark on one client
WHEN a world becomes the current world, the core SHALL remove its mark. IF no visible pane showed the unseen line, THEN the core SHALL report no position that covers it. The core SHALL NOT give the mark again for a line that came before the end of the visit.

#### Scenario: A line in a hidden pane
- **GIVEN** the output of the stream `chat` is hidden, line 10 of `beta/bryn` in the stream `chat` gave the mark, and `alpha/aria` is the current world
- **WHEN** the user makes `beta/bryn` and then `alpha/aria` the current world
- **THEN** the snapshot does not mark `beta/bryn` as unseen
- **AND** the core reported no position for the stream `chat` of `beta/bryn`

#### Scenario: A line during a visit that nobody saw
- **GIVEN** `beta/bryn` is the current world, and the window has no focus
- **WHEN** a line of `beta/bryn` comes, and the user then makes `alpha/aria` the current world with no visible pane of `beta/bryn` between the two
- **THEN** the snapshot does not mark `beta/bryn` as unseen, and the core reported no position for the line

### Requirement: A lost connection that no output shows
IF no output shows a disconnect event that gives the mark, THEN the core SHALL count it as seen when any pane of its world counts as seen.

#### Scenario: A layout with no line of the disconnect
- **GIVEN** the output `main` shows only the stream `chat`, and a disconnect of `beta/bryn` with the number 20 in the stream `main` gave the mark
- **WHEN** the user makes `beta/bryn` the current world, and the pane of `main` shows its newest row
- **THEN** the core reports the position 20 for the stream `main` of `beta/bryn`

### Requirement: The core reports its presence
The core SHALL report the age of the last use, the current world and each new position. The first report of a call SHALL hold each position that the core has. The core SHALL send at most one report each second. IF only the time of the last use changed, THEN it SHALL wait 10 seconds from the report before. It SHALL send nothing while nothing changes.

#### Scenario: Many lines in one second
- **GIVEN** a core that sent a report
- **WHEN** 100 seen lines come within half a second
- **THEN** the core sends one report with the last position, not earlier than one second after the report before

#### Scenario: Only keys
- **GIVEN** a core that sent a report
- **WHEN** the person presses a key each second for 9 seconds, and no line comes
- **THEN** the core sends no report in these 9 seconds
- **AND** it sends one report with the time of the last key when the report before is 10 seconds old

#### Scenario: Nothing changes
- **GIVEN** a core that sent a report
- **WHEN** no line comes and nobody uses the client for 5 minutes
- **THEN** the core sends no report in these 5 minutes

#### Scenario: A new current world
- **GIVEN** the last report of the core is 2 seconds old
- **WHEN** the user makes `beta/bryn` the current world
- **THEN** the core sends a report with `beta/bryn` at once

### Requirement: The core goes on with no presence
IF the server refuses a report for the scope of the caller, THEN the core SHALL send no more reports in its life, and SHALL show no notice. IF a call of the presence ends for another reason, THEN the core SHALL open it again with the waits of the event stream. In both cases, the marks SHALL keep working with the lines that this client saw.

#### Scenario: A device with the scope read
- **GIVEN** a client with the scope `read`
- **WHEN** its pane shows a line of `alpha/aria` that has the mark
- **THEN** its snapshot does not mark `alpha/aria`, it shows no notice, and the position of the person does not change

#### Scenario: A lost connection to the server
- **GIVEN** a core that reported the position 10, and whose connection to the server broke
- **WHEN** the pane shows line 11, and the connection comes back
- **THEN** the first report of the new call holds the position 11

### Requirement: Another journal clears the positions
WHEN the event stream gives a journal with another id, the core SHALL drop each position, each unseen line and each visit of the old one. It SHALL send no position of the old journal after that. It SHALL use a position of the person only for the journal that the position belongs to, also if the position came before that journal.

#### Scenario: A restored journal
- **GIVEN** a core with the position 100 for the stream `main` of `alpha/aria`
- **WHEN** the server gives the journal a new id, and line 5 comes to the visible pane
- **THEN** the next report holds the new id and the position 5

### Requirement: The core leaves hidden characters out of a line
The core SHALL leave these hidden characters out of each text that it gives as a line, as an unfinished line or as a line of a search: U+202A to U+202E, U+2066 to U+2069, and each character from U+E0000 to U+E007F that is not part of a flag. A flag here is U+1F3F4 and directly after it the tag characters `gbeng`, `gbsct` or `gbwls` and U+E007F. The core SHALL keep each other character, and each style SHALL stay on its characters.

#### Scenario: A character that turns the order around
- **WHEN** the game sends the line `g`, U+202E, `old`
- **THEN** the line has the text `gold`

#### Scenario: Each direction character
- **WHEN** the game sends one line for each of the nine characters U+202A to U+202E and U+2066 to U+2069, with the character between `a` and `b`
- **THEN** each of the nine lines has the text `ab`

#### Scenario: Hidden tag characters
- **WHEN** the game sends the line `hi` and after it the tag characters of `secret`
- **THEN** the line has the text `hi`

#### Scenario: The three flags
- **WHEN** the game sends a line with the flags of England, Scotland and Wales
- **THEN** the text of the line holds the three flags with each of their characters

#### Scenario: A flag that is not one of the three
- **WHEN** the game sends the line U+1F3F4, the tag characters `ustx` and U+E007F
- **THEN** the text of the line is U+1F3F4 alone

#### Scenario: A hidden character inside a flag
- **WHEN** the game sends the flag of Wales with U+202E between two of its tag characters
- **THEN** the text of the line is U+1F3F4 alone

#### Scenario: Characters that stay
- **WHEN** the game sends a line with U+200B, U+200C, U+200D, U+200E, U+200F, U+061C, U+2060 and U+FEFF
- **THEN** the text of the line holds each of them

#### Scenario: The style after a hidden character
- **WHEN** the game sends `a`, U+202E, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A prompt
- **WHEN** the game sends the prompt `HP`, U+202E, `>`
- **THEN** the unfinished line has the text `HP>`

#### Scenario: A line of a search
- **GIVEN** the journal holds the game line `g`, U+202E, `old` with the code for red before `old`
- **WHEN** a client opens the newest lines of that world
- **THEN** the page gives that line with the text `gold`, and the color red on `old`

#### Scenario: A quote
- **GIVEN** the world `alpha/aria` has no quote value, and a page of a search gave the game line `g`, U+202E, `old`
- **WHEN** the client gives a quote with that line and an empty prefix
- **THEN** the one text of the quote is `gold`

### Requirement: A line says that hidden characters were left out
Each line, each unfinished line and each line of a search SHALL say whether the core left a hidden character out of it. A line of a picture, a line of the system, a notice and an echo SHALL always say no.

#### Scenario: A line with a hidden character
- **WHEN** the game sends the line `g`, U+202E, `old`
- **THEN** the line says that a hidden character was left out

#### Scenario: A line with none
- **WHEN** the game sends the line `gold`, and then a line with the flag of Wales
- **THEN** neither line says that a hidden character was left out

#### Scenario: A line of only hidden characters
- **WHEN** the game sends a line of only U+202E
- **THEN** the line has an empty text, and it says that a hidden character was left out

#### Scenario: A sent line
- **WHEN** the player sends `g`, U+202E, `old`, and an output shows the stream `sent`
- **THEN** the echo has the text `> gold`, and it does not say that a hidden character was left out

#### Scenario: A notice and a line of the system
- **WHEN** the user runs the command `/no`, U+202E, `such`, and the event of a login comes whose text holds U+202E
- **THEN** neither the text of the notice nor the text of the line of the system holds U+202E
- **AND** neither line says that a hidden character was left out

#### Scenario: A line of a picture
- **GIVEN** the client draws pictures
- **WHEN** an event of a game line names a picture whose URL holds U+202E
- **THEN** the line of the picture does not say that a hidden character was left out

### Requirement: A picture keeps the URL that the event names
The core SHALL ask the server for a picture with the URL as the event names it, also if that URL holds a hidden character.

#### Scenario: A URL with a hidden character
- **GIVEN** the client draws pictures, and an event of a game line names a picture whose URL holds U+202E
- **WHEN** the client asks for the picture of the line of that URL
- **THEN** the server gets a call with the URL as the event names it

### Requirement: A prompt of only hidden characters changes nothing
IF the text of a prompt holds no character but white space after the core removes the escape codes and the hidden characters, THEN the core SHALL keep the unfinished line of each pane, and the prompt SHALL NOT mark its world as unseen.

#### Scenario: A pane with a prompt
- **GIVEN** a pane with the unfinished line `HP: 10>`
- **WHEN** the game sends a prompt of only U+202E
- **THEN** the newest page still holds the unfinished line `HP: 10>`

#### Scenario: No unseen mark
- **GIVEN** the current world is `alpha/aria`, and `beta/bryn` has no unseen mark
- **WHEN** the game of `beta/bryn` sends a prompt of U+202E and a space
- **THEN** `beta/bryn` has no unseen mark

### Requirement: What ends an unfinished line
An unfinished line SHALL stay WHILE only lines of the system, notices and anti-idle lines come to its pane. WHEN the pane gets a line of a game, a line of a script or the echo of a line that the player sent, the unfinished line SHALL go. WHEN a world connects or disconnects, the unfinished line of each pane of that world SHALL go.

#### Scenario: A notice
- **GIVEN** the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest page holds the notice, and still the unfinished line `HP: 10>`

#### Scenario: A line of the system
- **GIVEN** the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** the event of a login comes for that world
- **THEN** the newest page holds the line of the system, and still the unfinished line `HP: 10>`

#### Scenario: An anti-idle line
- **GIVEN** an output shows the streams `main` and `sent`, and its pane has the unfinished line `HP: 10>`
- **WHEN** mu sends an anti-idle line to the game
- **THEN** the newest page of that pane holds the echo, and still the unfinished line `HP: 10>`

#### Scenario: The echo in the same pane
- **GIVEN** an output shows the streams `main` and `sent`, and its pane has the unfinished line `HP: 10>`
- **WHEN** the player sends `look`
- **THEN** the newest page of that pane holds `> look`, and no unfinished line

#### Scenario: The echo in another pane
- **GIVEN** one output shows `main`, another one shows `sent`, and the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** the player sends `look`
- **THEN** the newest page of the pane of `main` still holds the unfinished line `HP: 10>`

#### Scenario: A line of a script
- **GIVEN** the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** a script records an echo event in the stream `main` of that world
- **THEN** the newest page holds the line of the script, and no unfinished line

#### Scenario: A disconnect
- **GIVEN** the world `alpha/aria` has two panes, for `main` and for `chat`, each with an unfinished line
- **WHEN** the world disconnects
- **THEN** neither pane has an unfinished line, and a change names each of the two panes

#### Scenario: A connect
- **GIVEN** the pane of `main` of `alpha/aria` has the unfinished line `HP: 10>`
- **WHEN** the event of a connect of that world comes
- **THEN** the newest page holds the line of the connect, and no unfinished line

#### Scenario: Another world disconnects
- **GIVEN** the pane of `main` of `alpha/aria` has the unfinished line `HP: 10>`
- **WHEN** the world `beta/bryn` disconnects
- **THEN** the newest page of that pane still holds the unfinished line `HP: 10>`

### Requirement: A change with lines says if it ends the unfinished line
Each change with new lines of a pane SHALL say whether these lines end the unfinished line of the pane. If one line of the change ends it, the change SHALL say so.

#### Scenario: Only a notice
- **GIVEN** the pane of `main` has an unfinished line
- **WHEN** the user runs the command `/nosuch`
- **THEN** the listener gets a change with the notice that does not end the unfinished line

#### Scenario: A line of the game and a line of the system in one change
- **GIVEN** the pane of `main` has an unfinished line, and the listener did not take a change yet
- **WHEN** the game sends a line, and then the event of a login comes for that world
- **THEN** the listener gets one change with both lines, and that change ends the unfinished line

### Requirement: The core gives blink only with the setting
The styles of a line, of an unfinished line and of a line of a search SHALL hold no slow blink and no rapid blink WHILE the configuration of the client has `game-blink` off. A change of the setting SHALL act on each line that comes after it, and SHALL NOT change a line that a pane holds.

#### Scenario: Blink is off
- **GIVEN** the configuration of the client has `game-blink` off
- **WHEN** the game sends a line with the text `x` in red with SGR 5, and a line with the text `y` with SGR 6
- **THEN** the style of `x` has the color red and no blink, and `y` has the default style

#### Scenario: Blink is on
- **GIVEN** the configuration of the client has `game-blink` on
- **WHEN** the game sends `x` with SGR 5, and `y` with SGR 6
- **THEN** `x` has slow blink, and `y` has rapid blink

#### Scenario: A change between two lines
- **GIVEN** the configuration has `game-blink` off, and the game sent the line `one` with SGR 5 and no reset
- **WHEN** the client gets a configuration with `game-blink` on, and the game sends the line `two`
- **THEN** `one` has no blink, and `two` has slow blink

### Requirement: A pane has no limit of styles
Each line of a pane SHALL have the styles that it came with, whatever the number of different styles in that pane is.

#### Scenario: More than 65536 styles
- **WHEN** the game sends 70000 lines, each with another 24-bit color
- **THEN** the last line has its own color

#### Scenario: More than 65536 styles in a few lines
- **WHEN** the game sends 4000 lines of 20 letters, each letter with another 24-bit color
- **THEN** each letter of the last line has its own color

#### Scenario: The same style in lines that follow each other
- **WHEN** the game sends 5000 lines, each with the color red
- **THEN** each of the 5000 lines has the color red

#### Scenario: The first line after a reset
- **GIVEN** a pane with a line in red
- **WHEN** the journal of the server resets, and the game then sends a line in red
- **THEN** the new line has the color red

#### Scenario: The same style in many lines
- **GIVEN** a pane that dropped its oldest lines
- **WHEN** a client reads the page of the oldest lines that the pane still holds
- **THEN** each of these lines has the styles that it came with

### Requirement: A line names a new date above it
WHEN a line of an event comes to a pane, and the last line of an event in that pane has another date, the line SHALL carry the time of its event as a new date. It SHALL also say whether the year differs. The date SHALL be the one in the time zone that the client gives at the start of the core. The first line of an event in a pane SHALL carry no new date.

#### Scenario: A line of the next day
- **GIVEN** the time zone is UTC, and the pane of `main` holds a line with the time 2026-12-25 23:59 UTC
- **WHEN** a line with the time 2026-12-26 00:01 UTC comes
- **THEN** the second line carries a new date with that time and the same year
- **AND** the first line carries no new date

#### Scenario: Two lines of one day
- **GIVEN** the time zone is UTC, and the pane of `main` holds a line with the time 2026-12-26 00:01 UTC
- **WHEN** a line with the time 2026-12-26 23:59 UTC comes
- **THEN** the second line carries no new date

#### Scenario: The time zone of the client decides
- **GIVEN** the time zone is 5 hours behind UTC, and the pane of `main` holds a line with the time 2026-12-26 04:00 UTC
- **WHEN** lines with the times 2026-12-26 04:59 UTC and 2026-12-26 05:01 UTC come
- **THEN** only the line of 05:01 carries a new date

#### Scenario: A new year
- **GIVEN** the time zone is UTC, and the pane of `main` holds a line with the time 2026-12-31 23:59 UTC
- **WHEN** a line with the time 2027-01-01 00:01 UTC comes
- **THEN** the second line carries a new date and says that the year differs

#### Scenario: A time that no calendar holds
- **GIVEN** the pane of `main` holds a line of 2026-12-26
- **WHEN** a line comes whose time is the highest number of the format, and then another line of 2026-12-26
- **THEN** neither line carries a new date

### Requirement: A line names a reconnect above it
WHEN a line of a world comes to a pane, and the world was away for 5 minutes or more in all since the last line of that world in that pane, the line SHALL carry a reconnect. The reconnect SHALL hold the time of the last connect, whether that day is not the day of the line, and the time away. The first line of a world in a pane SHALL carry no reconnect.

#### Scenario: A night away
- **GIVEN** the pane of `main` holds a line of the game, and the world lost its connection at 20:41
- **WHEN** the world connects at 09:41 on the next day
- **THEN** the line `connected` carries a reconnect with the time 09:41 and 13 hours away
- **AND** no other line carries a reconnect

#### Scenario: A stream with no line of the system
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world was then away from 20:41 to 09:41
- **WHEN** a page comes at 10:02
- **THEN** the second page carries a reconnect with the time 09:41 and 13 hours away

#### Scenario: Less than 5 minutes
- **GIVEN** the pane of `main` holds a line of the game
- **WHEN** the world loses its connection and connects 299,999 milliseconds later
- **THEN** no line carries a reconnect

#### Scenario: Exactly 5 minutes
- **GIVEN** the pane of `main` holds a line of the game
- **WHEN** the world loses its connection and connects 300,000 milliseconds later
- **THEN** the line `connected` carries a reconnect with 5 minutes away

#### Scenario: Two short losses between two lines
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world was then away two times for 3 minutes
- **WHEN** the next page comes
- **THEN** it carries a reconnect with the time of the second connect and 6 minutes away

#### Scenario: Two short losses with a line between them
- **GIVEN** an output shows only the stream `pages` and holds one page
- **WHEN** the world is away for 3 minutes, a page comes, the world is away for 3 minutes again, and a page comes
- **THEN** no page carries a reconnect

#### Scenario: A failed attempt
- **GIVEN** the pane of `main` holds a line of the game, and the world lost its connection at 20:00
- **WHEN** an attempt fails at 20:04, and the world connects at 20:06
- **THEN** the line `connected` carries a reconnect with 6 minutes away

#### Scenario: The first connect of a world
- **GIVEN** the journal holds no connect of the world
- **WHEN** an attempt fails at 20:00, and the world connects at 21:00
- **THEN** no line carries a reconnect

#### Scenario: A connect with no loss in the journal
- **GIVEN** the world is connected, its last line came at 20:00, and the server stopped with no event for the loss
- **WHEN** the world connects at 22:00
- **THEN** the line `connected` carries a reconnect with 2 hours away

#### Scenario: A welcome text before the connect
- **GIVEN** the world is connected, its last line came at 20:00, and the server stopped with no event for the loss
- **WHEN** the game sends its welcome text from 21:59:40 on, and the world connects at 22:00
- **THEN** the line `connected` carries a reconnect with 2 hours away

#### Scenario: A typed command after a loss with no event
- **GIVEN** the world is connected, its last line came at 20:00, and the server stopped with no event for the loss
- **WHEN** the server records a typed text, an echo and a script error of the world at 21:59, and the world connects at 22:00
- **THEN** the line `connected` carries a reconnect with 2 hours away

#### Scenario: A journal that starts in a connection
- **GIVEN** the oldest event of the journal is a line of the game
- **WHEN** the world loses its connection and connects 5 minutes later
- **THEN** the line `connected` carries a reconnect with 5 minutes away

#### Scenario: A clock that goes back
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world lost its connection at 20:00 and connected at 19:00
- **WHEN** the world is then away for 5 minutes, and the next page comes
- **THEN** the page carries a reconnect with 5 minutes away

#### Scenario: A pane of two worlds
- **GIVEN** an output with `worlds = ["*"]` holds one page of `alpha/aria` and one of `beta/bryn`, and `alpha/aria` was then away for 13 hours
- **WHEN** a page of `beta/bryn` comes, and then one of `alpha/aria`
- **THEN** the page of `beta/bryn` carries no reconnect
- **AND** the page of `alpha/aria` carries a reconnect, and its owner is `alpha/aria`

#### Scenario: A line on a later day than the connect
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world was then away until 2026-12-25 20:14
- **WHEN** the next page comes on 2026-12-26
- **THEN** its reconnect says that the day of the connect is not the day of the line

### Requirement: Each pane finds its own boundaries
The core SHALL compare each line only with the earlier lines of the same pane. The pane of a tab is a pane of its own. A notice of the client SHALL carry no boundary, and the core SHALL skip it in each comparison. An unfinished line SHALL count as no line. WHEN the journal loads again, each line SHALL carry the boundary that it had after the first load.

#### Scenario: Two outputs with different streams
- **GIVEN** the output `main` shows every stream, an output `pages` shows only pages, and both hold a page of 2026-12-25
- **WHEN** a line of the game and then a page come on 2026-12-26
- **THEN** in `main`, the line of the game carries the new date, and the page carries none
- **AND** in `pages`, the page carries the new date

#### Scenario: A tab of a player
- **GIVEN** an output with `group = "player"` holds a page of Bryn and one of Cora, both of 2026-12-25
- **WHEN** a page of Bryn and then one of Cora come on 2026-12-26
- **THEN** both pages carry the new date in the tabs of the two players
- **AND** in the tab `all`, only the page of Bryn carries it

#### Scenario: A notice between two lines
- **GIVEN** the pane of `main` holds a line of 2026-12-25
- **WHEN** a notice of the client comes, and then a line of 2026-12-26
- **THEN** the notice carries no boundary, and the line carries the new date

#### Scenario: A prompt of the next day
- **GIVEN** the pane of `main` holds a line of 2026-12-25
- **WHEN** a prompt comes on 2026-12-26, and then a line
- **THEN** the line carries the new date

#### Scenario: The journal loads again
- **GIVEN** the pane of `main` holds lines of two days, with a loss of 13 hours between them
- **WHEN** the server starts again and sends its journal from the start
- **THEN** the same lines carry the same boundaries as before

### Requirement: A boundary is a part of its line
A boundary SHALL take no line number and SHALL count as no line. The core SHALL give it with its line in the change of the new line and in each page that holds the line, whatever the size of the page. The configuration SHALL hold the two settings of the time dividers, and they SHALL NOT change what a line carries.

#### Scenario: Pages of one line
- **GIVEN** a pane holds 3 lines, and the second one carries a new date
- **WHEN** the client asks for each line in a page of its own
- **THEN** the lines have the numbers 0, 1 and 2, and only the page of the second line holds a boundary

#### Scenario: A change holds the boundary
- **GIVEN** the pane of `main` holds a line of 2026-12-25
- **WHEN** a line of 2026-12-26 comes with no load of the journal
- **THEN** the change that gives the line to the listener holds the new date

#### Scenario: A server that sends no settings
- **GIVEN** the first configuration of the client holds no settings of the time dividers
- **WHEN** a configuration with `date = false` comes, and then one with no settings again
- **THEN** the snapshot has both settings on at first, and `date` off after each of the two configurations

#### Scenario: The settings are off
- **GIVEN** the configuration of the client has `date = false` in the time dividers
- **WHEN** a line of the next day comes
- **THEN** the line carries the new date, and the snapshot has the setting off

### Requirement: A snapshot gives the id of each world
A snapshot SHALL hold, for each world, the id that the server gave in its last list of the worlds. IF the server gave a world an empty id or a text that is no id of the form that mu writes, THEN the core SHALL NOT list that world, and SHALL show one warning for the list. WHEN a restore gives the name of a held world another id, the core SHALL keep that world under the new id.

#### Scenario: The id of a world
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A new list gives another id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and `alpha/aria` is the current world
- **WHEN** the server sends a Reset, and then a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and `alpha/aria` is still the current world

#### Scenario: A server that gives no id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with an empty field `id`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot holds no world, and a warning has the text `the server gave no id for a world, because it runs an older version of mu; start the server again`

#### Scenario: A text that is no id
- **GIVEN** a core with no world
- **WHEN** the server sends a list that holds `alpha/aria` with the id `alpha/aria`, and `beta/bryn` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds `beta/bryn` and no world `alpha/aria`, and the core shows one warning

#### Scenario: Two worlds with no id give one warning
- **GIVEN** a core with no world
- **WHEN** the server sends a list that holds `alpha/aria` and `beta/bryn`, each with an empty field `id`
- **THEN** the snapshot holds no world, and the core shows one warning

### Requirement: The core keeps the state of a world by its id
The core SHALL keep the panes, the lines, the input history, the returned texts, the paced sends, the read positions and the place as the current world of a world by the id of the world. WHEN a list gives a held id with another name, the core SHALL keep each of these, and the snapshot SHALL give the new name. The core SHALL put an event to the world of the id of the event, and SHALL drop an event with no such id.

#### Scenario: A rename keeps the lines and the current world
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, it is the current world, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`, and the client takes a snapshot
- **THEN** the snapshot holds one world, with that id and the name `alpha/cara`, and it is the current world
- **AND** the pane of that world holds the line `hello`

#### Scenario: A rename that changes the order
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, `alpha/aria` is the current world, the pane of `alpha/aria` holds the line `hello`, and the pane of `beta/bryn` holds the line `there`
- **WHEN** the server sends a list that holds `beta/bryn` and that id with the name `gamma/gil`
- **THEN** the snapshot gives `beta/bryn` and then `gamma/gil`, and `gamma/gil` is the current world
- **AND** the pane of `gamma/gil` holds `hello`, and the pane of `beta/bryn` holds `there`

#### Scenario: A rename of another world that changes the order
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, and `beta/bryn` is the current world
- **WHEN** the server sends a list that holds `beta/bryn` and that id with the name `gamma/gil`
- **THEN** `beta/bryn` is still the current world

#### Scenario: A rename keeps the input history
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and its input history holds `look`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`
- **THEN** the input history of that id holds `look`

#### Scenario: An event after a rename
- **GIVEN** a core lists the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `alpha/cara` after a rename, and its pane holds the line `hello`
- **WHEN** an event of a line `two` comes with that id and the name `alpha/cara`
- **THEN** the pane of that world holds `hello` and then `two`

#### Scenario: A list in the middle of a rename
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, `alpha/aria` is the current world, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds only `beta/bryn`, and then a list that holds `beta/bryn` and that id with the name `alpha/cara`
- **THEN** `beta/bryn` is the current world, and the pane of `alpha/cara` holds the line `hello`

#### Scenario: A rename and an add of the old name
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`, and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, the pane of `alpha/cara` holds `hello`, and the pane of `alpha/aria` holds no line

#### Scenario: An event with a name that the list does not have yet
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** an event of a line `two` comes with that id and the name `alpha/cara`, before a new list
- **THEN** the pane of that id holds `two`, and the snapshot still gives the name `alpha/aria`

#### Scenario: An event with no id
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** an event of a line `two` comes with an empty id and the name `alpha/aria`
- **THEN** no pane holds `two`, and the snapshot holds one world

### Requirement: A world keeps its state when a Reset gives its name another id
After a Reset, each world that the core held SHALL be open until an event or a list names its id, or until the core applied the next list. WHEN an event or a list holds an id that the core does not hold and the name of an open world, the core SHALL move that world to the new id, with its place as the current world and each text that it holds for the world. The snapshot SHALL give each move with a number. IF no world of that name is open, THEN the id SHALL give a new world.

#### Scenario: A restore with the list first
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the server sends a Reset, and then a list that holds `beta/bryn` and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, `alpha/aria` has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and is the current world
- **AND** the snapshot gives one move, from `01JG3ZK0A1B2C3D4E5F6G7H8J9` to `01JG3ZK0A1B2C3D4E5F6G7H8JA`

#### Scenario: A restore with events before the list
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the server sends a Reset, then an event of a line `two` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and the name `alpha/aria`, and then a list that holds `beta/bryn` and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, `alpha/aria` has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and is the current world, and its pane holds `two`
- **AND** the snapshot gives one move, from `01JG3ZK0A1B2C3D4E5F6G7H8J9` to `01JG3ZK0A1B2C3D4E5F6G7H8JA`

#### Scenario: A Reset that keeps the ids
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and it is the current world
- **WHEN** the server sends a Reset, and then a list that holds `alpha/aria` with that id
- **THEN** `alpha/aria` is the current world, and the snapshot gives no move

#### Scenario: Another world takes a name with no Reset
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the snapshot holds one world with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, its pane holds no line, and the snapshot gives no move

### Requirement: A rename that gives another layout ends a layout edit
IF a new name gives the current world another layout while a layout edit is open, THEN the core SHALL end the edit with no save and SHALL say why.

#### Scenario: A rename that gives another layout ends an edit
- **GIVEN** a core whose configuration gives `alpha/aria` the layout `tall`, `alpha/aria` is the current world, and arrange mode shows a layout that is not saved
- **WHEN** the server sends a list that holds the id of `alpha/aria` with the name `alpha/cara`
- **THEN** the snapshot holds no edit and the layout of the new name, and the core asks for no save
- **AND** a notice says `the current world has another name, so arrange mode ended with no save`

### Requirement: A list from before a Reset moves a world or changes nothing
A list that the core asked for before a Reset SHALL end the open state of a world only by a move. The next list SHALL still move an open world whose name it gives another id.

#### Scenario: A restore with a list from before the Reset
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, `alpha/aria` is the current world, and the core asked for the list of the worlds
- **WHEN** the server sends a Reset, then the answer of that list with both worlds and the ids of before, and then a list that holds `beta/bryn` and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, `alpha/aria` has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and is the current world
- **AND** the snapshot gives one move, from `01JG3ZK0A1B2C3D4E5F6G7H8J9` to `01JG3ZK0A1B2C3D4E5F6G7H8JA`

### Requirement: The texts and the swaps of a world follow its move
WHEN the core moves a world to a new id, a text of the world that waits for its answer SHALL keep its place: the core SHALL send a later text of the world to the new id only after that answer. A returned text SHALL name the id of the editor that the client holds for it. Each swap of a block that the layout of the snapshot gives for the world SHALL name the new id.

#### Scenario: A text after a restore waits for the answer before it
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and the text `one` of that world has no answer yet
- **WHEN** the server sends a Reset and a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the person sends `two` to that world
- **THEN** the core sends no text before the answer of `one`
- **AND** after that answer, the core sends `two` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`

#### Scenario: A returned text after a restore
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and the server refused the text `one` of that world
- **WHEN** the server sends a Reset and a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the client takes the returned texts for its editor of the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the core gives `one` back for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A swap of a world that moves
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and an open layout edit gave the block `main` of its layout the name `game`
- **WHEN** the server sends a Reset and a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** no swap of the layout in the snapshot names the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and a swap names the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`

### Requirement: A command takes the name of a world
A command that takes a world SHALL take the name that the person typed. The core SHALL act on the listed world with exactly that name, and SHALL take no id in a command. The command `world-switch` SHALL also take a place from 1 to 9, which is no name. A place means the world at that place of the list that the client showed.

#### Scenario: The new name after a rename
- **GIVEN** a core lists the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `alpha/cara` after a rename from `alpha/aria`
- **WHEN** the client runs the command `world-connect alpha/cara`
- **THEN** the core makes the call `Connect` with that id

#### Scenario: The old name after a rename
- **GIVEN** a core lists the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `alpha/cara` after a rename from `alpha/aria`
- **WHEN** the client runs the command `world-connect alpha/aria`
- **THEN** the core makes no call to the server, and a warning has the text `no world is named alpha/aria`

#### Scenario: An id as the argument
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client runs the command `world-switch 01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the current world does not change, the core makes no call to the server, and the core shows a warning

#### Scenario: A place for world-switch
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, with `alpha/aria` as the current world
- **WHEN** the client runs the command `world-switch 2`
- **THEN** `beta/bryn` is the current world, and the core shows no warning

### Requirement: The core names a world by its id in each request
Each request that the core makes for a world SHALL hold the id of that world. A search of one world SHALL hold the id of the world, and a search of each world SHALL hold the scope of each world. A report of the presence SHALL hold the id of the current world or the value for no current world, and the id of the world of each position.

#### Scenario: A send
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and it is the current world
- **WHEN** the client gives the text `look`
- **THEN** the request of `Send` that the core makes holds that id and the text `look`

#### Scenario: A search of one world and of each world
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client starts a search of `alpha/aria` for `dragon`, and then a search of each world for `dragon`
- **THEN** the first request of `SearchLines` holds that id, and the second holds the scope of each world

#### Scenario: A report with no current world
- **GIVEN** a core that waits for its first list of the worlds
- **WHEN** the core reports its presence
- **THEN** the message holds the value for no current world

### Requirement: The core reads the list again after an unknown id
WHEN the server refuses a call of the core that names a world with `not_found`, the core SHALL show the warning `<name>: the server no longer lists this world`, with the name that it holds for the world and in place of the message of the server. It SHALL then read the list of the worlds again. A refusal with another code SHALL start no read of the list.

#### Scenario: A send to a world that another client removed
- **GIVEN** a core lists `beta/bryn`, and the client sent `hi` to it
- **WHEN** the server refuses the send with `not_found` and the message `unknown world "beta/bryn"`
- **THEN** a warning has the text `beta/bryn: the server no longer lists this world`, and no warning holds `unknown world`
- **AND** the text `hi` comes back for `beta/bryn`, and the core asks the server for the list of the worlds

#### Scenario: A connect to a world that another client removed
- **GIVEN** a core lists `beta/bryn`
- **WHEN** the client runs the command `world-connect beta/bryn`, and the server refuses the call `Connect` with `not_found`
- **THEN** a warning has the text `beta/bryn: the server no longer lists this world`, and the core asks the server for the list of the worlds

#### Scenario: A search of a world that another client removed
- **GIVEN** a core lists `beta/bryn`
- **WHEN** the client starts a search of `beta/bryn` for `dragon`, and the server refuses the call `SearchLines` with `not_found`
- **THEN** a warning has the text `beta/bryn: the server no longer lists this world`, and the core asks the server for the list of the worlds

#### Scenario: A refusal with another code
- **GIVEN** a core lists `beta/bryn`, and its first list ended
- **WHEN** the client runs the command `world-connect beta/bryn`, and the server refuses the call `Connect` with `failed_precondition` and the message `the world is gone`
- **THEN** a warning holds `the world is gone`, and the core asks the server for no list

### Requirement: A command says which pane has the scroll keys
With each command and each typed text, a client SHALL give the block in front of its pane that has the scroll keys, or none, beside the values of the requirement "A command says what the client showed". WHEN a tab step has no name, the core SHALL take that block, if it is in front of its pane and has a `group`. In each other case the core SHALL take the first pane whose block in front has a `group`, in the order of the lines of the plan.

#### Scenario: The shown pane has tabs
- **GIVEN** a core with the world `alpha/aria`, whose layout has the outputs `chat` and then `dm`, each with a `group` and one tab beside `all`
- **WHEN** the client runs `pane-tab-next` with no name, and gives `dm` as the block of the scroll keys
- **THEN** the tab beside `all` is in front in `dm`, and the tab `all` is in front in `chat`

#### Scenario: The shown pane has no tabs
- **GIVEN** the core of the scenario "The shown pane has tabs"
- **WHEN** the client runs `pane-tab-next` with no name, and gives `main`, which has no `group`, as the block of the scroll keys
- **THEN** the tab beside `all` is in front in `chat`, and the tab `all` is in front in `dm`

#### Scenario: The client gives no block
- **GIVEN** the core of the scenario "The shown pane has tabs"
- **WHEN** the client runs `pane-tab-prev` with no name, and gives no block of the scroll keys
- **THEN** the tab beside `all` is in front in `chat`, and the tab `all` is in front in `dm`

### Requirement: The core finds the draft of an editor for a client
WHEN a client asks for the draft of an editor of a world, the core SHALL answer one time, with the draft or with none. The answer SHALL name the ask, so that the client finds the editor also after a rename of the editor or another id of the world. The call SHALL NOT wait for the file.

#### Scenario: A free draft
- **GIVEN** a free draft `one` of the editor `editor` of `alpha/aria`
- **WHEN** the client asks for the draft of that editor, and takes the answers after the change that names the drafts
- **THEN** it gets one answer with the number of the ask, the id of the draft and `one`
- **AND** a second take gives no answer

#### Scenario: No draft
- **WHEN** the client asks for the draft of an editor that has none
- **THEN** it gets one answer with the number of the ask and no draft

#### Scenario: A core with no file
- **GIVEN** a core that the program gave no file of the drafts
- **WHEN** the client asks for the draft of an editor
- **THEN** it gets one answer with no draft, and the core gives no warning

### Requirement: The core saves the drafts of a client
WHEN a client gives the text of an editor, the core SHALL save it as the draft with the id that the client names, or as a new draft with a new id, and SHALL give that id at once. An empty text SHALL end the draft. A text over the limit SHALL save nothing and give the id that the client named. The core SHALL run the saves in the order of the calls. WHEN the client asks for it, the core SHALL run each failed write again.

#### Scenario: A new draft and its next text
- **WHEN** the client saves `one` with no id, and then `two` with the id that it got
- **THEN** the file holds one draft with that id and the text `two`

#### Scenario: A text after a text that is too large
- **GIVEN** the client saved `one`, and then a text over the limit with the id that it got
- **WHEN** the client saves `two` with the id that the last call gave
- **THEN** the file holds one draft, with the first id and the text `two`

#### Scenario: A failed write runs again
- **GIVEN** the save of `one` failed, and the file takes writes again
- **WHEN** the client asks the core to run the failed writes again
- **THEN** the file holds the draft `one`

#### Scenario: The end of a draft
- **GIVEN** the client saved `one`
- **WHEN** the client saves an empty text with the id of that draft
- **THEN** the call gives no id, and the file holds no draft of that id

### Requirement: A snapshot counts the saves that wait
A snapshot SHALL hold the count of the saves that the core did not finish. A failed save SHALL count as finished. WHEN the last one ends, the core SHALL give a change that names the drafts, so that a client can wait for it before it quits.

#### Scenario: The last save ends
- **GIVEN** the client saved two texts, and the snapshot counts 2
- **WHEN** both saves end
- **THEN** a change names the drafts, and a new snapshot counts 0

#### Scenario: A save that fails
- **GIVEN** a file of the drafts that takes no write
- **WHEN** the client saves a text, and the save fails
- **THEN** a new snapshot counts 0, and it holds a warning

### Requirement: A style of a rule changes only the fields that it names
The core SHALL lay the style of a rule over the style that the game gave the same text. A field that the style names SHALL replace the one of the game, `false` SHALL turn an attribute off, and `default` SHALL give the color of the terminal. Each other field SHALL stay. WITH `reset = true`, the core SHALL first clear each field that the game set.

#### Scenario: The background of the game stays
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { fg = "yellow", bold = true }`
- **WHEN** the game sends `Aria` in green on blue
- **THEN** `Aria` has the foreground yellow, the background blue, and bold

#### Scenario: One part goes
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { bg = "default", bold = false }`
- **WHEN** the game sends `Aria` in green on blue and bold
- **THEN** `Aria` has the foreground green, the default background, and no bold

#### Scenario: A reset
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { reset = true, fg = "yellow" }`
- **WHEN** the game sends `Aria` in green on blue, bold and crossed out
- **THEN** `Aria` has the foreground yellow, and each other field has its default

#### Scenario: A match over two styles of the game
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the game sends `Ar` in red and `ia` in blue
- **THEN** `Ar` is red and bold, and `ia` is blue and bold

### Requirement: The earlier rule wins each field
WHEN several rules style the same text, the core SHALL take each field, `reset` included, from the first of these rules in the order of the check that sets it.

#### Scenario: Two rules on one name
- **GIVEN** the rule `mine` with `pattern = 'Aria'` and `style = { fg = "red" }`, and after it the rule `all` with `pattern = 'Aria'` and `style = { fg = "yellow", bold = true }`
- **WHEN** the game sends `Aria`
- **THEN** `Aria` is red and bold

#### Scenario: A name in a styled line
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { fg = "red" }`, and after it the rule `row` with `pattern = 'Aria'` and `style = { on = "line", fg = "cyan", bg = "blue" }`
- **WHEN** the game sends `Hi Aria`
- **THEN** `Hi ` is cyan on blue, and `Aria` is red on blue

#### Scenario: A reset of a later rule
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { fg = "red" }`, and after it the rule `row` with `pattern = 'Aria'` and `style = { on = "line", reset = true }`
- **WHEN** the game sends `Aria` in green on blue
- **THEN** `Aria` is red, with the default background

### Requirement: Only a line of the game gets the style of a rule
The core SHALL give the styles of the rules of a world to each line that the game of that world sent, in each pane that shows the line. A prompt, an echo, a line of a script, a line of the system, a notice, an image, a line of a search and the lines around a line SHALL get none.

#### Scenario: A pane of two worlds
- **GIVEN** a pane of an output with `worlds = ["*"]`, and only the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the games of `alpha/aria` and `beta/bryn` each send `Aria`
- **THEN** the line of `alpha/aria` is bold, and the line of `beta/bryn` is not

#### Scenario: Lines that are not from the game
- **GIVEN** the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the player sends `Aria`, a script writes `Aria`, and the game sends the prompt `Aria`
- **THEN** none of the three texts is bold

#### Scenario: A line of a search
- **GIVEN** the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** a search and the lines around a line give the line `Aria`
- **THEN** the line has the default style in both

### Requirement: A change of the style rules changes the lines that a pane holds
WHEN a list of the worlds gives other style rules for a world, or a rule of that world goes off, the core SHALL give a change that names each pane that holds a line of that world. A page after it SHALL have the styles of the new rules, also for a line from before the change. A pane in a snapshot SHALL have a number that rises with each such change, so that a client reads the lines of that pane again.

#### Scenario: A new rule on an old line
- **GIVEN** the pane of `main` holds the line `Aria` of `alpha/aria`, and the world has no style rule
- **WHEN** a list of the worlds gives the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **THEN** the change names the pane, and its number is higher than before
- **AND** the page of the pane has the line `Aria` in bold

#### Scenario: A rule goes
- **GIVEN** the line `Aria` shows in bold through the rule `me`, and the game sent it in red
- **WHEN** a list of the worlds gives no style rule
- **THEN** the page has the line `Aria` in red and not bold

#### Scenario: Another cut
- **GIVEN** the pane holds a line of 9000 `a` characters and then `Aria`, and the rule `me` with `pattern = 'Aria'` does not see that far
- **WHEN** a list of the worlds gives the same rule with a `match_kib` of 32
- **THEN** the number of the pane is higher than before, and the page has `Aria` in the style of the rule

#### Scenario: A rule goes off
- **GIVEN** the pane of `main` holds the line `ab` in bold through the rule `slow` with `pattern = 'ab|^(a|aa)+\1c'`
- **WHEN** the game sends a line of 40 `a` characters
- **THEN** a change names the pane, and the page has the line `ab` with no style

#### Scenario: The same rules
- **GIVEN** the world `alpha/aria` has a style rule
- **WHEN** a list of the worlds gives the same rules
- **THEN** the core gives no change that names a pane

#### Scenario: A line on the screen
- **GIVEN** `mu client` shows the line `Aria` of the connected world `alpha/aria`
- **WHEN** `global.toml` gets the rule `me` with `pattern = 'Aria'` and `style = { fg = "magenta" }`, and a reload runs
- **THEN** the cells of `Aria` have the foreground color magenta, with no new line and no key press

### Requirement: A pattern that fails turns its style off in the client
IF a match ends with an error or a panic of the engine, THEN the core SHALL turn that rule off for the styles of its world. The core SHALL do the same if the matches of one rule take more than 250 ms on one line. It SHALL show one warning that names the world, the rule and the cause, and SHALL go on with the other rules. A rule that is off SHALL style no line, also not the line that turned it off.

#### Scenario: A pattern that backtracks too much
- **GIVEN** the world `alpha/aria` has the rule `slow` with `pattern = '^(a|aa)+\1b'` and `style = { bold = true }`, and after it the rule `all` with `pattern = 'a'` and `style = { fg = "red" }`
- **WHEN** the game sends two lines of 40 `a` characters
- **THEN** both lines are red and not bold
- **AND** exactly one warning shows, and its text contains `alpha/aria`, `slow` and `backtrack limit`

#### Scenario: A pattern that fails in a page
- **GIVEN** the pane of `main` holds a line of 40 `a` characters of `alpha/aria`, and a list of the worlds gives the rule `slow` with `pattern = '^(a|aa)+\1b'` and a style
- **WHEN** the client reads the page two times
- **THEN** the listener gets a change with no other input, and exactly one warning shows

#### Scenario: A slow match
- **GIVEN** the matches of the rule `me` on the line `a1` take more than 250 ms, and `me` matches `a` with `style = { bold = true }`
- **WHEN** the finder reads the lines `a1` and `a2`
- **THEN** neither line has a style
- **AND** one error contains `me` and `250 ms`

#### Scenario: A panic of the engine
- **GIVEN** a match of the rule `me` panics
- **WHEN** the finder reads two lines
- **THEN** one error names `me`, and the finder runs `me` no more

### Requirement: The time of a style rule adds up over a page and over the new lines
IF the matches of one rule take more than 1 second together in one page, THEN the core SHALL turn that rule off as after a pattern that fails. For new lines, the core SHALL add up the time of each rule until it gives out its changes, with the same limit. A page SHALL NOT count in the time of the new lines.

#### Scenario: A page that takes too long
- **GIVEN** the matches of the rule `me` take 200 ms on each line
- **WHEN** the finder reads the lines `a1` to `a7` for one page
- **THEN** the finder runs `me` on the first 6 lines only
- **AND** one error contains `me` and `1000 ms`

#### Scenario: A page at the limit
- **GIVEN** the matches of the rule `me` take 200 ms on each line
- **WHEN** the finder reads 5 lines for one page, and then 5 lines for the next page
- **THEN** the finder gives no error, and each line has its style

#### Scenario: New lines that take too long together
- **GIVEN** the matches of the rule `me` take 200 ms on each line
- **WHEN** 6 new lines come one after another, before the core gives out its changes
- **THEN** the rule `me` goes off with one error

#### Scenario: New lines after the changes went out
- **GIVEN** the matches of the rule `me` take 200 ms on each line, and 5 new lines came
- **WHEN** the core gives out its changes, and then 5 more new lines come
- **THEN** the finder gives no error

#### Scenario: A page between two new lines
- **GIVEN** the matches of the rule `me` take 200 ms on each line, and 5 new lines came
- **WHEN** a client reads a page of 2 lines, and then one more new line comes, before the core gives out its changes
- **THEN** the page gives no error, and the new line gives one

### Requirement: A failed rule stays off until the style rules change
WHEN a list of the worlds gives other style rules for a world, the core SHALL turn each rule of that world on again. Until then, a rule that is off SHALL stay off, also after a connect of the world and after a list with the same rules, and SHALL give no other warning.

#### Scenario: A connect keeps the rule off
- **GIVEN** the rule `slow` of `alpha/aria` is off after a line of 40 `a` characters, and that line is in the pane
- **WHEN** the world connects again, and the client reads the page
- **THEN** no other warning shows

#### Scenario: Another rule turns it on
- **GIVEN** the rule `slow` with `pattern = '^(a|aa)+\1b'` and `style = { bold = true }` is off, and the pane holds no line that it fails on
- **WHEN** a list of the worlds gives `slow` and one more rule, and the game sends the line `aab`
- **THEN** the text `aab` is bold

### Requirement: A rule that the client cannot read is off
IF a style rule of a list has a pattern that does not compile or a field that the client does not know, THEN the core SHALL show one warning that names the world and the rule, and SHALL use the other rules.

#### Scenario: Two bad rules and a good one
- **GIVEN** a list of the worlds gives `alpha/aria` the rule `one` with the pattern `(`, the rule `two` with the field `blink`, and the rule `me` with `pattern = 'Aria'` and a bold style
- **WHEN** the game sends `Aria`
- **THEN** `Aria` is bold, and one warning names `one` and one warning names `two`

### Requirement: A panic in a match does not end the client
WHILE the client runs a match of a style rule, a panic of the engine SHALL neither restore the terminal nor end the client. Each other panic SHALL end the client as before.

#### Scenario: A panic in a match
- **GIVEN** the panic hook of the terminal client is in place
- **WHEN** a guarded match panics
- **THEN** the client records no panic, and the terminal keeps its modes

#### Scenario: A panic after a match
- **GIVEN** a guarded match panicked before
- **WHEN** other code of the client panics
- **THEN** the hook restores the terminal

### Requirement: The core lists the drafts for a client
WHEN a client asks for the list of the drafts, the core SHALL answer one time with each draft of the file, the newest first, or with a failure. Each draft SHALL have its id, its world, the name of its editor, its text, the time of its last change, and whether no client, this client or another running client holds it. The answer SHALL hold each save that the client asked for before. The call SHALL NOT wait for the file.

#### Scenario: Drafts of two clients
- **GIVEN** a free draft `one`, a draft `two` that another running client holds, and the save of `three` just before
- **WHEN** the client asks for the list, and takes the answers after the change that names the drafts
- **THEN** the list holds the three drafts, the newest first
- **AND** no client holds `one`, another client holds `two`, and this client holds `three`

#### Scenario: A world that got another id
- **GIVEN** a free draft of `alpha/aria`, and the server gave `alpha/aria` another id while the client runs
- **WHEN** the client asks for the list
- **THEN** the draft names the new id of `alpha/aria`

#### Scenario: A list that fails
- **GIVEN** a file of the drafts that does not open
- **WHEN** the client asks for the list
- **THEN** the answer is a failure, and a new snapshot holds a warning with the reason

### Requirement: The core pulls a draft for a client
WHEN a client asks to pull a draft into an editor, the core SHALL give the draft the world and the name of that editor, SHALL free the draft that this editor held, and SHALL answer with the text. The id SHALL stay. The core SHALL do all of it or nothing. The pulled draft SHALL be newer than each other draft of that world and editor.

#### Scenario: A pull from another world
- **GIVEN** a free draft `one` of the editor `notes` of `beta/bryn`, and the client saved `two` for the editor `editor` of `alpha/aria`
- **WHEN** the client pulls `one` into `editor` of `alpha/aria`
- **THEN** the answer holds the id of `one` and its text
- **AND** the file holds `one` for `editor` of `alpha/aria` with the same id, and `two` is a free draft of `editor` of `alpha/aria`

#### Scenario: The next start after a pull
- **GIVEN** the client pulled `one` into an editor that held `two`
- **WHEN** the client ends, and another one asks for the draft of that editor
- **THEN** it gets `one`

#### Scenario: A draft that another client holds
- **GIVEN** another running client took the draft `one` after the list was read
- **WHEN** the client pulls `one` into an editor that holds `two`
- **THEN** the answer says that the draft is in use, and the file does not change

#### Scenario: A draft that is gone
- **GIVEN** another client deleted the draft `one` after the list was read
- **WHEN** the client pulls `one`
- **THEN** the answer says that the draft is gone, and the file does not change

#### Scenario: A text that is not saved
- **GIVEN** the save of the text `two` of the editor failed, and fails again
- **WHEN** the client pulls `one` into that editor
- **THEN** the answer is a failure with the reason, and `one` stays as it was

#### Scenario: A save after the pull
- **GIVEN** the client pulled `one` into an editor that held `two`, and the clock then went back by an hour
- **WHEN** the client saves `one` again and ends, and another client asks for the draft of that editor
- **THEN** it gets `one`

### Requirement: The core deletes a draft for a client
WHEN a client asks to delete a draft, the core SHALL remove it from the file and answer. A draft that another running client holds SHALL stay, and the answer SHALL say that it is in use. A draft that this client does not hold, and whose text is not the text that the list showed, SHALL stay, and the answer SHALL say that it changed. A failed save of a deleted draft SHALL NOT run again.

#### Scenario: A free draft
- **GIVEN** the free drafts `one` and `two`
- **WHEN** the client deletes `one`
- **THEN** the answer says that it worked, and the file holds only `two`

#### Scenario: A draft in use
- **GIVEN** a draft `one` that another running client holds
- **WHEN** the client deletes `one`
- **THEN** the answer says that the draft is in use, and the file holds `one`

#### Scenario: A free draft that changed
- **GIVEN** the list showed the free draft `one`, and then another client changed it to `two` and ended
- **WHEN** the client deletes that draft
- **THEN** the answer says that the draft changed, and the file holds `two`

#### Scenario: A failed save of the deleted draft
- **GIVEN** this client holds `one`, a save of a new text of it failed, and the file takes writes again
- **WHEN** the client deletes that draft, and then saves another draft
- **THEN** the file holds only the other draft

### Requirement: The core names a write that is left
The core SHALL tell a client whether a failed write is left, and why it failed. A write is left until it works, a newer write of its draft works, or its draft goes. A failed read SHALL NOT count, and neither SHALL a text over the limit, which the core did not write.

#### Scenario: A failed save and a later one
- **GIVEN** the save of `one` failed
- **WHEN** the client asks, then the save runs again and works, and the client asks again
- **THEN** the first answer is the reason, and the second answer is none

#### Scenario: A file that does not open
- **GIVEN** a file of the drafts that does not open
- **WHEN** the client asks before any save, then saves `one` and asks, and then saves an empty text for that draft and asks
- **THEN** the answers are none, the reason, and none

#### Scenario: A pull that repairs a save
- **GIVEN** the save of `one` failed, the client showed the warning, and the file takes writes again
- **WHEN** the client pulls another draft, and the pull works
- **THEN** the core names no write that is left, and the warning is gone

#### Scenario: A delete that drops a save
- **GIVEN** the only failed write is a save of the draft `one`, and the file takes writes again
- **WHEN** the client deletes `one`
- **THEN** the core names no write that is left

### Requirement: A snapshot names the drafts that are not saved
A snapshot SHALL name each draft whose last write failed and did not work since. In a client with no file for the drafts, and in one whose file did not open, it SHALL name each draft that holds a text. In each other client, a write that still runs SHALL NOT count as failed. WHEN the named drafts change, the core SHALL give a change that names the part of the drafts.

#### Scenario: A save that fails and then works
- **GIVEN** a file of the drafts that takes no write, and a snapshot that names no draft
- **WHEN** the client saves `one` and the save fails, and then the file takes writes again and the client runs the failed save again
- **THEN** after the failure a change names the drafts, and a new snapshot names the draft of `one`
- **AND** after the second save a change names the drafts, and a new snapshot names no draft

#### Scenario: One of two drafts fails
- **GIVEN** the draft of `one` is saved, and the file of the drafts then takes no write
- **WHEN** the client saves `two` as another draft, and the save fails
- **THEN** the snapshot names the draft of `two`, and does not name the draft of `one`

#### Scenario: A save that runs
- **GIVEN** no write of a draft failed
- **WHEN** the client saves `one`, and the save did not end yet
- **THEN** the snapshot counts 1 save that did not finish, and names no draft

#### Scenario: A client with no file
- **GIVEN** a client that got no place for the file of the drafts
- **WHEN** the client saves `one`, and then saves an empty text for that draft
- **THEN** after the first call a snapshot names the draft of `one`, and after the second one it names no draft

#### Scenario: A file that does not open
- **GIVEN** a file of the drafts that does not open, and the client showed the warning
- **WHEN** the client saves `one`, and then saves an empty text for that draft
- **THEN** after the first call a snapshot names the draft of `one`, also while that save runs, and after the end of the second one it names no draft

### Requirement: A change of the streams fills the panes again
WHEN the event stream starts again with the same journal and another version of the streams, the core SHALL empty each pane of a world of the lines of the journal and fill it again. Each pane SHALL then show its newest line. The core SHALL keep the current world, the text of each editor, the history, the lines of an open search and the lines of the client itself, such as its notices. It SHALL add no notice about the change. No requirement about a Reset SHALL apply to this start.

#### Scenario: A line moves to another pane
- **GIVEN** the pane `main` shows the stream `main`, the pane `pages` shows the stream `pages`, the line `Bob beeps you.` of the current world `alpha/aria` is in `main` alone, and the editor holds `say hi`
- **WHEN** a new rule gives the line the one stream `pages`, and the event stream starts again
- **THEN** after the load, `pages` holds the line `Bob beeps you.`, and `main` does not hold it
- **AND** the current world is `alpha/aria`, the editor holds `say hi`, and no new notice shows

#### Scenario: A pane that is scrolled back
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10`, scrolled back so that it shows `4`, `5` and `6`
- **WHEN** the event stream starts again with the same journal and another version of the streams
- **THEN** after the load, the pane shows `8`, `9` and `10`

#### Scenario: A line of the client itself
- **GIVEN** no output of the layout of `alpha/aria` shows the stream `quiet`, the journal holds the line `Bob hums.` in that stream, and the pane `main` shows the warning of the client that no output shows `quiet`
- **WHEN** the event stream starts again with the same journal and another version of the streams, and the line `Bob hums.` comes again in the stream `quiet`
- **THEN** the pane `main` shows that warning one time, and no new alert shows
