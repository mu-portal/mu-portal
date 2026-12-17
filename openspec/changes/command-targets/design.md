# Design

## Context

See proposal.md for the motivation. These facts of the code shape the approach:

- `Core::run` takes a `Command`, and `Core::send` takes the world of the editor, a text and a mode. `State::run` then reads the focus, the alert and the layout that the core holds now. Only a text for a game uses the named world in each case.
- The terminal client keeps its last `Snapshot` in `Model::seen`, and it draws each frame from it. `Model::run` gives a command to the core and then takes a new snapshot. A key can come while a change still waits in the queue of the listener, so the core is then ahead of the screen.
- A typed command with no world gets the world of its editor today. A key such as `connect` does not.
- `layout-next` asks the server for the names of the layouts. `State::layout_after` picks the next name and the choice when the answer comes, from the focus of that moment.
- While a journal loads, `Outbox::gather` collects the changes of the events with no new number. An event can add a world or give the first focus.
- `Core::snapshot` already changes the state: it closes the open change.
- `EditId` is a counter in an opaque type. It already solves this problem for an edit of the layout.

In this document, "the core" is `mu-model` inside one client, and "the server" is the `mu` server. "Shown" means what the last snapshot of the client holds.

## Goals / Non-Goals

**Goals:**

- A command acts on what the client showed, or it changes nothing.
- A caller cannot forget the target, because the call does not compile without it.
- A change that does not touch the target refuses no command.

**Non-Goals:**

- A check between two devices. The server has to do that, and #626 adds it.
- A second way to read changes, such as a channel for control messages.

## Decisions

### D1: Each call carries one value `Seen`

`edge.rs` gets this type, and the two calls take it:

```rust
/// What a client showed when its user gave a command.
pub struct Seen {
    /// The world in focus.
    pub focus: Option<String>,
    /// The worlds in their order.
    pub worlds: Vec<String>,
    /// The alert.
    pub alert: Option<AlertId>,
    /// The layout.
    pub layout: LayoutId,
}

pub fn run(&self, seen: Seen, command: Command);
pub fn send(&self, seen: Seen, text: String, mode: SendMode) -> Sent;
```

`Snapshot::seen` builds the value. In `send`, `seen.focus` takes the place of the argument `world`: the editor that takes the text is the one of the world that the client showed in focus.

After its own command, a client takes a new snapshot before it gives the next command. Otherwise its second command still names the state from before the first one. The documentation of `run` says this, and `Model::run` does it today.

Alternatives:

- The revision of the snapshot. During a load, two snapshots with one number can hold different states. The core would also have to keep the old states to know what a number showed, and each new line would make a number old.
- A ULID on each message of the server. `connect`, `focus-3` and the layout commands act on a state, and no message stands for it. The core makes an alert itself, so the server has no id for it.
- A target in each variant of `Command`. The table `SHARED_ENTRIES` builds a `Command` from a name and an argument, with no view of the screen. Each entry would need a second step, and a new command could leave the step out.
- The whole `Snapshot` as the argument. It carries each pane and the configuration back over the binding for no use.

### D2: The alert has an id

`Snapshot::alert` becomes an `AlertInfo` with an `id` of the type `AlertId` and a `notice` of the type `NoticeInfo`. The notice of the statusline and the kept notices stay a `NoticeInfo`, because no command names them.

`Notices::place` gives the next id to each warning and each error. `AlertId` is a counter in an opaque type, as `EditId` is. `EditId`, `AlertId` and `LayoutId` of D3 have the same form, so one small private macro in `edge.rs` gives each of them its `NONE` and its `next`. The types themselves stand outside the macro, because the source rule of the interface reads no macro. They stay three types, so the compiler refuses an id of the wrong kind. The state stays free of a clock and of randomness, so a test gets the same ids each time. A later change can put another value into the type, and no client notices.

`Notices::dismiss` takes the id and removes the alert with that id, whatever world has the focus. With no such alert, it changes nothing.

`differs` compares the id too. So a second warning with the same text gives one change that names the notices. Today it gives only the new line. Without that change, the client keeps the old id, and the next dismiss does nothing.

### D3: The layout has an id that changes with its name or its content

`Snapshot` gets the field `layout_id` of the type `LayoutId`, which gets its `NONE` and its `next` from the macro of D2 too. `LayoutSet` keeps the last id with the name and the layout that it stands for. Its new method `stamp` takes the world in focus, compares the name and the layout of that world with the kept ones, and takes the next id if they differ.

