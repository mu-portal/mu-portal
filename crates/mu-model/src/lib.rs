//! The screen rules that each client of `mu` shares: the worlds, the focus, the panes, the lines,
//! the commands and the layouts. The crate draws nothing and links no terminal.

pub mod command;
mod commands;
mod configure;
mod convert;
mod core;
mod drive;
mod edge;
pub mod history;
mod input;
mod key;
mod layouts;
mod load;
mod matches;
mod names;
mod outbox;
mod plan;
pub mod rank;
mod server;
mod state;
mod text;
mod texts;

pub use commands::{SHARED_ENTRIES, SharedEntry, arity};
pub use convert::convert;
pub use core::{Core, Listener};
pub use drive::{Port, Setup, Taken, core, system_ms};
pub use edge::{
    Arg, ArgKind, Bounds, Change, Changed, Command, Configuration, EditId, EditInfo, EditKind,
    EntryCall, EntryInfo, Front, Held, KeyBinding, LayoutInfo, Level, Line, LineKind, LoadInfo,
    Match, Matches, NewLines, NoticeInfo, Owner, Page, PaneId, PaneInfo, PaneKey, Returned,
    SendMode, Sender, Sent, Snapshot, StatePart, StyleRun, StyledText, TextStyle, WorldInfo,
    WorldStatus,
};
pub use input::{ControlError, Effect, Input};
pub use plan::{layout_file, plan_message};
pub use state::layout_set::{FALLBACK_LAYOUT, LayoutSet, WorldLayouts};
pub use state::lines::{CAPACITY, CLIENT_MAIN, PAGE_MAX, Panes};
pub use state::notices::{Kept, NO_OUTPUT_MAX, Notices, Shown};
pub use state::session::{Inserted, Session, World};
pub use text::{clean, clean_styled, echo_rows};
