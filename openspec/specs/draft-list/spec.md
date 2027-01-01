# draft-list Specification

## Purpose

Lists the drafts of a device in a modal of the client, so that a person can pull a draft into the editor with the input focus or delete it.

## Requirements

### Requirement: The entry draft-list opens the list
WHEN the user runs `draft-list`, the client SHALL open a modal next to the editor with the input focus. It SHALL list the drafts of this device, but not the draft of that editor. With no argument, it SHALL start with the current world, or with all worlds if there is no current world. The name of a world SHALL start it with that world, and `*` with all worlds. A name that the client does not show SHALL count as an unknown world of a command. The entry SHALL have no default key.

#### Scenario: The current world
- **GIVEN** a free draft `one` of `alpha/aria` and a free draft `two` of `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the user types `/draft-list` and presses Enter
- **THEN** a modal with the title `Drafts: alpha/aria` shows a row with `one` and no row with `two`

#### Scenario: The typed command is no draft
- **GIVEN** a file with no draft, and the user typed `/draft-list` and waited for 2 seconds
- **WHEN** the user presses Enter
- **THEN** the list shows the one row `no draft`

#### Scenario: A named world
- **GIVEN** the same drafts
- **WHEN** the user types `/draft-list beta/bryn` and presses Enter
- **THEN** a modal with the title `Drafts: beta/bryn` shows a row with `two` and no row with `one`

#### Scenario: All worlds
- **GIVEN** the same drafts
- **WHEN** the user types `/draft-list *` and presses Enter
- **THEN** a modal with the title `Drafts: all worlds` shows a row with `one` and `alpha/aria`, and a row with `two` and `beta/bryn`

#### Scenario: An unknown name
- **WHEN** the user types `/draft-list gamma/gil` and presses Enter
- **THEN** no modal shows, a warning line contains `gamma/gil`, and the editor holds `/draft-list gamma/gil`

#### Scenario: The list of commands opens the list
- **GIVEN** the editor holds `half a pose`
- **WHEN** the user presses Ctrl+Shift+P, types `draft-list` and presses Enter two times
- **THEN** the list is open, and the editor still holds `half a pose`
- **AND** no row of the list holds `half a pose`

#### Scenario: A key with an argument
- **GIVEN** the keys of the client bind Alt+D to `draft-list` with the argument `*`
- **WHEN** the user presses Alt+D
- **THEN** a modal with the title `Drafts: all worlds` shows

#### Scenario: No current world
- **GIVEN** a server with no world, and a free draft `one`
- **WHEN** the user runs `draft-list`
- **THEN** a modal with the title `Drafts: all worlds` shows a row with `one`

#### Scenario: No room
- **GIVEN** a screen with no room for the frame, the search row and one row next to the editor
- **WHEN** the user runs `draft-list`
- **THEN** no modal shows, and a warning says that the list has no room

### Requirement: Each row tells a draft from the others
Each row SHALL show the name of the editor, the age of the draft and the start of its text. With all worlds, it SHALL also show the name of the world. In place of the age, a draft that another running client holds SHALL show `in use`. A line break of the text SHALL show as `⏎`, and a text that does not fit SHALL end with `…`. The newest draft SHALL be in the last row, and that row SHALL be selected. With no draft, the list SHALL show the one row `no draft`.

#### Scenario: The order and the age
- **GIVEN** the time is 12:00, and the current world has the free drafts `old` of `notes` from 3 days before, `mid` of `say` from 11:00 and `new` of `editor` from 11:59:30
- **WHEN** the user opens the list
- **THEN** its rows hold `notes`, `3 d ago` and `old`, then `say`, `1 h ago` and `mid`, then `editor`, `now` and `new`
- **AND** the row of `new` is selected

#### Scenario: The steps of the age
- **WHEN** the list shows drafts that are 59 seconds, 60 seconds, 60 minutes, 24 hours and 400 days old, and one from the future
- **THEN** their ages are `now`, `1 m ago`, `1 h ago`, `1 d ago`, `400 d ago` and `now`

#### Scenario: A draft in use
- **GIVEN** another running client holds a draft of the current world
- **WHEN** the user opens the list
- **THEN** the row of that draft shows `in use` and no age

#### Scenario: A world that the server does not list
- **GIVEN** a free draft of a world whose id ends with `F6G7H8J9`, which the server does not list
- **WHEN** the user opens the list with all worlds
- **THEN** the row of that draft shows `unknown world F6G7H8J9`

#### Scenario: No draft
- **GIVEN** a file with no draft
- **WHEN** the user opens the list
- **THEN** the list shows the one row `no draft`

### Requirement: The list steps through the worlds
WHEN the user runs `draft-next-world` in the list, the list SHALL show the next world. The order SHALL be the current world, all worlds, each other world of the client that has a draft, in the order of the worlds, then each unknown world that has one, and the current world again. By default, the modal context SHALL bind Ctrl+W to `draft-next-world`. In another modal, the entry SHALL do nothing.

#### Scenario: One round
- **GIVEN** the worlds `alpha/aria`, `beta/bryn` and `gamma/gil`, drafts in `gamma/gil` and in an unknown world, and `alpha/aria` is the current world
- **WHEN** the user opens the list and presses Ctrl+W four times
- **THEN** the titles are `Drafts: alpha/aria`, `Drafts: all worlds`, `Drafts: gamma/gil`, `Drafts: unknown world` with the short id, and `Drafts: alpha/aria`

#### Scenario: The search text stays
- **GIVEN** the list is open with the search text `rain`
- **WHEN** the user presses Ctrl+W
- **THEN** the list shows only the drafts of all worlds that match `rain`

#### Scenario: Ctrl+W in the history search
- **GIVEN** the history search is open, and its last row is selected
- **WHEN** the user presses Ctrl+W
- **THEN** the history search does not change

### Requirement: The search row tells about other drafts and about a delete
The search row SHALL show at most one note, at its right end. WHILE a delete waits for the second key, the note SHALL say that any other key keeps the draft. At any other time, IF the list shows one world and other worlds have drafts, THEN the note SHALL say how many drafts the other worlds have.

#### Scenario: The count of the other worlds
- **GIVEN** one draft in the current world and three in other worlds
- **WHEN** the user opens the list
- **THEN** the search row shows `3 more in other worlds`
- **AND** after Ctrl+W the search row does not show it

#### Scenario: A delete that waits
- **GIVEN** the list shows one world, and another world has one draft
- **WHEN** the user presses Ctrl+X
- **THEN** the search row shows `any other key keeps the draft` and no count
- **AND** after Esc it shows `1 more in other worlds`

### Requirement: Typed text narrows the drafts
The last row inside the frame SHALL be the search row, as in the history search. The list SHALL show only the drafts whose text matches the search text. It SHALL match and rank the whole texts by the rules of the history search, with the best match in the last row. Two drafts with the same text SHALL have a row each. The search text SHALL start empty. With no match, the list SHALL show the one row `no match`.

#### Scenario: A word in a later line
- **GIVEN** the free drafts `one`, and `two` with the second line `rain`
- **WHEN** the user opens the list and types `rain`
- **THEN** the list shows only the row of the draft with the line `rain`

#### Scenario: Two equal texts
- **GIVEN** the free drafts `one` of `editor` and `one` of `notes`
- **WHEN** the user opens the list
- **THEN** it shows two rows

#### Scenario: No match
- **GIVEN** the free draft `one`
- **WHEN** the user opens the list, types `zzz` and presses Enter
- **THEN** the list shows the one row `no match`, and it stays open

### Requirement: Enter pulls the draft into the editor
WHEN the user runs `modal-run` on a draft, the client SHALL put its text in the editor that had the input focus when the list opened, with the cursor at the end, and SHALL close the list. The draft SHALL keep its id and belong to that editor and the current world. The text that the editor held SHALL stay a draft of its own world and editor. WHILE the pull runs, the list SHALL take only `modal-close` and the quit.

#### Scenario: An empty editor
- **GIVEN** a free draft `two` of the editor `notes`, and the empty editor `editor` has the input focus
- **WHEN** the user opens the list, selects `two` and presses Enter
- **THEN** no modal shows, and `editor` holds `two` with the cursor after it
- **AND** after a quit and a restart, `editor` holds `two`

#### Scenario: An editor with a text
- **GIVEN** a free draft `two` of `beta/bryn`, and the editor of `alpha/aria` holds `one`
- **WHEN** the user pulls `two`, and opens the list of `alpha/aria` again
- **THEN** the editor holds `two`, and a row of the list holds `one`

#### Scenario: The old text comes back
- **GIVEN** the user pulled `two` into an editor that held `one`
- **WHEN** the user pulls `one`
- **THEN** the editor holds `one`, and a row of the list holds `two`

#### Scenario: An editor that shows an entry of the history
- **GIVEN** the user typed `one` and pressed Up, so the editor shows `old`
- **WHEN** the user pulls `two`, and then presses Down
- **THEN** the editor still holds `two`, and a row of the list holds `one`

#### Scenario: A text that comes during the pull
- **GIVEN** the pull of `two` runs, and the editor is empty
- **WHEN** the server refuses the text `three`, so that it comes back into the editor, and then the pull ends
- **THEN** the editor holds the two lines `two` and `three`

#### Scenario: A held Enter
- **GIVEN** the free drafts `one` and `two`, and `two` is selected
- **WHEN** the user presses Enter, Ctrl+X, Up and Enter before the file answers
- **THEN** the editor holds `two` after the answer, and the file still holds `one`

#### Scenario: A quit during the pull
- **GIVEN** the pull of `two` into an editor that held `one` runs
- **WHEN** the server refuses the text `three`, so that it comes back into the editor, and the user quits before the pull ends
- **THEN** the file holds `one`, `two` and `three`, and stderr holds no line about the drafts

#### Scenario: Two clients
- **GIVEN** two running clients on one machine, and a free draft `one`, which both lists show
- **WHEN** the user pulls `one` in the first client, and then in the second one
- **THEN** the editor of the first client holds `one`, and the editor of the second client is still empty

### Requirement: A draft of another editor of the client moves
The list SHALL show the drafts of the other editors of this client, also of an editor that the layout does not show. WHEN the user pulls one, the client SHALL move the text that this other editor holds, and the other editor SHALL be empty.

#### Scenario: An editor of another world
- **GIVEN** the editor of `beta/bryn` holds `two`, and `alpha/aria` is the current world with an empty editor
- **WHEN** the user pulls `two`, and goes to `beta/bryn`
- **THEN** the editor of `alpha/aria` holds `two`, and the editor of `beta/bryn` is empty

#### Scenario: An editor that the layout does not show
- **GIVEN** the editor `notes` holds `two`, and the user changed to a layout with no `notes`
- **WHEN** the user pulls `two` into `editor`, and changes back to the layout with `notes`
- **THEN** `editor` holds `two`, and `notes` is empty

#### Scenario: A text over the limit
- **GIVEN** the client saved `two` for `notes`, and `notes` now holds a text of 1,048,577 bytes
- **WHEN** the user pulls the draft of `notes` into `editor`
- **THEN** `editor` holds the text of 1,048,577 bytes, and `notes` is empty

#### Scenario: The other editor shows an entry of the history
- **GIVEN** the user typed `two` in `notes` and pressed Up, so `notes` shows `old`
- **WHEN** the user pulls `two` into `editor`
- **THEN** `editor` holds `two`, and `notes` is empty

### Requirement: The client refuses a pull that cannot work
IF the draft is in use or gone, or the text of the editor is not saved, THEN the client SHALL change no editor and SHALL show a warning with the reason. The list SHALL stay open and load the drafts again. With no current world, a pull SHALL do nothing but show a warning.

#### Scenario: A draft in use
- **GIVEN** another running client holds the selected draft
- **WHEN** the user presses Enter
- **THEN** the list is still open, a warning says that another client uses the draft, and the editor does not change

#### Scenario: A draft that is gone
- **GIVEN** the list shows `one`, and another client deleted it
- **WHEN** the user presses Enter on `one`
- **THEN** a warning says that the draft is gone, and the list shows no row with `one`

#### Scenario: A text that is not saved
- **GIVEN** the editor holds `one`, and the file takes no write
- **WHEN** the user pulls `two`
- **THEN** the editor holds `one`, and a warning gives the reason

#### Scenario: A text over the limit in the target
- **GIVEN** the editor holds a text of 1,048,577 bytes
- **WHEN** the user pulls `two`
- **THEN** the editor holds its text, `two` is still in the list, and a warning names the editor

#### Scenario: No current world
- **GIVEN** a server with no world, and the list shows `one`
- **WHEN** the user presses Enter
- **THEN** the editor is empty, and a warning says that a pull needs a current world

### Requirement: A delete asks first
WHEN the user runs `draft-delete` in the list, the selected row SHALL ask whether to delete the draft. Only `modal-run` SHALL then delete it. `draft-delete` again SHALL change nothing, `modal-close` SHALL only end the question, and any other input SHALL end the question and then do what it does with no question. By default, the modal context SHALL bind Ctrl+X to `draft-delete`. In another modal, the entry SHALL do nothing.

#### Scenario: A delete
- **GIVEN** the list shows the free drafts `one` and `two`, and `one` is selected
- **WHEN** the user presses Ctrl+X and then Enter
- **THEN** the list is open and shows only `two`, and the file holds only `two`

#### Scenario: A held key
- **GIVEN** the draft `one` is selected
- **WHEN** the user presses Ctrl+X five times
- **THEN** the row still asks, and the file holds `one`

#### Scenario: Esc keeps the draft
- **GIVEN** the row of `one` asks
- **WHEN** the user presses Esc, and then Enter
- **THEN** the client pulls `one` into the editor

#### Scenario: Another key keeps the draft
- **GIVEN** the row of `two` asks, and `one` is in the row above
- **WHEN** the user presses Up
- **THEN** the row of `one` is selected, no row asks, and the file holds both drafts

#### Scenario: A character and a paste keep the draft
- **GIVEN** the drafts `one` and `two`, and the row of `two` asks
- **WHEN** the user types `t`, or pastes `t`, and then presses Enter
- **THEN** the client pulls `two` into the editor, and the file holds both drafts

#### Scenario: A draft in use
- **GIVEN** another running client holds the selected draft
- **WHEN** the user presses Ctrl+X
- **THEN** no row asks, and a warning says that another client uses the draft

### Requirement: A delete empties the other editor
WHEN the user deletes a draft that another editor of this client holds, the client SHALL empty that editor. IF the text of that editor changed after the list was read, THEN the editor SHALL keep its text, and that text SHALL be a new draft. IF the delete does not work, THEN the client SHALL change no editor, SHALL show a warning with the reason, and SHALL load the list again. WHILE the delete runs, the list SHALL take only `modal-close` and the quit.

#### Scenario: A draft of another editor
- **GIVEN** the editor of `beta/bryn` holds `two`, and `alpha/aria` is the current world
- **WHEN** the user deletes `two` in the list, and goes to `beta/bryn`
- **THEN** the editor is empty, also after a quit and a restart

#### Scenario: A text that came back
- **GIVEN** the list shows the draft `two` of the editor of `beta/bryn`, and then a refused text changed that editor to `three`
- **WHEN** the user deletes `two`
- **THEN** the editor of `beta/bryn` holds `three`, and the file holds `three` and not `two`

#### Scenario: A text that came back and was saved
- **GIVEN** the list shows the draft `two` of the editor of `beta/bryn`, a refused text changed that editor to `three`, and the client saved it
- **WHEN** the user deletes `two`
- **THEN** the editor of `beta/bryn` holds `three`, and the file holds `three`

#### Scenario: A second Enter before the answer
- **GIVEN** the drafts `one` and `two`, and the row of `two` asks
- **WHEN** the user presses Enter two times before the file answers
- **THEN** the file holds only `one`, and the editor does not change

#### Scenario: A delete that fails
- **GIVEN** the editor of `beta/bryn` holds `two`, and the file takes no write
- **WHEN** the user deletes `two` in the list
- **THEN** that editor still holds `two`, and a warning gives the reason

### Requirement: The list follows the client
The list SHALL use the modal context for its keys and the mouse wheel, and SHALL sit next to the editor by the rules of the history search. WHEN the current world changes, the client SHALL close the list. IF the drafts do not load, THEN the client SHALL close the list and show a warning with the reason. Until the drafts load, the list SHALL show the one row `reading the drafts`.

#### Scenario: The current world leaves
- **GIVEN** the list is open, and `alpha/aria` is the current world
- **WHEN** `alpha/aria` leaves the list of the worlds
- **THEN** no modal shows

#### Scenario: A list that does not load
- **GIVEN** a file of the drafts that does not open
- **WHEN** the user runs `draft-list`
- **THEN** no modal shows, and a warning gives the reason

#### Scenario: Esc closes the list
- **GIVEN** the editor holds `one`, and the list is open
- **WHEN** the user presses Esc
- **THEN** no modal shows, and the editor holds `one`

#### Scenario: Before the drafts load
- **GIVEN** the user ran `draft-list`, and the file did not answer yet
- **WHEN** the user presses Enter
- **THEN** the list is open and shows `reading the drafts`, and the editor does not change

### Requirement: A draft of a conversation goes only to that conversation
The list SHALL show the target of a draft of a bound editor on its row, as the label shows it. IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor and give a warning that names the target.

#### Scenario: Pull a page into an ordinary editor
- **GIVEN** a free draft `secret` of the conversation with `Bob`, and the main editor, with no binding, has the input focus
- **WHEN** the user runs `draft-list`, selects `secret` and presses Enter
- **THEN** the main editor is empty, the list is still open, and a warning line holds `Bob`

#### Scenario: Pull a page into its conversation
- **GIVEN** a free draft `secret` of the conversation with `Bob`, and an editor bound to an output of pages with the tab `Bob` in front has the input focus
- **WHEN** the user runs `draft-list`, selects `secret` and presses Enter
- **THEN** that editor holds `secret`
