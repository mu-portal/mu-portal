# Design

## Context

See proposal.md for the reason, and explore.md and clarify.md for the choices of the owner.

These facts of the code shape the design:

- The table of an output is `OutputTable` in `crates/mu-config/src/layout/table.rs`, with the file form `TableFile` (`deny_unknown_fields`) and the change `TableChange`. The change output-worlds added `worlds` there in the same three places, with one value reader `worlds_value` in `crates/mu-config/src/world_id.rs`.
- At the arrival of a line, the core chooses its panes. `route` in `crates/mu-model/src/state.rs` calls `Layout::showing` and gives the key of each pane. A line in the store (`Record` in `crates/mu-model/src/state/lines.rs`) keeps no streams and no names. So the core must choose the tab of a line at arrival too.
- A pane of the store has the key `PaneKey { owner, id }` (`crates/mu-model/src/edge.rs`), and `key_of` in `crates/mu-model/src/key.rs` is the one place that builds it. A pane holds at most 100 000 lines, and the store never removes a pane.
- The block in front of a stack is core state: `LayoutSet.fronts` in `crates/mu-model/src/state/layout_set.rs`. `pane-next` steps only the first stack of the plan. `Needs::of` in `crates/mu-model/src/commands.rs` decides, with a `match` that has no wildcard arm, whether a command needs the shown layout and stops quietly or with a warning.
- The terminal client draws the title row with `title_cells` in `crates/mu-tui/src/geometry.rs`, and a click on a name runs `Command::PaneFront` (`click_title` in `crates/mu-tui/src/update.rs`).
- At the send of an event, the server finds names in `NameFinder` (`crates/mu-core/src/player_names.rs`), and it does not store them. The table `names` of a world is `NamesFields` in `crates/mu-core/src/world/layer.rs`, checked into `Names` in `crates/mu-core/src/world/names.rs`. The built-in types are TOML files in `crates/mu-core/src/world/types/`.
- `ListWorlds` already carries `name_commands` and the quote values of a world, and the core keeps them in its private `World` of `crates/mu-model/src/state/session.rs`.
- The dictionary of the commands is `crates/mu-tui/src/dictionary.rs`, checked by `entry_names_follow_the_dictionary` in `crates/mu-tui/tests/keymap.rs`.

## Goals / Non-Goals

**Goals:**

- Tabs that the core makes from the lines, with one rule for each client.
- A reply that goes only to the persons of the tab that the client showed.
- Both sides of a page in one tab on each built-in type, with a test for each format that the change claims.

**Non-Goals:**

