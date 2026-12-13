# Design

## Context

See proposal.md. The rule model of #459 is in place: each rule that matches adds its streams, the rules of the built-in types come last, and a rule can have the id of a script.

`Quirks` in `crates/mu-core/src/world/layer.rs` is the schema of a built-in type, and it has no `rules`. `accumulate_rules` in `crates/mu-core/src/world/resolve.rs` already handles rules of a built-in layer. A rule of a type that the game names replaces the rule with the same id of a type that it extends.

The line formats come from the source of each server, read on 2026-12-13 from the default branch: TinyMUX `speech.cpp` and `comsys.cpp`, PennMUSH `speech.c` and `extchat.c`, RhostMUSH `speech.c` and `Mushcode/comsys`, Evennia `comms.py`, and the page and channels plugins of AresMUSH. No line of the other servers was taken from a running server. The AresMUSH page and channel forms also agree with lines that the owner showed from a live game on 2026-12-13: the received and the sent page, a recipient with an idle time such as `Bob<5h>`, a name with an alias, a channel line, and a connect line that names several channels.

A live Evennia game of the owner does not use the default page of Evennia. It writes `From afar, Bob pages: hi`, `From afar, Bob waves`, `Long distance to Bob: Aria waves` and `You paged Bob with: 'hi'`. These are forms of the MUSH servers, so the rule of `evennia` takes them beside the default.

## Goals / Non-Goals

**Goals:**

- The rules are data in the TOML files of the types. The engine of the rules changes only in the names that it accepts.

**Non-Goals:**

- A match of each form that a game can configure.

## Decisions

### D1: The ids are `mux-page` and `mux-channel`

The shipped scripts use the prefix `mux-`, such as `mux-page`. The ids of rules and scripts are separate, so `mux-page` is free. The prefix also keeps a default apart from a rule of the user: the guide uses `page` and `chan` for rules of the user, and a rule with the same id replaces the default.

Alternative: `pages` and `channels`. Rejected: a user is likely to pick such an id and remove a default by accident.

Each type has the same two ids, so one `disable.rules` entry in `global.toml` turns a default off for each family.

`mux-page` is now the id of a rule and of a script. So the scenario "An id of the other kind in global.toml" uses `mux-whisper`, which is the id of a script alone.

### D2: A built-in type sets rules

`Quirks` gets the field `rules: toml::Table` with `#[serde(default)]`, as `LayerFile` has it. The type of the field already refuses a value that is not a table. The checks of a layer then apply to a built-in type as to a file.

A type gets the rules of the types that it extends, and replaces one by its id:

| Type | `mux-page` | `mux-channel` |
|---|---|---|
| `tinymux` | own | own, `[Name] ` |
| `rhostmush` | own | from `tinymux` |
| `pennmush` | own | own, `<Name> ` |
| `aresmush` | own | own, `<Name> ` but not `<PM> ` |
| `evennia` | own | own, `[Name] ` |

### D3: The patterns

Each pattern starts with `^` and is one regex with one branch for each form. NAME below is `[^,:="()\[\]“”]+?`.

| Type | A page that you receive | A page that you send |
|---|---|---|
| `tinymux` | `(?:To [^:]+, )?NAME pages: ` and `From afar, ` | `You paged [^:]+? with [‘']`, `Long distance to [^:]+: ` and `You page [^:"]+\.$` |
| `pennmush` | `NAME(?: \([^)]*\))? pages(?: [^:]+)?: ` and `From afar(?: \(to [^)]*\))?, ` | `You paged [^:]+? with '` and `Long distance to [^:]+: ` |
| `rhostmush` | after an optional `\(To: .*?\) `: `NAME(?:\([^)]*\))? pages: `, `From afar, ` and `You sense that [^,:="]+? is looking for you in ` | `You paged [^:]+? with '`, `Long distance to [^:]+: ` and `You notified [^:]+? of your location\.$` |
| `evennia` | `Account NAME pages: ` and `From afar(?: \([^)]*\))?, ` | `You paged [^:]+? with: '` and `Long distance to [^:]+: ` |
| `aresmush` | `<PM> \(to ` | the same line |

`From afar, ` with no more text takes a pose and `From afar, Bob pages you.`. TinyMUX can turn its curly quotes into ASCII quotes for a client that cannot read them, so its pattern takes both.

A channel line is `^\[([A-Za-z0-9_-](?:[A-Za-z0-9_ -]{0,57}[A-Za-z0-9_-])?)\] `, or with `<` and `>`. The class and the count admit only a name that makes a valid stream name with `chan-` after D8, which has at most 64 characters. A name with another character, or a longer one, is no match: the line gets no stream and no script error. D8 states the one case with an error. The AresMUSH rule starts with `^<(?!PM>)`.

