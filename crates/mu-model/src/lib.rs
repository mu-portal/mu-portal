//! The screen rules that each client of `mu` shares: the worlds, the focus, the panes, the lines,
//! the commands and the layouts. The crate draws nothing and links no terminal.

pub mod command;
mod convert;
mod drive;
mod edge;
pub mod history;
mod key;
mod names;
mod plan;
pub mod rank;
mod state;
mod text;

pub use convert::convert;
pub use drive::system_ms;
pub use edge::{
    Bounds, Level, Line, LineKind, Owner, Page, PaneId, PaneKey, Sender, StyleRun, StyledText,
    TextStyle,
};
pub use plan::{layout_file, plan_message};
pub use state::layout_set::{FALLBACK_LAYOUT, LayoutSet, WorldLayouts};
pub use state::lines::{CAPACITY, CLIENT_MAIN, PAGE_MAX, Panes};
pub use state::notices::{Kept, NO_OUTPUT_MAX, Notices, Shown};
pub use state::session::{Inserted, Session, World, WorldStatus};
pub use text::{clean, clean_styled, echo_rows};
