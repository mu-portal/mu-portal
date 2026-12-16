# Design

## Context

See proposal.md for the motivation. These facts of the code shape the approach:

- `Model` in `crates/mu-tui/src/model.rs` has 52 fields with `pub(crate)`. `update.rs`, `view.rs`, `config.rs`, `layouts.rs`, `arrange.rs`, `completion.rs`, `statusline.rs` and `run.rs` use them directly.
- The tests under `crates/mu-tui/tests` use only the public functions of the crate. They hold 19,887 lines, and they reach no field.
- `view::solved_now` gives the rectangles of the panes. It needs the size of the last frame, the layout on the screen, the rows of each editor and the state of arrange mode. It draws nothing.
- The panes already have private fields, in the type `Panes`. The queue of the sends and the retry of the configuration are types of `mu-client` with private fields.

## Goals / Non-Goals

**Goals:**

- Each rule of the model that needs more than one field has one owner, and the compiler keeps other code from the fields.
- The sub-models with no terminal can move to the crate of #570 as whole files.

**Non-Goals:**

- A sub-model does not return an `Effect`, and it does not know another sub-model. `Model` joins them.
- The public functions of `Model` do not change.

## Decisions

### D1: A sub-model is a child module of `model` with private fields

`model.rs` stays the file of the module `model`. Each sub-model is a file in `crates/mu-tui/src/model/`. A private field of a child module is closed for its parent too. So `model.rs`, `update.rs` and each other file can only call the methods, and the compiler enforces that. A later change can still open a field with `pub(crate)`, so a source rule of D11 reports such a field.

`Model` holds each sub-model as one `pub(crate)` field. A method of `Model` that needs two sub-models borrows two fields, which a getter does not allow. An example is `panes.at(key, &caps)`.

Alternative: private fields in `model.rs` with a method of `Model` for each access. `Model` then has over 100 methods, and the rules still have no owner.

### D2: The cut

| Sub-model | Fields of `Model` today | Side |
|---|---|---|
| `Session` | `worlds`, `focus`, `sends`, `lost`, `list_changes`, `listing`, `first_list`, `list_failure`, `journal` | No terminal |
| `LayoutSet` | `layout`, `layout_name`, `world_layouts`, `served`, `fronts`, `layout_names` | No terminal |
| `Notices` | `notices`, `no_output`, `status_notice`, `alerts` | No terminal |
| `Panes` | `panes` | Terminal |
| `Editors` | `editors`, `input`, `completion`, `send_holds` | Terminal |
| `Keys` | `keymap`, `modal_keymap`, `completion_keymap`, `arrange_keymap`, `waiting`, `press`, `quit_arm` | Terminal |
| `LateReplies` | `late`, `keeps_grapheme_mode` | Terminal |
| `Edits` | `arrange`, `drag`, `hover`, `pressed_pane`, `ended_small` | Terminal |

The history and the known names of a world stay in `World`, which `Session` holds. The panes hold wrapped rows and image cells, so they are on the side of the terminal. #570 decides which part of them moves.

These 14 fields stay in `Model`:

| Field | Reason |
|---|---|
| `theme`, `label`, `segments`, `echo`, `device` | A plain value that the configuration or a builder of `Model` writes |
| `config`, `config_follow`, `catch_up`, `modal` | A value of a type that holds its own rules |
| `caps` | The panes and the editors share it, and `set_caps` gives it to both |
| `screen` | The size of the last frame, which `view` writes |
| `now_ms`, `tick`, `loading` | The clock, which `update.rs` and the start of the client alone write |

### D3: `Session` owns the worlds and the focus

`Session` keeps the worlds in their order, and no caller gets a mutable list. Its methods:

| Method | What it does |
|---|---|
| `insert(id)` | If the world is new, adds it in its order, and moves the index of the focus with it. It says whether the world is new |
| `learn(list)` | Takes a list of the worlds, and marks each world that the list does not hold as gone |
| `focus_on(index)` | Gives the focus, and clears the unseen mark. For a world that cannot take it, it does nothing. `takes_focus(index)` says whether a world can: the first list ended, and the world is not gone |
| `next_shown()` | The world that takes the focus after the world in focus left the list |
| `ask()`, `ask_again()`, `listed()` | The state of the list that is with the server. The first two say whether a call must go |
| `reset()` | Clears the state of each world for a replay of the journal |

