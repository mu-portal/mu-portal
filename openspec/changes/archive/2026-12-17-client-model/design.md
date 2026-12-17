# Design

## Context

See proposal.md for the motivation. These facts of the code shape the approach:

- `Model` in `crates/mu-tui/src/model.rs` joins eight sub-models. Three of them name no terminal crate, except one part of `ratatui::style`: `Session`, `LayoutSet` and `Notices`.
- `update` takes a `Msg` and gives a list of `Effect`. `run.rs` performs the effects with `PortalClient`. So a state machine with no I/O is there today, but it mixes the keys of the terminal with the events of the server.
- `LineStore` keeps 100,000 lines for each pane, each with a number. A style in it is a type of `ratatui`. A notice line holds the leader and the colors of the theme as text and styles.
- `PaneState` reads its lines from `LineStore` for the wrap, the scroll, the selection and the copy.
- The tests under `crates/mu-tui/tests` hold 19,463 lines. They call `update` with a message and look at the screen or at the effects. They start no server.
- `mu_tui::run` takes a `PortalClient` and a `GetClientConfigResponse`, so `mu-tui` names `mu-client` and `mu-proto`.
- The spike for the native log measured 0.05 to 0.1 ms for a change that the listener gets. A page of 200 lines took 0.15 to 0.18 ms.

## Goals / Non-Goals

**Goals:**

- Both clients reach the screen rules through one interface, and the crate graph holds that.
- Each type at that interface is one that a generated binding can carry.
- The tests of the terminal client keep their cases and their expected values.

**Non-Goals:**

- No binding crate, and no choice of the side that owns the async runtime across a binding.
- No page of lines from the server. `lines` reads the lines that the core holds.
- No new behavior for the route of a line, the commands or the notices, except the theme of older lines.

## Decisions

### D1: The crate `mu-model` and its edges

| Crate | Depends on |
|---|---|
| `mu-model` | `mu-client`, `mu-config`, `mu-proto` |
| `mu-tui` | `mu-config`, `mu-model` |
| `mu-tui`, its tests only | `mu-client`, `mu-proto` |
| `mu-cli` | `mu-model`, and what it has today |

`ALLOWED_EDGES` holds the first, second and fourth rows, and `ALLOWED_DEV_EDGES` holds the third. `ALLOWED_CRATES` gets a list for `mu-model`: `futures`, `nucleo-matcher`, `proptest`, `tokio`, `tracing` and `unicode-segmentation`. The tests also use `tracing-subscriber`, and the example of D17 uses `hex` to read the transcripts of `mu-core`. The function `rank_words` splits its texts into graphemes with the last one, and `mu-tui` keeps it too. `nucleo-matcher` leaves the list of `mu-tui`, because `rank_words` moves. The modals of the terminal client call it in `mu-model`.

A new test in the form of `mu_client_links_no_network_transport` reads the resolved graph, so a terminal crate that comes through another crate fails too. It replaces the source rule for the three files.

Alternative: the screen rules go into `mu-client`. Each verb of `mu` then links them, and the rules of the connection lose their own crate.

### D2: One type for the client, and one for the driver

```rust
pub struct Setup { /* device, clock, first configuration */ }
pub fn core(setup: Setup) -> (Core, Port);

#[derive(Clone)]
pub struct Core { /* Arc<Mutex<State>> and a wake */ }
impl Core {
    pub fn snapshot(&self) -> Snapshot;
    pub fn lines(&self, pane: PaneId, before: Option<u64>, count: u32) -> Page;
    pub fn send(&self, world: Option<String>, text: String, mode: SendMode) -> Sent;
    pub fn run(&self, command: Command);
    pub fn say(&self, level: Level, text: String, keep: bool);
    pub fn add_entries(&self, entries: Vec<EntryInfo>);
    pub fn matches(&self, text: String, cursor: u32) -> Option<Matches>;
    pub fn history(&self, world: String) -> Vec<String>;
    pub fn older(&self, world: String, draft: String) -> Option<String>;
    pub fn newer(&self, world: String) -> Option<String>;
    pub fn walk_to(&self, world: String, place: u32, draft: String) -> Option<String>;
    pub fn take_returned(&self, held: Vec<Held>) -> Vec<Returned>;
    pub fn begin_edit(&self, kind: EditKind) -> Option<EditId>;
    pub fn show_edit(&self, edit: EditId, layout: Layout);
    pub fn end_edit(&self, edit: EditId, save: bool);
}

pub trait Listener: Send + Sync {
    fn changed(&self, change: Change);
}
```

