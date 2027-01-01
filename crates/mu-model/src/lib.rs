//! The screen rules that each client of `mu` shares: the worlds, the focus, the panes, the lines,
//! the commands and the layouts. The crate draws nothing and links no terminal.

mod calls;
pub mod command;
mod commands;
mod configure;
mod convert;
mod core;
mod drafts;
mod drive;
mod edge;
mod hidden;
pub mod history;
mod input;
mod key;
mod layouts;
pub mod links;
mod load;
mod matches;
mod names;
mod outbox;
mod quote;
pub mod rank;
mod server;
mod state;
mod tab_commands;
mod target;
mod telemetry;
mod text;
mod texts;

pub use calls::{Call, Panic};
pub use commands::{SHARED_ENTRIES, SharedEntry, arity};
pub use convert::convert;
pub use core::{Core, Listener};
pub use drive::{Port, Setup, Taken, core, drive, system_ms};
pub use edge::{
    ALL_WORLDS, AlertId, AlertInfo, Arg, ArgKind, AroundInfo, Bounds, Change, Changed, Command,
    Configuration, Divider, DraftAsk, DraftRefusal, DraftReply, EditId, EditInfo, EditKind,
    EntryCall, EntryInfo, FindResult, FoundLine, Front, Held, KeyBinding, LayoutId, LayoutInfo,
    Level, Line, LineKind, LoadInfo, Match, Matches, NewDay, NewLines, NoticeInfo, Notification,
    Owner, PacedInfo, Page, PaneId, PaneInfo, PaneKey, PaneSwap, Picture, PictureAnswer,
    PictureFailure, PictureResult, Place, QuoteEnds, QuotePlan, Reconnect, Returned, ReturnedFor,
    SearchInfo, SearchKinds, Seen, SendMode, Sender, Sent, ShownTab, Snapshot, StatePart, StyleRun,
    StyledText, TabFront, TabId, TabInfo, TabKey, TabPart, TextStyle, Toward, WorldInfo, WorldMove,
    WorldStatus, other_target,
};
pub use input::{
    CallError, ControlError, DraftAnswer, DraftStep, Effect, FillKind, Input, LayoutError,
    NextLayout, ReadError, SearchFrom, SurfaceChoice, TypedId, UnsavedDrafts,
};
pub use mu_client::{NamedWorld, OpenedSurface, Surface, SurfaceId, SurfaceNews, WorldId};
pub use mu_convert::{layout_file, output_group, plan_message};
pub use mu_drafts::{Draft, DraftHolder, DraftId, DraftTarget, ListedDraft};
pub use state::drafts::{DRAFT_MAX, draft_too_large, over_draft_max};
pub use state::line_count;
pub use state::lines::CAPACITY;
pub use state::notices::NO_OUTPUT_MAX;
pub use target::{Conversation, Target, persons_key};
pub use text::{clean, clean_styled, echo_rows};
