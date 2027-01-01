//! The registry: one table of the entries that the player can run. A key of the keymap and a
//! client command both choose an entry, and [`update`](crate::update) runs its [`Action`]. The
//! entries that each client has come from `mu-model`, and the core runs them.

use mu_config::layout::Side;
use mu_config::{Contexts, EntryName, KeyContext};
use mu_model::{ALL_WORLDS, Arg, ArgKind, Command, EntryInfo, SHARED_ENTRIES, SharedEntry, Toward};

use crate::arrange::Slot;
use crate::modal::ModalMove;
use crate::model::Model;
use crate::update::{Action, ArrangeAct};

/// The group of an entry: the heading that the help lists it under. The order of the values is
/// the order of the headings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// The text of the pose editor, its send, its drafts and the editor that takes the keys.
    Editor,
    /// The completion of a command or a name.
    Completion,
    /// The history of sends.
    History,
    /// The scroll of a pane, and the pane that has the scroll keys. After a typed entry of this
    /// group, Enter does not return the pane of the world to the bottom.
    Scroll,
    /// The search view.
    Search,
    /// The current world, the connection of a world and the players of its game.
    Worlds,
    /// The blocks and the panes on the screen.
    Blocks,
    /// The layouts, their plans and their quiet streams.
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
    pub const ALL: [Self; 11] = [
        Self::Editor,
        Self::Completion,
        Self::History,
        Self::Scroll,
        Self::Search,
        Self::Worlds,
        Self::Blocks,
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
            Self::Completion => "Completion",
            Self::History => "History",
            Self::Scroll => "Scroll",
            Self::Search => "Search",
            Self::Worlds => "Worlds",
            Self::Blocks => "Blocks",
            Self::Layouts => "Layouts",
            Self::Arrange => "Arrange",
            Self::Modal => "Modal",
            Self::Client => "Client",
        }
    }
}

/// One thing that the player can run.
#[derive(Clone, Debug)]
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
    /// command, because the command is that text.
    pub edits: bool,
    /// What makes the action of the entry.
    build: Build,
}

/// What makes the action of an entry.
#[derive(Clone, Debug)]
enum Build {
    /// The action of an entry that only this client has.
    Own(Action),
    /// The action of an entry that only this client has, from its argument.
    OwnWith(fn(Option<String>) -> Action),
    /// The command of an entry that each client has, from its argument.
    Shared(fn(Option<String>) -> Command),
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

    /// The action of the entry with the argument `arg`.
    #[must_use]
    pub fn action(&self, arg: Option<String>) -> Action {
        match &self.build {
            Build::Own(action) => action.clone(),
            Build::OwnWith(action) => action(arg),
            Build::Shared(command) => Action::Shared(command(arg)),
        }
    }

    /// Why the entry does not run as a command, or none for a command.
    #[must_use]
    pub fn no_command(&self) -> Option<&'static str> {
        if self.edits {
            Some("it edits the text")
        } else if self.runs_in(KeyContext::Panes) {
            None
        } else if self.runs_in(KeyContext::Arrange) {
            Some("it acts only in arrange mode")
        } else {
            Some("it acts only on an open modal")
        }
    }
}

/// Every entry as the core takes it, in the order of the table.
pub(crate) fn infos() -> Vec<EntryInfo> {
    let info = |entry: &Entry| EntryInfo {
        name: entry.name.to_owned(),
        arg: entry.arg,
        no_command: entry.no_command().map(str::to_owned),
    };
    ENTRIES.iter().map(info).collect()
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

/// An entry of this client alone, which takes no argument.
const fn plain(
    group: Group,
    name: &'static str,
    description: &'static str,
    edits: bool,
    action: Action,
) -> Entry {
    Entry {
        group,
        name,
        description,
        arg: None,
        edits,
        build: Build::Own(action),
    }
}

/// The entry `name` that each client has, from the table of `mu-model`. With no such entry, the
/// build of the table fails.
const fn shared(group: Group, name: &str) -> Entry {
    let mut at = 0;
    while !same(SHARED_ENTRIES[at].name, name) {
        at += 1;
    }
    let SharedEntry {
        name,
        description,
        arg,
        command,
    } = SHARED_ENTRIES[at];
    Entry {
        group,
        name,
        description,
        arg,
        edits: false,
        build: Build::Shared(command),
    }
}

/// Whether two names are the same. The comparison of two `str` is not `const`.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// The slot `number` of a pick entry. The build fails for a number that no slot has.
const fn slot(number: u8) -> Slot {
    match Slot::new(number) {
        Some(slot) => slot,
        None => panic!("a pick entry names a number that no slot has"),
    }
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
            Action::ArrangeStep(ArrangeAct::Pick(slot($n))),
        )
    };
}

