# Spec Delta

## ADDED Requirements

### Requirement: A draft that does not load has its own warning
IF the client opened the file of the drafts and the read of a stored draft fails, THEN the client SHALL show one warning that says that a stored draft did not load and why. A later save SHALL NOT remove this warning. The client SHALL NOT warn about a failed read again until a read works. A failed save after it SHALL still give the warning that the drafts are not saved.

#### Scenario: A save after a failed read
- **GIVEN** the read of a stored draft failed, and the client shows the warning `a stored draft did not load`
- **WHEN** the user types `one`, and the save works
- **THEN** the client still shows that warning

#### Scenario: A failed save after a failed read
- **GIVEN** the read of a stored draft failed, and the client showed the warning
- **WHEN** the user types `one`, and the save fails
- **THEN** the client shows a warning that the drafts are not saved

#### Scenario: Two editors
- **GIVEN** a layout with the editors `editor` and `notes`, and an open file whose reads fail
- **WHEN** the client asks for the draft of each editor
- **THEN** the client shows one warning

#### Scenario: A file that does not open
- **GIVEN** a file of the drafts that does not open
- **WHEN** the user starts the client and types `one`
- **THEN** the client shows the warning that the drafts are not saved, and no warning that a stored draft did not load

## MODIFIED Requirements

### Requirement: A quit saves each draft
WHEN the client quits, it SHALL save each changed text of an editor of a world before it ends. It SHALL also try each failed write again. It SHALL wait at most 2 seconds for the end of the writes. IF the text of an editor of a world is then not saved, THEN the client SHALL write one line with the reason to stderr, also after an earlier warning. Otherwise it SHALL write nothing about the drafts.

#### Scenario: A quit at once
- **GIVEN** an empty editor
- **WHEN** the user types `one` and quits before 1 second passed
- **THEN** the editor holds `one` after the next start

#### Scenario: A write that failed before
- **GIVEN** the save of the draft `one` failed, and the file takes writes again
- **WHEN** the user quits with no other change
- **THEN** the editor holds `one` after the next start

#### Scenario: A save that does not end
- **GIVEN** the file of the drafts takes no write
- **WHEN** the user quits
- **THEN** the client ends after at most 2 seconds of waiting, with the status 0
- **AND** a line on stderr says that the drafts are not saved

#### Scenario: A failure that the person knows of
- **GIVEN** the save of the draft `one` failed, and the client showed the warning
- **WHEN** the user quits, and the last save fails too
- **THEN** a line on stderr says that the drafts are not saved, with the reason

#### Scenario: Nothing to save
- **GIVEN** a file of the drafts that does not open, and the client showed the warning
- **WHEN** the user quits with each editor empty
- **THEN** stderr holds no line about the drafts

#### Scenario: A failed read and a save that works
- **GIVEN** the read of a stored draft failed, and the client showed the warning
- **WHEN** the user types `one` and quits, and the save works
- **THEN** stderr holds no line about the drafts

#### Scenario: A text over the limit at the quit
- **GIVEN** the editor `notes` holds a text of 1,048,577 bytes, and the client showed the warning
- **WHEN** the user quits
- **THEN** a line on stderr says that the draft of `notes` is not saved

#### Scenario: A text over the limit that is gone
- **GIVEN** the editor `notes` held a text of 1,048,577 bytes, and the user renamed it to `log`
- **WHEN** the user deletes the text and quits
- **THEN** stderr holds no line about the drafts

### Requirement: An empty editor has no draft
WHEN an editor of a world becomes empty, the client SHALL remove its draft with no wait, unless a pull moved that draft to another editor. The next text of that editor SHALL be a new draft with a new id.

#### Scenario: A send
- **GIVEN** the client saved the draft `one`
- **WHEN** the user presses Enter, and the client takes the text
- **THEN** the file holds no draft of that editor
- **AND** the editor is empty after a restart

#### Scenario: A send of an entry of the history
- **GIVEN** the client saved the draft `one`, and the user pressed Up, so the editor shows `old`
- **WHEN** the user presses Enter, and the client takes `old`
- **THEN** the file holds no draft of that editor

#### Scenario: A refused text
- **GIVEN** the user sent `one`, and the editor is empty
- **WHEN** the server refuses `one`, so that the text comes back into the editor
- **THEN** the client saves the draft `one` again

#### Scenario: A clear
- **GIVEN** the client saved the draft `one`
- **WHEN** the user deletes the text
- **THEN** the file holds no draft of that editor

### Requirement: The client works with no file of the drafts
IF the client cannot open or write the file of the drafts, THEN it SHALL work with its editors in memory, and SHALL show one warning that says that the drafts are not saved and why. It SHALL NOT delete, replace or change a file that it cannot read. After this warning, the client SHALL NOT warn about a failed write again until a write changes the file and no failed write is left. After that, a failed write SHALL give a warning again.

#### Scenario: A file that is no file of the drafts
- **GIVEN** `mu/drafts.db` holds the text `not a database`
- **WHEN** the user starts the client and types `one`
- **THEN** the editor holds `one`, and the client shows one warning that names the file
- **AND** the file still holds `not a database`

#### Scenario: A file of a later format
- **GIVEN** a file of the drafts with a format that this build does not know
- **WHEN** the user starts the client
- **THEN** the client shows one warning that names the file, and the bytes of the file stay

#### Scenario: A write that fails
- **GIVEN** a running client that saved a draft
- **WHEN** two writes of the file fail one after the other
- **THEN** the client shows one warning, and its editors keep their text

#### Scenario: One draft fails while another one is saved
- **GIVEN** the save of the draft in `notes` failed, and the client showed the warning
- **WHEN** the save of the draft in `editor` works, the save of `notes` fails again, and then a save of `editor` fails
- **THEN** the client shows no second warning
- **AND** after both drafts are saved, the next save that fails gives a warning again
