//! Terminal client for `mu`.
//!
//! The client follows the Elm architecture. Every input becomes a [`Msg`], [`update`] changes
//! the [`Model`] and returns the [`Effect`]s for the loop to perform, and [`view`] draws the
//! model. The layout of the screen is a plan of `mu-config`, and its solver gives each pane its
//! rectangle.

pub mod arrange;
mod catch_up;
pub mod command;
pub mod completion;
pub mod config;
pub mod convert;
mod diacritics;
mod editor;
pub mod entry_view;
pub mod history;
pub mod history_search;
mod keymap;
pub mod kitty;
mod layouts;
pub mod modal;
mod model;
mod names;
mod pane;
pub mod probe;
mod registry;
mod run;
pub mod screen;
pub mod statusline;
pub mod store;
mod text;
mod theme;
mod update;
mod view;
pub mod width;
pub mod wrap;

pub use catch_up::LOADING_FRAME;
pub use config::Echo;
pub use editor::{Editor, EditorState};
pub use keymap::{Chord, Hint, Keymap, Next, Wheel};
pub use layouts::{layout_file, plan_message};
pub use model::{
    FALLBACK_LAYOUT, Level, MIN_COLUMNS, MIN_ROWS, Model, NO_OUTPUT_MAX, Owner, PaneId, PaneKey,
};
pub use pane::{Caps, OutputPane, PaneState, Position};
pub use registry::{Arg, ArgKind, ENTRIES, Entry, EntryId, Group, candidates};
pub use run::{
    Answers, CALL_LIMIT, Call, Panic, Replies, control_error, control_of, draw_frame, ended,
    needs_frame, next_reply, reason_of, reply_channel, reply_of, run, spawn_reply, start, step,
    system_ms, take, timed, within,
};
pub use text::echo_rows;
pub use update::{Action, ControlError, Effect, Msg, Reply, TICK, Timer, update, update_at};
pub use view::{catalog_blocks, drawn_blocks, solved, solved_now, view};