/// Every entry. The list of commands shows them in this order, and the help in this order
/// inside each group.
pub static ENTRIES: &[Entry] = &[
    plain(
        Group::Editor,
        "editor-send",
        "send the text of the editor as one line",
        true,
        Action::Submit,
    ),
    plain(
        Group::Editor,
        "editor-send-lines",
        "send each line of the editor as its own line",
        true,
        Action::SubmitLines,
    ),
    shared(Group::Editor, "editor-send-stop"),
    plain(
        Group::Editor,
        "editor-newline",
        "insert a line break",
        true,
        Action::Newline,
    ),
    plain(
        Group::Editor,
        "editor-join-lines",
        "join the lines with the line break of the world",
        true,
        Action::JoinLines,
    ),
    plain(
        Group::Editor,
        "editor-delete-to-start",
        "delete from the start of the line to the cursor",
        true,
        Action::DeleteToLineStart,
    ),
    plain(
        Group::Editor,
        "editor-undo",
        "undo the last edit",
        true,
        Action::Undo,
    ),
    plain(
        Group::Editor,
        "editor-redo",
        "bring back the edit that undo removed",
        true,
        Action::Redo,
    ),
    plain(
        Group::Editor,
        "editor-next",
        "give the input focus to the next editor",
        false,
        Action::EditorNext,
    ),
    shared(Group::Editor, "editor-set"),
    Entry {
        group: Group::Editor,
        name: "draft-list",
        description: "list the drafts of the world or of all worlds, to pull one into the editor",
        arg: Some(Arg {
            kind: ArgKind::WorldOrAll,
            required: false,
        }),
        edits: false,
        build: Build::OwnWith(Action::Drafts),
    },
    plain(
        Group::Editor,
        "draft-next-world",
        "in the list of the drafts, show the drafts of the next world, or of all worlds",
        false,
        Action::DraftNextWorld,
    ),
    plain(
        Group::Editor,
        "draft-delete",
        "in the list of the drafts, ask whether to delete the selected draft",
        false,
        Action::DraftDelete,
    ),
    plain(
        Group::Completion,
        "completion-accept",
        "in a command or a list of names, put the best match in place of the word under the cursor",
        true,
        Action::Complete,
    ),
    plain(
        Group::Completion,
        "completion-next",
        "in a command or a list of names, show the next match as the ghost text",
        true,
        Action::CompleteNext,
    ),
    plain(
        Group::Completion,
        "completion-menu",
        "in a command or a list of names, open the menu of the matches next to the editor",
        true,
        Action::CompleteMenu,
    ),
    plain(
        Group::History,
        "history-prev",
        "on the first line, put the previous entry of the history in the editor",
        true,
        Action::HistoryPrev,
    ),
    plain(
        Group::History,
        "history-next",
        "on the last line, put the next entry of the history, or the draft, in the editor",
        true,
        Action::HistoryNext,
    ),
    plain(
        Group::History,
        "history-search",
        "search the history of the world, and put the selected text in the editor",
        true,
        Action::HistorySearch,
    ),
    plain(
        Group::Scroll,
        "scroll-page-up",
        "scroll the pane back one page",
        false,
        Action::ScrollPage(-1),
    ),
    plain(
        Group::Scroll,
        "scroll-page-down",
        "scroll the pane forward one page",
        false,
        Action::ScrollPage(1),
    ),
    plain(
        Group::Scroll,
        "scroll-up",
        "scroll the pane back three rows",
        false,
        Action::ScrollRows(-3),
    ),
    plain(
        Group::Scroll,
        "scroll-down",
        "scroll the pane forward three rows",
        false,
        Action::ScrollRows(3),
    ),
    plain(
        Group::Scroll,
        "scroll-top",
        "scroll the pane to its oldest line",
        false,
        Action::ScrollTop,
    ),
    plain(
        Group::Scroll,
        "scroll-bottom",
        "return the pane to the bottom",
        false,
        Action::ScrollBottom,
    ),
    plain(
        Group::Scroll,
        "scroll-next",
        "give the scroll keys to the next output pane",
        false,
        Action::ScrollNext,
    ),
    Entry {
        group: Group::Search,
        name: "search-open",
        description: "search the lines of the world in the journal, also of an earlier day",
        arg: Some(Arg {
            kind: ArgKind::Text,
            required: false,
        }),
        edits: false,
        build: Build::OwnWith(Action::Search),
    },
    Entry {
        group: Group::Search,
        name: "search-quote-open",
        description: "open the search view on the IC lines of the world, to send lines back to the game",
        arg: Some(Arg {
            kind: ArgKind::Text,
            required: false,
        }),
        edits: false,
        build: Build::OwnWith(Action::Quote),
    },
    plain(
        Group::Search,
        "search-kind-next",
        "in the search view, show the next kind: all lines, game lines, IC lines or sent lines",
        false,
        Action::SearchKinds,
    ),
    plain(
        Group::Search,
        "search-older",
        "in the search view, go to the next older line that matches the search text",
        false,
        Action::SearchFind(Toward::Older),
    ),
    plain(
        Group::Search,
        "search-newer",
        "in the search view, go to the next newer line that matches the search text",
        false,
        Action::SearchFind(Toward::Newer),
    ),
    plain(
        Group::Search,
        "search-mark",
        "in the search view, mark or unmark a line for a quote, or drop a row of the review step",
        false,
        Action::SearchMark,
    ),
    plain(
        Group::Search,
        "search-range",
        "in the search view, start a range of marks at the selected line, or keep the open range",
        false,
        Action::SearchRange,
    ),
    plain(
        Group::Search,
        "search-quote-preview",
        "in the search view, show the marked lines and what a quote of them sends, before it goes",
        false,
        Action::SearchQuote,
    ),
    shared(Group::Worlds, "world-next"),
    shared(Group::Worlds, "world-prev"),
    shared(Group::Worlds, "world-switch"),
    shared(Group::Worlds, "world-connect"),
    shared(Group::Worlds, "world-disconnect"),
    shared(Group::Worlds, "players-refresh"),
    shared(Group::Blocks, "block-place"),
    shared(Group::Blocks, "block-hide"),
    shared(Group::Blocks, "block-size"),
    shared(Group::Blocks, "block-rename"),
    shared(Group::Blocks, "pane-next"),
    shared(Group::Blocks, "pane-tab-next"),
    shared(Group::Blocks, "pane-tab-prev"),
    shared(Group::Blocks, "pane-tab-send"),
    shared(Group::Blocks, "output-set"),
    shared(Group::Layouts, "layout-use"),
    shared(Group::Layouts, "layout-save"),
    shared(Group::Layouts, "layout-list"),
    shared(Group::Layouts, "layout-next"),
    shared(Group::Layouts, "plan-show"),
    shared(Group::Layouts, "plan-insert"),
    shared(Group::Layouts, "plan-edit"),
    shared(Group::Layouts, "plan-delete"),
    shared(Group::Layouts, "layout-use-world"),
    shared(Group::Layouts, "layout-forget"),
    shared(Group::Layouts, "quiet-set"),
    plain(
        Group::Arrange,
        "arrange-start",
        "arrange the blocks of the screen with keys or the mouse",
        false,
        Action::Arrange,
    ),
    plain(
        Group::Arrange,
        "arrange-save",
        "leave arrange mode and save the layout",
        false,
        Action::ArrangeStep(ArrangeAct::Save),
    ),
    plain(
        Group::Arrange,
        "arrange-cancel",
        "drop the pick, or leave arrange mode and restore the layout",
        false,
        Action::ArrangeStep(ArrangeAct::Cancel),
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
        "place the pick above its neighbor, or above the second block",
        false,
        Action::ArrangeStep(ArrangeAct::Place(Side::Above)),
    ),
    plain(
        Group::Arrange,
        "arrange-below",
        "place the pick below its neighbor, or below the second block",
        false,
        Action::ArrangeStep(ArrangeAct::Place(Side::Below)),
    ),
    plain(
        Group::Arrange,
        "arrange-left",
        "place the pick left of its neighbor, or left of the second block",
        false,
        Action::ArrangeStep(ArrangeAct::Place(Side::Left)),
    ),
    plain(
        Group::Arrange,
        "arrange-right",
        "place the pick right of its neighbor, or right of the second block",
        false,
        Action::ArrangeStep(ArrangeAct::Place(Side::Right)),
    ),
    plain(
        Group::Arrange,
        "arrange-stack",
        "stack the pick with the second block",
        false,
        Action::ArrangeStep(ArrangeAct::Stack),
    ),
    plain(
        Group::Arrange,
        "arrange-grow",
        "make the pick larger by one step",
        false,
        Action::ArrangeStep(ArrangeAct::Grow),
    ),
    plain(
        Group::Arrange,
        "arrange-shrink",
        "make the pick smaller by one step",
        false,
        Action::ArrangeStep(ArrangeAct::Shrink),
    ),
    plain(
        Group::Arrange,
        "arrange-hide",
        "hide the pick",
        false,
        Action::ArrangeStep(ArrangeAct::Hide),
    ),
    plain(
        Group::Arrange,
        "arrange-add",
        "list the blocks that the layout can take, to pick one",
        false,
        Action::ArrangeStep(ArrangeAct::Add),
    ),
    plain(
        Group::Arrange,
        "arrange-rename",
        "give the pick another name",
        false,
        Action::ArrangeStep(ArrangeAct::Rename),
    ),
    plain(
        Group::Arrange,
        "arrange-show",
        "set the streams that the picked output shows",
        false,
        Action::ArrangeStep(ArrangeAct::Show),
    ),
    plain(
        Group::Arrange,
        "arrange-omit",
        "set the streams that the picked output leaves out",
        false,
        Action::ArrangeStep(ArrangeAct::Omit),
    ),
    plain(
        Group::Arrange,
        "arrange-list-unshown",
        "list the streams that no pane shows",
        false,
        Action::ArrangeStep(ArrangeAct::ListUnshown),
    ),
    plain(
        Group::Arrange,
        "arrange-save-as",
        "save the layout under another name",
        false,
        Action::ArrangeStep(ArrangeAct::SaveAs),
    ),
    plain(
        Group::Modal,
        "modal-close",
        "close the modal, or go back to the list",
        false,
        Action::ModalClose,
    ),
    plain(
        Group::Modal,
        "modal-up",
        "move the selection back one row",
        false,
        Action::ModalScroll(ModalMove::Lines(-1)),
    ),
    plain(
        Group::Modal,
        "modal-down",
        "move the selection forward one row",
        false,
        Action::ModalScroll(ModalMove::Lines(1)),
    ),
    plain(
        Group::Modal,
        "modal-page-up",
        "move the selection back one page",
        false,
        Action::ModalScroll(ModalMove::Pages(-1)),
    ),
    plain(
        Group::Modal,
        "modal-page-down",
        "move the selection forward one page",
        false,
        Action::ModalScroll(ModalMove::Pages(1)),
    ),
    plain(
        Group::Modal,
        "modal-top",
        "move the selection to the first row",
        false,
        Action::ModalScroll(ModalMove::Top),
    ),
    plain(
        Group::Modal,
        "modal-bottom",
        "move the selection to the last row",
        false,
        Action::ModalScroll(ModalMove::Bottom),
    ),
    plain(
        Group::Modal,
        "modal-run",
        "open the page of the selected entry in the help, or run it in the list of commands",
        false,
        Action::ModalRun,
    ),
    plain(
        Group::Modal,
        "modal-erase",
        "remove the last character of the filter",
        false,
        Action::ModalErase,
    ),
    shared(Group::Client, "alert-dismiss"),
    plain(
        Group::Client,
        "leader-start",
        "wait for the next keys of a leader sequence",
        false,
        Action::Leader,
    ),
    plain(
        Group::Client,
        "help-toggle",
        "open or close the help",
        false,
        Action::Help,
    ),
    plain(
        Group::Client,
        "commands-toggle",
        "open or close the list of commands, to run one",
        false,
        Action::Palette,
    ),
    plain(
        Group::Client,
        "client-quit",
        "leave the client; it asks first if a key runs it or a text is lost",
        false,
        Action::Quit,
    ),
];

