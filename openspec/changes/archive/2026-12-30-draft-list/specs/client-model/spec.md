# Spec Delta

## ADDED Requirements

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
