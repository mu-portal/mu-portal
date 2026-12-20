# Design

## Context

The registry of the terminal client (`crates/mu-tui/src/registry.rs`) holds every entry with its group. The shared entries come from `crates/mu-model/src/commands.rs`. The configuration crate keeps its own list of entry names and key contexts (`crates/mu-config/src/entries.rs`), and a test holds that list in step with the registry (`the_entry_table_matches_the_registry` in `crates/mu-tui/tests/keymap.rs`). An unknown entry name in a binding makes its client layer bad, and the server skips a bad layer. The `mu` verbs are clap subcommands: `mu layout` in `crates/mu-cli/src/layout_verb.rs` and `mu world` in `crates/mu-cli/src/world.rs`.

The change doctor (#256) adds `mu migrate` and an ordered list `STEPS` of configuration migration steps in `crates/mu-server/src/migrate.rs`. A step has a name, the files it reads, a `find` that detects the old form by content, and an `apply` that edits a `toml_edit` document. The builder follows the fields of the merged doctor code. A bad client layer whose `find` matches gets a notice that ends with `old form, step <name>: run mu migrate --apply`. Before a run writes, it loads the new text with the client-layer check, so the new names must be valid in the same build as the step.

The main specs still write some layout commands in an older form with a space, such as `/pane hide` and `/layout here`. The code also joined the two words of such a command into an entry name. The change removes that join, so only the forms with `-` run. The deltas write the new names, so this drift ends with the change. The deltas also reword each requirement that says "the focus" for the world in play, and the notice texts `no world has the focus` and `the focus moved` become `there is no current world` and `the current world changed`.

## Goals / Non-Goals

**Goals:**

- One table of old and new names that the migration step reads, and no other code.
- A dictionary of nouns and verbs in code that a test checks each entry name against.
- The rename, the step and the new help groups in one build.

**Non-Goals:**

- Aliases of old names, for entries or for verbs.
- A hint for a typed old name.
- A general form for migrations of other stored data (#692).

## Decisions

### D1: One rename table, read only by the migration step

`crates/mu-config/src/entries.rs` gets a table `RENAMED_ENTRIES` of pairs, old name to new name, with `none` as the new value of `ignore` and `search-worlds`, and `layout-forget` as the new value of `layout-here`. A key binding passes no argument, so a binding of `layout-here` always ran the form with no name. The table holds only names that change, and no pair of a name with itself. The migration step reads it. The registry, the keymap, the command check and the palette never read it, so an old name is unknown everywhere at run time. The table lives in `mu-config`, because both `mu-server` and `mu-tui` depend on it already, and it holds the list of entry names.

Each old name maps to exactly one new name, and no new name is an old name with another act. So the step never needs the context of a binding to choose. A unit test holds this property and checks that each new name is a name of `ENTRY_NAMES` or `none`.

Alternative: hidden aliases in the registry. The owner refused them in the exploration, because 0.1.0 is one week old.

### D2: A dictionary of nouns and verbs in code

`crates/mu-tui/src/dictionary.rs` holds, for each `Group`, its nouns, and one list of verbs. A noun is one or more words, such as `world` or `search-quote`. A test in `crates/mu-tui/tests/keymap.rs` checks each entry of `ENTRIES`: its name starts with a noun of its group, the next word is a verb of the list, and no noun belongs to two groups. The check is a function of the crate, so the test of the scenario "A noun that belongs to another group" can run it on a small registry. The test also gives it names that it must refuse: `arrange` and `search` (a noun with no verb), `world-1` (no verb), and `worlds-next` in `Worlds` (a noun that is a prefix with no `-`). It must accept `search-quote-open` in `Search`, because a noun can be more than one word.

The dictionary sits in `mu-tui`, because the groups are a type of that crate. The shared entries of `mu-model` get their group in the registry, so they pass the same check. The verb list holds the verbs of the table: send, newline, join, delete, undo, redo, next, prev, accept, menu, search, page, up, down, top, bottom, open, kind, older, newer, mark, range, preview, switch, connect, disconnect, refresh, place, hide, size, set, use, save, list, show, insert, edit, forget, start, cancel, pick, above, below, left, right, stack, grow, shrink, add, close, run, erase, toggle, quit and dismiss. A number counts as a detail.

Alternative: the docs page as the dictionary. A test may not read a docs page, so review alone would hold it. The owner chose the dictionary in code.

### D3: One migration step of doctor, of kind ClientLayer

The step `command-names` goes at the end of `STEPS`. Its `find` is true when a value of `[keys]`, `[keys.modal]`, `[keys.completion]` or `[keys.arrange]` is an old name of `RENAMED_ENTRIES`. Its `apply` replaces each such value and leaves every key, comment and other value. Its `sample` is a client layer with old names in each of the four tables and a leader sequence. The notice of an old form comes from doctor, because a layer with an old name is bad and the `find` of the step matches it.

The step checks the value only, so a key such as `"leader f n"` stays. The new default sequences differ, but a binding of the player keeps its keys, as the proposal says.

### D4: The help groups

`enum Group` becomes `Editor`, `Completion`, `History`, `Scroll`, `Search`, `Worlds`, `Blocks`, `Layouts`, `Arrange`, `Modal` and `Client`, in that order, and `Group::ALL` follows. The modal moves of every list stay in `Modal`. The entries that only the search view has move to `Search`, with `search-open` and `search-quote-open`. `arrange-start` moves from `Layouts` to `Arrange`, so the noun `arrange` belongs to one group. Its default key `leader l a` stays, so the hint after `leader l` shows `more`.

### D5: layout-here splits in two

`Command::LayoutHere(Option<String>)` becomes `Command::LayoutUseWorld(String)` with a required argument and `Command::LayoutForget`. The names match `mu layout use --world` and `mu layout forget`. Both need the shown layout, as `LayoutHere` does today in `Needs::of`.

### D6: The mu verbs

The clap subcommands of `mu layout` and `mu world` take the new names. No `alias` or `visible_alias` keeps an old name, so clap reports an old verb as a usage error with status 2. The value `focus` of `--worlds` becomes `current`, and `focus` is refused. The verb list of `cli-entrypoint` names only top-level verbs, so it does not change.

### D7: The default leader sequences

The keymap binds `leader w n`, `leader w p`, `leader e n` and `leader e s`, and drops `leader f n`, `leader f p`, `leader f e` and `leader w s`. The guide of the default keys follows, and the existing test that the guide lists each default key holds it.

### D8: Mechanical renames in specs, code and docs

Every spec, test and docs page that names an entry or a verb takes the new name from the table of the proposal. "The world in focus" becomes "the current world". A requirement title that names an old command is renamed. The scenario titles keep their text, because a test may name them. Prose that still says "the focus" for the world in play is reworded in the deltas, and a main requirement that holds an old name or that prose is in the deltas as MODIFIED. The LikeC4 descriptions get the same wording. The new docs pages are a decision page, a reference page and a glossary of the terms of the commands. The new rules of `openspec/config.yaml` make later changes keep them current.

## Risks / Trade-offs

- [A player updates and does not run `mu migrate --apply`] → The whole client layer is skipped, not only its keys. The notice names the step and the command. The owner accepted this.
- [The rename lands before doctor] → No step exists, and old layers break with no path. #256 blocks this change, and the rename and the step land in one pull request.
- [A script calls an old `mu` verb] → It gets a usage error. The change note says so, and the owner accepted it.
- [The docs drift from the registry] → The dictionary and the names are in code and tested. The pages are held by review and by the new rules of `openspec/config.yaml`.

## Migration Plan

1. Doctor (#256) merges.
2. One pull request renames the entries, the verbs and the groups, adds `RENAMED_ENTRIES`, the dictionary and the step, and changes specs, tests and docs.
3. A player runs `mu migrate --apply` once. `<file>.before-command-names` keeps the old bytes, and `mu migrate --restore --apply` puts them back.

Rollback: an older build cannot read the new names, and the project supports no downgrade.

## Open Questions

None.

## Requirement map

| Requirement | Decision |
|---|---|
| Each entry name follows the dictionary | D2 |
| An old entry name is an unknown command | D1 |
| One registry names each entry | D1, D8 |
| Each front end runs an entry the same way | D1, D8 |
| A line that starts with a slash is a command | D1, D8 |
| Two slashes send one slash | D1, D8 |
| A bad command keeps its text | D1, D8 |
| Connect and disconnect a world by command | D1, D8 |
| Switch to a world by name | D1, D8 |
| Quit by the command client-quit | D1, D8 |
| Each entry has one group | D4 |
| A layer with an old entry name is in an old form | D3 |
| The step command-names rewrites old entry names | D1, D3 |
| The keys table binds a key to an entry | D1, D8 |
| The echo field sets the echo line | D1, D8 |
| A bad binding makes its layer bad | D1, D8 |
| The table keys.modal binds the keys of a modal | D1, D8 |
| A bad binding of a modal key makes its layer bad | D1, D8 |
| The keys table holds the panes context | D1, D8 |
| The table keys.arrange binds the keys of arrange mode | D1, D8 |
| A bad binding of an arrange key makes its layer bad | D1, D8 |
| A wheel name binds a step of the mouse wheel | D1, D8 |
| The guide lists the default keys of each context | D1, D8 |
| A key of the keys table can be a key sequence | D1, D8 |
| A bad key sequence makes its layer bad | D1, D8 |
| A key is not both a binding and the start of a sequence | D1, D8 |
| The table keys.completion binds the keys of the completion menu | D1, D8 |
| A bad binding of a completion key makes its layer bad | D1, D8 |
| The blocks of the screen | D1, D8 |
| An output shows the lines of its id | D1, D8 |
| At most one output is the main output | D1, D8 |
| A line stays in the output where it arrived | D1, D8 |
| A layout can hold several editors | D1, D8 |
| One editor has the input focus | D1, D8 |
| A layout is a plan of numbered lines | D1, D8 |
| A line can name several anchors | D1, D8 |
| Each block has a stable id | D1, D8 |
| Blocks can share a pane as a stack | D1, D8 |
| The size of a block | D1, D8 |
| The editor grows with its text | D1, D8 |
| Editors side by side take the same rows | D1, D8 |
| A bad sentence makes its layout bad | D1, D8 |
| The built-in layouts | D1, D8 |
| The client draws the layout of the current world | D1, D8 |
| A bad list of patterns is refused | D1, D8 |
| A line shows in each output that matches it | D1, D8 |
| A stream with no output gets one notice | D1, D8 |
| A layout always keeps an output of the notices | D1, D8 |
| The pane of a world | D1, D8 |
| The stream main of a layout with no main | D1, D8 |
| An output can show the streams of all worlds | D1, D8 |
| A line in an output of all worlds names its owner | D1, D8 |
| A world sends a line by its own layout | D1, D8 |
| Ids and stream names are lower case | D1, D8 |
| Below the minimum only quit acts | D1, D8 |
| A small screen shows the hint of a quit | D1, D8 |
| A quiet stream gets no notice | D1, D8 |
| A place changes no table | D1, D8 |
| A layout has a list of quiet streams | D1, D8 |
| An output shows the streams of its table | D1, D8 |
| A table omits the lines of a stream | D1, D8 |
| The tables of a layout are checked | D1, D8 |
| A snapshot gives the present state | D1, D8 |
| A snapshot names the pane of a world | D1, D8 |
| A text runs a command or goes to the current world | D1, D8 |
| A client adds its own commands | D1, D8 |
| The alert and the layout have an id | D1, D8 |
| A command says what the client showed | D1, D8 |
| A change of the current world counts in the shown list | D1, D8 |
| A change of the layout needs the shown layout | D1, D8 |
| Each change has the next revision number | D1, D8 |
| A text and a walk name their world | D1, D8 |
| An edit of the layout has one owner | D1, D8 |
| A dismiss removes the shown alert | D1, D8 |
| A step of a stack needs the shown layout | D1, D8 |
| The next layout starts at the key press | D1, D8 |
| The level follows the cause | D1, D8 |
| Each kind of line has a leader and a style | D1, D8 |
| An empty leader shows the text alone | D1, D8 |
| No line has the mark of a notice | D1, D8 |
| A reply shows only in the notices output | D1, D8 |
| An info notice shows in the statusline | D1, D8 |
| A warning or an error shows in the alert bar | D1, D8 |
| The alert bar and the statusline notice belong to a world | D1, D8 |
| The alert bar keeps one notice for each world | D1, D8 |
| The alert bar goes after its time or a dismiss | D1, D8 |
| A modal draws over the panes and moves none | D1, D8 |
| A modal scrolls its lines | D1, D8 |
| A modal has its own key context | D1, D8 |
| A modal takes the mouse while it is open | D1, D8 |
| The completion menu sits on the editor | D1, D8 |
| The completion menu needs room above the editor | D1, D8 |
| The completion menu has its own key context | D1, D8 |
| The content of a modal gives its size | D1, D8 |
| The default keys of the modal context | D1, D8 |
| The default keys of the completion context | D1, D8 |
| The segments of the statusline | D1, D8 |
| No current world | D1, D8 |
| The times count each second | D1, D8 |
| The statusline shows the next keys of a waiting sequence | D1, D8 |
| Each part of the chrome has a style | D1, D8 |
| The leader of a part | D1, D8 |
| The entry view parts have a style | D1, D8 |
| The built-in styles of the entry view parts | D1, D8 |
| The built-in styles of the row parts | D1, D8 |
| Completion offers names and then values | D1, D8 |
| The ghost text shows the best match | D1, D8 |
| No ghost text outside a command | D1, D8 |
| A whole name shows its argument and description | D1, D8 |
| Completion-accept accepts the best match | D1, D8 |
| Tab outside a command keeps its old effect | D1, D8 |
| Completion-next cycles the ghost text | D1, D8 |
| The completion menu lists the matches | D1, D8 |
| Typing in the menu edits the command | D1, D8 |
| The completion entries | D1, D8 |
| A name list is the part of a line that takes names | D1, D8 |
| Completion offers the names that start with the word | D1, D8 |
| The ghost text shows a name | D1, D8 |
| Completion-accept puts a name in the list | D1, D8 |
| The verbs of mu layout and mu world take the names of the client commands | D6 |
| The server checks every client layer at start | D1, D8 |
| Client layers merge from global to device | D1, D8 |
| mu config show prints one client configuration | D1, D8 |
| An attached client gets a new configuration | D1, D8 |
| mu layout prints layouts | D1, D8 |
| EditLayout changes one line of a layout | D1, D8 |
| EditLayout refuses what it cannot save | D1, D8 |
| DescribeLayout gives the panes of a layout | D1, D8 |
| EditLayout of a built-in layout can name a world | D1, D8 |
| An edit starts from the file | D1, D8 |
| An edit replaces another layout only on request | D1, D8 |
| Help opens the entry view in the help layout | D1, D8 |
| Palette opens the entry view in the palette layout | D1, D8 |
| A row shows the entry, its keys and its description | D1, D8 |
| A row of the palette has no keys | D1, D8 |
| The detail area shows the selected entry | D1, D8 |
| The detail area follows the step and the size | D1, D8 |
| The keys of an entry come from the keymaps in use | D1, D8 |
| Backspace and a paste edit the filter | D1, D8 |
| The filter ranks the entries that match | D1, D8 |
| The view marks the match | D1, D8 |
| The move entries move the selection | D1, D8 |
| Enter runs the selected entry | D1, D8 |
| The argument step asks for the argument | D1, D8 |
| Enter in the argument step runs the entry | D1, D8 |
| The view keeps its size while the filter changes | D1, D8 |
| The parts of a row have their styles | D1, D8 |
| The page of an entry shows its full help | D1, D8 |
| The labels and the hint of the page | D1, D8 |
| The page leaves to the list | D1, D8 |
| Help and commands on the page | D1, D8 |
| The keys of an entry show its key sequences | D1, D8 |
| A name that is nearer to the filter ranks first | D1, D8 |
| Help and palette close or switch the view | D1, D8 |
| A move selects a value in the argument step | D1, D8 |
| Ctrl+R opens the history search | D1, D8 |
| The text of the editor starts the search | D1, D8 |
| The newest text is at the bottom | D1, D8 |
| Typed text narrows the list | D1, D8 |
| The best match is at the bottom | D1, D8 |
| Case and accents in the match | D1, D8 |
| The match covers the whole text | D1, D8 |
| Each text takes one row | D1, D8 |
| The keys move the selection | D1, D8 |
| Enter starts a walk at the text | D1, D8 |
| Esc keeps the editor | D1, D8 |
| The search sits on the editor | D1, D8 |
| The search goes below the editor | D1, D8 |
| The search needs room next to the editor | D1, D8 |
| The search follows its world | D1, D8 |
| Help replaces the search | D1, D8 |
| The core records each typed text | D1, D8 |
| RecordTyped writes a typed event | D1, D8 |
| The entry leader-start starts a leader sequence | D1, D7 |
| A sequence waits for its next key | D1, D8 |
| The default sequences of the panes | D7 |
| A key that is not a next key ends the sequence | D1, D8 |
| The block-place command puts a block on the screen | D1, D8 |
| The block commands hide and resize a block | D1, D8 |
| The plan commands show and edit the lines | D1, D8 |
| A change keeps the other lines of the plan | D1, D8 |
| A drag of a divider resizes two panes | D1, D8 |
| Arrange mode marks each block | D4, D8 |
| Arrange mode moves a block with three keys | D1, D8 |
| Arrange mode adds, hides and resizes | D1, D8 |
| Each finished change saves the layout | D1, D8 |
| A new configuration ends an edit of the layout | D1, D8 |
| A failed save puts the layout of the server back | D1, D8 |
| The layout commands choose and name a layout | D1, D8 |
| The name of a layout saved from a built-in layout | D1, D8 |
| The layout-use-world and layout-forget commands set the layout of one world | D5 |
| A drag of a rule of rows resizes two panes | D1, D8 |
| The default keys of arrange mode | D1, D8 |
| The output-set command changes the table of an output | D1, D8 |
| The quiet-set command changes the quiet streams | D1, D8 |
| A change of an older layout is not saved | D1, D8 |
| A new layout with a taken name waits for a confirmation | D1, D8 |
| The same save again replaces the layout | D1, D8 |
| A choice that fails changes nothing on the screen | D1, D8 |
| The saves of one client go in their order | D1, D8 |
| Arrange mode has its own key context | D1, D8 |
| An internal stream belongs to mu | D1, D8 |
| A text of a paced send is no command and no history | D1, D8 |
| A typed text waits for the end of a paced send | D1, D8 |
| The entry editor-send-stop ends the paced send of the current world | D1, D8 |
| The own character gives no name | D1, D8 |
| The client keeps the names of each world | D1, D8 |
| The words of a known name are one name | D1, D8 |
| The client can ask for the list again | D1, D8 |
| The entry search-open opens the search view | D1, D8 |
| The search text has a limit | D1, D8 |
| A key cycles the kinds of line | D1, D8 |
| The top row of the frame names the world, the kinds and the time | D1, D8 |
| The kinds and the finds have modal entries | D1, D8 |
| The entry search-quote-open opens the search view on the IC lines | D1, D8 |
| A key starts a range and keeps it | D1, D8 |
| A quote holds at most 1000 marked lines | D1, D8 |
| A key opens the review step | D1, D8 |
| Enter in the review step sends the quote | D1, D8 |
| The marks have modal entries | D1, D8 |
| Help replaces the search view | D1, D8 |
| Esc closes the search view | D1, D8 |
| The newest line is at the bottom | D1, D8 |
| The search view shows the lines of one world | D1, D8 |
| Typed text finds while the user types | D1, D8 |
| The search view closes with its world and its journal | D1, D8 |
| A key marks a line of the game | D1, D8 |
| The screen has three parts | D1, D8 |
| Enter sends the input to the current world | D1, D8 |
| Keys change the current world | D1, D8 |
| Ctrl+C quits the client only | D1, D8 |
| Keys and the mouse scroll the pane | D1, D8 |
| Keys scroll the pane to its ends | D1, D8 |
| Alt+Enter sends each line as a command | D1, D8 |
| A refusal changes only its world | D1, D8 |
| Alt+R joins the lines in place | D1, D8 |
| Alt+R on a world that no list held | D1, D8 |
| Each world keeps an input history | D1, D8 |
| Up and Down walk the history | D1, D8 |
| Each world keeps its own editor | D1, D8 |
| Alt and a digit switch to a world | D1, D8 |
| The echo line shows each line of a pose | D1, D8 |
| A hint with no world | D1, D8 |
| The first press of a quit shows a hint | D1, D8 |
| The echo of a send is in the stream sent | D1, D8 |
| The echo of an anti-idle line | D1, D8 |
| Only quit acts during a catch-up | D1, D8 |
| The client reads its input during a catch-up | D1, D8 |
| The first send after dropped text is held | D1, D8 |
| The top row shows the first list | D1, D8 |
| A world that leaves the list leaves the screen | D1, D8 |
| The top row shows a paced send | D1, D8 |
| The match gives the characters that the words took | D1, D8 |
| mu world password-set stores a new password | D1, D8 |
| The server knows the items that it made | D1, D8 |

## Reuse

- The rename table follows the entry table of `crates/mu-config/src/entries.rs`.
- The dictionary `crates/mu-tui/src/dictionary.rs` (new) follows the groups of `crates/mu-tui/src/registry.rs`, and its test joins the checks of names in `crates/mu-tui/tests/keymap.rs`.
- The migration step follows the `Step` form of the change doctor, in its file `migrate.rs` of `mu-server` (added by #256), and edits with `toml_edit`, which the workspace has.
- The split of `layout-here` follows the shared entries of `crates/mu-model/src/commands.rs` and the layout commands of `crates/mu-model/src/layouts.rs`.
- The verb renames follow the clap subcommands of `crates/mu-cli/src/layout_verb.rs` and `crates/mu-cli/src/world.rs`.
- The default keys follow `crates/mu-tui/src/keymap.rs`.
- The new pages follow `docs/src/content/docs/decisions/layout-model.md` and `docs/src/content/docs/guides/client.md`, as `docs/src/content/docs/decisions/command-names.md` (new), `docs/src/content/docs/guides/commands.md` (new) and `docs/src/content/docs/glossary.md` (new).

## Invariants

- I1: Each entry name starts with a noun of its group and a verb of the dictionary, and no noun is in two groups. Enforced: `crates/mu-tui/src/dictionary.rs`. Test: `entry_names_follow_the_dictionary` in `crates/mu-tui/tests/keymap.rs`.
- I2: No name of `RENAMED_ENTRIES` is a name of `ENTRY_NAMES`, and each new name is a name of `ENTRY_NAMES` or `none`. Enforced: `crates/mu-config/src/entries.rs`. Test: `renamed_entries_point_at_entries` in `crates/mu-config/src/entries.rs`.
- I5: Each binding of an old name, in each keys table where that name ran in 0.1.0, loads with no notice after the step. Enforced: the `RENAMED_ENTRIES` of `crates/mu-config/src/entries.rs` and the key check of `crates/mu-config/src/layer.rs`. Test: `every_old_binding_loads_after_the_step` in `crates/mu-server/tests/config_migration.rs`, which builds its layer from a frozen copy of the entry names and contexts of 0.1.0.
- I6: A sequence bound to `leader-start` is refused. Enforced: `crates/mu-config/src/layer.rs`. Test: the test of the scenario "A sequence that binds the leader" in `crates/mu-cli/tests/config_store.rs`.
- I3: The entry table of `mu-config` and the registry hold the same names. Enforced: `crates/mu-config/src/entries.rs`. Test: `the_entry_table_matches_the_registry` in `crates/mu-tui/tests/keymap.rs`.
- I4: The step changes only values of the four keys tables. Enforced: the step `command-names` of doctor. Test: `old_entry_names_migrate` in `crates/mu-server/tests/config_migration.rs`, whose sample also holds a `[world-layouts]` value equal to an old entry name, which stays.

## Not covered

- A binding written with an old name after the migration ran. The next `mu migrate --apply` finds it again, because `find` works on content.
- A key of a player that the new default leader sequences now use. The later layer wins a clash, as today.
- Old verbs in scripts of the player. mu cannot see them.
- The bug #637 of a typed `/world-switch-1` with no world.