Two places call `stamp`: `State::snapshot`, and the check of D6. So a layout that came and went with no snapshot between keeps the old id, and a command then runs. That is right, because the screen shows the same layout.

The id is not a part of `LayoutInfo`, and `differs` does not compare it. `State::snapshot` can take a new id, so a comparison would see a change that the snapshot itself made. A client loses nothing: a new id always comes with a change that names the layout.

The focus is not in the id. Two worlds can share one layout, and D6 compares the focus on its own.

Alternatives:

- A count that goes up with each write into `LayoutSet`. A configuration with the same plan then refuses a command, although nothing changed on the screen.
- The whole layout in `Seen`. It needs no id, but each command then carries a copy of the plan over the binding.
- An id from the server. The screen can show a layout that the server does not have yet, or never gets.

### D4: A command with no world means the shown focus

`State::world_arg` takes `seen.focus` in place of the focus of the core. `connect`, `disconnect` and `refresh-player-names` use it from a key and from a text. The refusals keep their texts: `unknown_world` for a world that left the list, and `no_world` for no world.

A typed command is checked before it runs, so its refusal leaves the text in the editor, as for each bad command today. A key has no text.

### D5: A move of the focus counts in the shown list

`focus-1` to `focus-9` take the world at that place of `seen.worlds`. If it does not show now, the warning is the one of `unknown_world`. A place past the end does nothing, as today.

`focus-next` and `focus-prev` find `seen.focus` in `seen.worlds`, also if that world left the list. From there they go through the list in their direction, over the end too, and take the first other world that shows now. If none is left, or if the client showed no focus, nothing happens. `Session::beside` goes away, because nothing else uses it.

`focus` with a name does not change. The text names the target.

### D6: A layout command needs the shown layout

`State::run` first asks what the command needs. A new function gives one of three answers for each `Command`: nothing, a quiet stop or a warning. It is a `match` with no wildcard arm, so a new command does not compile until its author decides.

| Answer | Commands |
|---|---|
| Warning | `Place`, `PaneHide`, `PaneSize`, `Output` with a field, `Quiet` with a value, `LayoutInsert`, `LayoutDelete`, `LayoutEdit`, `LayoutSave`, `LayoutHere`, `LayoutNext` |
| Quiet stop | `PaneNext`, `PaneFront` |
| Nothing | Each other one |

For the first two answers, the core compares `seen.focus` with its focus and `seen.layout` with the id that `stamp` gives. If one differs, the command does not run. The check comes before the core reads the argument. So a command with a bad argument also gets the warning about the layout if the layout changed.

`LayoutUse` needs nothing, because it names the layout and sets the field of the device, whatever the screen shows. The owner agreed to this exception. `LayoutList` and `LayoutPlan` only print. They print what the core holds now, which is the newer answer.

`State::send` asks the same question before it puts the text into the history. If the command stops, the core answers `Sent::Refused`, also for a quiet stop. So the text stays in the editor, and the user presses Enter to run it again. This holds too if the client showed no world, and such a text has no history to go to. A typed command for a world that left the list works in the same way.

The alternative is to do the command on the shown layout if it still exists. But then the command changes a layout that is not on the screen, and the user does not see the result.

### D7: `layout-next` keeps its start

`Effect::ListLayouts` and `Input::Layouts` carry `next: Option<NextLayout>` in place of `next: bool`. `NextLayout` holds the name of the layout and the `Choice` of the key press. `drive` gives the value back with the names, as it gives the flag back today. `LayoutSet::name_after` takes the name in place of a world.

Two presses before the first answer both start at the same layout, as today. The screen shows the new layout only after the next configuration.

### D8: The terminal client gives its snapshot

`Model::run` and `submit` give `self.seen.seen()`. They read it before the call, and they take a new snapshot after it, as today. The special case of the quit hint stays: while the hint covers the alert bar, Esc only cancels the quit.

No user of `mu` sees a new key, and no page of the keys changes. The page `guides/layouts.md` says when a layout command stops.

### D9: The rules go into the decision page

The page `client-layers.md` gets three rows in its table of rules, each with what enforces it:

| Rule | What enforces it |
|---|---|
| The core gives all changes in one numbered sequence, with no second channel for control messages. A client would have to guess the order between two channels | The trait `Listener` has one method, and the test `the_numbers_have_no_gap`. Review alone for a new way out of the core |
| The core decides the cause of a change where it happens, and not at the end of a step | Review alone |
| Each command names the target that the user saw | The type of `run` and `send`, and the tests of `crates/mu-model/tests/seen.rs` |

