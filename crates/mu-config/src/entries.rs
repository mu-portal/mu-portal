//! The names of the entries that a key can run, and the key context of each.

/// A key context: the set of keys that applies while the client is in one state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyContext {
    /// The panes, with no modal open. The table `[keys]` binds its keys.
    Panes,
    /// An open modal. The table `[keys.modal]` binds its keys.
    Modal,
    /// An open completion menu. The table `[keys.completion]` binds its keys.
    Completion,
    /// Arrange mode. The table `[keys.arrange]` binds its keys.
    Arrange,
    /// The confirm box of a quit. The table `[keys.confirm]` binds its keys.
    Confirm,
}

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Modal`].
pub const MODAL_TABLE: &str = "modal";

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Completion`].
pub const COMPLETION_TABLE: &str = "completion";

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Arrange`].
pub const ARRANGE_TABLE: &str = "arrange";

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Confirm`].
pub const CONFIRM_TABLE: &str = "confirm";

/// The count of the pick slots of arrange mode. The entries [`PICK_PREFIX`] and a number from 1
/// to this count pick the blocks of the screen.
pub const PICK_SLOTS: u8 = 26;

/// The start of the name of a pick entry. The number of its slot follows.
pub const PICK_PREFIX: &str = "arrange-pick-";

impl KeyContext {
    /// Every key context, in the order of the tables in `[keys]`.
    pub const ALL: [Self; 5] = [
        Self::Panes,
        Self::Modal,
        Self::Completion,
        Self::Arrange,
        Self::Confirm,
    ];

    /// The name of the table of the context in `[keys]`. None for the panes, whose keys are in
    /// `[keys]` itself.
    #[must_use]
    pub const fn name(self) -> Option<&'static str> {
        match self {
            Self::Panes => None,
            Self::Modal => Some(MODAL_TABLE),
            Self::Completion => Some(COMPLETION_TABLE),
            Self::Arrange => Some(ARRANGE_TABLE),
            Self::Confirm => Some(CONFIRM_TABLE),
        }
    }

    /// The path of the table of the context, such as `keys.modal`.
    #[must_use]
    pub fn table(self) -> String {
        self.name().map_or_else(
            || crate::KEYS_TABLE.to_owned(),
            |name| crate::keyed_path(crate::KEYS_TABLE, name),
        )
    }

    /// The path of the binding of `key` in the table of the context, such as `keys.modal.esc`.
    #[must_use]
    pub fn path(self, key: &str) -> String {
        crate::keyed_path(&self.table(), key)
    }

    const fn bit(self) -> u8 {
        match self {
            Self::Panes => 1,
            Self::Modal => 1 << 1,
            Self::Completion => 1 << 2,
            Self::Arrange => 1 << 3,
            Self::Confirm => 1 << 4,
        }
    }
}

/// The set of key contexts in which an entry runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contexts(u8);

impl Contexts {
    /// Only the panes.
    pub const PANES: Self = Self::of(KeyContext::Panes);
    /// Only a modal.
    pub const MODAL: Self = Self::of(KeyContext::Modal);
    /// Only the completion menu.
    pub const COMPLETION: Self = Self::of(KeyContext::Completion);
    /// Only arrange mode.
    pub const ARRANGE: Self = Self::of(KeyContext::Arrange);
    /// Only the confirm box of a quit.
    pub const CONFIRM: Self = Self::of(KeyContext::Confirm);
    /// Every key context in which a quit can start: each one but the confirm box.
    pub const QUIT: Self = Self::PANES
        .union(Self::MODAL)
        .union(Self::COMPLETION)
        .union(Self::ARRANGE);

    /// The set of `context` alone.
    #[must_use]
    pub const fn of(context: KeyContext) -> Self {
        Self(context.bit())
    }

    /// The contexts of `self` and of `other`.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether the entry runs in `context`.
    #[must_use]
    pub const fn has(self, context: KeyContext) -> bool {
        self.0 & context.bit() != 0
    }
}

/// How an entry uses an argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgUse {
    /// The entry takes no argument.
    None,
    /// The entry takes an argument, and also runs with none.
    Optional,
    /// The entry refuses to run without an argument.
    Required,
}

/// The name of one entry, how it uses an argument, and its key contexts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryName {
    /// The name, in lowercase words joined with `-`.
    pub name: &'static str,
    /// Whether a binding gives the entry an argument, and whether it must.
    pub arg: ArgUse,
    /// The key contexts in which a key can run it.
    pub contexts: Contexts,
}

const fn plain(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::None,
        contexts: Contexts::PANES,
    }
}

const fn needs(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::Required,
        contexts: Contexts::PANES,
    }
}

const fn takes(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::Optional,
        contexts: Contexts::PANES,
    }
}

