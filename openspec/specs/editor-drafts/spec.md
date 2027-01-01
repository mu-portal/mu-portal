# editor-drafts Specification

## Purpose

Keeps the unsent text of each editor of a client on the device, so that a quit, a crash or a restart does not lose it.

## Requirements

### Requirement: An editor gets its draft back
A draft is the unsent text of one editor of one world, and for a bound editor of one target. WHEN a client shows an editor of a world for the first time in its run, and a free draft of that world, that editor name and that target exists, the client SHALL put the newest one in the editor, with the cursor at the end. A draft is free if no running client holds it. The client then holds the draft.

#### Scenario: A quit and a restart
- **GIVEN** the current world is `alpha/aria`, and its editor holds the two lines `one` and `two`
- **WHEN** the user quits the client and starts it again
- **THEN** the editor holds the two lines `one` and `two`, and the cursor is after `two`

#### Scenario: A kill
- **GIVEN** the client saved the draft `one` of `alpha/aria`
- **WHEN** the signal SIGKILL ends the client, and the user starts it again
- **THEN** the editor holds `one`

#### Scenario: Two editors
- **GIVEN** a layout with the editors `editor` and `notes`, which hold `one` and `two` for `alpha/aria`
- **WHEN** the user quits the client and starts it again
- **THEN** `editor` holds `one`, and `notes` holds `two`

#### Scenario: Two worlds
- **GIVEN** the editor holds `one` for `alpha/aria` and `two` for `beta/bryn`
- **WHEN** the user quits the client, starts it again and goes to `beta/bryn`
- **THEN** the editor holds `two`

#### Scenario: A rename of the world
- **GIVEN** the client quit with the draft `one` for `alpha/aria`
- **WHEN** the server renames the world to `alpha/anna`, and the user starts the client
- **THEN** the editor of `alpha/anna` holds `one`

#### Scenario: A layout that comes later
- **GIVEN** a free draft `two` of the editor `notes` of `alpha/aria`, and a layout with no `notes`
- **WHEN** the user changes to a layout with `notes`
- **THEN** `notes` holds `two`

#### Scenario: A draft of a conversation after a restart
- **GIVEN** the editor `reply`, bound to an output of pages, holds `yes, one mom` for the tab `Bob` of `alpha/aria`, and the draft is saved
- **WHEN** the user quits, starts `mu client` again and clicks the tab `Bob`
- **THEN** `reply` holds `yes, one mom`, and on the tab `all` it does not

### Requirement: Each running client holds its own drafts
A client SHALL NOT read into an editor, change or remove a draft that another running client holds. The drafts of a client SHALL be free after its process ends, whatever ended it.

#### Scenario: A second client
- **GIVEN** a running client holds the draft `one` of the editor of `alpha/aria`
- **WHEN** the user starts a second client on the same machine with `mu client --surface chat`
- **THEN** the editor of the second client is empty
- **WHEN** the user types `two` in the second client, and both clients quit and one starts again
- **THEN** its editor holds `two`

#### Scenario: The older draft waits
- **GIVEN** the free drafts `one` and, newer, `two` of the editor of `alpha/aria`
- **WHEN** a first client starts with `mu client`, and then a second one with `mu client --surface chat` while the first one runs
- **THEN** the editor of the first client holds `two`, and the editor of the second client holds `one`

#### Scenario: A layout with fewer editors
- **GIVEN** the free drafts `one` of `editor` and `two` of `notes`, both of `alpha/aria`
- **WHEN** a client whose layout has only `editor` starts, and then a client whose layout has both
- **THEN** the editor `notes` of the second client holds `two`

### Requirement: The client saves while the person types
WHEN the text of an editor of a world changes, the client SHALL save it within about 1 second. It SHALL start at most one save of an editor in a second, except a save that ends a draft and the save of a quit.

#### Scenario: A change
- **GIVEN** an empty editor
- **WHEN** the user types `one`, and 1 second passes
- **THEN** the client saved the draft `one`

#### Scenario: Typing with no pause
- **WHEN** the user types a character each 100 milliseconds for 3 seconds
- **THEN** the client starts at most 3 saves of that text in these 3 seconds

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

### Requirement: A step through the history changes no draft
WHILE an editor shows an entry of the history that the person did not edit, its draft SHALL stay the text that the editor held before the walk. WHEN the person edits the entry, the edited text SHALL be the draft.