/// The values that an argument of `kind` can take now. For [`ArgKind::World`] and
/// [`ArgKind::WorldOrPlace`] they are the names of the worlds in the order of the top row, and a
/// place is not in the list. For [`ArgKind::WorldOrAll`], [`ALL_WORLDS`] comes after them. For
/// [`ArgKind::Block`] they are the names of the blocks of the plan,
/// and for [`ArgKind::Layout`] the names of the last list of the layouts. Free text has none.
#[must_use]
pub fn candidates(model: &Model, kind: ArgKind) -> Vec<String> {
    match kind {
        ArgKind::World | ArgKind::WorldOrPlace => {
            model.world_names().into_iter().map(str::to_owned).collect()
        }
        ArgKind::WorldOrAll => model
            .world_names()
            .into_iter()
            .chain([ALL_WORLDS])
            .map(str::to_owned)
            .collect(),
        ArgKind::Text => Vec::new(),
        ArgKind::Block => model
            .layout()
            .steps()
            .iter()
            .map(|step| step.name.to_string())
            .collect(),
        ArgKind::Layout => model.layout_names().to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_shared_entry_is_in_the_table_once() {
        let mut names: Vec<&str> = ENTRIES
            .iter()
            .filter(|entry| matches!(entry.build, Build::Shared(_)))
            .map(|entry| entry.name)
            .collect();
        let mut shared: Vec<&str> = SHARED_ENTRIES.iter().map(|entry| entry.name).collect();
        names.sort_unstable();
        shared.sort_unstable();
        assert_eq!(names, shared);
    }
}
