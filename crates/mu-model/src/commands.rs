//! The commands: the table of the entries that each client has, the check of a typed command, and
//! what each [`Command`] does.

use crate::command::{self, Parse};
use crate::edge::{Arg, ArgKind, Command, EntryCall, EntryInfo, Front, Level, SendMode, Sent};
use crate::input::Effect;
use crate::state::State;
use crate::state::session::World;
use crate::texts::{no_world, unknown_world};

/// An entry that each client has. A key of a client and a typed command both run it.
#[derive(Clone, Copy, Debug)]
pub struct SharedEntry {
    /// The name, in lowercase words joined with `-`.
    pub name: &'static str,
    /// What the entry does, in one line.
    pub description: &'static str,
    /// The argument, or none for an entry that takes none.
    pub arg: Option<Arg>,
    /// The command of the entry with its argument.
    pub command: fn(Option<String>) -> Command,
}

impl SharedEntry {
    /// The entry named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        SHARED_ENTRIES.iter().find(|entry| entry.name == name)
    }
}

/// An entry that takes no argument.
const fn plain(
    name: &'static str,
    description: &'static str,
    command: fn(Option<String>) -> Command,
) -> SharedEntry {
    SharedEntry {
        name,
        description,
        arg: None,
        command,
    }
}

/// An entry that takes an argument of `kind`.
const fn with_arg(
    name: &'static str,
    description: &'static str,
    kind: ArgKind,
    required: bool,
    command: fn(Option<String>) -> Command,
) -> SharedEntry {
    SharedEntry {
        name,
        description,
        arg: Some(Arg { kind, required }),
        command,
    }
}

/// The entry `focus-<n>` for the place `n` of the worlds.
macro_rules! focus_place {
    ($n:literal) => {
        plain(
            concat!("focus-", $n),
            concat!("give the focus to world ", $n, " of the top row"),
            |_| Command::FocusIndex($n),
        )
    };
}

/// Every entry that each client has.
pub const SHARED_ENTRIES: &[SharedEntry] = &[
    focus_place!(1),
    focus_place!(2),
    focus_place!(3),
    focus_place!(4),
    focus_place!(5),
    focus_place!(6),
    focus_place!(7),
    focus_place!(8),
    focus_place!(9),
    plain(
        "alert-dismiss",
        "remove the alert bar of a warning or an error",
        |_| Command::AlertDismiss,
    ),
    plain("focus-next", "give the focus to the next world", |_| {
        Command::FocusNext
    }),
    plain("focus-prev", "give the focus to the previous world", |_| {
        Command::FocusPrev
    }),
    with_arg(
        "focus",
        "give the focus to a world",
        ArgKind::World,
        true,
        |world| Command::Focus(world.unwrap_or_default()),
    ),
    with_arg(
        "connect",
        "connect a world, the world in focus by default",
        ArgKind::World,
        false,
        Command::Connect,
    ),
    with_arg(
        "disconnect",
        "disconnect a world, the world in focus by default",
        ArgKind::World,
        false,
        Command::Disconnect,
    ),
    with_arg(
        "refresh-player-names",
        "ask a game for its players, the world in focus by default",
        ArgKind::World,
        false,
        Command::RefreshPlayerNames,
    ),
    with_arg(
        "place",
        "put a block on the screen with a sentence, such as: tabs at top",
        ArgKind::Text,
        true,
        |text| Command::Place(text.unwrap_or_default()),
    ),
    with_arg(
        "pane-hide",
        "take a block off the screen",
        ArgKind::Block,
        true,
        |id| Command::PaneHide(id.unwrap_or_default()),
    ),
    with_arg(
        "pane-size",
        "set the size of a block: its id, then 30%, 12, max 3 or fill",
        ArgKind::Text,
        true,
        |text| Command::PaneSize(text.unwrap_or_default()),
    ),
    with_arg(
        "output",
        "the streams of an output: its id, then show, omit or worlds",
        ArgKind::Text,
        true,
        |text| Command::Output(text.unwrap_or_default()),
    ),
    with_arg(
        "quiet",
        "show or set the quiet streams of the layout, - for none",
        ArgKind::Text,
        false,
        Command::Quiet,
    ),
    plain("pane-next", "show the next block of a stack", |_| {
        Command::PaneNext
    }),
    with_arg(
        "layout-use",
        "set the layout of this device",
        ArgKind::Layout,
        true,
        |name| Command::LayoutUse(name.unwrap_or_default()),
    ),
    with_arg(
        "layout-save",
        "save the layout on the screen under a name",
        ArgKind::Text,
        true,
        |name| Command::LayoutSave(name.unwrap_or_default()),
    ),
    plain("layout-list", "show the name of each layout", |_| {
        Command::LayoutList
    }),
    plain(
        "layout-next",
        "use the next layout in the order of the names",
        |_| Command::LayoutNext,
    ),
    plain(
        "layout-plan",
        "show the numbered lines of the layout on the screen",
        |_| Command::LayoutPlan,
    ),
    with_arg(
        "layout-insert",
        "put a line into the plan: its number, then a sentence",
        ArgKind::Text,
        true,
        |text| Command::LayoutInsert(text.unwrap_or_default()),
    ),
    with_arg(
        "layout-delete",
        "remove a line of the plan, by its number or the id of its block",
        ArgKind::Text,
        true,
        |line| Command::LayoutDelete(line.unwrap_or_default()),
    ),
    with_arg(
        "layout-edit",
        "replace a line of the plan: its number or id, then a sentence",
        ArgKind::Text,
        true,
        |text| Command::LayoutEdit(text.unwrap_or_default()),
    ),
    with_arg(
        "layout-here",
        "set the layout of the world in focus, or remove it with no name",
        ArgKind::Layout,
        false,
        Command::LayoutHere,
    ),
];

