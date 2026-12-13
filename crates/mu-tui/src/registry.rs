//! The registry: one table of the entries that the player can run. A key of the keymap and a
//! client command both choose an entry, and [`update`](crate::update) builds its [`Action`].

use mu_config::layout::Side;
use mu_config::{Contexts, EntryName, KeyContext};

use crate::modal::ModalMove;
use crate::model::Model;
use crate::update::{Action, ArrangeAct};

/// The kind of value that an argument takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgKind {
    /// The id of a world, such as `alpha/aria`.
    World,
    /// Free text, such as a placement sentence.
    Text,
    /// The id of a block of the layout on the screen.
    Block,
    /// The name of a layout.
    Layout,
}

impl ArgKind {
    /// The word for a value of this kind in help and in hints, such as `world`.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::World => "world",
            Self::Text => "text",
            Self::Block => "block id",
            Self::Layout => "layout name",
        }
    }
}

/// The argument of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arg {
    /// The kind of its value.
    pub kind: ArgKind,
    /// Whether the entry refuses to run without it.
    pub required: bool,
}

/// The group of an entry: the heading that the help lists it under. The order of the values is
/// the order of the headings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// The text of the pose editor.
    Editor,
    /// The history of sends.
    History,
    /// The scroll of a pane.
    Scroll,
    /// The world and the editor in focus.
    Focus,
    /// The connection of a world.
    Worlds,
    /// The blocks on the screen.
    Panes,
    /// The layouts, and the start of arrange mode.
    Layouts,
    /// The keys of arrange mode.
    Arrange,
    /// The keys of an open modal.
    Modal,
    /// The client itself.
    Client,
}

impl Group {
    /// Every group, in the order of the headings.
    pub const ALL: [Self; 10] = [
        Self::Editor,
        Self::History,
        Self::Scroll,
        Self::Focus,
        Self::Worlds,
        Self::Panes,
        Self::Layouts,
        Self::Arrange,
        Self::Modal,
        Self::Client,
    ];

    /// The heading of the group.
    #[must_use]
    pub const fn heading(self) -> &'static str {
        match self {
            Self::Editor => "Editor",
            Self::History => "History",
            Self::Scroll => "Scroll",
            Self::Focus => "Focus",
            Self::Worlds => "Worlds",
            Self::Panes => "Panes",
            Self::Layouts => "Layouts",
            Self::Arrange => "Arrange",
            Self::Modal => "Modal",
            Self::Client => "Client",
        }
    }
}

/// One thing that the player can run.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The group that the help lists it under.
    pub group: Group,
    /// The name, in lowercase words joined with `-`.
    pub name: &'static str,
    /// What the entry does, in one line.
    pub description: &'static str,
    /// The argument, or `None` for an entry that takes none.
    pub arg: Option<Arg>,
    /// Whether the entry acts on the text of the pose editor. Such an entry does not run as a
    /// command, because the command is that text. `ignore` has it too, so `/ignore` is no
    /// command.
    pub edits: bool,
    /// The action of the entry with its argument.
    pub build: fn(Option<String>) -> Action,
}

impl Entry {
    /// The key contexts in which the entry runs, from the entry table of `mu-config`.
    #[must_use]
    pub fn contexts(&self) -> Contexts {
        EntryName::named(self.name).map_or(Contexts::PANES, |entry| entry.contexts)
    }

    /// Whether the entry runs in `context`.
    #[must_use]
    pub fn runs_in(&self, context: KeyContext) -> bool {
        self.contexts().has(context)
    }
}

/// The place of an entry in [`ENTRIES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntryId(usize);

impl EntryId {
    /// The place of the entry in the table, from 0.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }

    /// The entry at this place.
    #[must_use]
    pub fn entry(self) -> &'static Entry {
        &ENTRIES[self.0]
    }

    /// The id of the entry named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        ENTRIES
            .iter()
            .position(|entry| entry.name == name)
            .map(Self)
    }

    /// The ids of every entry, in the order of the table.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..ENTRIES.len()).map(Self)
    }

    /// The id of the entry named `name`, for a name of the table.
    pub(crate) fn of(name: &str) -> Self {
        Self::named(name).unwrap_or_else(|| panic!("no entry is named {name}"))
    }
}

/// An entry that takes no argument.
const fn plain(
    group: Group,
    name: &'static str,
    description: &'static str,
    edits: bool,
    build: fn(Option<String>) -> Action,
) -> Entry {
    Entry {
        group,
        name,
        description,
        arg: None,
        edits,
        build,
    }
}