The section about the interface of the screen rules explains the third rule with `Seen`. The page names no issue.

### D10: No new signal, no new data and no new part

The change has no new entry, no new exit and no new seam, so it adds no span and no metric. A refusal is a notice on the screen. The change stores nothing, so it needs no migration. It adds no part to the architecture, so no diagram changes.

## Risks / Trade-offs

- [A client gives a fresh snapshot in place of the one that it showed] → The type cannot hold that. The documentation of `Seen` says it, and two tests of the terminal client hold it for that client.
- [A stale layout command surprises the user] → The warning says that nothing changed, and a typed command stays in the editor.
- [The compare of two layouts costs time in each snapshot] → A layout is a short list of sentences, and a copy of it is already in each snapshot. Task 5.1 runs the example `copy_cost` again.
- [Another device changes the layout, and this core does not know it yet] → This change does not close that case. #626 does.

## Requirement map

| Requirement | Decision |
|---|---|
| The alert and the layout have an id | D2, D3 |
| A command says what the client showed | D1, D4, D8 |
| A move of the focus counts in the shown list | D5 |
| A dismiss removes the shown alert | D2 |
| A change of the layout needs the shown layout | D6 |
| A step of a stack needs the shown layout | D6 |
| The next layout starts at the key press | D7 |

## Reuse

- `AlertId` and `LayoutId`: the form of `EditId` in `crates/mu-model/src/edge.rs`, with one macro that gives the three types their `NONE` and their `next`.
- `Snapshot::seen`: beside the other methods of `Snapshot` in `crates/mu-model/src/key.rs`.
- The texts of the refusals of a world: `no_world` and `unknown_world` in `crates/mu-model/src/texts.rs`.
- The warning of a layout command: `State::hint` in `crates/mu-model/src/state.rs`, because it is about one moment.
- The stamp of the layout: beside the counter of the edits in `crates/mu-model/src/state/layout_set.rs`.
- The tests: the helper `Rig` in `crates/mu-model/tests/support/mod.rs`, and the random inputs of `crates/mu-model/tests/changes.rs`. New file: `crates/mu-model/tests/seen.rs` (new).
- A core that is ahead of the terminal client: the form of `a_gap_takes_a_new_snapshot` in `crates/mu-tui/tests/update.rs`.

## Invariants

- I1: A call to the server for a world with no name in the command goes to the world that the client showed in focus. Enforced: `crates/mu-model/src/commands.rs`. Test: `a_command_acts_only_on_what_the_client_showed`.
- I2: A layout command makes a call to the server only if the client showed the focus, the name and the content of the layout that the core holds. Enforced: `crates/mu-model/src/commands.rs`. Test: `a_command_acts_only_on_what_the_client_showed`.
- I3: An id of an alert never names a second alert. Enforced: `crates/mu-model/src/state/notices.rs`. Test: `two_alerts_with_one_text_have_two_ids`.
- I4: A new id of the layout always comes with a change that names the layout. Enforced: `crates/mu-model/src/state/layout_set.rs`. Test: `a_snapshot_and_the_later_changes_give_the_state`.
- I5: The numbers of two changes in a row still differ by one. Enforced: `crates/mu-model/src/outbox.rs`. Test: `the_numbers_have_no_gap`.
- I6: The interface still holds only owned values. Enforced: `crates/mu-cli/tests/source_rules.rs`. Test: `the_interface_of_mu_model_holds_owned_values`.

## Not covered

- The time that a person needs to read. If the screen changes a moment before the key, the command acts on the new screen.
- Another device that changes the same layout. #626 covers it.
- A snapshot that the terminal client took and did not draw, such as behind the box of a load or on a screen that is too small. The client gives its snapshot also then.
- The start of an edit of the layout. Arrange mode takes the layout of the core and shows it before the first step, so the user sees what they change. A drag already compares the layout of the press with the one of the first move.
- The completion. It reads the present state, and the core checks the text when the user gives it.
- A notice of the client through `say`. It goes to the world in focus of the core, and it is no command.
- The block in front of a stack that changed with the same layout. Only a command of the same client changes it, and the client then takes a new snapshot.
- A client that makes up a `Seen`. The fields are public, because a binding needs them. A made-up value can only name a world or an id that the core then checks.