Alternative: capture each name and let the engine drop a bad one. Rejected: the engine records a script error for it, and #410 asks for none. Alternative: `stop = true` on the AresMUSH page rule to keep a page from the channel rule. Rejected: a user who turns `mux-page` off then gets the stream `chan-pm`.

A name from a `From afar` pose is not captured, so the patterns do not need the rules of `names.patterns`. The two lists stay apart: a name pattern finds one sender, and leaves out sent pages and pages with no text.

### D4: The notice needs a line that no output shows

`route` in `crates/mu-tui/src/model.rs` already gives the panes and the missing streams. The caller in `crates/mu-tui/src/update.rs` gives the notices only if the list of panes is empty. A quiet stream still gets none. A stream of a line that another output shows does not enter the memory of the pairs, so a later line with that stream alone gets its notice.

Alternative: no notice only if `main` shows the line. Rejected: #410 asks for any output, and a rule `["chat", "friends"]` has the same case with no `main`.

### D5: The tests of the rules of the user turn the defaults off

A line such as `[Public] hi` now also matches the default of `tinymux`, the type of the test worlds. The scenarios of `line-rules` that test rules of the user turn `mux-channel` or `mux-page` off with `disable.rules` in `global.toml`. Their results stay as they are.

Alternative: change each expected result. Rejected: a test of one behavior then also depends on the patterns of TinyMUX. Alternative: a test type with no parent. Rejected: it changes the base of each scenario.

### D6: The documentation

The guide `configuration.md` gets a part about the two rules: the forms of each type, the limit of a channel name, and how to turn a rule off. It says today that the built-in types set only quirks. The guide `layouts.md` states the new condition of the notice and shows an output for `pages`. Its spawn example drops its rules `chan` and `page`, which copy the defaults, and its sentence about the notice of `chan-ooc` changes, because that line now shows in `main`. The decision page `world-type-profiles.md` says that a built-in type holds line rules, and why they are on by default. Review alone covers these pages. The examples `rules.chan` and `rules.page` of `configuration.md` also copy the defaults, so they become rules that no default covers. Its name rule names `_`, and its bad name `chan-role play` becomes `chan-role.play`.

### D7: A name has at most 64 characters

The owner asked for 64 on 2026-12-13. `ID_MAX` in `crates/mu-config/src/layout/step.rs` is the one limit of an id of a block, and a stream name is such an id, so both change together. A channel name then has at most 59 characters in `chan-<name>`, which covers the 50 of TinyMUX and the 30 of PennMUSH. The text of the error says the limit, so it takes the constant. The limit of 256 characters for a line of a plan stays.

Alternative: a limit of its own for stream names. Rejected: a stream could then have no `output` with the same id. Alternative: 69, so that a channel name has 64. Rejected: the owner asked for 64.

### D8: A captured space becomes `__`, and `_` is an id character

The owner asked on 2026-12-13 for `_` and for spaces inside the delimiters. `is_id_byte` in `crates/mu-config/src/layout/step.rs` takes `_`, so a stream name, an id of a block and a pattern after `showing` all accept it.

A stream name holds no space, because a layout sentence is split at spaces. So the expansion of a template in `crates/mu-core/src/rules.rs` turns each space of the result into `__`, before the check of the name. It applies to each rule. A fixed name of a rule with a space stays an error, and so does a name from a hook. The examples of a bad name use `Role.Play`.

The owner chose `__` over `-`, so a space reads apart from a `-` of a name. A name then grows by one character for each space. The built-in patterns admit 59 characters, so a long name with many spaces can pass the pattern and fail the check of the name, with a script error. A pattern cannot count this in a simple form, and no server name of 50 characters or less with 9 spaces or less meets it.

Alternative: a stream name with a space. Rejected: the layout sentences then need quotes, which is a new grammar. Alternative: the built-in rules alone map the space. Rejected: a regex cannot replace a character, and a rule of the user would then refuse a channel that a default takes.

## Risks / Trade-offs

- [A game changes its page or channel format] → The line stays in `main`, as today. The user writes a rule.
- [A line that only looks like a page or a channel line gets a stream] → It still shows in `main`.
- [A rule of the user with the same streams as before now also leaves the line in `main`] → proposal.md states it, and `stop = true` or `disable.rules` gives the old result.
- [A format read from source differs from a live server] → The live game tests of TinyMUX and Evennia check the page lines. The AresMUSH game of the test has one character, and it refuses a page to the sender alone, so its forms were checked against lines of a live game.