`World` gets private fields too, with the methods `note(event)`, `reset()` and one method for each value that the screen shows. `note` is the function of that name in `update.rs` today.

`World` keeps the style at the end of the last game line. That style is a type of `ratatui::style`, so `session.rs` names that one part. #570 replaces it with a type of its own.

`Model` keeps `set_focus`, `learn` and `world`, because each one also changes the panes, the editors, the notices and the edits. They call `Session` for its part. Each keeps the order of its steps, because a notice goes to the world that has the focus at that time.

### D4: `LayoutSet` owns the choice of the layout

Each method takes the world as an argument, because the focus belongs to `Session`.

| Method | What it does |
|---|---|
| `of(world)`, `name_of(world)`, `choice(world)` | The layout, its name and the entry that gives it |
| `show(world, layout)`, `show_as(world, name, layout)` | Puts a layout in place of the one in use |
| `show_saved(name, layout)` | Gives a saved layout to each entry that has its name |
| `serve(...)`, `restore()` | Takes the layouts of a configuration, and puts them back after a save that failed |
| `front_of(blocks)`, `bring_to_front(first, block)` | The block of a stack that shows |

The commands of `layouts.rs` stay methods of `Model`, because they give notices and effects.

### D5: `Notices` owns what shows and what comes back

`Notices` holds the kept notices, the alert of each world, the notice of the statusline and the memory of the streams with no output. Its methods take the time and the world in focus as arguments. `Model` finds the panes of a notice and draws its line, because that needs the layouts, the theme and the panes.

A replay takes the kept notices out, and puts them back with their panes. The method `replay(route)` does both steps, so no caller can lose the list between them. Its argument `route` gives the panes of one notice and adds the line.

### D6: `Editors` owns the input focus and the completion

A change of the input focus makes the matches of the completion wrong. Two functions of `update.rs` reset the completion by hand today. The method `focus_on(now, next)` does both. `now` is the editor that has the input focus in the layout on the screen. If `next` is `now`, the matches stay. Three new tests fix both sides through `update`. The test `a_click_into_another_editor_forgets_the_completion` of today passes with no reset too, because the matches of one text do not fit the other text. So the new tests of a change give both editors the same text.

The fields of `Completion` become private to `completion.rs`. Its methods are `forget`, `edited`, `undo_steps`, `redo_steps`, `show` and `next`. The functions that read the model, such as `matches`, stay functions of `&Model`.

The holds of a send after a load of the journal go to `Editors`, because each one names an editor. The method `take_hold(editor)` removes both holds that one send answers.

### D7: `Keys` owns the sequence, the press and the quit

`Keys` holds one keymap for each key context, so `apply_config` sets a keymap by its context. The name of the key that runs is set by `begin(name)` and removed by `end()`. `take_press()` gives it to the first entry. `arm_key(now)`, `arm_command()`, `disarm_key()` and `disarm()` are the only ways to change the armed quit.

The text of the quit hint needs the count of the lines that wait, so it takes the count as an argument.

### D8: `LateReplies` turns keys into late answers

The state machine of `on_key` and `on_cut_reply_key` becomes the method `take(key)`. It gives one of three results: the key is part of an answer, the keys that the player pressed, or the events of a rebuilt answer. `update` then handles the keys and the events as it does today.

The method is pure, so it needs no model. The existing tests cover it through `update`, but none reaches the limit of 256 keys of a graphics answer. A new test fixes that limit.

### D9: `Edits` owns arrange mode and the mouse

`Edits` holds arrange mode and the drag of a border. It also holds the pane of the press, the cell of the mouse and the edit that a small screen ended. The method `end()` ends both edits. It gives what ended, and the layout from before the edit. `Model::take_edits` puts that layout back.

