# Proposal

## Why

A reload applies only the Lua scripts to an open session. To apply a new line rule, a keepalive or a character set, the player must disconnect and connect again, which ends the scene of the character. This change is GitHub issue #415.

## What Changes

- A reload applies each changed setting to an open session at once: `keepalive`, `anti_idle`, `line_break`, `match_kib`, `reconnect`, `names`, the line rules, the handlers, `charset`, `columns` and `rows`.
- `host`, `port`, `tls` and `login` still apply at the next connect, because they belong to the connection.
- A changed `charset` switches the decoder and the encoder at once. mu also asks the game for the new set with a CHARSET request, if the telnet options permit it. A changed `columns` or `rows` sends the new window size.
- A change of the line rules ends each open capture and turns each slow rule on again.
- A changed `keepalive` or `anti_idle` counts its next time from the reload.
- A world that waits to reconnect stops its wait when the reload turns `reconnect` off.
- The journal of the world records `settings changed, applied`.
- **BREAKING**: `mu config reload` and `mu world add` print `<id>: changed, applied`, or name what waits, in place of `<id>: changed, applies at the next connect`.

Choices that the owner notices:

| Choice | Value |
|---|---|
| Fields that wait | `host`, `port`, `tls`, `login`, only while the world has an open connection or attempts one |
| Output with nothing that waits | `<id>: changed, applied` |
| Output with applied and waiting fields | `<id>: changed, applied, host and port apply at the next connect` |
| Output with only waiting fields | `<id>: changed, host applies at the next connect` |
| Game rejects the new character set | mu keeps the set of the file, and the journal records one message |
| Game never answers the request | mu keeps the set of the file, and sends no other request on that connection |
| Open capture at a rule change | It ends |
| Untested | No test drives a real TinyMUX, AresMUSH or Evennia through a change of the character set |

Difference from the convention of the field: after a rejection, RFC 2066 leaves the character set as it was. mu keeps the set that the configuration names, as it already does when a game never agrees at a connect.

Not in the change:

- A live change of the address, the TLS or the login.
- A queue of the text while a CHARSET request is open (RFC 2066 recommends it).
- The telnet option BINARY.
- A new flag, a new configuration key, or a way to apply a change from the terminal client.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-sessions`: a reload applies the settings of a changed world to its open session.
- `line-rules`: a change of the rules ends each capture.
- `telnet-protocol`: the framer takes a new character set and window size on an open connection.
- `config-store`: the lines of `mu config reload`.
- `world-editing`: the line of an add for a world that the engine still has.

## Impact

- `mu-core`: the session, the framer trait, the telnet framer and the resolved world.
- `mu-server`, `mu-proto`, `mu-cli`: the change of a world carries what applied and what waits.
- Documentation: the configuration guide, the page about the server and its clients, and the decision about configuration ownership.
- The change of issue #447 is below this one in a stack and also edits the session, the portal and the API schema.
