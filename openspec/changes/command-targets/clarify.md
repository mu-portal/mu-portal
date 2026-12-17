# Clarify

The ask is the `goal` of `.openspec.yaml`. It holds the title of the request and the part "The work" of issue #620.

## Questions

### Q1: Which form does a target have in the interface of the core?

**Answer:** One value with each command and each text that says what the client showed: the focus, the order of the worlds, the id of the alert and the id of the layout. The owner first asked whether a ULID on each message does the same. It does not, because `connect`, `focus-3` and the layout commands act on a state and not on a message. The owner then asked for an id of the layout in place of the whole layout, and agreed to this form.

### Q2: What happens to a layout command if the focus or the layout changed before it?

**Answer:** The core refuses it with a warning, and nothing changes. This holds for each command that changes, saves or chooses the layout of the screen. `pane-next` does nothing in that case, with no warning. After the plan review, the owner agreed to two details. `/layout use` still runs, because it names its layout and sets the one of the device. A typed command that stops stays in the editor.

### Q3: What happens to `connect`, `disconnect`, `refresh-player-names` or `focus-3` if the world that the user saw left the list?

**Answer:** A warning comes, with the text that a typed line to such a world gets. No other world gets the command.

### Q4: What happens to `alert-dismiss` if the alert that the user saw is gone or a newer one came?

**Answer:** The newer alert stays, and no notice comes. If the old alert still waits behind the newer one, the core removes it there.

### Q5: Does the server also check a version, so that two devices do not overwrite the layout of each other?

**Answer:** Yes, and now, but as a change of its own directly after this one: #626. A lease is not the way, because it misses a hand edit and still needs the version.
