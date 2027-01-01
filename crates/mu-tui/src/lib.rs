//! Terminal client for `mu`.
//!
//! The client follows the Elm architecture. Every input becomes a [`Msg`], [`update`] changes
//! the [`Model`] and returns the [`Effect`]s for the loop to perform, and [`view`] draws the
//! model. The layout of the screen is a plan of `mu-config`, and its solver gives each pane its
//! rectangle.

pub mod arrange;
pub mod arrange_view;
pub mod completion;
mod config;
mod diacritics;
pub mod dictionary;
pub mod draft_list;
mod drafts;
mod editor;
mod editor_counts;
pub mod entry_view;
mod geometry;
pub mod history_search;
mod keymap;
pub mod kitty;
pub mod links;
pub mod modal;
mod model;
pub mod notify;
mod pane;
pub mod pictures;
pub mod probe;
mod question;
mod registry;
mod run;
pub mod screen;
pub mod search_view;
pub mod statusline;
mod text;
mod text_row;
mod theme;
pub mod time_divider;
mod update;
mod view;
pub mod width;
mod window;
pub mod wrap;

pub use editor::{Editor, EditorState};
pub use geometry::{solved, solved_now};
pub use keymap::{Bound, Chord, Hint, Keymap, Next, Wheel};
pub use model::{Level, MIN_COLUMNS, MIN_ROWS, Model, Owner, PaneId, PaneKey};
pub use pane::{Caps, IMAGE_CELLS, IMAGE_IDS, Image, LineId, OutputPane, PaneState, Position};
pub use registry::{ENTRIES, Entry, EntryId, Group, candidates};
pub use run::{Pending, draw_frame, ended, first_msgs, needs_frame, run, save_last, step, take};
pub use update::{Action, ArrangeAct, Effect, LOADING_FRAME, Msg, TICK, Timer, update, update_at};
pub use view::{catalog_blocks, drawn_blocks, view};
pub use window::{Look, Source};