## Requirement map

| Requirement | Decision |
|---|---|
| Built-in types set only quirks and line rules | D2 |
| A stream name is an id | D7, D8 |
| Each block has a stable id | D7, D8 |
| The line rules of the built-in types | D1, D2 |
| A default rule finds each page | D3 |
| A default rule finds each channel line | D3 |
| A stream with no output gets one notice | D4 |
| A rule is a match part and actions | D5 |
| The fields of a rule are checked at the load | D5 |
| A pattern has the full syntax of fancy-regex | D5 |
| A stream name comes from a template | D5, D8 |
| A capture can span several lines | D5 |
| A bad name is reported once | D5 |
| Each rule that matches applies | D5 |
| A rule with stop ends the check | D5 |
| A stop holds for the lines of a capture | D5 |
| Rules and scripts accumulate | D2 |
| Disable names rules and scripts apart | D2 |
| The global layer disables what a built-in type holds | D1 |
| A script error names its kind | D8 |
| A slow rule is off until the world connects again | D8 |
| `mu world match` shows the streams of each line | D5, D8 |

## Reuse

- The limit and the characters of an id: `crates/mu-config/src/layout/step.rs`.
- The expansion of a template: `crates/mu-core/src/rules.rs`.
- The TOML files of the types: `crates/mu-core/src/world/types/tinymux.toml`, `crates/mu-core/src/world/types/pennmush.toml`, `crates/mu-core/src/world/types/rhostmush.toml`, `crates/mu-core/src/world/types/aresmush.toml`, `crates/mu-core/src/world/types/evennia.toml`.
- The field of the rules: `rules` of `LayerFile` in `crates/mu-core/src/world/layer.rs`.
- The order and the replacement of the rules: `crates/mu-core/src/world/resolve.rs`, with no change.
- The panes and the missing streams of a line: `route` in `crates/mu-tui/src/model.rs`.
- The tests of a world with a built-in type: `crates/mu-cli/tests/world_config.rs` and the helpers of `crates/mu-cli/tests/support/mod.rs`.
- The property test of any line: `crates/mu-config/tests/filter.rs`.
- The pages of the live games: `crates/mu-server/tests/live_games.rs`.

This change adds no trait and no new implementation of one, so it adds no contract test.

## Invariants

- I1: A channel line of a built-in rule gives a valid stream name or no stream. Enforced: `crates/mu-core/src/world/types/tinymux.toml`, `crates/mu-core/src/world/types/pennmush.toml`, `crates/mu-core/src/world/types/aresmush.toml`, `crates/mu-core/src/world/types/evennia.toml`. Test: `the_edges_of_a_channel_name` and the property test `the_built_in_rules_hold_for_any_line`. It draws any text, and also a channel line: `[` or `<`, up to 61 characters from letters, digits, `-`, `_` and space, `] ` or `> `, and any text. Each `chan-` stream is a valid name of at most 64 characters. `mux-channel` gives a script error exactly when the name has at most 59 characters and its length plus its spaces is more than 59.
- I2: A built-in rule never takes a line out of `main`. Enforced: the same files. Test: `the_built_in_rules_keep_main`, which reads each built-in type and asserts that each `stream` holds `main` and that no rule has `stop`, and `the_built_in_rules_hold_for_any_line`, which gives each type the lines of I1 and finds `main` in its streams. It finds no error of a rule but the one of I1.
- I3: The client gives the notice of a stream only for a line that no pane takes. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_line_that_one_output_shows_gives_no_notice`.

## Not covered

- Two channels whose names differ only in a space and a `__` share one stream.
- The compressed connect line of RhostMUSH, `[Chat and Public]`, now reads as one channel name and gets `chan-chat__and__public`. It stays in `main` too.
- A channel header or a page format that the admin of a game changed, such as `@cheader` of TinyMUX, `@chatformat` of PennMUSH or the markers of AresMUSH. mu cannot know them.
- A PennMUSH or AresMUSH line that names several channels. #410 asks for a stream of one valid name.
- The empty line that AresMUSH sends before a page. It stays in `main`.
- A second line of a page that the game wraps. The rule sees one line.
- A page between ports of RhostMUSH is taken by the same forms, and no test names it.
- A line that already has 8 streams from rules of the user loses the streams of a default, with the script error of that limit, which the tests of the rule model cover.
- Channel lines of a live server, and each line of a live PennMUSH or RhostMUSH.
