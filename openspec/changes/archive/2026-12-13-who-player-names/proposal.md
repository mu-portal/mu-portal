# Proposal

## Why

Completion (issue #409) knows only the names that the player typed and the senders of pages and whispers, so it does not know a person before the first page. The `WHO` list of the game holds each person who is connected. Issue #447 tracks this change.

## What Changes

- A new table `names.who` of a layer: the command (`command`), the pattern of the first line (`first`), of a name in a row (`row`, group 1 is the name), of the last line (`last`), and `auto`.
- After a connect, mu sends the command once, hidden. `/refresh-player-names` sends it again.
- mu reads the names of each `WHO` reply, hidden or typed. A typed `WHO` shows as before.
- The lines of a hidden reply go to the internal stream `__player_names`. They stay in the journal.
- A stream whose name starts with `__` is internal: only mu writes it, a rule or hook cannot name it, a wildcard of `showing` does not match it, and it is quiet with no notice and no `*` mark.
- Each event carries the names of a list apart from the names of pages, and completion ranks them after the others.
- A new call of the server API asks a world for its player list.
- The built-in types `tinymux`, `rhostmush`, `pennmush`, `aresmush` and `evennia` set `names.who`.
- `mu world match --names` also prints the name of a row of a list.

### What the user notices

| Item | Choice |
|---|---|
| Command of the client | `/refresh-player-names`, for the world in focus or a named world. No default key. |
| Default of `auto` | `true`. `names.who.auto = false` stops the hidden command on connect; the client command still works. |
| World with no stored login | No hidden command on connect. |
| Echo | The hidden command shows in the stream `sent`, as the anti-idle line does. |
| Rules and hooks | They do not run on the lines of a hidden reply. |
| Limits | A reply ends after 500 lines or 10 seconds; later lines show as normal. |
| Refusals | The client command gives an error for a world that is not connected, or with no `names.who`. A second request while a reply is pending sends nothing. |
| Partial table | A world that sets some of `command`, `first`, `row` and `last`, but not all, is a configuration error. |
| Show the list | `output as names showing __player_names`. |
| Not tested on a live game | The default patterns come from the source of each server. An AresMUSH game can change its columns. |

The convention of MUD clients is a user-written trigger for `WHO`. mu differs: it sends the command itself and hides the reply.

### Not in this change

- No removal of a name when its player leaves.
- No list of players as a pane of its own, and no default key.
- No mapping from an Evennia account to its character.
- `sent` and `notices` keep their names.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `player-names`: the list of the game is a third source of names, with the hidden command, the client command and the rank.
- `line-rules`: internal streams.

## Impact

`mu-config` (stream names, entry names), `mu-core` (world configuration, session, name finder, commands), `mu-proto` and `mu-server` (one new call, one new event field), `mu-tui` (command, name list, internal streams), `mu-cli` (`world show`, `world match --names`), the built-in types, and the configuration guide.
