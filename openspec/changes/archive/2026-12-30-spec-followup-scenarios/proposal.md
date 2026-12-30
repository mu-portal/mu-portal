# Proposal

## Why

The specs do not match the code at four places. Follow-up issues added tests or found these places, and the spec text stayed as it was. Issue #1130 tracks this change.

## What Changes

- `world-editing`: add the scenario of an add that cannot read the configuration directory again (#303).
- `entry-view`: give the scenario "Case does not matter" a title that says what it shows (#706). **BREAKING** for the spec only: the requirement "The filter ranks the entries that match" is removed and added under a new name.
- `developer-workflow`: add the scenario of the CI run of the tests with a slow connect (#457).
- `world-sessions`: the scenario of the system line after a reload turns the script watcher off, and states the line that the game gets and that the journal holds exactly one echo event (#398). The requirement above it says that a new type chain or login name also gives a world with a script a new Lua state.

This change closes #303 and #398. It is part of #706 and #457, which are closed already.

### Choices that you will notice

- No key, default, limit or refusal of `mu` changes.
- `entry-view`: OpenSpec refuses a new scenario title inside a modified requirement. So the requirement "The filter ranks the entries that match" is removed, and it comes back as "The filter shows the matches in one ranked list" with the same statement. The retitled scenario also states the empty filter, the entry `editor-undo` and the four presses of Backspace. It moves to the end of the spec file.
- No test proves that the slow connect adds 100 ms, or that it delays only the connect step. Review covers both.

### Difference from the convention of the field

None.

## Not in this change

- A change to the behavior of `mu`.
- The requirements of `developer-workflow` about the macOS check.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-editing`: one more scenario of an exit with status 1.
- `entry-view`: a new title of one scenario, under a new requirement name.
- `developer-workflow`: one more scenario of what CI runs.
- `world-sessions`: one scenario states that the watcher is off, and the requirement names the three changes that give a new Lua state.

## Impact

Spec text. One test in `crates/mu-tui/tests/update.rs` takes the name of the new scenario title. No code of `mu` changes.
