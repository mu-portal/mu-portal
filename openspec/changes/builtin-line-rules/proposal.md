# Proposal

## Why

A page or a channel line from the game is in the stream `main`, like every other line. To give pages or a channel a pane of its own, each user must write patterns for each game. #410 tracks this change.

## What Changes

- Each built-in world type ships two line rules, `mux-page` and `mux-channel`.
- `mux-page` gives a page line the streams `pages` and `main`. It takes a page that you receive and a page that you send, also a page with no text.
- `mux-channel` gives a channel line the streams `chan-<name>` and `main`.
- A stream name and the id of a block have at most 64 characters, in place of 32, and can hold `_`.
- A space in a name that a rule captures becomes `__`, for each rule, also a rule of yours.
- The client gives the notice of a stream with no output only if no output shows the line.
- The scenarios of `line-rules` that test rules of the user turn a default off with `disable.rules`: "A rule is a match part and actions", "The fields of a rule are checked at the load", "A pattern has the full syntax of fancy-regex", "A stream name comes from a template", "A bad name is reported once", "A capture can span several lines", "Each rule that matches applies", "A rule with stop ends the check", "A stop holds for the lines of a capture" and "`mu world match` shows the streams of each line". Those scenarios change no behavior of a rule.

What you notice:

- The layout `default` shows the same lines as before, with no new notice.
- `output as pages right of main, 30%` or an output that shows `chan-*` now gets lines with no rule of yours.
- `mu world show` lists the two rules with the source `built-in <type>`.
- To turn a rule off, set `disable.rules = ["mux-page"]` or `["mux-channel"]` in any layer. In `global.toml`, it is off for each world.
- `disable.rules = ["mux-page"]` in `global.toml` was an error, because `mux-page` was the id of a script alone. It now turns the rule off.
- A rule of yours with the id `mux-page` or `mux-channel` replaces the built-in one.
- A rule of yours that sends a channel line elsewhere no longer takes it out of `main`, because the built-in rule adds `main`. With `stop = true`, your rule ends the check and the line leaves `main`.
- `output as <id>` takes an id of up to 64 characters.
- A rule of yours with `stream = "chan-$1"` gets the same name as the built-in rule, so the line has it one time.
- A channel name can hold letters, digits, `-`, `_` and spaces. Each space becomes `__` in the stream, so `<RP Requests>` gives `chan-rp__requests`. So two channels that differ only in a space and a `__` share one stream. A name whose stream is then longer than 64 characters gets none, with a script error. A TinyMUX name of 50 characters needs more than 9 spaces for that. This replaces the decision of #410 that such a name gets no stream.
- A channel gets no `chan-` stream if its name holds another character or has more than 59 characters. TinyMUX permits 50 and PennMUSH 30. Such a line has no script error. A connect line that names several channels also gets none.
- A line that only looks like a channel line, such as `[Weather] Rain`, gets a `chan-` stream. A pose such as `Bob pages: three` can get `pages`. Both still show in `main`.
- On `evennia`, `mux-page` also takes the MUSH forms `From afar, …` and `Long distance to …`, because a live Evennia game uses them in place of the default.
- The names of players that the client completes do not change, so on such a game `page ` completes no name from those lines.
- A whisper, an idle or away message and a refused page stay in `main` only.
- A game that changes its page or channel format gets no stream from these rules.
- A line that one output shows gives no notice, also if another of its streams has no output, for example a name that you typed wrong in a layout.

Not tested by a test against a live server: each channel format, and each format of PennMUSH and RhostMUSH. Their samples come from the server source. The AresMUSH forms also agree with lines of a live game.

Differs from the convention of the field: MUD clients ship no triggers that are on by default. Here the rules are on, because they only add a stream and keep `main`.

Not in this change:

- A setting that keeps pages out of `main`. The layout does this with #460 (output tables).
- A rule for a whisper.
- A rule for a custom format of a game.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-config`: a built-in type can set line rules, and each one ships the rules for pages and channels.
- `client-layout`: the notice of a stream with no output needs a line that no output shows, and the id of a block has at most 64 characters and can hold `_`.
- `telemetry`: the example of a bad name changes, because a space is no longer bad.
- `line-rules`: a stream name has at most 64 characters and can hold `_`, and a captured space becomes `__`. Scenarios about rules of the user turn the built-in rules off, so their results stay the same.

## Impact

- `crates/mu-config/src/layout/step.rs`: the limit of an id.
- `crates/mu-core/src/world/`: the schema of the quirk fields and the TOML files of the built-in types.
- `crates/mu-tui/src/update.rs`: when the client gives the notice.
- Tests of `mu-core`, `mu-cli` and `mu-tui`, and the live game tests.
- The guides `configuration.md` and `layouts.md`, and the decision page `world-type-profiles.md`.
- No change of the API, the journal or a dependency.