const fn modal(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::None,
        contexts: Contexts::MODAL,
    }
}

const fn menu(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::None,
        contexts: Contexts::MODAL.union(Contexts::COMPLETION),
    }
}

const fn answer(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::None,
        contexts: Contexts::MODAL
            .union(Contexts::COMPLETION)
            .union(Contexts::CONFIRM),
    }
}

const fn arrange(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::None,
        contexts: Contexts::ARRANGE,
    }
}

const fn both(name: &'static str) -> EntryName {
    EntryName {
        name,
        arg: ArgUse::None,
        contexts: Contexts::PANES.union(Contexts::MODAL),
    }
}

/// Every entry of the terminal client, in the order of its registry.
pub const ENTRY_NAMES: &[EntryName] = &[
    plain("editor-send"),
    plain("editor-send-lines"),
    plain("editor-send-stop"),
    plain("editor-newline"),
    plain("editor-join-lines"),
    plain("editor-delete-to-start"),
    EntryName {
        name: "editor-undo",
        arg: ArgUse::None,
        contexts: Contexts::PANES.union(Contexts::ARRANGE),
    },
    plain("editor-redo"),
    plain("editor-next"),
    needs("editor-set"),
    takes("draft-list"),
    modal("draft-next-world"),
    modal("draft-delete"),
    plain("completion-accept"),
    plain("completion-next"),
    plain("completion-menu"),
    plain("history-prev"),
    plain("history-next"),
    plain("history-search"),
    plain("scroll-page-up"),
    plain("scroll-page-down"),
    plain("scroll-up"),
    plain("scroll-down"),
    plain("scroll-top"),
    plain("scroll-bottom"),
    plain("scroll-next"),
    takes("search-open"),
    takes("search-quote-open"),
    modal("search-kind-next"),
    modal("search-older"),
    modal("search-newer"),
    modal("search-mark"),
    modal("search-range"),
    modal("search-quote-preview"),
    plain("world-next"),
    plain("world-prev"),
    needs("world-switch"),
    takes("world-connect"),
    takes("world-disconnect"),
    takes("players-refresh"),
    needs("block-place"),
    needs("block-hide"),
    needs("block-size"),
    needs("block-rename"),
    plain("pane-next"),
    takes("pane-tab-next"),
    takes("pane-tab-prev"),
    takes("pane-tab-send"),
    needs("output-set"),
    needs("layout-use"),
    needs("layout-save"),
    plain("layout-list"),
    plain("layout-next"),
    plain("plan-show"),
    needs("plan-insert"),
    needs("plan-edit"),
    needs("plan-delete"),
    needs("layout-use-world"),
    plain("layout-forget"),
    takes("quiet-set"),
    plain("arrange-start"),
    arrange("arrange-save"),
    arrange("arrange-cancel"),
    arrange("arrange-pick-1"),
    arrange("arrange-pick-2"),
    arrange("arrange-pick-3"),
    arrange("arrange-pick-4"),
    arrange("arrange-pick-5"),
    arrange("arrange-pick-6"),
    arrange("arrange-pick-7"),
    arrange("arrange-pick-8"),
    arrange("arrange-pick-9"),
    arrange("arrange-pick-10"),
    arrange("arrange-pick-11"),
    arrange("arrange-pick-12"),
    arrange("arrange-pick-13"),
    arrange("arrange-pick-14"),
    arrange("arrange-pick-15"),
    arrange("arrange-pick-16"),
    arrange("arrange-pick-17"),
    arrange("arrange-pick-18"),
    arrange("arrange-pick-19"),
    arrange("arrange-pick-20"),
    arrange("arrange-pick-21"),
    arrange("arrange-pick-22"),
    arrange("arrange-pick-23"),
    arrange("arrange-pick-24"),
    arrange("arrange-pick-25"),
    arrange("arrange-pick-26"),
    arrange("arrange-above"),
    arrange("arrange-below"),
    arrange("arrange-left"),
    arrange("arrange-right"),
    arrange("arrange-stack"),
    arrange("arrange-grow"),
    arrange("arrange-shrink"),
    arrange("arrange-hide"),
    arrange("arrange-add"),
    arrange("arrange-rename"),
    arrange("arrange-show"),
    arrange("arrange-omit"),
    arrange("arrange-list-unshown"),
    arrange("arrange-save-as"),
    answer("modal-close"),
    menu("modal-up"),
    menu("modal-down"),
    modal("modal-page-up"),
    modal("modal-page-down"),
    modal("modal-top"),
    modal("modal-bottom"),
    answer("modal-run"),
    menu("modal-erase"),
    plain("alert-dismiss"),
    plain("leader-start"),
    both("help-toggle"),
    both("commands-toggle"),
    EntryName {
        name: "client-quit",
        arg: ArgUse::None,
        contexts: Contexts::QUIT,
    },
];