`Core` is the interface of both clients. Each call takes the lock, changes the state or reads it, and returns. No call waits for the server. `Port` is the other half, which D4 describes. It belongs to the program that makes the core, and a view never gets it.

The call `send` and the three calls of the history name the world whose editor the client means. The focus of the core can move before the client takes the change. Without the name, a text or a draft of one world then goes to another one. A command that takes a world and names none is for the named world. A command for the layout acts on the layout on the screen.

Each argument and each result of `Core` is an owned value with no type parameter. `Core` and `Listener` are in `crates/mu-model/src/core.rs`, and the types that they carry are in `crates/mu-model/src/edge.rs`. `Setup`, `Port` and the function `core` are in `crates/mu-model/src/drive.rs`, because they hold types of `mu-client` and `mu-proto`. A new source rule in `crates/mu-cli/tests/source_rules.rs` reads the two files. In a public signature or a public field, it reports a reference other than `&self`, a lifetime and a type parameter. It also reports `impl`, `dyn`, `async` and the names `mu_proto`, `mu_client` and `futures`, also in an import, because an import can hide the name. It does not read a private field, because no caller sees one.

`Layout` is a type of `mu-config`. The binding crate later decides how it carries that type. `Setup`, `Port`, `Input`, `Effect`, `layout_file` and `plan_message` are the only public names that hold a type of `mu-proto` or `mu-client`.

The cursor of `matches` counts bytes of the text. If it is past the end or inside a character, the call gives no matches. So a bad cursor cannot stop the core under its lock.

Some conversions between a layout and its API message are in `mu-server` too. That copy exists today, and one shared copy needs a new edge between crates. A follow-up issue holds it.

Alternative: a trait for the core, with one implementation for each client. The clients do not differ in the rules, so the trait has one implementation and hides nothing.

### D3: The state is a pure step, and its sub-models keep private fields

`State` is private to the crate. `State::step(input, now)` changes the state and adds effects and changes to an outbox. It does no I/O, and it reads no clock. The files of `crates/mu-model/src/state/` hold the sub-models:

| File | What it holds | It comes from |
|---|---|---|
| `session.rs` | The worlds, the focus, the sends, the histories and the names | `model/session.rs` of `mu-tui` |
| `layout_set.rs` | The layouts, the names, the fronts of the stacks and the edit of D11 | `model/layout_set.rs` |
| `notices.rs` | The kept notices, the alerts and the notice of the statusline | `model/notices.rs` |
| `lines.rs` | The lines, the unfinished line and the numbers of each pane | `store.rs` |

The source rule "Private fields" reads this folder and `src/model` of `mu-tui`. The retry of the configuration stays the type `ConfigFollow` of `mu-client`, which `State` holds.

### D4: The driver is the only place with I/O

`Port` has three calls for the driver: `feed(input)` gives the state an event or an answer, `take()` takes the effects and the next change, and `next_end()` gives the time of the next expiry. The function `drive(port, client, listener)` uses only these three. Two more calls, `kept_notices()` and `walk_place(world)`, are for the helper of D14, because its values need them and no client does. `drive` opens the event stream and the watch of the configuration, performs each effect with `PortalClient` and gives each change to the listener.

`drive` is one task. It applies the inputs that are ready, at most 256 in a row, and then calls the listener for each change. A listener that is slow then slows the read of the event stream, as a slow frame does today. No lock is held while the listener runs, so the listener can call the core.

A call that panics ends `drive` with the name of the call. The task-local name that the panic hook of the terminal client reads moves to `mu-model`. The text of that error stays.

