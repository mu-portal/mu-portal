//! The commands: the table of the entries that each client has, the check of a typed command, and
//! what each [`Command`] does.

use mu_config::layout::BlockName;

use crate::command::{self, Parse};
use crate::edge::{
    ALL_WORLDS, Arg, ArgKind, Command, EntryCall, EntryInfo, Front, Level, Seen, SendMode, Sent,
    TabFront,
};
use crate::input::Effect;
use crate::state::State;
use crate::target::Target;
use crate::texts::TAB_CHANGED;
use crate::texts::{NAME_WITH_SPACE, no_world, unknown_world};
use crate::{NamedWorld, WorldId};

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

/// The place that `text` names in the list of the worlds: exactly one character from `1` to `9`.
fn place_of(text: &str) -> Option<u8> {
    match text.as_bytes() {
        [digit @ b'1'..=b'9'] => Some(digit - b'0'),
        _ => None,
    }
}

/// Every entry that each client has.
pub const SHARED_ENTRIES: &[SharedEntry] = &[
    plain("world-next", "switch to the next world", |_| {
        Command::FocusNext
    }),
    plain("world-prev", "switch to the previous world", |_| {
        Command::FocusPrev
    }),
    with_arg(
        "world-switch",
        "switch to a world by its name or its place",
        ArgKind::WorldOrPlace,
        true,
        |world| {
            let world = world.unwrap_or_default();
            place_of(&world).map_or(Command::Focus(world), Command::FocusIndex)
        },
    ),
    with_arg(
        "world-connect",
        "connect a world, the current world by default",
        ArgKind::World,
        false,
        Command::Connect,
    ),
    with_arg(
        "world-disconnect",
        "disconnect a world, the current world by default",
        ArgKind::World,
        false,
        Command::Disconnect,
    ),
    with_arg(
        "players-refresh",
        "ask a game for its players, the current world by default",
        ArgKind::World,
        false,
        Command::RefreshPlayerNames,
    ),
    with_arg(
        "block-place",
        "put a block on the screen with a sentence, such as: tabs at top",
        ArgKind::Text,
        true,
        |text| Command::Place(text.unwrap_or_default()),
    ),
    with_arg(
        "block-hide",
        "take a block off the screen",
        ArgKind::Block,
        true,
        |block_name| Command::PaneHide(block_name.unwrap_or_default()),
    ),
    with_arg(
        "block-size",
        "set the size of a block: its name, then 30%, 12, max 3 or fill",
        ArgKind::Text,
        true,
        |text| Command::PaneSize(text.unwrap_or_default()),
    ),
    with_arg(
        "block-rename",
        "rename a block: its name, then the new name",
        ArgKind::Block,
        true,
        |text| Command::BlockRename(text.unwrap_or_default()),
    ),
    with_arg(
        "output-set",
        "an output: its name, then show, omit, worlds or group, then its value",
        ArgKind::Text,
        true,
        |text| Command::Output(text.unwrap_or_default()),
    ),
    with_arg(
        "editor-set",
        "set the target of an editor: its name, then to, then an output or none",
        ArgKind::Text,
        true,
        |text| Command::EditorSet(text.unwrap_or_default()),
    ),
    with_arg(
        "quiet-set",
        "show or set the quiet streams of the layout, - for none",
        ArgKind::Text,
        false,
        Command::Quiet,
    ),
    plain("pane-next", "show the next block of a stack", |_| {
        Command::PaneNext
    }),
    with_arg(
        "pane-tab-next",
        "show the next tab of a pane, by default the pane with the scroll keys",
        ArgKind::Block,
        false,
        Command::TabNext,
    ),
    with_arg(
        "pane-tab-prev",
        "show the tab before in a pane, by default the pane with the scroll keys",
        ArgKind::Block,
        false,
        Command::TabPrev,
    ),
    with_arg(
        "pane-tab-send",
        "send a page to the persons of the tab in front",
        ArgKind::Text,
        false,
        |text| Command::TabSend(text.unwrap_or_default()),
    ),
    with_arg(
        "layout-use",
        "set the layout of this surface",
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
        "plan-show",
        "show the numbered lines of the layout on the screen",
        |_| Command::LayoutPlan,
    ),
    with_arg(
        "plan-insert",
        "put a line into the plan: its number, then a sentence",
        ArgKind::Text,
        true,
        |text| Command::LayoutInsert(text.unwrap_or_default()),
    ),
    with_arg(
        "plan-delete",
        "remove a line of the plan, by its number or the name of its block",
        ArgKind::Text,
        true,
        |line| Command::LayoutDelete(line.unwrap_or_default()),
    ),
    with_arg(
        "plan-edit",
        "replace a line of the plan: its number or the name of its block, then a sentence",
        ArgKind::Text,
        true,
        |text| Command::LayoutEdit(text.unwrap_or_default()),
    ),
    with_arg(
        "layout-use-world",
        "set the layout of the current world",
        ArgKind::Layout,
        true,
        |name| Command::LayoutUseWorld(name.expect("arity checks a required argument")),
    ),
    plain(
        "layout-forget",
        "remove the layout of the current world, so another layout of the settings shows",
        |_| Command::LayoutForget,
    ),
    plain(
        "editor-send-stop",
        "stop the send of several lines to the current world",
        |_| Command::SendStop,
    ),
    plain(
        "alert-dismiss",
        "remove the alert bar of a warning or an error",
        |_| Command::AlertDismiss,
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

/// What a command needs of the layout on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Needs {
    /// The command runs with each layout.
    Nothing,
    /// The command runs only on the layout and with the current world that the client showed. If
    /// it does not run, it says nothing.
    Layout,
    /// The command runs only on the layout and with the current world that the client showed. If
    /// it does not run, a warning says so.
    LayoutOrWarning,
    /// The command runs only on the layout that the client showed, with the same tabs in front.
    /// The current world can be another one. If the command does not run, it says nothing.
    Tab,
    /// The command runs only on the layout that the client showed, with the same tabs in front.
    /// The current world can be another one. If the command does not run, a warning says so.
    TabOrWarning,
}

impl Needs {
    /// What `command` needs. The match names each command, so the author of a new one has to decide.
    fn of(command: &Command) -> Self {
        match command {
            Command::Output(text) if text.split_whitespace().nth(1).is_some() => {
                Self::LayoutOrWarning
            }
            Command::Quiet(Some(text)) if !text.trim().is_empty() => Self::LayoutOrWarning,
            Command::Place(_)
            | Command::PaneHide(_)
            | Command::PaneSize(_)
            | Command::BlockRename(_)
            | Command::EditorSet(_)
            | Command::LayoutInsert(_)
            | Command::LayoutDelete(_)
            | Command::LayoutEdit(_)
            | Command::LayoutSave(_)
            | Command::LayoutUseWorld(_)
            | Command::LayoutForget
            | Command::LayoutNext => Self::LayoutOrWarning,
            Command::PaneNext | Command::PaneFront(_) => Self::Layout,
            Command::TabNext(_) | Command::TabPrev(_) | Command::TabFront(_) => Self::Tab,
            Command::TabSend(_) => Self::TabOrWarning,
            // An output with no field and a quiet with no value print, as `State::output` and
            // `State::quiet` read them. A use names its layout.
            Command::Output(_)
            | Command::Quiet(_)
            | Command::LayoutList
            | Command::LayoutPlan
            | Command::LayoutUse(_)
            | Command::FocusNext
            | Command::FocusPrev
            | Command::FocusIndex(_)
            | Command::Focus(_)
            | Command::AlertDismiss
            | Command::Connect(_)
            | Command::Disconnect(_)
            | Command::RefreshPlayerNames(_)
            | Command::SendStop
            | Command::ListWorlds => Self::Nothing,
        }
    }
}

/// The text of a notice for the entry `name`, which got no world and has no current world to
/// take.
fn needs_world(name: &str) -> String {
    no_world(&format!("{name} needs a {}", ArgKind::World.word()))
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

    /// The bound editor of `seen` with its target. The editor is bound if it is bound now, or if
    /// the client showed it so. An editor whose binding went then fails the check of the shown
    /// layout.
    pub(crate) fn bound_editor<'a>(&self, seen: &'a Seen) -> Option<(&'a BlockName, Target)> {
        let editor = seen.editor.as_ref()?;
        let target = self.targets().remove(editor);
        let shown = seen.bound.contains(editor);
        (shown || target.is_some()).then(|| (editor, target.unwrap_or(Target::Missing)))
    }

    /// Runs `text`, which the editor of `seen` held, as a command, or sends it: to the target of a
    /// bound editor, and else to the current world of `seen`. A text that the state took goes into
    /// the history of that target or world. A bound editor with no target has no history. A command
    /// goes into no history if the target is not the one that the client showed.
    pub(crate) fn send(&mut self, seen: &Seen, text: &str, mode: SendMode) -> Sent {
        let seen = &self.after_moves(seen);
        let world = seen.focus;
        let bound = self.bound_editor(seen);
        let sent = match command::parse(text, text.len()) {
            None => match &bound {
                Some((editor, target)) => self.bound_send(seen, editor, target, text, mode),
                // The text can be one of a bound editor, which never goes as an ordinary line.
                None if seen.editor.is_none() && !seen.bound.is_empty() => {
                    Err("the client did not say which editor holds the text".to_owned())
                }
                None => self.send_text(world, text, mode),
            }
            .map(|()| Sent::Taken),
            Some(parse) => self.check(world, &parse).map(|checked| {
                // The text of a command that stops stays in its editor.
                if let Checked::Run(command) = &checked
                    && !self.has_its_layout(seen, command)
                {
                    return Sent::Refused;
                }
                // A reply that cannot go stays in its editor, and the history does not take it.
                if let Checked::Run(Command::TabSend(text)) = &checked
                    && let Err(reason) = self.reply_check(seen, text)
                {
                    self.hint(Level::Warning, &reason);
                    return Sent::Refused;
                }
                let target = bound.as_ref().map(|(editor, target)| {
                    if self.shows_its_target(seen, editor) {
                        target
                    } else {
                        &Target::Missing
                    }
                });
                let typed_in = target.map_or(world, |target| target.world_or(world));
                self.enter_history(typed_in, target, text);
                match checked {
                    Checked::Run(command) => {
                        self.perform(seen, command);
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
    /// command that takes a world is for `from` if it names none. A place of
    /// [`ArgKind::WorldOrPlace`] is no name, so it passes with no check of the worlds. So does
    /// [`ALL_WORLDS`] of [`ArgKind::WorldOrAll`], and with no argument that kind passes too.
    ///
    /// # Errors
    ///
    /// The text of a notice that says why the command is bad.
    fn check(&self, from: Option<WorldId>, parse: &Parse<'_>) -> Result<Checked, String> {
        let Some(entry) = self.entry(parse.name) else {
            return Err(format!("unknown command /{}", parse.name));
        };
        let shown = format!("/{}", parse.name);
        if let Found::Own(EntryInfo {
            no_command: Some(reason),
            ..
        }) = entry
        {
            return Err(format!("{shown} is not a command, because {reason}"));
        }
        let given = arity(entry.arg(), parse.arg.map(str::to_owned), &shown)?;
        let kind = entry.arg().map(|arg| arg.kind);
        let is_world = match kind {
            Some(ArgKind::World) => true,
            Some(ArgKind::WorldOrPlace) => given.as_deref().and_then(place_of).is_none(),
            Some(ArgKind::WorldOrAll) => given.as_deref().is_some_and(|text| text != ALL_WORLDS),
            _ => false,
        };
        if is_world {
            let given = given.or_else(|| self.name_of(from).map(str::to_owned));
            // The words after the name can be a password, so the notice does not repeat them.
            if kind == Some(ArgKind::World)
                && given
                    .as_deref()
                    .is_some_and(|text| text.contains(char::is_whitespace))
            {
                return Err(NAME_WITH_SPACE.to_owned());
            }
            return Ok(entry.call(parse.name.to_owned(), Some(self.world_arg(given, &shown)?)));
        }
        Ok(entry.call(parse.name.to_owned(), given))
    }

    /// `world`, if a world that shows now has exactly this name. A command takes a name and no
    /// id, so the text of an id is a name that no world has. If a command names no world, the
    /// caller gives the name of the one that the client showed as the current world. `name` is
    /// the entry, for the text of a refusal.
    ///
    /// # Errors
    ///
    /// The text of a notice for no such world, or if the world does not show now.
    fn world_arg(&self, world: Option<String>, name: &str) -> Result<String, String> {
        match world {
            None => Err(needs_world(name)),
            Some(world) if self.session.find_named(&world).is_some() => Ok(world),
            Some(world) => Err(unknown_world(&world)),
        }
    }

    /// What the client showed, after each move of a world to another id that the core made since
    /// then: a moved world has its id of now.
    fn after_moves(&self, seen: &Seen) -> Seen {
        let moved = |id: &WorldId| self.session.moved(*id);
        Seen {
            focus: seen.focus.as_ref().map(moved),
            worlds: seen.worlds.iter().map(moved).collect(),
            ..seen.clone()
        }
    }

    /// The names of the worlds that show, in their order.
    fn world_names(&self) -> impl Iterator<Item = String> {
        let shown = self.session.shown();
        shown.map(|(_, world)| world.name().to_owned())
    }

    /// The values that an argument of `kind` can take now. For [`ArgKind::World`] and
    /// [`ArgKind::WorldOrPlace`] they are the names of the worlds in their order, and a place is
    /// not in the list. For [`ArgKind::WorldOrAll`], [`ALL_WORLDS`] comes after them. For
    /// [`ArgKind::Block`] they are the names of the blocks of the plan, and for
    /// [`ArgKind::Layout`] the names of the last list of the layouts. Free text has none.
    pub(crate) fn candidates(&self, kind: ArgKind) -> Vec<String> {
        match kind {
            ArgKind::World | ArgKind::WorldOrPlace => self.world_names().collect(),
            ArgKind::WorldOrAll => self.world_names().chain([ALL_WORLDS.to_owned()]).collect(),
            ArgKind::Text => Vec::new(),
            ArgKind::Block => {
                let steps = self.layout().steps();
                steps.iter().map(|step| step.name.to_string()).collect()
            }
            ArgKind::Layout => self.layouts.names().to_vec(),
        }
    }

    /// Runs `command` of a client that showed `seen`.
    pub(crate) fn run(&mut self, seen: &Seen, command: Command) {
        let seen = &self.after_moves(seen);
        if self.has_its_layout(seen, &command) {
            self.perform(seen, command);
        }
    }

    /// Whether what `command` needs, as [`Needs`] says, is still on the screen as `seen` holds it.
    /// If not, a warning can say so.
    fn has_its_layout(&mut self, seen: &Seen, command: &Command) -> bool {
        let needs = Needs::of(command);
        if needs == Needs::Nothing {
            return true;
        }
        // The check stamps no new id, because a new id can drop tabs, and a refused command
        // changes nothing.
        let focused = self.focused();
        let holds = self.layouts.has_id(self.focused_name(), seen.layout)
            && match needs {
                // The id of a tab names one tab of one pane. So a shown tab that is still in front
                // is what the client showed, also with another current world. With no tab before
                // and now, there is no tab to act on.
                Needs::Tab | Needs::TabOrWarning => self.has_its_tabs(seen, command),
                _ => focused == seen.focus,
            };
        if holds {
            return true;
        }
        match needs {
            Needs::LayoutOrWarning => self.hint(
                Level::Warning,
                "the layout on the screen changed first, so this command changed nothing",
            ),
            Needs::TabOrWarning => self.hint(Level::Warning, TAB_CHANGED),
            Needs::Nothing | Needs::Layout | Needs::Tab => {}
        }
        false
    }

    /// Runs `command` of a client that showed `seen`, after the check of [`Self::has_its_layout`].
    fn perform(&mut self, seen: &Seen, command: Command) {
        match command {
            Command::FocusNext => self.move_focus(seen, true),
            Command::FocusPrev => self.move_focus(seen, false),
            Command::FocusIndex(place) => self.focus_place(seen, place),
            Command::Focus(world) => self.focus(&world),
            Command::AlertDismiss => {
                if let Some(alert) = seen.alert {
                    self.notices.dismiss(alert);
                }
            }
            Command::Connect(world) => {
                self.world_call(seen, world, "world-connect", |world| Effect::Connect {
                    world,
                });
            }
            Command::Disconnect(world) => {
                self.world_call(seen, world, "world-disconnect", |world| {
                    Effect::Disconnect { world }
                });
            }
            Command::RefreshPlayerNames(world) => {
                self.world_call(seen, world, "players-refresh", |world| {
                    Effect::RefreshPlayerNames { world }
                });
            }
            Command::SendStop => self.stop_paced(seen.focus),
            Command::ListWorlds => self.list_worlds(),
            Command::Place(sentence) => self.place(&sentence),
            Command::PaneHide(block_name) => self.pane_hide(&block_name),
            Command::PaneSize(text) => self.pane_size(&text),
            Command::BlockRename(text) => self.block_rename(&text),
            Command::Output(text) => self.output(&text),
            Command::EditorSet(text) => self.editor_set(&text),
            Command::Quiet(text) => self.quiet(text.as_deref()),
            Command::PaneNext => self.pane_next(),
            Command::PaneFront(Front { stack, shown }) => {
                self.layouts.bring_to_front(stack, shown);
            }
            Command::LayoutUse(name) => self.layout_use(&name),
            Command::LayoutSave(name) => self.layout_save(&name),
            Command::LayoutList => self.outbox.effect(Effect::ListLayouts { next: None }),
            Command::LayoutNext => self.layout_next(),
            Command::LayoutPlan => self.layout_plan(),
            Command::LayoutInsert(text) => self.layout_insert(&text),
            Command::LayoutDelete(line) => self.layout_delete(&line),
            Command::LayoutEdit(text) => self.layout_edit(&text),
            Command::LayoutUseWorld(name) => self.world_layout(Some(&name)),
            Command::LayoutForget => self.world_layout(None),
            Command::TabNext(name) => {
                self.tab_step(seen, name.as_deref(), "pane-tab-next", true);
            }
            Command::TabPrev(name) => {
                self.tab_step(seen, name.as_deref(), "pane-tab-prev", false);
            }
            Command::TabFront(TabFront { block, tab }) => self.tab_front(&block, tab),
            Command::TabSend(text) => self.tab_send(seen, &text),
        }
    }

    /// Makes current the world after the one that the client showed as the current world, in the
    /// order that it showed, or with `forward` off to the one before it. The order goes over its
    /// end. The step skips a world that left the list, but it starts at the shown one also if that
    /// one left.
    fn move_focus(&mut self, seen: &Seen, forward: bool) {
        let Some(start) = seen
            .focus
            .and_then(|focus| seen.worlds.iter().position(|world| *world == focus))
        else {
            return;
        };
        let (before, after) = (&seen.worlds[..start], &seen.worlds[start + 1..]);
        let shown = |world: &WorldId| self.session.find_shown(*world);
        let next = if forward {
            after.iter().chain(before).find_map(shown)
        } else {
            let mut back = before.iter().rev().chain(after.iter().rev());
            back.find_map(shown)
        };
        if let Some(index) = next {
            self.set_focus(index);
        }
    }

    /// Makes current the world at `place`, from 1, of the list that the client showed.
    fn focus_place(&mut self, seen: &Seen, place: u8) {
        let place = usize::from(place).checked_sub(1);
        let Some(world) = place.and_then(|place| seen.worlds.get(place)).copied() else {
            return;
        };
        match self.session.find_shown(world) {
            Some(index) => self.set_focus(index),
            None => self.hint(Level::Warning, &self.not_shown(world)),
        }
    }

    fn focus(&mut self, world: &str) {
        if self.session.first_list() {
            self.hint(
                Level::Warning,
                "the worlds are not listed yet, so the current world does not change",
            );
            return;
        }
        match self.session.find_named(world) {
            Some(index) => self.set_focus(index),
            None => self.hint(Level::Warning, &unknown_world(world)),
        }
    }

    /// Makes the call `effect` of the entry `name` on `world`, by default the world that the client
    /// showed as the current world. With no such world, a notice says so and no call goes.
    fn world_call(
        &mut self,
        seen: &Seen,
        world: Option<String>,
        name: &str,
        effect: fn(NamedWorld) -> Effect,
    ) {
        let index = match (world, seen.focus) {
            (Some(world), _) => {
                let index = self.session.find_named(&world);
                index.ok_or_else(|| unknown_world(&world))
            }
            (None, Some(focus)) => {
                let index = self.session.find_shown(focus);
                index.ok_or_else(|| self.not_shown(focus))
            }
            (None, None) => Err(needs_world(name)),
        };
        match index {
            Ok(index) => {
                let world = self.session.at(index).named().clone();
                self.outbox.effect(effect(world));
            }
            Err(reason) => self.hint(Level::Warning, &reason),
        }
    }
}
