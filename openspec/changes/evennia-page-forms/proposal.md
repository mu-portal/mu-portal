# Proposal

## Why

Daily use of a live Evennia game found three gaps in paging. #492 tracks this change, and the change closes it. A run of the built binary on 2026-12-13 shows each gap:

- `mu world input` passes `p ;'s here` unchanged, so the game shows the `;`.
- `mu world match --names` reads no name from `From afar, (To Ann and Bob), Cara pages: hi`.
- `mu world match` gives `To (Ann, Bob) you paged: 'hi'` the stream `main` only.

The live test game, Evennia as the image pins it, takes `page :text` with no name as a pose to the last account that the player paged.

## What Changes

- The script `mux-page` of `evennia` sends `p ;text` and `page ;text`, with no `=`, as `page :text`.
- The name patterns of `evennia` also take `From afar, (…), `, with a comma after `afar`. The rule `mux-page` takes it already.
- The rule `mux-page` of `evennia` also takes the sent page `To (…) you paged: '…'`.

What you notice:

- `p ;'s here` reaches the last people paged as a pose. The game puts a space after your name: `Ledger 's eyes`.
- Each line `p ;…` or `page ;…` with no `=` is rewritten, also `p ;` alone, which sends an empty pose.
- A line with a `=` in it, such as `p ;'s a=b`, is read as before: the words before `=` are names. Evennia reads it the same way, so a pose to the last people paged cannot hold a `=`.
- `p :text` with no name still passes as typed. A game with no command `p` refuses it, as before.
- A page to the last people paged that starts with other text, such as `p hi`, passes as typed.
- After the next start of the server, `page ` completes the sender of a `From afar, (…), ` page, also for lines that are already in the journal.
- A page that you send in the `To (…)` form gets the stream `pages`. It gives no name, because it has no sender.

Not tested by a test against a live server: the two MUSH forms. Evennia does not send them. The code of the live game does, and #492 holds lines like them.

Differs from the convention of the field: `;` in a page on a MUSH joins the name and the text with no space. Evennia has no such form.

Not in this change:

- A page to the last people paged with `:` or with no mark.
- A sent form with one receiver and no parentheses, which nobody showed.
- The other built-in types.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mux-commands`: a new requirement, so the type `evennia` rewrites a page with `;` and no name.
- `world-config`: the type `evennia` takes two more page forms.
- `live-games`: the Evennia check also sends a page with `;` and no name.

## Impact

- `crates/mu-core/src/world/types/evennia/mux-page.lua` and `crates/mu-core/src/world/types/evennia.toml`.
- Tests of `mu-cli`, the live game test and the guide `configuration.md`.
- No change of the API, the journal or a dependency.