The state gives the time of its next expiry, such as the end of an alert. `drive` waits for that time and feeds a tick, so no client needs a timer for the notices.

Alternative: each view performs the effects. Each client then has its own copy of `run.rs`, and a Swift client needs the types of `mu-client`.

### D5: Each change has one number, and a snapshot closes the open change

Each change gets its number at the time that it enters the outbox. If these three conditions hold, new lines join the last change of the outbox:

- It is a change with lines of the same pane.
- The listener did not take it.
- No snapshot holds its number.

A snapshot marks the last change as closed. So a number that a snapshot holds never gets more lines. Parts that change in one step go out as one change, with each part one time. The lines of the step come after it. If a line makes its pane, the first change names the new pane, so a client knows the pane before it gets the line.

New lines remove the unfinished line of their pane. So if a step adds lines to a pane and also changes the pane in another way, such as a prompt, a change after the lines names the pane. The client then reads the pane as it is.

A line that goes to two panes gives two changes. So lines that alternate between two panes do not join, and each one costs a change for each pane. D17 measures the cost of one change.

The property test of I1 runs random inputs. It takes a snapshot at a random place, follows the later changes, and compares the result with a new snapshot. Each task that adds a kind of input also adds it to this test: the events, the load, the commands, the returned texts and the edits.

Alternative: the core gathers lines for 16 ms, as the spike did. The terminal client then shows the echo of a line later, and the tests need a clock. If the listener is slow, the merge above gives the same saving.

### D6: The load of a journal holds its changes

If the journal holds an event, a Reset starts the load. The state then adds one change with the load and the panes that it cleared. Until the last event of the replay, it gathers each part and each pane that an event touches. At the end it adds one change with all of them and the load. A change that comes from a command or from an answer of the server goes out at once.

Such a command can add a line to a pane that the load already touched. The client does not know the lines before it. So the core gives a change that names the pane, and then the change with the line.

A notice that an event of the journal causes waits with the event, such as the hint about a stream with no output. The Reset can end an edit, and the core says so at the end of the load. No event causes that notice, so its line comes with its text, after the change of the end. The outbox decides this where the event ends and not at the end of the step, because the last event and the end of the load are in one step.

A third property test, I10, holds the rule. After each random input, each new line of each pane came one time with its text, except the lines that an event adds during a load.

The snapshot gives the counts of the load. The terminal client reads them for each frame of its box, with the timer that it has today.

### D7: The numbers of the lines go on

Each pane counts its lines from 0. A clear at a Reset drops the lines and keeps the count, so a number never names two lines. The snapshot gives the oldest and the newest number, and a view drops each copied line under the oldest one.

A pane without a line has no newest number, and its oldest number is the one of its next line. `lines` gives an empty page for a count of 0, and for a line at or below the oldest one.

A pane keeps its id while the core lives, also while the layout hides it, as `Panes` of `mu-tui` does today. No pane goes away, so an id names one pane.

`lines` gives at most 1000 lines, so one call holds the lock for a short time.

### D8: A line has a kind, and the view adds the theme

```rust
pub struct Line { pub number: u64, pub owner: Option<String>, pub kind: LineKind, pub text: String, pub runs: Vec<StyleRun> }
pub enum LineKind { Game, Echo(Sender), System, Notice(Level) }
pub enum Sender { Player, System }
pub struct StyleRun { pub start: u32, pub end: u32, pub style: TextStyle }
```

`TextStyle` has the two colors of `mu_config::theme::Color` and one flag for each attribute: bold, dim, italic, underline, reverse, slow blink, rapid blink, hidden and crossed out. `start` and `end` count bytes of the text. The function `convert` moves from `mu-tui` and gives runs of this type.

An echo names its sender, because an anti-idle line is an echo that the server sent. The terminal client shows it in the style of a system line, and with no leader. The echo of the player keeps the dim attribute of the setting `echo` as a run, so a change of that setting does not change an older line.