/// The entry `focus-<n>` for the place `n` of the top row.
macro_rules! focus_place {
    ($n:literal) => {
        plain(
            Group::Focus,
            concat!("focus-", $n),
            concat!("give the focus to world ", $n, " of the top row"),
            false,
            |_| Action::FocusIndex($n),
        )
    };
}

/// The entry that picks the block of slot `$n` in arrange mode.
macro_rules! arrange_pick {
    ($n:literal) => {
        plain(
            Group::Arrange,
            concat!("arrange-pick-", $n),
            concat!(
                "pick block ",
                $n,
                " of the screen, or name it as the second block"
            ),
            false,
            |_| Action::ArrangeStep(ArrangeAct::Pick($n)),
        )
    };
}

/// An entry that takes an argument of `kind`.
const fn with_arg(
    group: Group,
    name: &'static str,
    description: &'static str,
    kind: ArgKind,
    required: bool,
    build: fn(Option<String>) -> Action,
) -> Entry {
    Entry {
        group,
        name,
        description,
        arg: Some(Arg { kind, required }),
        edits: false,
        build,
    }
}

/// An entry that takes a world, the world in focus if `required` is false and no world is given.
const fn on_world(
    group: Group,
    name: &'static str,
    description: &'static str,
    required: bool,
    build: fn(Option<String>) -> Action,
) -> Entry {
    Entry {
        group,
        name,
        description,
        arg: Some(Arg {
            kind: ArgKind::World,
            required,
        }),
        edits: false,
        build,
    }
}