#### Scenario: A quit during a walk
- **GIVEN** the user sent `old`, typed `one` and pressed Up, so the editor shows `old`
- **WHEN** the user quits the client and starts it again
- **THEN** the editor holds `one`

#### Scenario: A second walk
- **GIVEN** the user typed `one`, pressed Up and sent the entry `old`
- **WHEN** the user types `two`, presses Up, quits the client and starts it again
- **THEN** the editor holds `two`

#### Scenario: An edited entry
- **GIVEN** the user sent `old` and pressed Up, so the editor shows `old`
- **WHEN** the user types `er` at the end of the text, quits the client and starts it again
- **THEN** the editor holds `older`

### Requirement: Typed text goes below a draft that comes later
IF an editor holds text when its draft comes, THEN the client SHALL put the draft first and the text of the editor below it, on a line of its own. The whole text SHALL be the draft that came.

#### Scenario: A key before the draft
- **GIVEN** a free draft `one` of the editor of `alpha/aria`
- **WHEN** the user types `x` before the draft comes
- **THEN** the editor holds the two lines `one` and `x`, and the cursor is after `x`

#### Scenario: A quit before the draft comes
- **GIVEN** a free draft `one` of the editor of `alpha/aria`
- **WHEN** the user types `x` and quits before the draft comes
- **THEN** the file holds the draft `one` and the draft `x`

### Requirement: A draft follows its editor
WHEN the person renames an editor that the client shows, or its world gets another id while the client runs, the client SHALL save the draft with the new name or the new id. The id of the draft SHALL stay. A rename SHALL bring no other draft into the editor.

#### Scenario: A rename of the editor
- **GIVEN** the editor `notes` holds `one`
- **WHEN** the user runs `/block-rename notes log`, saves the layout, quits the client and starts it again
- **THEN** the editor `log` holds `one`

#### Scenario: A rename with no edit after it
- **GIVEN** the client saved the draft `one` of the editor `notes`
- **WHEN** the user runs `/block-rename notes log`, and 1 second passes
- **THEN** the file holds one draft `one`, with the same id and the editor `log`

#### Scenario: A free draft of the new name
- **GIVEN** the editor `notes` holds `one`, and a free draft `old` of the editor `log` exists
- **WHEN** the user runs `/block-rename notes log`
- **THEN** the editor `log` holds only `one`

#### Scenario: A world with another id
- **GIVEN** the editor of `alpha/aria` holds `one`
- **WHEN** the server gives `alpha/aria` another id, and the user quits the client and starts it again
- **THEN** the editor of `alpha/aria` holds `one`

### Requirement: A draft with no editor stays
The client SHALL keep a draft whose editor no layout holds, or whose world the server does not list, with no limit of time. It SHALL show no notice about it.

#### Scenario: The editor comes back
- **GIVEN** a free draft `two` of the editor `notes` of `alpha/aria`
- **WHEN** a client whose layout has no `notes` starts and quits, and then a client whose layout has `notes` starts
- **THEN** `notes` holds `two`

### Requirement: A draft has at most 1 MiB
IF the text of an editor has more than 1,048,576 bytes, THEN the client SHALL NOT save it, and SHALL show one warning that names the editor. The draft that the client saved before SHALL stay. After a text that fits, a larger one SHALL give a warning again.

#### Scenario: The largest text
- **WHEN** the editor holds a text of 1,048,576 bytes, and 1 second passes
- **THEN** the client saved it, and shows no warning

#### Scenario: One byte more
- **GIVEN** the client saved the draft `one`
- **WHEN** the editor holds a text of 1,048,577 bytes, and the client tries two saves
- **THEN** the file holds the draft `one`, and the client showed one warning that names the editor

#### Scenario: A clear after a text that is too large
- **GIVEN** the client saved the draft `one`, and the editor then held a text of 1,048,577 bytes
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

### Requirement: The file of the drafts is private
The client SHALL keep the drafts in `mu/drafts.db` of the data directory, with the mode 0600. The file SHALL name a world by its id and never by its name. The client SHALL refuse a symbolic link, a file of another user, and a file that the group or others can read.

#### Scenario: A new file
- **GIVEN** no file of the drafts
- **WHEN** the client saves the draft `one` of `alpha/aria`
- **THEN** `mu/drafts.db` has the mode 0600, and it holds the id of the world and not `alpha/aria`

#### Scenario: A file that others can read
- **GIVEN** a file of the drafts with the mode 0644
- **WHEN** the user starts the client
- **THEN** the client shows one warning that names the file, and reads no draft from it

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