When the terminal client copies a line into its window, it adds the leader and the style of the part. It also adds the dim prefix of the owner. A change of the theme makes the window build its lines again. So an older notice takes the new theme, which the proposal names.

Alternative: the core keeps the leader and the style in the line, as today. To a native client, the colors of the theme then look like colors of the game. It also cannot tell a notice from a line of a game.

### D9: The terminal client holds a window of copied lines

`PaneState` reads its lines from a new type, `Window`, in place of `LineStore`. A window holds lines in a row for one pane. If a wrap, a scroll or a copy needs a line outside the window, the window asks the core for the page that holds it. If the first number of a change follows the last line of the window, the window adds the lines to its end. Otherwise the window starts again at the new lines, and a read of an older line loads the page that holds it. If the window does not reach the newest line, the pane shows older lines. Such a window stays where it is, and takes only the new end number of the pane. So a dropped change leaves no hole. A window keeps at most 2000 lines, also while the pane shows older ones.

The scroll bar counts lines with the two numbers of the snapshot. The selection and the copy use line numbers, as today.

An image stays in the terminal client, and the type `Image` moves from `store.rs` to `pane.rs`. Its pane holds the cells of the image beside the window, at the line number where it stands. Only an example and tests make one.

### D10: The listener of the terminal client is a bounded queue

The listener puts each change into a queue of 1024 places, and the event loop takes them as messages. If the queue is full, the listener drops the change and wakes the event loop, which then takes a new snapshot. The gap in the numbers is not enough for the last change, because only a later change shows it. So the memory has a limit, and the listener returns at once.

A load can start and end before the model takes a snapshot, or a second one can start before the first event. So the snapshot counts the loads, and the model compares the count.

A change with parts makes the model of the terminal client take one snapshot. It compares the parts that it needs, such as the focus, and does its own work: it closes the modal of the old world, builds the keymaps or ends arrange mode.

Alternative: a queue with no limit. A terminal that stops reading then lets the queue grow with no end.

### D11: An edit of the layout is a value of the core

Arrange mode and the drag of a border stay in the terminal client. Their layout does not. `begin_edit` keeps the layout from before the edit and gives an id. The core counts the ids up, so an old id never names a new edit. `show_edit` puts a step on the screen of each caller. `end_edit` saves the layout or puts back the old one.

The core can have a newer state than the one that the user pressed on. So the terminal client compares the layouts at the first move of a drag. If the focus moved or the layout changed after the press, the client ends the edit with no save, and the drag goes.

The core ends the edit itself for each event of the spec, and gives the notice with the texts of today. A later call with the old id changes nothing. The terminal client sees the part "edit" in a change and leaves the mode.

### D12: The table of the entries

`mu-model` holds the entries of the proposal with the texts, the argument and the `Command` of each one. `ENTRIES` of `mu-tui` keeps its order, so the help keeps its order too. An entry of `mu-model` stands in it by its name, and its action is `Action::Shared(Command)`.

At its start, the terminal client gives its own entries to the core with `add_entries`. The parse and the checks of a command then know both tables. `send` gives one of three results: `Taken`, `Entry { name, arg }` for an entry of the client, or `Refused`.

`send` covers a command and a text for a game. The hold of a send after dropped text stays in the terminal client, because it names an editor. The terminal client asks the public function `command::parse` first, as it does for the ghost text.

### D13: A returned text waits in the core

A refusal puts the texts of a world into a list, and the snapshot names the world with the editors of its layout. The world can be one that left the list, so the list of the worlds does not give its editors. `take_returned` takes the list. The client gives the text of each editor with the call. So one step gives the history, the count in the notice and the new text of the editor. At each change with the part "returned texts", the terminal client makes this call.

Alternative: a third kind of change with the text in it. A client that missed that change loses the text of the player.

### D14: The tests of the terminal client keep their values

The helper `Client` in `crates/mu-tui/tests/support/mod.rs` holds the model, the core and the port. Its function `update` has the form of today. It feeds a message of the server to the port, or a key to the model. Then it gives each change to the model until none is left, and it returns the effects. The tests call the helper in place of `mu_tui::update`.

