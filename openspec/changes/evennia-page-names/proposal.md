# Proposal

## Why

A live Evennia game writes a page that you receive in the form of the MUSH servers, `From afar, Bob pages: hi`. The type `evennia` finds no sender in that line, so `page ` completes no name from it. #484 tracks this change, and the change closes it.

A run of the built binary on 2026-12-13 shows the gap. `mu world match --names` on an `evennia` game gave a name for `Account Bob pages: hi` only. It gave none for `From afar, Bob pages: hi` and `From afar, Bob waves`.

## What Changes

- The `names.patterns` of the type `evennia` also find the sender of a page in the form `From afar, …` and `From afar (to …), …`: a page with text, a pose and a page with no text.

What you notice:

- After the next start of the server, `page ` completes the sender of such a page, also for lines that are already in the journal.
- If the line has `pages: ` after the name, a name with a space is whole, as in `From afar, Jo Ann pages: hi`. In a pose, such as `From afar, Jo Ann waves`, the name is the first word, `Jo`, as on the other types.
- A pose whose text holds `pages: ` can give a wrong name of several words.
- A page that you send, `Long distance to …` or `You paged … with: …`, gives no name, because it has no sender. The line that you typed still gives the names of its receivers.
- A layer that sets `names.patterns` replaces the list, so it gets none of the new patterns.

Not tested by a test against a live server: each form of this change. The Evennia of the live game test writes its default form only. The forms agree with lines that the owner showed from a live game.

Differs from the convention of the field: none.

Not in this change:

- Names from the `WHO` list of the game (#447). #447 knows only the people who are connected, and it reads no page.
- A whisper in a MUSH form. Nobody showed one from the game.
- The names of the other types.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-config`: the type `evennia` also finds the sender of a page in the `From afar` form.

## Impact

- `crates/mu-core/src/world/types/evennia.toml` and `crates/mu-cli/tests/world_config.rs`. The change `builtin-line-rules` edits both files, so the branch of this change is stacked on the branch of that one, and merges after it.
- No change of the API, the journal or a dependency.