/// The entries whose argument is the name of a world. An argument of `world-switch` can also be the
/// place of a world, which is a number and so never a name.
pub const WORLD_ENTRIES: [&str; 4] = [
    "world-switch",
    "world-connect",
    "world-disconnect",
    "players-refresh",
];

/// The old name and the new name of each entry that the step `command-names` renames or
/// removes. A new name is `none`, an entry, or an old value of [`KEY_ARGUMENT_VALUES`]. The new
/// name `none` makes a key do nothing. No client reads it at run time, so an
/// old name in a layer is an unknown entry, and the layer is bad until `mu migrate --apply`
/// rewrites it.
pub const RENAMED_ENTRIES: &[(&str, &str)] = &[
    ("send", "editor-send"),
    ("send-lines", "editor-send-lines"),
    ("send-stop", "editor-send-stop"),
    ("newline", "editor-newline"),
    ("join-lines", "editor-join-lines"),
    ("delete-to-line-start", "editor-delete-to-start"),
    ("undo", "editor-undo"),
    ("redo", "editor-redo"),
    ("ignore", "none"),
    ("complete", "completion-accept"),
    ("complete-next", "completion-next"),
    ("complete-menu", "completion-menu"),
    ("search", "search-open"),
    ("quote", "search-quote-open"),
    ("search-kinds", "search-kind-next"),
    ("search-quote", "search-quote-preview"),
    ("search-worlds", "none"),
    ("focus-1", "world-switch-1"),
    ("focus-2", "world-switch-2"),
    ("focus-3", "world-switch-3"),
    ("focus-4", "world-switch-4"),
    ("focus-5", "world-switch-5"),
    ("focus-6", "world-switch-6"),
    ("focus-7", "world-switch-7"),
    ("focus-8", "world-switch-8"),
    ("focus-9", "world-switch-9"),
    ("focus-next", "world-next"),
    ("focus-prev", "world-prev"),
    ("focus", "world-switch"),
    ("connect", "world-connect"),
    ("disconnect", "world-disconnect"),
    ("refresh-player-names", "players-refresh"),
    ("place", "block-place"),
    ("pane-hide", "block-hide"),
    ("pane-size", "block-size"),
    ("output", "output-set"),
    ("layout-plan", "plan-show"),
    ("layout-insert", "plan-insert"),
    ("layout-edit", "plan-edit"),
    ("layout-delete", "plan-delete"),
    ("layout-here", "layout-forget"),
    ("quiet", "quiet-set"),
    ("arrange", "arrange-start"),
    ("help", "help-toggle"),
    ("commands", "commands-toggle"),
    ("leader", "leader-start"),
    ("quit", "client-quit"),
];

/// The old value and the new value of each binding that the step `key-arguments` replaces. An old value named an entry that is gone. No client reads the table at run time, so an
/// old value in a layer is an unknown entry, and the layer is bad until `mu migrate --apply`
/// rewrites it.
pub const KEY_ARGUMENT_VALUES: &[(&str, &str)] = &[
    ("world-switch-1", "world-switch 1"),
    ("world-switch-2", "world-switch 2"),
    ("world-switch-3", "world-switch 3"),
    ("world-switch-4", "world-switch 4"),
    ("world-switch-5", "world-switch 5"),
    ("world-switch-6", "world-switch 6"),
    ("world-switch-7", "world-switch 7"),
    ("world-switch-8", "world-switch 8"),
    ("world-switch-9", "world-switch 9"),
    ("tab-next", "pane-tab-next"),
    ("tab-send", "pane-tab-send"),
];

impl EntryName {
    /// The entry named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        ENTRY_NAMES.iter().find(|entry| entry.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renamed_entries_point_at_entries() {
        let mut olds: Vec<&str> = RENAMED_ENTRIES.iter().map(|(old, _)| *old).collect();
        let count = olds.len();
        olds.sort_unstable();
        olds.dedup();
        assert_eq!(olds.len(), count, "an old name is in the table twice");
        for (old, new) in RENAMED_ENTRIES {
            assert!(EntryName::named(old).is_none(), "{old} is still an entry");
            // The step `key-arguments` runs after the step `command-names`, and moves such a name on.
            let moves_on = KEY_ARGUMENT_VALUES.iter().any(|(old, _)| old == new);
            assert!(
                *new == crate::layer::NONE || EntryName::named(new).is_some() || moves_on,
                "{old} becomes {new}, which is no entry"
            );
            assert!(
                !RENAMED_ENTRIES.iter().any(|(other, _)| other == new),
                "{new} is an old name too"
            );
        }
    }
}