An expected value changes only for the theme of an older line. The review of the pull request reads each changed line that holds an assertion.

The new tests of `mu-model` use `Core` and `Port` with no driver. Only the tests of `drive` use a transport, and that transport never answers.

### D15: The counts of the listener

`drive` is a new seam, and it is on the path of each line. So it gets metrics and no span, as the page "Telemetry" says. The names are `mu.client.changes` and `mu.client.listener.duration`. Both are events with the target `METRICS_TARGET` of `mu-client`, because the metrics layer takes only that target. The list `CRATES` of the telemetry is for spans, and `mu-model` makes none, so the list does not change.

### D16: The trait `Listener` has one shipped implementation

The terminal client is the first implementation, and the Mac app is the second. Until then, `Listener` breaks the rule that a trait needs two shipped implementations. The table of the workspace page has the column "Where the code does not follow it yet". `Listener` goes into it, beside `ApiTransport`. The tests of `drive` fix what a listener can rely on: the order, the numbers and the free lock.

### D17: The cost of the copy is measured

The example `crates/mu-model/examples/copy_cost.rs` fills a pane with 100,000 lines of the test fixtures. It prints the time of a page of 200 lines, of a snapshot with 20 worlds, and of a change with one line. The page "Client layers" records the numbers and the machine. The limit is 1 ms for the page, which is a sixteenth of a frame at 60 Hz. If the page takes longer, the work stops and the owner decides.

### D18: Saved drafts and one history for each world stay possible

Two later changes build on this one, and this change adds no code for them. #378 keeps the unsent text of a world across a restart and gives it to the other clients of the owner. #165 keeps the input history.

The owner decided on 2026-12-16 that a world has one input history, in the order of the sends, for all editors and all clients. In this change, `mu-model` holds one history for each world. Its key is the world and never an editor, so all editors of one client share it. Two clients still have two histories, as today. The journal of the server already holds each sent line of every client in one order, so a later change can fill the history from it.

The editor with the live text stays in each client. For a saved draft, the client gives `mu-model` a copy of the text. Three parts of this design take that with no new kind of interface:

- A draft goes to the server as one more effect of the state, and `drive` performs it.
- A draft of another client comes in as an input of the state, and a change names it as one more part.
- A command that puts a draft into the editor is one more entry of D12. The client takes the text with a call, as it does in D13.

While a walk of the history is open, the editor shows an entry of the history, and `mu-model` holds the draft. A saved draft is then the text of the walk, and not the text on the screen.

## Risks / Trade-offs

