# Design

## Context

See proposal.md for the motivation. #459 holds the decisions of the owner, and this design does not repeat their reasons.

`accumulate` in `crates/mu-core/src/world/resolve.rs` walks the chain of a world in the merge order: `global.toml`, the types from the general one to the one that the game names, the game, the plugins and the character. It puts the rules and the scripts in one list. A rule with the id of an older rule takes its place in the list.

`RuleState::route_with` in `crates/mu-core/src/rules.rs` runs the rules on a line. If a capture runs, no rule does. If not, the first rule that matches returns its streams. One bad name sends the line to `main`.

A layer reads `rules` as a list of `toml::Table`. The `toml` crate keeps a table in a `BTreeMap`, so named tables come out in alphabetical order.

These facts come from their current documentation, read on 2026-12-12:

- The type `Table` of the `toml` crate keeps its keys in alphabetical order. Its feature `preserve_order` keeps the order of the source file (docs.rs, `toml::Table`).
- The TOML specification gives no meaning to the order of tables, and it refuses a table that is defined two times.
- TinyFugue applies each "fall-thru" macro that matches, and stops at the first other one. MUSHclient stops at the first trigger that matches, unless "Keep Evaluating" is on.

A trial program with the locked version of `toml` showed the effects of `preserve_order` that D1 lists.

## Goals / Non-Goals

**Goals:**

- One order that the matcher, `mu world show` and the guide share.
- A matcher whose result for a line depends only on the rules, the open captures and the line.

**Non-Goals:**

- A speed goal. Each rule can now run on each line, where today the first match ends the work. `stop` and the limit of 250 ms bound the cost.
- A change of the merge order of the fields. A built-in type still beats `global.toml` for a field such as `charset`. Only the order of the rules differs, and the guide says so.

## Decisions

### D1: The feature `preserve_order` of `toml` keeps the file order

The workspace dependency `toml` gets the feature `preserve_order`. `Cargo.lock` already holds `indexmap`, which the feature needs.

The feature applies to each `toml::Table` of the workspace. The trial showed these effects:

- `mu world show` prints the fields of a rule in the order of the file.
- If a file has two fields of a wrong type, the error names the first one in the file.
- Two tables with the same keys in another order are still equal. So a new order of the fields of one rule changes no world. A new order of the rules does, because `Rules` compares a list.
- The text of a new game or character file does not change, because `crates/mu-core/src/world/new_files.rs` adds its keys in alphabetical order.

Alternative: read each key with its place in the file, and sort by the place. Rejected: it needs a type of our own for a thing that the crate does with one feature. Alternative: a direct dependency on `indexmap` for this one field. Rejected for the same reason.

### D2: A rule is the table `rules.<id>`

`LayerFile` and `LayerFields` hold `rules` as one `toml::Table`. `check_rules` in `crates/mu-core/src/world/check.rs` makes sure that each value is a table. This error names `rules.<id>` and quotes no value, because the value can be a secret in the wrong place. `Rule::compile` gets the id from the key. `id` leaves the list `FIELDS`, so an `id` in a rule with an action is an unknown field. `Entry` no longer holds the id in its table.

The old form `[[rules]]` gives the type error of the parser, with the file and `rules`. There is no special text for it, because no release read the old form. An id twice in one file is an error of the parser, so `check_ids` no longer looks at the rules. It keeps the check for a repeated script id in one layer. The scripts of a built-in type come from a list in the code and not from files, and this is the only check on that list.

TOML reads `[rules.chan.public]` with no quotes as a table `public` inside the rule `chan`. The old form had no such trap, because the id was a text. That outer rule has no action, so mu would ignore it with no error. `Rule::compile` refuses a table with an action inside a rule with no action, at any depth. Alternative: only a sentence in the guide. Rejected: the player loses a rule with no message, and `mu world show` prints the rule as if it were correct.

### D3: The resolver sorts the rules by the order of the check

`accumulate` splits into one function for the rules and one for the scripts, because the two kinds no longer meet (D9). The enum `Item` goes away. Both walk the merge order, because `disable` acts on what a layer inherits. The function for the rules gives each rule a key of two parts: whether its layer is a built-in type, and the place of its layer in the chain. The built-in types come last. In each of the two groups, a later place in the chain comes first. `global.toml` is first in the chain, so it comes after the character, the plugin, the game and the user types. After the walk, a stable sort by this key gives the order of the check. Rules of one layer keep the order of the file.

If two layers hold one id, the rule with the lower key stays. If the new rule stays, the old one leaves the list and the new one goes to the end, so it has the place of its own file. This matters for one pair only. `global.toml` comes before a built-in type in the merge order and in the order of the check, so its rule must stay when the built-in type has the same id.

The scripts keep their order and their replacement. #461 can use the same key later.

Alternative: move `global.toml` after the built-in types in the merge order. Rejected: it changes which layer wins for each field, and that is not in #459.

### D4: Each rule that matches adds its streams

`route_with` walks the compiled rules in order, and keeps one list of names for the line. For each rule that is on, it runs `until` if the rule has an open capture, and `pattern` if not. A match or an open capture adds the names of the rule that are not in the list yet. A line with an empty list gets `main`.

