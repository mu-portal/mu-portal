# Proposal

## Why

The GitHub issue #459 tracks this change, and the change closes it. A line rule of `global.toml` beats a rule of a character, because the rules run from `global.toml` to the character and the first match wins. Only one rule can act on a line, so a rule that adds a stream takes the line away from each other rule. With default rules in the built-in types (#410), a built-in rule would hide the rules of a game and of a character. #410 waits for it.

## What Changes

- **BREAKING** A rule is a table with its id as the name, `[rules.bob]`. The form `[[rules]]` and the field `id` go away.
- **BREAKING** The rules of a world run in this order: the character, the game, the user types, `global.toml`, the built-in types. In a chain of types, the type that the game names comes first. In one file, the rules run in the order of the file.
- **BREAKING** Each rule that matches applies. The line gets the streams of all of them. A line that gets no stream has the one stream `main`.
- A rule with `stop = true` ends the check, so no later rule sees the line. The default is `false`.
- A rule that replaces an inherited rule by its id runs with the file that holds the new version.
- A rule with `until` adds its streams to each line of its capture, and the other rules still run on those lines. So several captures can run at one time. With `stop = true`, the rule ends the check on each of those lines.
- `mu world show` lists the rules in the order of the check, each one with its source.
- **BREAKING** Rules and scripts have separate ids, so a rule and a script can have the same one. `disable` becomes a table with the lists `rules` and `scripts`.
- `disable` in `global.toml` can name the rules and the scripts of the built-in types. It turns them off in each world.

## Choices the owner will notice

The issue leaves these points to the design. The design gives the reason for each one.

- A line has at most 8 streams, the limit of one rule today. If the rules give more, the line keeps the first 8 in the order of the check. The server drops the others and records one script error for each rule that lost a name, until the world connects again.
- A bad stream name from a capture adds no stream, and everything else stays: the other names of the same rule and the streams of the other rules. Today one bad name sends the whole line to `main`. A line with no good name still goes to `main`. The script error stays.
- `stop` is an action. So a rule with `pattern` and `stop = true`, and no `stream`, keeps a line from the later rules and adds no stream.
- A rule with a bad name still matched, so its `stop = true` still ends the check.
- Each capture has its own count of `lines` and its own `until`. The end of one does not end another. A disconnect ends all of them.
- If an earlier rule with `stop = true` takes a line, a later capture does not see that line. It does not add its streams, it does not count the line, and the line cannot end it.
- While a capture of a rule runs, its `pattern` does not run. So a rule has at most one capture at a time, as today.
- The form of `disable` is `disable.rules = ["page"]` and `disable.scripts = ["mux-page"]`, or the table `[disable]` with both lists. The old form `disable = ["page"]` is an error that names the file and `disable`.
- An id in the wrong list is an error, as an id that names nothing is today.
- If `global.toml` and a built-in type hold a rule with one id, the rule of `global.toml` stays. No built-in type holds a rule yet.
- An id in `disable` of `global.toml` must name something that a built-in type holds. If not, it is an error for the whole directory. A world whose type does not hold it ignores it.
- `disable` in `global.toml` removes only entries of the built-in types. If `global.toml` itself or another layer has an entry with that id, the entry runs.
- If `global.toml` turns a built-in script off, and a game also names it in `disable`, the game has an error. The script is no longer there to disable. Two layers that disable one id already give this error today.
- If a file has two fields of a wrong type, the error names the first one in the file. Today it names the first one in alphabetical order.
- A file with an id twice in `rules` is an error of the TOML format. The error names the file and the line, and not the id.
- `mu world show` prints the fields of a rule in the order of its file. Today it prints them in alphabetical order.
- There is no help for the old form. A file with `[[rules]]` is an error that names the file and `rules`.
- Untested: a rule in a shipped built-in type, because none exists. The tests give the resolver a built-in type with a rule.

## Where this differs from the convention of the field

- TinyFugue and MUSHclient stop at the first trigger that matches, and a trigger must ask for more: "fall-thru" in TinyFugue and "Keep Evaluating" in MUSHclient. Here each match applies, and a rule must ask for the stop.
- TinyFugue and MUSHclient order the triggers by a number, the priority or the sequence. Here the layer and the place in the file give the order.
- TOML gives no meaning to the order of tables. mu reads it.

## What is not in this change

- The default rules of the built-in types (#410). The fields that a built-in type can set do not change.
- `before` and `after` between rules.
- Highlights, triggers and a gag in a rule (#59).
- The run order of the scripts (#461). A script that replaces a script still runs in its place. This change touches scripts only in their ids and in `disable`.
- A change of the limit of 8 streams in an event, in the API or in the journal.
- A change of the client. The notice of a stream with no output belongs to #410.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-rules`: the order of the check, the combined matches, `stop`, several captures at one time, a bad name that drops only itself, and the limit of streams for a line.
- `world-config`: the table `rules`, the rule that stays when two layers hold one id, the separate ids, the table `disable`, and the order of the rules in `mu world show`.
- `mux-commands` and `world-sessions`: the new form of `disable`. A fake world takes each rule of `global.toml`, because `disable` of that file acts on the built-in types.
- `telemetry`: a new kind of script error, for a line with too many streams.

## Impact

- `Cargo.toml`: the feature `preserve_order` of the `toml` crate. No new crate.
- `crates/mu-core/src/rules.rs`: the check of a line, the captures and the new error kind.
- `crates/mu-core/src/world/`: the table `rules` in the layer, the checks, and the order in the resolver.
- `crates/mu-cli/src/world.rs`: the rules in `mu world show`.
- Tests in `mu-core` and `mu-cli`, with the helper `rule` of `crates/mu-cli/tests/support/mod.rs`.
- The guides `configuration.md` and `layouts.md`, and the decision pages `world-type-profiles.md`, `lua-scripting.md` and `telemetry.md`.
- Each configuration file that holds `[[rules]]` or `disable = [...]` needs an edit by hand before the new binary reads it.
- No change to `crates/mu-tui`, to the API or to the journal file.
