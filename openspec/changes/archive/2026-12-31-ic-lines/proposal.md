# Proposal

## Why

A search for the IC lines has to give the lines of the scene, because a quote starts there. Today it gives each line of the game that has the one stream `main` and that no pattern of `quote.exclude` matches. So it also shows the login screen, the list of the players, the answer to each command, connect notices and OOC talk. In a journal of the owner with 19,282 such lines, about nine of ten were no part of a scene. Issue #985 tracks this change, in Phase 2, and the change closes it.

## What Changes

- The text around a login is no longer IC: the login screen, and the lines in the first 2 seconds after the login.
- The answer to a command is no longer IC: a line that comes less than 1 second after a line that the player sent. If the sent line was a scene command, such as a pose, `say` or `@emit`, the lines after it stay IC.
- A line rule gets the action `ic`. `ic = false` says that a line is not IC, and `ic = true` keeps a line that a later rule names.
- The built-in types get a rule for the connect notices. `aresmush` also gets one for `<OOC>`.
- An empty line is IC only between two IC lines.
- The new table `ic` of a layer holds the two times and the list of the scene commands.

This is a game with its own pose command and a line of `-`, `=` or `~` between two poses:

```toml
# games/alpha.toml
[ic]
commands = ["+spose"]

[rules.separator]
pattern = '^[-=~]{5,}$'
ic = false
```

## Choices that the owner notices

- The server applies the definition at each search. So it covers the lines that the journal holds already, and a changed rule or list also changes what a search gives for last week.
- The name `IC lines` stays. The kind `game lines` still shows each line, so no line is lost.
- `ic.answer_ms` is 1000 and `ic.login_ms` is 2000 by default. Each takes 0 to 10000. The value 0 turns its time off. If the world has a stored login, its login screen is never IC, also with `login_ms = 0`.
- `ic.commands` adds up over the layers. A layer cannot remove a command of another layer.
- If a world has no stored login, mu records the connect before the login screen. So only `login_ms` takes that screen out, and the login line that the player types counts as each other command.
- A login screen counts up to 500 events before the event that ends it. A longer screen can show its first lines as IC.
- A world whose layers give no scene command has no rule for the answers, because mu cannot tell its poses from its commands.
- An item of `ic.commands` with no letter and no digit, such as `:`, is a mark, and it matches the start of the sent line. Any other item is a word, and it matches the first word in any case, also with a switch such as `@emit/room`.
- Only the last line that the player sent before a line decides. A line that mu sends by itself, such as the anti-idle command, does not count.
- If several rules with `ic` match, the first one in the order of the check decides, and `stop` ends the check. `ic = true` acts only against a later rule. It does not bring back a line that a time, an exclude pattern or another stream takes out.
- `ic` and `until` in one rule are an error at the load.
- `<FS3>` and `<FS3Combat>` of `aresmush` stay IC. No type names a line that separates poses.
- `quote.exclude` stays as it is.

These errors stay, and the owner accepted them. A pose of another player is not IC if it comes less than 1 second after a command, or in the first 2 seconds after a login. A pose by a command that no layer lists is not IC, and one line in a file corrects that for older lines too.

Not tested against a live game. The notices and the commands come from the source of each server.

## Differences from the convention of the field

- Other tools that clean a log find each kind of line by a pattern. mu also uses the time of the sent line, because no pattern tells an answer from a pose.
- A MUD client usually takes out an answer with a pattern for each command. Here one time holds for all commands, and the list names the commands whose answers stay.
- Each other list of a layer replaces the list of the layer before it. `ic.commands` adds up, as the rules do.

## Compatibility

No stored data changes its form, so no migration is needed. An older build refuses the new fields, so a person who goes back to one first removes each table `ic` and each field `ic` of a rule. A rule with a field `ic` and no other action did nothing before, and mu did not check it. It is now a rule with an action, so a wrong field in it is an error at the load. A rule of the user with the name `mux-connect` or `mux-ooc` replaces the rule of the type.

## Not in this change

- The streams of older lines: #984.
- A notice, a bell or a notification for a match: #931.
- A flag of `mu world match` that shows what the rules with `ic` say.
- A guess of the speaker of a line.

## Documentation

- `guides/client.md`: what the IC lines are, at the search view and at the quote.
- `guides/configuration.md`: the action `ic`, the table `ic`, and the new rules and lists of the built-in types.
- `glossary.md`: a new entry for the IC line, and the entry of the line rule.
- `architecture/server-and-clients.mdx`, `decisions/journal-storage.md` and `decisions/world-type-profiles.md`: the definition, the cost of a search, and what a type can set.
- `games/*.md`: the rules and the scene commands of each type.

The change adds no client command and no verb, so the dictionary of the commands does not change. It gets one change note of the kind Changed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-search`: what an IC line is, and which patterns count against the time of a call.
- `line-rules`: the action `ic`, its checks and its order.
- `world-config`: the table `ic`, and the new rules and the scene commands of the built-in types.

## Impact

`mu-core` changes: the layers, the built-in types, the rules and the search of the journal. `mu-server` passes the values of a world to the search, and `mu-cli` prints them in `mu world show`. The API and the journal format do not change. No dependency is new.
