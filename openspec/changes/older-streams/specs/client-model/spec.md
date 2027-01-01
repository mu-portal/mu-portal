## ADDED Requirements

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

## MODIFIED Requirements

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
