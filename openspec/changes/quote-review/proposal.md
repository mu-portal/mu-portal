# Proposal

## Why

Issues #756 and #757 track this change. The owner found both gaps in daily use of the quote. A player who sees a wrong line in the review step must go back to the whole log to remove its mark. And the other players of a scene cannot tell the lines of a quote from new text, because nothing says where the replay starts and ends.

## What Changes

- In the review step of a quote, `search-mark` (Ctrl+T) drops the selected row from the quote. For a quoted line, its mark goes too.
- The table `[quote]` of a world gets the fields `header` and `footer`: one text that goes before the lines of a quote, and one text that goes after them.
- The review step shows the header and the footer as rows, and its counts include them.
- `ListWorlds` gives both texts to each client.

Not in this change:

- An edit of the header or the footer in the review step.
- A value in a header or a footer, such as the count of the lines or a time.
- An undo of a removal. Esc goes back to the search view, where Ctrl+T marks the line again.
- A header or a footer for the send of a file or a typed block (#142).
- A header or a footer in a built-in type.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `search-view`: the review step drops a row with `search-mark`, closes with the last quoted line, and shows the header and the footer.
- `line-quote`: a quote can have a header and a footer, each a text of its own, and the plan of a quote gives them.
- `world-config`: the table `quote` takes `header` and `footer`, with their limits and their default.
- `world-sessions`: `ListWorlds` gives the header and the footer, and a reload applies a change of them.

## Impact

- `crates/mu-proto`: the message `QuoteValues` gets two fields. An older client ignores them, and an older server sends none.
- `crates/mu-core`: the table `quote`, its checks, its merge and its defaults. `crates/mu-server` gives the values to a client.
- `crates/mu-model`: the texts and the plan of a quote.
- `crates/mu-tui`: the review step, and the text of the entry `search-mark` in the help.
- `crates/mu-cli`: `mu world show` prints the two fields.
- Documentation: `guides/client.md`, `guides/configuration.md`, `guides/commands.md` and `glossary.md`. No command and no verb is new, so the dictionary of the commands in code and the decision page Command names stay as they are.
- Dependencies: none.
- The change `device-pairing` (#653) also edits `portal.proto` and `guides/client.md`, in other parts. The owner accepts a possible merge conflict.

## Choices the owner will notice

- **Ctrl+T in the review step drops the selected row.** Before, it did nothing there. No question comes first, and no key brings the row back.
- After a removal, the next newer quoted line is selected, or else the next older one. A removal never selects the header or the footer, so Ctrl+T again and again drops only quoted lines.
- After the last quoted line goes, the review step closes, also if the header and the footer are still there. The search view shows with no mark.
- Each of the header and the footer is a send of its own, with the prefix before it. This is so with groups too. So a quote with both takes two more sends and two more waits.
- The escape table does not apply to the header and the footer. On TinyMUX, a `%` or a `[` in them reaches the game as code. The player can use this for a color.
- On a world with no prefix, such as an Evennia game with no setting, the game reads the header and the footer as commands, as it reads each quoted line.
- A header and a footer each have at most 256 characters and no control character. An empty text means none, and it is the default. A later layer turns an inherited one off with an empty text.
- The counts of the top row include the header and the footer. The limit of 1000 lines does not.
- The review step opens with the oldest quoted line selected, and not the header.
- The header and the footer show in the gray of `modal-filter`, so they do not look like a line of the game.
- Ctrl+T on the header or the footer drops it for this quote. After Esc, the next review step shows it again.
- If the configuration changes while the review step is open, the quote sends the header and the footer that the step shows.
- An older `mu` refuses a file with `header` or `footer`, because it does not know the field.
- Untested on a live game: a header with a color code.

## Where this differs from the convention of the field

- MUSHclient has a text for the start and the end of a paste too. It sends each one as it is, and the text can have several lines. Here the prefix of the quote stands before the header and the footer, so the game shows them as it shows the quoted lines, and each one is one line.