/// Every entry. The list of commands shows them in this order, and the help in this order
/// inside each group.
pub static ENTRIES: &[Entry] = &[
    plain(
        Group::Editor,
        "send",
        "send the text of the editor as one line",
        true,
        |_| Action::Submit,
    ),
    plain(
        Group::Editor,
        "send-lines",
        "send each line of the editor as its own line",
        true,
        |_| Action::SubmitLines,
    ),
    plain(
        Group::Editor,
        "newline",
        "insert a line break",
        true,
        |_| Action::Newline,
    ),
    plain(
        Group::Editor,
        "join-lines",
        "join the lines with the line break of the world",
        true,
        |_| Action::JoinLines,
    ),
    plain(
        Group::Editor,
        "delete-to-line-start",
        "delete from the start of the line to the cursor",
        true,
        |_| Action::DeleteToLineStart,
    ),
    plain(Group::Editor, "undo", "undo the last edit", true, |_| {
        Action::Undo
    }),
    plain(
        Group::Editor,
        "redo",
        "bring back the edit that undo removed",
        true,
        |_| Action::Redo,
    ),
    plain(
        Group::Editor,
        "complete",
        "in a command or a list of names, put the best match in place of the word under the cursor",
        true,
        |_| Action::Complete,
    ),
    plain(
        Group::Editor,
        "complete-next",
        "in a command or a list of names, show the next match as the ghost text",
        true,
        |_| Action::CompleteNext,
    ),
    plain(
        Group::Editor,
        "complete-menu",
        "in a command or a list of names, open the menu of the matches next to the editor",
        true,
        |_| Action::CompleteMenu,
    ),
    plain(Group::Editor, "ignore", "do nothing", true, |_| {
        Action::Ignore
    }),
    plain(
        Group::History,
        "history-prev",
        "on the first line, put the previous entry of the history in the editor",
        true,
        |_| Action::HistoryPrev,
    ),
    plain(
        Group::History,
        "history-next",
        "on the last line, put the next entry of the history, or the draft, in the editor",
        true,
        |_| Action::HistoryNext,
    ),
    plain(
        Group::History,
        "history-search",
        "search the history of the world, and put the selected text in the editor",
        true,
        |_| Action::HistorySearch,
    ),
    plain(
        Group::Scroll,
        "scroll-page-up",
        "scroll the pane back one page",
        false,
        |_| Action::ScrollPage(-1),
    ),
    plain(
        Group::Scroll,
        "scroll-page-down",
        "scroll the pane forward one page",
        false,
        |_| Action::ScrollPage(1),
    ),
    plain(
        Group::Scroll,
        "scroll-up",
        "scroll the pane back three rows",
        false,
        |_| Action::ScrollRows(-3),
    ),
    plain(
        Group::Scroll,
        "scroll-down",
        "scroll the pane forward three rows",
        false,
        |_| Action::ScrollRows(3),
    ),
    plain(
        Group::Scroll,
        "scroll-top",
        "scroll the pane to its oldest line",
        false,
        |_| Action::ScrollTop,
    ),
    plain(
        Group::Scroll,
        "scroll-bottom",
        "return the pane to the bottom",
        false,
        |_| Action::ScrollBottom,
    ),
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
        Group::Client,
        "alert-dismiss",
        "remove the alert bar of a warning or an error",
        false,
        |_| Action::AlertDismiss,
    ),
    plain(
        Group::Focus,
        "focus-next",
        "give the focus to the next world",
        false,
        |_| Action::FocusNext,
    ),
    plain(
        Group::Focus,
        "focus-prev",
        "give the focus to the previous world",
        false,
        |_| Action::FocusPrev,
    ),
    plain(
        Group::Focus,
        "editor-next",
        "give the input focus to the next editor",
        false,
        |_| Action::EditorNext,
    ),
    on_world(
        Group::Focus,
        "focus",
        "give the focus to a world",
        true,
        |world| Action::Focus(world.unwrap_or_default()),
    ),
    on_world(
        Group::Worlds,
        "connect",
        "connect a world, the world in focus by default",
        false,
        Action::Connect,
    ),
    on_world(
        Group::Worlds,
        "disconnect",
        "disconnect a world, the world in focus by default",
        false,
        Action::Disconnect,
    ),
    on_world(
        Group::Worlds,
        "refresh-player-names",
        "ask a game for its players, the world in focus by default",
        false,
        Action::RefreshPlayerNames,
    ),
    with_arg(
        Group::Panes,
        "place",
        "put a block on the screen with a sentence, such as: tabs at top",
        ArgKind::Text,
        true,
        |text| Action::Place(text.unwrap_or_default()),
    ),
    with_arg(
        Group::Panes,
        "pane-hide",
        "take a block off the screen",
        ArgKind::Block,
        true,
        |id| Action::PaneHide(id.unwrap_or_default()),
    ),
    with_arg(
        Group::Panes,
        "pane-size",
        "set the size of a block: its id, then 30%, 12, max 3 or fill",
        ArgKind::Text,
        true,
        |text| Action::PaneSize(text.unwrap_or_default()),
    ),
    with_arg(
        Group::Panes,
        "output",
        "the streams of an output: its id, then show, omit or worlds",
        ArgKind::Text,
        true,
        |text| Action::Output(text.unwrap_or_default()),
    ),
    with_arg(
        Group::Panes,
        "quiet",
        "show or set the quiet streams of the layout, - for none",
        ArgKind::Text,
        false,
        Action::Quiet,
    ),
    plain(
        Group::Panes,
        "pane-next",
        "show the next block of a stack",
        false,
        |_| Action::PaneNext,
    ),
    with_arg(
        Group::Layouts,
        "layout-use",
        "set the layout of this device",
        ArgKind::Layout,
        true,
        |name| Action::LayoutUse(name.unwrap_or_default()),
    ),
    with_arg(
        Group::Layouts,
        "layout-save",
        "save the layout on the screen under a name",
        ArgKind::Text,
        true,
        |name| Action::LayoutSave(name.unwrap_or_default()),
    ),
    plain(
        Group::Layouts,
        "layout-list",
        "show the name of each layout",
        false,
        |_| Action::LayoutList,
    ),
    plain(
        Group::Layouts,
        "layout-next",
        "use the next layout in the order of the names",
        false,
        |_| Action::LayoutNext,
    ),
    plain(
        Group::Layouts,
        "layout-plan",
        "show the numbered lines of the layout on the screen",
        false,
        |_| Action::LayoutPlan,
    ),
    with_arg(
        Group::Layouts,
        "layout-insert",
        "put a line into the plan: its number, then a sentence",
        ArgKind::Text,
        true,
        |text| Action::LayoutInsert(text.unwrap_or_default()),
    ),
    with_arg(
        Group::Layouts,
        "layout-delete",
        "remove a line of the plan, by its number or the id of its block",
        ArgKind::Text,
        true,
        |line| Action::LayoutDelete(line.unwrap_or_default()),
    ),
    with_arg(
        Group::Layouts,
        "layout-edit",
        "replace a line of the plan: its number or id, then a sentence",
        ArgKind::Text,
        true,
        |text| Action::LayoutEdit(text.unwrap_or_default()),
    ),
    with_arg(
        Group::Layouts,
        "layout-here",
        "set the layout of the world in focus, or remove it with no name",
        ArgKind::Layout,
        false,
        Action::LayoutHere,
    ),
    plain(
        Group::Layouts,
        "arrange",
        "arrange the blocks of the screen with keys or the mouse",
        false,
        |_| Action::Arrange,
    ),
    plain(
        Group::Arrange,
        "arrange-save",
        "leave arrange mode and save the layout",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Save),
    ),
    plain(
        Group::Arrange,
        "arrange-cancel",
        "drop the pick, or leave arrange mode and restore the layout",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Cancel),
    ),
    arrange_pick!(1),
    arrange_pick!(2),
    arrange_pick!(3),
    arrange_pick!(4),
    arrange_pick!(5),
    arrange_pick!(6),
    arrange_pick!(7),
    arrange_pick!(8),
    arrange_pick!(9),
    arrange_pick!(10),
    arrange_pick!(11),
    arrange_pick!(12),
    arrange_pick!(13),
    arrange_pick!(14),
    arrange_pick!(15),
    arrange_pick!(16),
    arrange_pick!(17),
    arrange_pick!(18),
    arrange_pick!(19),
    arrange_pick!(20),
    arrange_pick!(21),
    arrange_pick!(22),
    arrange_pick!(23),
    arrange_pick!(24),
    arrange_pick!(25),
    arrange_pick!(26),
    plain(
        Group::Arrange,
        "arrange-above",
        "place the pick above the second block",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Place(Side::Above)),
    ),
    plain(
        Group::Arrange,
        "arrange-below",
        "place the pick below the second block",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Place(Side::Below)),
    ),
    plain(
        Group::Arrange,
        "arrange-left",
        "place the pick left of the second block",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Place(Side::Left)),
    ),
    plain(
        Group::Arrange,
        "arrange-right",
        "place the pick right of the second block",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Place(Side::Right)),
    ),
    plain(
        Group::Arrange,
        "arrange-stack",
        "stack the pick with the second block",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Stack),
    ),
    plain(
        Group::Arrange,
        "arrange-grow",
        "make the pick larger by one step",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Grow),
    ),
    plain(
        Group::Arrange,
        "arrange-shrink",
        "make the pick smaller by one step",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Shrink),
    ),
    plain(
        Group::Arrange,
        "arrange-hide",
        "hide the pick",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Hide),
    ),
    plain(
        Group::Arrange,
        "arrange-add",
        "list the blocks that the layout can take, to pick one",
        false,
        |_| Action::ArrangeStep(ArrangeAct::Add),
    ),
    plain(
        Group::Modal,
        "modal-close",
        "close the modal, or go back to the list",
        false,
        |_| Action::ModalClose,
    ),
    plain(
        Group::Modal,
        "modal-up",
        "move the selection back one row",
        false,
        |_| Action::ModalScroll(ModalMove::Lines(-1)),
    ),
    plain(
        Group::Modal,
        "modal-down",
        "move the selection forward one row",
        false,
        |_| Action::ModalScroll(ModalMove::Lines(1)),
    ),
    plain(
        Group::Modal,
        "modal-page-up",
        "move the selection back one page",
        false,
        |_| Action::ModalScroll(ModalMove::Pages(-1)),
    ),
    plain(
        Group::Modal,
        "modal-page-down",
        "move the selection forward one page",
        false,
        |_| Action::ModalScroll(ModalMove::Pages(1)),
    ),
    plain(
        Group::Modal,
        "modal-top",
        "move the selection to the first row",
        false,
        |_| Action::ModalScroll(ModalMove::Top),
    ),
    plain(
        Group::Modal,
        "modal-bottom",
        "move the selection to the last row",
        false,
        |_| Action::ModalScroll(ModalMove::Bottom),
    ),
    plain(
        Group::Modal,
        "modal-run",
        "open the page of the selected entry in the help, or run it in the list of commands",
        false,
        |_| Action::ModalRun,
    ),
    plain(
        Group::Modal,
        "modal-erase",
        "remove the last character of the filter",
        false,
        |_| Action::ModalErase,
    ),
    plain(
        Group::Client,
        "leader",
        "wait for the next keys of a leader sequence",
        false,
        |_| Action::Leader,
    ),
    plain(
        Group::Client,
        "help",
        "open or close the help",
        false,
        |_| Action::Help,
    ),
    plain(
        Group::Client,
        "commands",
        "open or close the list of commands, to run one",
        false,
        |_| Action::Palette,
    ),
    plain(
        Group::Client,
        "quit",
        "leave the client; a second quit drops the lines not sent yet",
        false,
        |_| Action::Quit,
    ),
];

/// The values that an argument of `kind` can take now. For [`ArgKind::World`] they are the
/// worlds in the order of the top row. For [`ArgKind::Block`] they are the ids of the plan, and
/// for [`ArgKind::Layout`] the names of the last list of the layouts. Free text has none.
#[must_use]
pub fn candidates(model: &Model, kind: ArgKind) -> Vec<String> {
    match kind {
        ArgKind::World => model.world_ids().into_iter().map(str::to_owned).collect(),
        ArgKind::Text => Vec::new(),
        ArgKind::Block => model
            .layout()
            .steps()
            .iter()
            .map(|step| step.id.to_string())
            .collect(),
        ArgKind::Layout => model.layout_names().to_vec(),
    }
}