`main` has no special meaning in this list. A rule with `stream = "main"` beside a rule with `stream = "chat"` gives both, so a user can keep a copy in `main`.

Each match still goes through `MatchGuard`. A match that counts as no match adds nothing, and the next rule runs.

### D5: `stop` is an action

`stop` is a boolean. The walk ends after a rule with `stop = true` that matched, or that has a capture on the line. The word is in the list `ACTIONS`, so a rule with `stop` and no `stream` is complete and must have `pattern`. Without this, a user has no way to keep a line from the later rules and leave it in `main`.

A match whose names are all bad still ends the walk, because the pattern matched. So a typing error in a template cannot send a private line on to the rules of another layer.

Alternative: `stop` needs `stream`. Rejected: a user then writes `stream = "main"` to say nothing more.

### D6: Each rule has its own capture

`RuleState` holds a map from the id of a rule to its open capture, in place of one optional capture. A rule has at most one, because its `pattern` does not run while the capture is open. The capture keeps its names and its count. Its `until` and its `lines` come from the rule, because the rules of a session never change. The walk of D4 gives the rest:

- The end of a capture is its own `until`, its own `lines`, or its own rule that goes off.
- `reset` at a connect and at a disconnect clears the map.
- A `stop` of an earlier rule ends the walk before a later capture. The line is not in that capture, and not in its count.
- A `stop` of the rule of the capture holds for each line of the capture.

A rule with `until` and `stop`, and no `stream`, opens a capture with no names. A match whose names are all bad opens none.

Alternative: run each `until` on each line, also after a `stop`. Rejected: #459 says that no later rule sees the line.

### D7: A line has at most 8 streams

The limit of a line stays 8. The journal, the API and the client all read 1 to 8 names, and `Streams::from_wire` gives `main` for a longer list. The line keeps the first 8 names of the walk and drops each later one. So the rules of the character win over a rule of `global.toml`.

A rule that lost a name gives one error of the new kind `TooManyStreams`, with the name `too-many-streams` in the telemetry. `MatchGuard::report` records it one time for each rule until the world connects again. The walk goes on after the limit, because a later rule can have a capture or a `stop`. The limit does not change a capture: it stays open and keeps its names for the next line.

Alternative: no limit for a line. Rejected: one line with many names makes each event larger, and the API and the journal need a new limit. Alternative: the whole line goes to `main`. Rejected: one rule too many then breaks each output of the user.

### D8: A bad name drops only itself

`Rule::streams` gives the good names and the first bad one, in place of an error for the whole rule. The good names stay in the list, and the streams of the other rules do too. The error is the same script error as today, one time for each rule. Its text says that the name is refused, and no longer that the line goes to `main`.

Alternative: a bad name drops each name of its rule. Rejected: `stream = ["chan-$1", "chat"]` is the natural way to write a stream for each channel and one for all, and a channel with a space in its name must still reach `chat`.

### D9: Rules and scripts have separate ids, and `disable` is a table

The owner chose separate ids. A rule now has a table of its own and a script has a file, so the kind is clear at each place that defines one. Only `disable` named an id with no kind. It becomes a table with two lists:

```toml
[disable]
rules = ["hl-ooc"]
scripts = ["mux-page"]
```

A new type `DisableFields` in `crates/mu-core/src/world/layer.rs` holds both lists and refuses an unknown field, as `NamesFields` does. The field `disable` of `LayerFile` has the guard `deserialize_with = "table"`, as the other tables do. Without it, a derived struct also reads an array, so `disable = []` loads with no error. An error names `disable.rules` or `disable.scripts`. The script errors need no change, because each text already starts with `rule <id>` or `script <id>`.

Alternative: one list with a prefix, such as `disable = ["rules.page"]`. Rejected: it is a small language inside a string, and an id can itself hold a dot. Alternative: `disable = true` in the table of a rule. Rejected: a script has no table, so it needs a second way.

### D10: `disable` in `global.toml` reaches the built-in types

`global.toml` comes before the types in the merge order, so a plain walk finds nothing to remove. So `resolve_layers` in `crates/mu-core/src/world/resolve.rs` handles this layer apart. It checks one time that each id of the global lists names an entry of its kind in some built-in type. Then both functions of D3 leave out an entry of a built-in type whose id is in the global list. They do not look at that list again. An entry of `global.toml` itself with that id stays, as an entry of each later layer does.

The check uses all built-in types and not the chain of one world. So a typing error is an error, and a world of another type still loads. A fake world takes only `global.toml` and gets nothing from a built-in type, so a good id has no effect on it.

The other layers keep their rule: an id must name an entry that the layer inherits.

Alternative: an empty table `[rules.<id>]` in `global.toml`. The owner refused it, because an empty table hides its purpose.

### D11: `mu world show` prints `[rules.<id>]`