The fields of `Arrange` become private to `arrange.rs`. The steps of the mode become methods of `Arrange` that take the layout and the keymap. `Model` keeps the methods that save a layout or give a notice.

### D10: The geometry is a module of functions

The new file `geometry.rs` takes these functions from `view.rs`, with no change of their code: `solved`, `solved_now`, `front`, `title_cells`, `menu_anchor`, `anchor_in` and `model_input`. `lib.rs` exports `solved` and `solved_now` from there, so their public names stay.

The constant `TITLE_GAP` moves with `title_cells`, because `title_row` of `view.rs` can read it there.

`view` still writes the size of the frame, through the method `Model::resize`. The event loop starts that draw, so the size comes into `update` as a field. The rectangles stay a function of the model.

Alternative: the event loop stores the rectangles after each frame. A message that changes the layout then leaves old rectangles until the next frame. The tests send several messages with no frame between them, so they then get old rectangles. This alternative can change the behavior.

### D11: Three source rules hold the boundaries

`crates/mu-cli/tests/source_rules.rs` gets three rules for `mu-tui`. Two of them look at the part of a path after a root, in the form that `tui_hits` has for the root `mu_tui` today. That function gets two arguments more: the root, and a list that is either allowed or forbidden. With an allowed list, each other part is a hit. With a forbidden list, only a listed part is a hit, whatever follows it. After `super`, the scan takes each further `super` as a root too.

| Rule | Files | What it lists |
|---|---|---|
| Private fields | Each file of `src/model` | No list. A `pub` inside the fields of a struct is a hit |
| No view | Each file of `src` but `run.rs` and `lib.rs` | The forbidden part `view`, after `crate` and `super` |
| No terminal | `session.rs` | `crate::history`, `crate::names`, `ratatui::style`, and the parts `Level`, `Owner` and `PaneKey` of `super` |
| No terminal | `layout_set.rs` | No part of `crate` and no part of `super` |
| No terminal | `notices.rs` | The parts `Level`, `Owner` and `PaneKey` of `super` |

For the rule "No terminal", each list is an allowed list, and the names `termina` and `ratatui_textarea` are hits at each place. The rule names its files, so its test first asserts that each one exists. A renamed file then fails the test. The unit tests of the sub-models go into `crates/mu-tui/src/model/tests.rs`, so no test module of a sub-model needs `use super::*`.

`mu-tui` gets these three rules only. The sleep rule and the telnet rules do not apply to it.

### D12: One commit group for each sub-model, and no edit of a test

Each task group leaves the workspace green. The order follows the fields: the geometry first, because it removes the calls from `update` to `view`, and then the sub-models that the others use.

No existing test under `crates/mu-tui/tests` changes, and `crates/mu-cli/tests/client.rs` does not change. The change can add a test there. Task 10.2 makes sure that the diff to the merge base removes no line of these files. If a test must change, the code changed its behavior.

### D13: No telemetry and no trait

The change adds no entry point, no exit point and no seam. So it adds no span and no metric. Each sub-model is a concrete type, because only one implementation ships.

### D14: The documentation

- `docs/src/content/docs/decisions/terminal-client-architecture.md` names the sub-models and says which ones have no terminal. It also says what `view` changes in the model: the size of the frame, the edits that a small screen ends, the place of a modal, and what each pane drew.
- `architecture/model.c4` gets a new description of the part `Model`, and a part for the geometry.

## Risks / Trade-offs

- [A method changes the order of two steps, and a notice goes to another world] → D3 keeps the order. The tests of `update.rs` and `arrange.rs` assert the place of each notice.
- [The borrow checker forces a clone that the code does not have today] → `on_event` runs for each line of a replay. If a step needs a new clone of a text there, the reviewer asks for another form. No measurement exists, so the design makes no claim about the time.
- [Another change edits `mu-tui` at the same time] → The client changes of the plan wait for #570, and #570 waits for this change.
- [A sub-model gets a method for each field, and no rule moves] → Review alone holds this. A method that only sets a field needs a reason.

## Requirement map