- A count of new lines on a tab (#539).
- A reply on a channel.
- A native client.
- A version check between a client and a server.

## Decisions

### D1: The field group of a table

`crates/mu-config/src/layout/table.rs` gets `enum Group { Stream, Player }`. `OutputTable` gets `group: Option<Group>`, `TableFile` gets `group: Option<String>`, and `TableChange` gets `group: Option<Option<Group>>`: none keeps the field, `Some(None)` removes it, and `Some(Some(g))` sets it, as `worlds` does. The text of a table writes `group = "..."` after `worlds`. A table whose fields are all at the default is not kept, so a table with only `group` is kept.

`read` refuses any value other than `stream` and `player`, with the field `outputs.<id>.group` and the value. One function `group_value(text)` reads a typed value: `stream`, `player`, or `none` for a removal. An empty or other text is an error that names `group`. `/output-set` and `mu layout output-set --group` both call it.

### D2: The page form and the page patterns of a world

`NamesFields` gets `reply: Option<String>` and `pages: Option<Vec<String>>`, and a later layer replaces each, as for `commands`. `Names` gets a checked `ReplyForm` and `pages: Arc<[Regex]>`. The patterns go through the regex check of `names.patterns`, with the group 1 rule. `ReplyForm` holds the text and the place of its two parts. Its method `write(names, text)` puts the names, joined by `, `, in place of `{names}`, and the text in place of `{text}`. An empty `ReplyForm` means no page form.

`tinymux.toml` sets `reply = "page {names}={text}"` and `pages`. `pennmush.toml` and `rhostmush.toml` get the form through `extends`, and each sets its own `pages`. `evennia.toml` and `aresmush.toml` set both keys. `mu world show` prints both keys with their source.

The list form `, ` is the form that `NameList::parse` reads back. Whether each server takes it is not tested (see "Claims").

### D3: The server finds the other persons of a page

`Found` gets `pages: Vec<PlayerName>`. `NameFinder::line_with` runs the `pages` patterns after `patterns`, on the same text, through `guarded_captures`. So a slow or broken pattern turns off and warns, as a pattern of `patterns` does. The patterns have their own state of being off, so a broken page pattern does not turn off a sender pattern. Each group that took part gives a list. One function splits a list on `,` and on the word ` and `, trims it, removes a last part in `(...)` or `<...>`, and makes a `PlayerName`, which applies the rules of a name. `line_with` leaves out the character part of the world id, in any case, so `NameFinder::line` leaves it out too. `NameFinder::event` then also leaves out the login name, as it does for `names` today. `mu world match --pages` has no login, so it leaves out only the character part. Two names that differ only in case keep the first spelling. Only a game line gets page names.

`convert::event` puts them in `page_names`. `mu world match --pages` uses the same `NameFinder::line`, and `clap` makes `--pages` and `--names` conflict, which gives the exit status 2.

### D4: The API

`portal.proto` gets these fields, all new:

- `Event.page_names`, `repeated string`, field 12.
- `World.reply_form`, `string`, field 7. Empty means no page form.
- `enum OutputGroup { OUTPUT_GROUP_UNSPECIFIED = 0; OUTPUT_GROUP_STREAM = 1; OUTPUT_GROUP_PLAYER = 2; }`.
- `OutputTable.group`, `OutputGroup`, field 5. Unspecified means no group.
- `message GroupChange { OutputGroup group = 1; }` and `OutputChange.group`, `GroupChange`, field 6. An absent message keeps the field, unspecified removes it, and stream or player sets it, as `PatternList` does for `show`. A number that this build does not know reads as no group in `OutputTable`, and `EditLayout` refuses it in `GroupChange` with `InvalidArgument`, and writes nothing.

The change is not BREAKING. A side that does not know a field ignores it. An older client draws an output with a group as one log. A newer client on an older server gets no `page_names` and no `reply_form`: it makes no tab of a person, and `tab-send` is refused for the missing page form. An older build refuses a layout file with `group`. That is a downgrade, which the project does not support. `mu doctor` already reports a server of another build. `crates/mu-model/src/plan.rs` and the three places of `crates/mu-server/src/service.rs` that map `worlds` map `group` too.

### D5: The tabs in the core

A tab is a pane of the store. `PaneKey` gets `tab: Option<TabKey>`. In a pane of an output with `worlds`, `TabKey` holds the world of the line. It also holds either the stream or the sorted names of the key, in lower case. So the store, `Core::lines` and the bounds of a pane work for a tab with no new code. `key_of` stays the one place that builds a key, with a new `tab_key_of`.

`State` keeps one `Tabs` for each pane key with a group: the list of its tabs in their order of arrival, each with its key, its name, its `TabId` and its `PaneId`, and the tab in front. `TabId` is an opaque counter, made with the macro of `EditId`, `AlertId` and `LayoutId`, and it never names a second tab.

When a line arrives, `route` gives for each output also its table. The core then finds the keys of the tabs:

- `Group::Stream`: each stream of the line that the table shows. `OutputTable` gets `shown_streams(id, streams)` beside `shows`.
- `Group::Player`: the set of the `page_names` of the event. An empty set gives no key.

Before a line finds the keys of its tabs, the core calls `State::layout_id`, so `LayoutSet::stamp` gives a new id and drops the old tabs before the line arrives, and never after it. A notice of the client, from `add_line` or `replay_notices` of `crates/mu-model/src/state.rs`, finds no tab key: it goes only to the pane of the output, the tab `all`.

The core pushes the line to the pane of the output, which is the tab `all`, and to the pane of each key, one time each. A key with no tab makes a new tab, unless the pane holds 32 tabs. Then the line goes only to `all` and to the tabs that exist, with no notice. The name of a new tab is the stream, or the names in the order of the line joined by `+`. In a pane with `worlds`, the character part of the world id and `:` go first.

When `LayoutSet::stamp` gives a new layout id, the core drops each `Tabs` and its panes. The store gets `Panes::remove` for that, so the dropped lines free their memory. A load of the journal routes each line in the same way, so a new client gets the tabs.

The interface gets `TabInfo { id: TabId, name, world: Option<String>, front: bool, pane: PaneId }`, and `PaneInfo` gets `tabs: Vec<TabInfo>`, empty for a pane with no group. A new tab and a change of the front give a change that names the pane, as a new line does. The interface keeps owned values only, which `the_interface_of_mu_model_holds_owned_values` checks.

### D6: The shown tab in Seen

`Seen` gets `tabs: Vec<ShownTab>`, and `ShownTab` holds the `BlockId` of the pane and the `TabId` in front. `Snapshot::seen` fills it. `Needs` gets two answers: `Tab`, a quiet stop, and `TabOrWarning`. Both need the shown layout and focus first, as `Layout` and `LayoutOrWarning` do, and then the same tab in front of each pane that `Seen` names. A pane with a group that the command acts on and that `Seen` does not name is a mismatch too, so a `Seen` from before the first line of a pane acts on no tab. `Needs::of` gives `Tab` to `TabNext` and `TabFront`, and `TabOrWarning` to `TabSend`. The warning text is `the tab on the screen changed first, so this command sent nothing`, and `State::send` answers `Sent::Refused`, so the text stays in the editor.

### D7: The commands

`Command` gets `TabNext`, `TabFront(TabFront { block, tab })` and `TabSend(String)`. Each refusal of `tab-send` below is decided in `State::reply_check`, which `State::send` runs beside `has_its_layout`, before it records the typed text and before `perform`. A refusal gives its warning and answers `Sent::Refused`, so the text stays in the editor. `perform` of `TabSend` only writes and sends. `SHARED_ENTRIES` gets `tab-next` and `tab-send`. A click on a tab runs `TabFront`, as a click on a block runs `PaneFront`.

- `tab-next` takes the panes of the shown layout in the order of the plan, and the first one whose block in front has a group. It steps its front tab, and after the last tab it goes back to `all`. With no such pane, the warning contains `no tabs`.
- `tab-send` takes each pane whose block in front has `Group::Player`. With none, the warning names `group = "player"`. With two or more, it names their ids. With `all` in front, it names `all`. Otherwise the core takes the world of the tab, or the current world in a pane with no `worlds`, and its `ReplyForm` from the private `World`. An empty form gives a warning that names `names.reply` and the world. An empty text gives a warning that names `tab-send`. Otherwise `ReplyForm::write` gives the line, and the core sends it to that world through the path of a typed line (`send_text` of `crates/mu-model/src/texts.rs`). So the journal holds the typed text, the echo goes to `sent`, and the paced queue applies. The core checks no part of the text (record zvtgrwe9b3).

`pane-next` and `PaneFront` do not change.

### D8: The terminal client

`solve` in `crates/mu-config/src/layout/solve.rs` gives a title row to a text pane whose block in front has a table with `group`, also when it is the only block of its pane. It reads the table from the `Layout`. `title_cells` gives the cells of the blocks as today. If the block in front has tabs, it then gives a cell ` | ` that a click ignores, and one cell for each tab, with the name of the tab in front in square brackets. `draw_output` draws the pane of the tab in front, by `TabInfo.pane`. The scroll and the selection of each pane stay in the client and are kept by pane id, so each tab keeps its own place. A title row wider than the pane is cut at the right edge, as today. `tab-next` still reaches a tab whose name is cut.

`crates/mu-tui/src/dictionary.rs` gets the noun `tab` in the group `Blocks`. `crates/mu-tui/src/registry.rs` puts both entries in `Group::Blocks`. `crates/mu-tui/src/keymap.rs` gets `("leader t n", "tab-next")`.

### D9: The verbs

`mu layout output-set` gets `--group <value>`, read by `group_value`, which sends `OutputChange.group` (`crates/mu-cli/src/layout_verb.rs`). A bad value exits with status 1 and names `--group` and the value. `mu world match` gets `--pages` (`crates/mu-cli/src/world.rs`).

### D10: Stored data and migration

The change adds the optional field `group` to a layout table, and the optional keys `reply` and `pages` to the table `names`. A file of an older build has none of them and loads as it did. The page `contributing/stored-data.md` asks for a step of `STEPS` only for an old form that no longer loads. So the change adds no step, and `STEPS` keeps `command-names` and `output-worlds`. The four points of that page:

1. The migration: none, because no old value changes its meaning and no old file becomes bad.
2. The library: none is needed. A configuration step uses `toml_edit`.
3. The copy of the journal: the journal does not change. The server finds `page_names` at the send of an event, and no file holds a tab.
4. The test with old data: the existing tests of each layout and world file of `crates/mu-config/tests/layout.rs` and `crates/mu-cli/tests/world_config.rs` load files with no new key, and the new test `a_layout_of_an_older_build_keeps_one_log` in `crates/mu-cli/tests/client.rs` draws such a layout with no title row.

There is no downgrade support. An older build refuses a layout file with `group`, with the error of an unknown field.

### D11: Telemetry, seams and diagrams

The change adds no entry point, no exit point and no seam. `tab-send` sends through the path of a typed line, and that path already has its spans. The change adds no trait and builds no planned part of the target architecture, so no diagram changes.

### D12: Claims about the game servers

The built-in types claim formats of five servers (rule jj1rh367fw). The claimed clauses and their tests:

| Claim | Test |
|---|---|
| TinyMUX: the other persons of a received page, a page to several, a pose, the echo of a sent page and a long-distance pose | `pages_of_tinymux_name_both_sides` in `crates/mu-cli/tests/world_config.rs` |
| PennMUSH: the same, with an alias after a name and `and` in a list | `pages_of_pennmush_name_both_sides` |
| RhostMUSH: the same, with an alias in parentheses | `pages_of_rhostmush_name_both_sides` |
| Evennia: the `Account` form of a received page and of a pose, and the echo of a sent page to one and to several | `pages_of_evennia_name_both_sides` |
| AresMUSH: the `<PM>` form with a mark after a name | `pages_of_aresmush_name_both_sides` |
| Each type writes `page {names}={text}` | `the_page_form_of_each_type` |

Not claimed: that a server takes the reply that mu writes, the list form `, ` on each server, and a format that a game changed. Task 1.2 reads the documentation of each server before the patterns and the forms are written. If a server needs another list form, the design gets a new round.

### D13: Docs

- `guides/commands.md`: the entries `tab-next` and `tab-send`, the noun `tab` in the table of the dictionary, the key `leader t n`, and the value `group` of `output-set`.
- `glossary.md`: a new term "tab", and the term "stack" names its tabs with it.
- `decisions/command-names.md`: a command that acts on a tab of a group starts with `tab-`, beside rule 4.
- `guides/layouts.md`: the field `group`, the tabs, the title row and a reply.
- `guides/configuration.md`: `names.reply` and `names.pages`.
- `decisions/layout-model.md`: the field `group` of a table.

No page names an issue.

### What enforces each rule

| Rule | Enforced by |
|---|---|
| A tab comes from the data | The tests of the requirements of client-layout. No command makes a tab |
| The rules of the tabs and the reply are in mu-model | `crates/mu-cli/tests/workspace_boundary.rs` and the source rules of the interface. Review for a rule in mu-tui |
| Each entry name follows the dictionary | `entry_names_follow_the_dictionary` |
| A reply acts only on the shown tab | `Needs::of` with no wildcard arm, and the tests of `crates/mu-model/tests/seen.rs` |
| No sent line is checked as a password | Review alone |
| Docs pages name no issue | Review alone |

## Risks / Trade-offs

- [A game takes another list form for a page to several] → The form is one key, and a game layer can replace it. The proposal lists it as not tested.
- [A pattern of `names.pages` finds a wrong person] → `mu world match --pages` shows what a pattern finds, and a game layer replaces the list.
- [Each tab copies its lines in memory] → A tab holds only the lines of its key, at most 33 panes for each pane with a group, and a new layout frees them.
- [The title row is too narrow for many tabs] → The row is cut at the edge, and `tab-next` reaches each tab.
- [Two panes of persons make `tab-send` refuse] → The reason names both panes. An entry that names the pane is not in this change.

## Migration Plan

1. One pull request adds the fields, the patterns, the tabs, the commands, the tests and the docs.
2. A player adds `group` to a table, or runs `/output-set <id> group player`. Nothing else changes.

Rollback: an older build refuses a layout file with `group`, and the project supports no downgrade. Remove the field to go back.

## Open Questions

None.

## Requirement map

| Requirement | Decision |
|---|---|
| A pane with a group shows its tabs in the title row | D8 |
| An output can group its lines in tabs | D1, D5 |
| A group by stream gives a tab for each stream | D5 |
| A group by player gives a tab for each set of other persons | D3, D5 |
| A tab of an output with worlds belongs to one world | D5, D7 |
| A pane keeps at most 32 tabs | D5 |
| A tab lasts until the layout on the screen changes | D5 |
| A bad group makes its layout bad | D1 |
| A key or a click picks the block of a stack | D7, D8 |
| The output-set command sets the group | D1, D7 |
| The entry tab-next shows the next tab | D7 |
| A command says which tab the client showed | D6 |
| A snapshot gives the tabs of a pane | D5 |
| A step of a tab needs the shown tab | D6 |
| The entry tab-send writes a page for the tab | D2, D7 |
| The entry tab-send refuses with a reason | D7 |
| The entry tab-send needs the shown tab | D6 |
| The entries of a tab are in the group Blocks | D8 |
| The default sequences of the panes | D8 |
| An event of a page names its other persons | D3, D4 |
| Page names are not stored and change no other name | D3, D10 |
| The names of a page come from each group of the match | D3 |
| mu world match --pages shows the other persons of each line | D3, D9 |
| The keys reply and pages of the table names | D2 |
| A bad page form or page pattern is an error | D2 |
| A later layer replaces the page form and the page patterns | D2 |
| Each built-in type sets its page form | D2, D12 |
| The page patterns of the built-in types find both sides of a page | D2, D12 |
| The table of an output in the API carries its group | D4 |
| The flag group of mu layout output-set takes the value of the command | D1, D9 |
| ListWorlds gives the page form of a world | D4 |

## Reuse

- `Group` and `group_value` follow `worlds` and `worlds_value` in `crates/mu-config/src/layout/table.rs` and `crates/mu-config/src/world_id.rs`.
- `shown_streams` sits beside `shows` and `Layout::showing` of `crates/mu-config/src/layout/mod.rs`.
- `names.reply` and `names.pages` follow `commands` and `patterns` in `crates/mu-core/src/world/layer.rs` and `crates/mu-core/src/world/names.rs`, with the values in `crates/mu-core/src/world/types/tinymux.toml`, `crates/mu-core/src/world/types/pennmush.toml`, `crates/mu-core/src/world/types/rhostmush.toml`, `crates/mu-core/src/world/types/evennia.toml` and `crates/mu-core/src/world/types/aresmush.toml`.
- The page names use `guarded_captures`, `PlayerName` and the own-name filter of `crates/mu-core/src/player_names.rs`, and `convert::event` of `crates/mu-server/src/convert.rs`.
- The API fields follow `worlds`, `PatternList` and `name_commands` of `crates/mu-proto/proto/mu/v1/portal.proto`, mapped in `crates/mu-server/src/service.rs` and `crates/mu-model/src/plan.rs`.
- A tab is a pane of the store of `crates/mu-model/src/state/lines.rs`, with its key from `crates/mu-model/src/key.rs`.
- `TabId` and `ShownTab` follow `EditId`, `AlertId`, `LayoutId` and `Seen` in `crates/mu-model/src/edge.rs`. The front tab follows `fronts` of `crates/mu-model/src/state/layout_set.rs`.
- The commands follow `PaneNext`, `PaneFront` and `Needs::of` in `crates/mu-model/src/commands.rs` and `crates/mu-model/src/layouts.rs`. `tab-send` reads the page form from the private `World` of `crates/mu-model/src/state/session.rs` and sends through `send_text` of `crates/mu-model/src/texts.rs`.
- The title row and the click follow `title_cells` of `crates/mu-tui/src/geometry.rs`, `title_row` and `draw_output` of `crates/mu-tui/src/view.rs`, and `click_title` of `crates/mu-tui/src/update.rs`.
- The noun, the entries and the key go into `crates/mu-tui/src/dictionary.rs`, `crates/mu-tui/src/registry.rs` and `crates/mu-tui/src/keymap.rs`.
- The verbs follow `crates/mu-cli/src/layout_verb.rs` and `crates/mu-cli/src/world.rs`.
- The tests follow `crates/mu-cli/tests/client.rs`, `crates/mu-cli/tests/worlds.rs`, `crates/mu-cli/tests/world_config.rs`, `crates/mu-cli/tests/layout.rs`, `crates/mu-config/tests/layout.rs`, `crates/mu-tui/tests/update.rs`, `crates/mu-tui/tests/keymap.rs` and `crates/mu-model/tests/seen.rs`, with the `Rig` of `crates/mu-model/tests/support/mod.rs`. A test whose server writes configuration sets its own `MU_CONFIG`, as `server_with_config` in `crates/mu-cli/tests/client_library.rs` does.

## Invariants

- I1: A tab never holds a line of another key. The tab `all` holds each line that the output shows one time, and each tab of a key of the line holds it one time. Enforced: `crates/mu-model/src/state.rs` and `crates/mu-model/src/key.rs`. Test: the property test `each_line_is_in_all_and_in_its_tabs` in `crates/mu-model/tests/changes.rs`, which counts each line, and `a_line_of_two_shown_streams` in `crates/mu-model/tests/seen.rs`.
- I2: A pane holds at most 32 tabs beside `all`. Enforced: `crates/mu-model/src/state.rs`. Test: `the_33rd_channel_shows_only_in_all` and `a_full_pane_keeps_a_line_in_its_existing_tab` in `crates/mu-model/tests/seen.rs`.
- I3: `tab-send` sends only to the persons and the world of the tab that the client showed. Enforced: `Needs::of` in `crates/mu-model/src/commands.rs`. Test: `a_reply_acts_only_on_the_shown_tab` in `crates/mu-model/tests/seen.rs`.
- I4: A `TabId` never names a second tab. Enforced: `crates/mu-model/src/edge.rs`. Test: `a_new_layout_gives_new_tab_ids` in `crates/mu-model/tests/seen.rs`.
- I5: The page form holds `{names}` and `{text}` one time each, and `write` gives the names in a form that `NameList::parse` reads back. Enforced: `crates/mu-core/src/world/names.rs`. Test: the property test `a_written_reply_reads_back` in `crates/mu-core/src/world/names.rs`, which also checks that the text of the line is the text given, unchanged.
- I6: Page names are never in the journal. Enforced: `crates/mu-core/src/player_names.rs`. Test: `page_names_after_a_restart` and `a_new_page_pattern_reads_old_events` in `crates/mu-cli/tests/worlds.rs`. The second one changes `names.pages` between the write and the read, so it fails if the journal stored page names.
- I7: `/output-set` and `mu layout output-set` read a value of `group` with one function. Enforced: `group_value` in `crates/mu-config/src/layout/table.rs`. Test: `set_and_remove_a_group` in `crates/mu-tui/tests/update.rs` and `a_group_from_the_command_line` in `crates/mu-cli/tests/layout.rs`.

## Not covered

- A reply on a live game, and the list form on each server (D12).
- The same order of tabs on two clients. Each client routes the lines by its own layout, and a configuration can change between two loads of the journal.
- A tab whose name is wider than the pane. The row is cut, and the tab stays reachable by `tab-next`.
- A world that leaves the list while its tab is in front. `tab-send` then gives the warning of an unknown world, from the path of a typed line.
- The other receivers of a page to several on Evennia. Its receiver sees only the sender, so that page goes to the tab of the sender.
- A whisper in a tab. A whisper keeps its place in the log (clarify Q3).
- A page in a format that a game changed. A game layer replaces `names.pages`.
- An older client on a newer server, and a newer client on an older server, beyond D4.