`render_entry` in `crates/mu-cli/src/world.rs` writes a rule as the table `rules.<id>`, with the comment of its source above it, in the order of the resolver. `toml::to_string` quotes an id when TOML needs it. The trial showed that it writes no table `[rules]` of its own, so several rules in a row are valid TOML. The scripts keep `[[scripts]]` with `id`, because no file holds that table and the output must show one.

### D12: The documentation

The guide `configuration.md` describes the table, the order of the check, `stop`, the captures, the limit of a line, the separate ids and the table `disable`. Its slow-rule table changes where it names the next rule. The guide `layouts.md` uses the new form in its example. The decision page `world-type-profiles.md` states the order of the rules beside the merge order, and the new `disable`. The decision page `lua-scripting.md` no longer says that the rules follow TinyFugue. The decision page `telemetry.md` names the new kind.

Review alone covers these pages. Each other rule of this change has a test, which tasks.md names.

## Risks / Trade-offs

- [Each rule can now run on each line, so many slow patterns add up] → Each match has the limit of 250 ms, and a rule over it goes off. `stop = true` on a first rule ends the work early.
- [A new rule in a built-in type adds its streams to each world of the type] → `stop` in an earlier rule hides it, and `disable.rules` in any file turns it off. #410 decides the rules.
- [A program that writes a layer file can change the order of its tables] → `mu` writes rules to no file. `mu world show` gives the order that counts.
- [The feature applies to each crate that uses `toml`] → Task 1.1 turns it on alone and runs the whole test suite before any other change.
- [The owner's own files hold `[[rules]]` or the old `disable`] → The new binary refuses them and names the file. The pull request text states the edit. A running server is not changed until the owner restarts it.

## Requirement map

| Requirement | Decision |
|---|---|
| A rule is a match part and actions | D2, D5 |
| An id with a dot needs quotes | D2 |
| Each rule that matches applies | D4 |
| The rules run from the character to the built-in type | D1, D3 |
| A rule with stop ends the check | D5, D8 |
| A stream name comes from a template | D8 |
| A capture can span several lines | D6 |
| Several captures can run at one time | D6 |
| A stop holds for the lines of a capture | D5, D6 |
| A capture ends at its line limit | D6 |
| A capture ends at a disconnect | D6 |
| A slow rule is off until the world connects again | D4 |
| A line has at most 8 streams | D7 |
| Rules and scripts accumulate | D2, D3 |
| Rules and scripts have separate ids | D2, D9 |
| Disable names rules and scripts apart | D9 |
| The global layer disables what a built-in type holds | D10 |
| A built-in type holds scripts | D9 |
| A layer turns a command script off or replaces it | D9 |
| A pass changes only the scripts | D9 |
| A fake world takes the rules of global.toml | D10 |
| The tables and arrays of a layer | D2, D9 |
| Show lists the rules of a world in the order of the check | D1, D3, D11 |
| A script error names its kind | D7 |

## Reuse

- The file order: the feature `preserve_order` of the crate `toml`, in `Cargo.toml`.
- The limit of streams and the removal of a double name: `crates/mu-config/src/stream.rs`.
- The guard, the single report and the rules that are off: `MatchGuard` in `crates/mu-core/src/rules.rs`.
- The table `disable`: the type `NamesFields` in `crates/mu-core/src/world/layer.rs`.
- The sort key of a rule: the pattern of `rank` for the scripts in `crates/mu-core/src/world/resolve.rs`.
- The tests of a world with rules: the helper `rule` in `crates/mu-cli/tests/support/mod.rs`, and `world_with_rules` in `crates/mu-core/tests/support/mod.rs`.

This change adds no trait and no new implementation of one, so it adds no contract test.

## Invariants

- I1: Each line has 1 to 8 streams, with no name twice. Enforced: `crates/mu-core/src/rules.rs`. Test: `each_line_holds_the_model`.
- I2: No rule after a rule that stopped a line adds a stream, runs a match or counts the line. Enforced: `crates/mu-core/src/rules.rs`. Test: `each_line_holds_the_model`.
- I3: A capture never holds more than its `lines` lines. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_capture_never_holds_more_than_its_lines`.
- I4: For any chain of layers, the rules come in the order of the check, with each id once. Enforced: `crates/mu-core/src/world/resolve.rs`. Test: `accumulation_matches_a_model`.
- I5: The output of `mu world show` parses back to the same rules in the same order. Enforced: `crates/mu-cli/src/world.rs`. Test: `show_output_parses_back`.
- I6: An id in `disable` never removes an entry of the other kind. Enforced: `crates/mu-core/src/world/resolve.rs`. Test: `accumulation_matches_a_model`.

## Not covered

- An error text that explains the old form `[[rules]]` or `disable = [...]`. No release read those forms.
- A warning for a rule that no line can reach, for example after a rule with `pattern = ''` and `stop = true`. mu cannot decide this for a pattern in general.
- A capture that a later `stop` hides for ever. It ends at its own `until` or `lines`, and neither sees a hidden line. A disconnect ends it.
- A rule in a shipped built-in type, because none exists. The tests of the resolver use a built-in type of their own.
- The order of a table `rules` that a file writes in parts, with other tables between the parts. TOML permits it, and the rules keep the order in which their own headers come.