/// An entry that the check of a command found.
enum Found<'a> {
    Shared(&'static SharedEntry),
    Own(&'a EntryInfo),
}

impl Found<'_> {
    const fn arg(&self) -> Option<Arg> {
        match self {
            Self::Shared(entry) => entry.arg,
            Self::Own(entry) => entry.arg,
        }
    }

    /// What the entry `name` does with the checked argument `arg`.
    fn call(&self, name: String, arg: Option<String>) -> Checked {
        match self {
            Self::Shared(entry) => Checked::Run((entry.command)(arg)),
            Self::Own(_) => Checked::Entry(EntryCall { name, arg }),
        }
    }
}

/// What a good command does.
enum Checked {
    Run(Command),
    Entry(EntryCall),
}

/// `given`, if it fits `arg`, the argument of the entry that `shown` names.
///
/// # Errors
///
/// The text of a notice if the entry takes no argument and has one, or needs one and has none.
pub fn arity(
    arg: Option<Arg>,
    given: Option<String>,
    shown: &str,
) -> Result<Option<String>, String> {
    match (arg, given) {
        (None, Some(_)) => Err(format!("{shown} takes no argument")),
        (Some(arg), None) if arg.required => Err(format!("{shown} needs a {}", arg.kind.word())),
        (_, given) => Ok(given),
    }
}

impl State {
    /// Takes each of `entries` whose name is new as an entry of the client.
    pub(crate) fn add_entries(&mut self, entries: Vec<EntryInfo>) {
        for entry in entries {
            if !self.entries.iter().any(|held| held.name == entry.name) {
                self.entries.push(entry);
            }
        }
    }

    /// Runs `text` as a command, or sends it to `world`, whose editor held it. A text that the
    /// state took goes into the history of `world`.
    pub(crate) fn send(&mut self, world: Option<&str>, text: &str, mode: SendMode) -> Sent {
        let sent = match command::parse(text, text.len()) {
            None => self.send_text(world, text, mode).map(|()| Sent::Taken),
            Some(parse) => self.check(world, &parse).map(|checked| {
                if let Some(index) = world.and_then(|world| self.session.find(world)) {
                    self.session.at_mut(index).record(text);
                }
                match checked {
                    Checked::Run(command) => {
                        self.run(command);
                        Sent::Taken
                    }
                    Checked::Entry(call) => Sent::Entry(call),
                }
            }),
        };
        sent.unwrap_or_else(|reason| {
            self.hint(Level::Warning, &reason);
            Sent::Refused
        })
    }

