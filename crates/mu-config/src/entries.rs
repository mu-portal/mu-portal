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
}

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Modal`].
pub const MODAL_TABLE: &str = "modal";

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Completion`].
pub const COMPLETION_TABLE: &str = "completion";

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Arrange`].
pub const ARRANGE_TABLE: &str = "arrange";

impl KeyContext {
    /// Every key context, in the order of the tables in `[keys]`.
    pub const ALL: [Self; 4] = [Self::Panes, Self::Modal, Self::Completion, Self::Arrange];

    /// The path of the table of the context, such as `keys.modal`.
    #[must_use]
    pub fn table(self) -> String {
        match self {
            Self::Panes => crate::KEYS_TABLE.to_owned(),
            Self::Modal => crate::keyed_path(crate::KEYS_TABLE, MODAL_TABLE),
            Self::Completion => crate::keyed_path(crate::KEYS_TABLE, COMPLETION_TABLE),
            Self::Arrange => crate::keyed_path(crate::KEYS_TABLE, ARRANGE_TABLE),
        }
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
    /// Every key context.
    pub const ALL: Self = Self::PANES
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

/// The name of one entry, whether it needs an argument, and its key contexts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryName {
    /// The name, in lowercase words joined with `-`.
    pub name: &'static str,
    /// Whether the entry refuses to run without an argument, so that no key can run it.
    pub needs_arg: bool,
    /// The key contexts in which a key can run it.
    pub contexts: Contexts,
}

const fn plain(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::PANES,
    }
}

const fn needs(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: true,
        contexts: Contexts::PANES,
    }
}

const fn modal(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::MODAL,
    }
}

const fn menu(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::MODAL.union(Contexts::COMPLETION),
    }
}

const fn arrange(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::ARRANGE,
    }
}

const fn both(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::PANES.union(Contexts::MODAL),
    }
}

/// Every entry of the terminal client, in the order of its registry.
pub const ENTRY_NAMES: &[EntryName] = &[
    plain("send"),
    plain("send-lines"),
    plain("newline"),
    plain("join-lines"),
    plain("delete-to-line-start"),
    EntryName {
        name: "undo",
        needs_arg: false,
        contexts: Contexts::PANES.union(Contexts::ARRANGE),
    },
    plain("redo"),
    plain("complete"),
    plain("complete-next"),
    plain("complete-menu"),
    plain("ignore"),
    plain("history-prev"),
    plain("history-next"),
    plain("history-search"),
    plain("scroll-page-up"),
    plain("scroll-page-down"),
    plain("scroll-up"),
    plain("scroll-down"),
    plain("scroll-top"),
    plain("scroll-bottom"),
    plain("search"),
    plain("quote"),
    plain("focus-1"),
    plain("focus-2"),
    plain("focus-3"),
    plain("focus-4"),
    plain("focus-5"),
    plain("focus-6"),
    plain("focus-7"),
    plain("focus-8"),
    plain("focus-9"),
    plain("alert-dismiss"),
    plain("focus-next"),
    plain("focus-prev"),
    plain("editor-next"),
    needs("focus"),
    plain("connect"),
    plain("disconnect"),
    plain("refresh-player-names"),
    plain("send-stop"),
    needs("place"),
    needs("pane-hide"),
    needs("pane-size"),
    needs("output"),
    plain("quiet"),
    plain("pane-next"),
    needs("layout-use"),
    needs("layout-save"),
    plain("layout-list"),
    plain("layout-next"),
    plain("layout-plan"),
    needs("layout-insert"),
    needs("layout-delete"),
    needs("layout-edit"),
    plain("layout-here"),
    plain("arrange"),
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
    menu("modal-close"),
    menu("modal-up"),
    menu("modal-down"),
    modal("modal-page-up"),
    modal("modal-page-down"),
    modal("modal-top"),
    modal("modal-bottom"),
    menu("modal-run"),
    menu("modal-erase"),
    modal("search-kinds"),
    modal("search-worlds"),
    modal("search-older"),
    modal("search-newer"),
    modal("search-mark"),
    modal("search-range"),
    modal("search-quote"),
    plain("leader"),
    both("help"),
    both("commands"),
    EntryName {
        name: "quit",
        needs_arg: false,
        contexts: Contexts::ALL,
    },
];

impl EntryName {
    /// The entry named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        ENTRY_NAMES.iter().find(|entry| entry.name == name)
    }
}