| Requirement | Decision |
|---|---|
| The sub-models of the terminal client keep their fields private | D1, D2, D11 |
| The terminal client changes its model without the view | D10, D11 |
| The screen rules of the terminal client name no terminal | D2, D3, D4, D5, D11 |

## Reuse

- `crates/mu-tui/src/model/session.rs` (new) follows `crates/mu-client/src/sends.rs`: a type with private fields and no I/O, which says what the caller must do.
- `crates/mu-tui/src/model/layout_set.rs` (new) takes the functions of `crates/mu-tui/src/layouts.rs` and `crates/mu-tui/src/config.rs` that choose a layout.
- `crates/mu-tui/src/model/notices.rs` (new) takes the notice functions of `crates/mu-tui/src/model.rs`.
- `crates/mu-tui/src/model/panes.rs` (new) takes the type `Panes` of `crates/mu-tui/src/model.rs` with no change.
- `crates/mu-tui/src/model/editors.rs` (new), `crates/mu-tui/src/model/keys.rs` (new), `crates/mu-tui/src/model/late_replies.rs` (new) and `crates/mu-tui/src/model/edits.rs` (new) take the rules that `crates/mu-tui/src/update.rs` holds today.
- `crates/mu-tui/src/geometry.rs` (new) takes functions of `crates/mu-tui/src/view.rs`.
- `crates/mu-tui/src/model/tests.rs` (new) uses `proptest`, a dev-dependency of `mu-tui`, in the form of `the_latest_hash_wins` in `crates/mu-tui/tests/update.rs`.
- The three source rules use the scanner of `crates/mu-cli/tests/source_rules.rs`.

## Invariants

- I1: After the first list ends, the focus names a world that is not gone. With no such world, it names none. Enforced: `crates/mu-tui/src/model/session.rs`, and `crates/mu-tui/src/model.rs`, which moves the focus after a list. Test: `the_focus_names_a_shown_world`.
- I2: At most one list of the worlds is with the server. Enforced: `crates/mu-tui/src/model/session.rs`. Test: `one_list_is_with_the_server`.
- I3: After a save that the server refused, the layouts are the ones that were in use right after the last configuration came. Enforced: `crates/mu-tui/src/model/layout_set.rs`. Test: `a_restore_gives_the_served_layouts`.
- I4: Outside of one input, no name of a pressed key stays. Enforced: `crates/mu-tui/src/model/keys.rs`, and `crates/mu-tui/src/update.rs`, which begins and ends each input. Test: `no_press_stays_after_a_message`.
- I5: The memory of the streams with no output holds at most 256 pairs. Enforced: `crates/mu-tui/src/model/notices.rs`. Test: `the_notice_comes_back_after_256_newer_pairs`.
- I6: The held bytes of a cut answer are at most `PENDING_MAX`. Enforced: `crates/mu-tui/src/model/late_replies.rs`. Test: `the_held_bytes_stay_in_their_limit`.
- I7: A click into another editor and the entry `editor-next` forget the matches and the undo steps of the completion. Enforced: `crates/mu-tui/src/model/editors.rs`. Test: `a_click_into_an_editor_with_the_same_text_forgets_the_completion`, `editor_next_forgets_the_completion`.
- I8: A click into the editor with the input focus keeps the matches of the completion. Enforced: `crates/mu-tui/src/model/editors.rs`. Test: `a_click_into_the_same_editor_keeps_the_completion`.
- I9: A graphics answer takes at most 256 keys after its start. Enforced: `crates/mu-tui/src/model/late_replies.rs`. Test: `a_graphics_answer_takes_256_keys`.

## Not covered

- A change of the layout that removes the editor with the input focus. The first editor then takes the focus, and the matches of the completion stay, as today. A reset there changes the behavior.
- A function that replaces a whole sub-model, such as `model.session = Session::new()`. The field of `Model` is open in the crate. Review alone covers it.
- A path that reaches `view` through another name, such as an alias in `lib.rs`. The rule reads the tokens of one file, and it does not resolve a name.
- A type of a terminal crate that a listed module gives. `names` and `history` name no terminal today, and no rule scans them.
- The order of the messages between two frames. This change keeps it, and no new test covers it.