    /// The entry named `name`.
    fn entry(&self, name: &str) -> Option<Found<'_>> {
        SharedEntry::named(name).map(Found::Shared).or_else(|| {
            let own = self.entries.iter().find(|entry| entry.name == name);
            own.map(Found::Own)
        })
    }

    /// What the command `parse` from the editor of `from` does, after the checks of a command. A
    /// command that takes a world is for `from` if it names none.
    ///
    /// # Errors
    ///
    /// The text of a notice that says why the command is bad.
    fn check(&self, from: Option<&str>, parse: &Parse<'_>) -> Result<Checked, String> {
        // A command of two words, such as `/pane hide`, is the entry `pane-hide`.
        let two_words = parse.arg.and_then(|arg| {
            let (word, rest) = arg.split_once(' ').unwrap_or((arg, ""));
            let name = format!("{}-{word}", parse.name);
            let rest = rest.trim_start_matches(' ');
            let entry = self.entry(&name)?;
            Some((entry, name, (!rest.is_empty()).then_some(rest)))
        });
        let (entry, name, given) = match (self.entry(parse.name), two_words) {
            (Some(entry), _) => (entry, parse.name.to_owned(), parse.arg),
            (None, Some(found)) => found,
            (None, None) => return Err(format!("unknown command /{}", parse.name)),
        };
        let shown = format!("/{name}");
        if let Found::Own(EntryInfo {
            no_command: Some(reason),
            ..
        }) = entry
        {
            return Err(format!("{shown} is not a command, because {reason}"));
        }
        let given = arity(entry.arg(), given.map(str::to_owned), &shown)?;
        if entry.arg().is_some_and(|arg| arg.kind == ArgKind::World) {
            let given = given.or_else(|| from.map(str::to_owned));
            return Ok(entry.call(name, Some(self.world_arg(given, &shown)?)));
        }
        Ok(entry.call(name, given))
    }

    /// The world that an argument names, or the world in focus for none. `name` is the entry, for
    /// the text of a refusal.
    ///
    /// # Errors
    ///
    /// The text of a notice if no world has the focus, or if no world `world` shows.
    fn world_arg(&self, arg: Option<String>, name: &str) -> Result<String, String> {
        match arg {
            None => self
                .focused()
                .map(str::to_owned)
                .ok_or_else(|| no_world(&format!("{name} needs a {}", ArgKind::World.word()))),
            Some(world) if self.session.find_shown(&world).is_some() => Ok(world),
            Some(world) => Err(unknown_world(&world)),
        }
    }

    /// The values that an argument of `kind` can take now. For [`ArgKind::World`] they are the
    /// worlds in their order. For [`ArgKind::Block`] they are the ids of the plan, and for
    /// [`ArgKind::Layout`] the names of the last list of the layouts. Free text has none.
    pub(crate) fn candidates(&self, kind: ArgKind) -> Vec<String> {
        match kind {
            ArgKind::World => {
                let shown = self.session.shown();
                shown.map(|(_, world)| world.id().to_owned()).collect()
            }
            ArgKind::Text => Vec::new(),
            ArgKind::Block => {
                let steps = self.layout().steps();
                steps.iter().map(|step| step.id.to_string()).collect()
            }
            ArgKind::Layout => self.layouts.names().to_vec(),
        }
    }

    /// Runs `command`.
    pub(crate) fn run(&mut self, command: Command) {
        match command {
            Command::FocusNext => self.move_focus(true),
            Command::FocusPrev => self.move_focus(false),
            Command::FocusIndex(place) => {
                let index = usize::from(place)
                    .checked_sub(1)
                    .and_then(|place| self.session.shown().nth(place))
                    .map(|(index, _)| index);
                if let Some(index) = index {
                    self.set_focus(index);
                }
            }
            Command::Focus(world) => self.focus(world),
            Command::AlertDismiss => {
                let focused = self.session.focused().map(World::id);
                self.notices.dismiss(focused, self.now);
            }
            Command::Connect(world) => {
                self.world_call(world, "connect", |world| Effect::Connect { world });
            }
            Command::Disconnect(world) => {
                self.world_call(world, "disconnect", |world| Effect::Disconnect { world });
            }
            Command::RefreshPlayerNames(world) => {
                self.world_call(world, "refresh-player-names", |world| {
                    Effect::RefreshPlayerNames { world }
                });
            }
            Command::ListWorlds => self.list_worlds(),
            Command::Place(sentence) => self.place(&sentence),
            Command::PaneHide(id) => self.pane_hide(&id),
            Command::PaneSize(text) => self.pane_size(&text),
            Command::Output(text) => self.output(&text),
            Command::Quiet(text) => self.quiet(text.as_deref()),
            Command::PaneNext => self.pane_next(),
            Command::PaneFront(Front { stack, shown }) => {
                self.layouts.bring_to_front(stack, shown);
            }
            Command::LayoutUse(name) => self.layout_use(&name),
            Command::LayoutSave(name) => self.layout_save(&name),
            Command::LayoutList => self.outbox.effect(Effect::ListLayouts { next: false }),
            Command::LayoutNext => self.outbox.effect(Effect::ListLayouts { next: true }),
            Command::LayoutPlan => self.layout_plan(),
            Command::LayoutInsert(text) => self.layout_insert(&text),
            Command::LayoutDelete(line) => self.layout_delete(&line),
            Command::LayoutEdit(text) => self.layout_edit(&text),
            Command::LayoutHere(name) => self.layout_here(name.as_deref()),
        }
    }

    /// Gives the focus to the next world that shows, or to the previous one.
    fn move_focus(&mut self, forward: bool) {
        if let Some(index) = self.session.beside(forward) {
            self.set_focus(index);
        }
    }

    fn focus(&mut self, world: String) {
        if self.session.first_list() {
            self.hint(
                Level::Warning,
                "the worlds are not listed yet, so the focus does not move",
            );
            return;
        }
        match self.world_arg(Some(world), "/focus") {
            Ok(world) => {
                if let Some(index) = self.session.find(&world) {
                    self.set_focus(index);
                }
            }
            Err(reason) => self.hint(Level::Warning, &reason),
        }
    }

    /// Makes the call `effect` of the entry `name` on `world`, the world in focus by default. With
    /// no such world, a notice says so and no call goes.
    fn world_call(&mut self, world: Option<String>, name: &str, effect: fn(String) -> Effect) {
        match self.world_arg(world, name) {
            Ok(world) => self.outbox.effect(effect(world)),
            Err(reason) => self.hint(Level::Warning, &reason),
        }
    }
}