- [A rule can change with no notice, because the change touches most of `mu-tui`] → The tests keep their expected values. Each commit group ends with the whole suite of `mu-tui`.
- [A listener that blocks also stops the answers of the server, because `drive` is one task] → The documentation of the trait says that the listener must return at once. The listener of the terminal client only fills a queue.
- [A snapshot copies the worlds and the layout for each change with parts] → D17 measures it. A part can get a finer change later, as the contract says.
- [A window and the core hold the same lines two times] → A window holds at most 2000 lines at the bottom. The core holds up to 100,000.
- [The drafts #538, #539, #542 and #543 name files that move] → They wait for this change. Each one then changes one crate for both clients.
- [A commit in the middle has both the old and the new path] → `mu-tui` keeps its edges to `mu-client` and `mu-proto` until the last group of code.

## Requirement map

| Requirement | Decision |
|---|---|
| A snapshot gives the present state | D2, D3 |
| A page gives lines by their number | D7 |
| The newest page holds the unfinished line | D7 |
| A line has a kind and no part of the theme | D8 |
| Each change has the next revision number | D5 |
| New lines come with their text | D5 |
| The cause of a notice decides when it comes during a load | D6 |
| Each other change names its parts | D5, D4 |
| The load of a journal gives one change for its lines | D6 |
| A call does not wait for the listener | D4 |
| A text runs a command or goes to the world in focus | D12 |
| A client adds its own commands | D12 |
| A refused text waits for the client | D13 |
| The core walks the history of a world | D2, D13 |
| A text and a walk name their world | D2 |
| An edit of the layout has one owner | D11 |
| The interface holds only owned values | D2 |
| The core counts the changes for the listener | D15 |
| The verbs take the client rules from the client library | D1 |
| An older line takes the theme in use | D8, D9 |
| The alert bar and the statusline notice do not come back | D8 |
| The sub-models of the terminal client keep their fields private | D3 |
| The crate of the screen rules links no terminal | D1 |
| The terminal client reaches the server through the screen rules | D1 |

## Reuse

- `Session`, `LayoutSet` and `Notices`: `crates/mu-tui/src/model/session.rs`, `crates/mu-tui/src/model/layout_set.rs` and `crates/mu-tui/src/model/notices.rs`, moved as files.
- The queue of the sends and the retry of the configuration: `crates/mu-client/src/sends.rs` and `crates/mu-client/src/config.rs`.
- The walk of game text: `crates/mu-config/src/ansi.rs`. The colors: `crates/mu-config/src/theme.rs`.
- The ranking of the matches: `rank_words` of `crates/mu-tui/src/entry_view.rs` with the library `nucleo-matcher`, moved.
- The form of the metrics: `crates/mu-client/src/telemetry.rs`.
- The form of the graph tests: `crates/mu-cli/tests/workspace_boundary.rs`. The form of the source rules: `crates/mu-cli/tests/source_rules.rs`.
- New files: `crates/mu-model/src/lib.rs` (new), `crates/mu-model/src/core.rs` (new), `crates/mu-model/src/edge.rs` (new), `crates/mu-model/src/state.rs` (new), `crates/mu-model/src/outbox.rs` (new), `crates/mu-model/src/drive.rs` (new), `crates/mu-tui/src/window.rs` (new).
- Removed files: `crates/mu-tui/src/store.rs` (removed), `crates/mu-tui/src/convert.rs` (removed), `crates/mu-tui/src/layouts.rs` (removed).

## Invariants

- I1: A snapshot and each change with a higher number give the state of a new snapshot. Enforced: `crates/mu-model/src/outbox.rs`. Test: `a_snapshot_and_the_later_changes_give_the_state`.
- I2: The numbers of two changes in a row differ by one. Enforced: `crates/mu-model/src/outbox.rs`. Test: `the_numbers_have_no_gap`.
- I3: A line number of a pane never names two lines. Enforced: `crates/mu-model/src/state/lines.rs`. Test: `a_number_names_one_line`.
- I4: The core holds no lock while the listener runs. Enforced: `crates/mu-model/src/drive.rs`. Test: `a_listener_takes_a_snapshot`.
- I5: A returned text goes to one caller, one time. Enforced: `crates/mu-model/src/state/session.rs`. Test: `a_second_take_gives_nothing`.
- I6: `mu-model` links no terminal crate. Enforced: `crates/mu-cli/tests/workspace_boundary.rs`. Test: `mu_model_links_no_terminal`.
- I7: A pane id names one pane, and a pane keeps its id. Enforced: `crates/mu-model/src/state/lines.rs`. Test: `a_hidden_pane_keeps_its_id`.
- I8: An id of an edit never names a later edit. Enforced: `crates/mu-model/src/state/layout_set.rs`. Test: `a_late_step_leaves_a_new_edit`.
- I9: The interface holds only owned values. Enforced: `crates/mu-cli/tests/source_rules.rs`. Test: `the_interface_of_mu_model_holds_owned_values`.
- I10: Each new line comes one time with its text, except the lines that an event adds during a load. Enforced: `crates/mu-model/src/outbox.rs` and `crates/mu-model/src/server.rs`. Test: `each_line_comes_with_its_text`.

## Not covered

- Two clients on one core. Nothing forbids two callers, but a returned text and an edit of the layout have one owner.
- A listener that panics. The panic ends `drive`, and the client ends with the error, as for a call that panics.
- A change of the listener while `drive` runs.
- The fields of `Layout` across a binding. The binding crate decides them.
- A journal with no event. It starts no load, as today.
