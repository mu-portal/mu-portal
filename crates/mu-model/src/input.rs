//! What the state takes from the program that drives it, and what the program must do for it.

use std::collections::HashSet;
use std::time::Duration;

use mu_client::{
    ClientError, ClientEvent, LayoutVersion, NamedWorld, Refusal, Send, SendAnswer, SendId,
    SurfaceId, SurfaceNews, WorldId,
};
use mu_config::layout::BlockName;
use mu_config::{Choice, layout::LayoutFile};
use mu_drafts::{Draft, DraftId, DraftTarget, ListedDraft};
use mu_proto::{GetClientConfigResponse, SearchLinesResponse, WatchPresenceResponse, World};

use crate::edge::{DraftAsk, DraftRefusal, PictureAnswer, SearchKinds};

/// The identity of a call of an [`Effect::RecordTyped`]. No two calls of one state have the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypedId(pub(crate) u64);

/// One input of the state: an item of the stream, the answer of a call, or the end of a wait.
#[derive(Clone, Debug)]
pub enum Input {
    /// An item of the event stream of the server, or of the watch of the configuration.
    Event(ClientEvent),
    /// The answer to an [`Effect::Send`].
    Answer {
        /// The send that the answer is for.
        send: SendId,
        /// The answer of the server.
        answer: SendAnswer,
    },
    /// The list of the worlds after an [`Effect::ListWorlds`], or the reason that it failed.
    Listed(Result<Vec<World>, String>),
    /// The result of an [`Effect::Connect`], an [`Effect::Disconnect`] or an
    /// [`Effect::RefreshPlayerNames`].
    Control {
        /// The world of the call.
        world: WorldId,
        /// `Ok` if the server took the call, else why it did not.
        result: Result<(), ControlError>,
    },
    /// The client configuration after an [`Effect::FetchConfig`], or the error of the
    /// call.
    Config(Result<Box<GetClientConfigResponse>, ClientError>),
    /// A message of the watch of the presence.
    Presence(Box<WatchPresenceResponse>),
    /// What happened to the surface of this client.
    Surface(SurfaceNews),
    /// The wait of an [`Effect::RetryConfig`] ended.
    RetryConfig,
    /// The wait of an [`Effect::PacedWait`] ended.
    PacedWait {
        /// The world of the paced send.
        world: WorldId,
        /// The number of the paced send.
        run: u64,
    },
    /// The result of an [`Effect::SaveLayout`] or an [`Effect::UseLayout`]. After a save, it is
    /// the version of the layout file that the server wrote. A choice gives no version.
    LayoutSaved(Result<Option<LayoutVersion>, LayoutError>),
    /// The names of the layouts after an [`Effect::ListLayouts`], or the reason that the call
    /// failed.
    Layouts {
        /// The start of the step, if the core then uses the next layout.
        next: Option<NextLayout>,
        /// The names, in their order.
        names: Result<Vec<String>, String>,
    },
    /// The names of the layouts after an [`Effect::LearnLayouts`], or the reason that the call
    /// failed.
    LayoutNames(Result<Vec<String>, String>),
    /// The answer to an [`Effect::AskPicture`].
    Picture(PictureAnswer),
    /// The answer to an [`Effect::SearchLines`] or an [`Effect::FillStep`], or the reason that
    /// the call failed.
    Searched(Result<Box<SearchLinesResponse>, CallError>),
    /// The answer to an [`Effect::RecordTyped`].
    Typed {
        /// The call of the effect.
        call: TypedId,
        /// The number of the `typed` event, or why the call failed.
        result: Result<u64, CallError>,
    },
    /// The answer to an [`Effect::Draft`].
    Draft(DraftAnswer),
    /// Time passed, so a notice can go and a notification can show.
    Tick,
}

/// Why the server did not take a save or a choice of a layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// The server holds another version of the layout file than the base of the save.
    Conflict {
        /// The version of the file that exists, or none if no file exists.
        existing: Option<LayoutVersion>,
        /// The message of the server.
        reason: String,
    },
    /// The call failed for another cause, with its text.
    Failed(String),
}

/// Where a step to the next layout starts: what the screen had at the command. The answer of the
/// server can come after a move of the focus or after another layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextLayout {
    /// The name of the layout, which the next one comes after.
    pub after: String,
    /// The choice that takes the name of the next one.
    pub choice: Choice,
}

/// Why a connect, a disconnect or a request for the players of a world did not happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlError {
    /// The server refused the call, for example for a world that it does not know.
    Refused {
        /// The code of the refusal.
        refusal: Refusal,
        /// The message of the server.
        reason: String,
    },
    /// The call failed: an error of the connection, an error of the server, or no answer in
    /// time.
    Failed(String),
}

/// Why a call to the server gave no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallError {
    /// The code of the refusal, or none for a call that failed for another cause.
    pub refusal: Option<Refusal>,
    /// The text for the person.
    pub reason: String,
}

impl CallError {
    /// The error of a call that failed with `error`.
    #[must_use]
    pub fn of(error: &ClientError) -> Self {
        let refusal = match error {
            ClientError::Refused { refusal, .. } => Some(*refusal),
            _ => None,
        };
        Self {
            refusal,
            reason: error.reason(),
        }
    }

    /// Whether the server refused the call because it does not know the world.
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        self.refusal == Some(Refusal::NotFound)
    }
}

/// Where a call of `SearchLines` starts, and its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFrom {
    /// From the newest line to older lines.
    Newest,
    /// The lines with a sequence number below this one, the newest first.
    Before(u64),
    /// The lines with a sequence number above this one, the oldest first.
    After(u64),
}

/// The kind of the events that a step of the fill of a history reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillKind {
    /// The texts that the player typed.
    Typed,
    /// The lines that the player sent.
    Sent,
}

/// One step of the file of the drafts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftStep {
    /// Take the newest free draft of an editor of a world.
    Take {
        /// The number of the ask.
        ask: DraftAsk,
        /// The world of the editor.
        world: WorldId,
        /// The editor.
        editor: BlockName,
        /// The target of a bound editor.
        target: Option<DraftTarget>,
    },
    /// Store a draft.
    Put {
        /// The id of the draft.
        id: DraftId,
        /// The world of the editor.
        world: WorldId,
        /// The editor.
        editor: BlockName,
        /// The target of a bound editor.
        target: Option<DraftTarget>,
        /// The text.
        text: String,
        /// The time of the save, in milliseconds since the Unix epoch.
        changed_ms: i64,
    },
    /// Remove a draft.
    End {
        /// The id of the draft.
        id: DraftId,
    },
    /// Run each write that failed one more time.
    Flush,
    /// Read each draft of the file.
    List {
        /// The number of the ask.
        ask: DraftAsk,
    },
    /// Give a draft to an editor of this client.
    Pull {
        /// The number of the ask.
        ask: DraftAsk,
        /// The id of the draft.
        id: DraftId,
        /// The world of the editor.
        world: WorldId,
        /// The editor.
        editor: BlockName,
        /// The target of a bound editor.
        target: Option<DraftTarget>,
        /// The draft that the editor held, which gets free.
        leave: Option<DraftId>,
        /// The time of the ask, in milliseconds since the Unix epoch.
        now_ms: i64,
    },
    /// Delete a draft that no other running client holds.
    Remove {
        /// The number of the ask.
        ask: DraftAsk,
        /// The id of the draft.
        id: DraftId,
        /// The text of the draft in the list.
        shown: String,
    },
}

impl DraftStep {
    /// The answer to a step that did not run, because no file is open for `reason`. `writes` is
    /// the state of the writes after it.
    #[must_use]
    pub fn not_open(self, reason: String, writes: Result<bool, UnsavedDrafts>) -> DraftAnswer {
        match self {
            Self::Take { ask, .. } => DraftAnswer::Found {
                ask,
                result: Err(ReadError::NotOpen(reason)),
            },
            Self::Put { .. } | Self::End { .. } | Self::Flush => DraftAnswer::Written(writes),
            Self::List { ask } => DraftAnswer::Listed {
                ask,
                result: Err(reason),
            },
            Self::Pull { ask, .. } => DraftAnswer::Pulled {
                ask,
                result: Err(DraftRefusal::Failed(reason)),
                writes,
            },
            Self::Remove { ask, .. } => DraftAnswer::Removed {
                ask,
                result: Err(DraftRefusal::Failed(reason)),
                writes,
            },
        }
    }
}

/// The drafts whose last write failed and did not work since.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsavedDrafts {
    /// The ids of the drafts.
    pub ids: HashSet<DraftId>,
    /// Why the newest of these writes failed.
    pub reason: String,
}

/// How a [`DraftStep`] ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftAnswer {
    /// The end of a [`DraftStep::Take`].
    Found {
        /// The number of the ask.
        ask: DraftAsk,
        /// The draft, or none if no draft is free, or why the step failed.
        result: Result<Option<Draft>, ReadError>,
    },
    /// The end of a [`DraftStep::Put`], a [`DraftStep::End`] or a [`DraftStep::Flush`]. It gives
    /// whether a write changed the file, or why a write that is left failed. The end of a draft that
    /// the file never held changes nothing.
    Written(Result<bool, UnsavedDrafts>),
    /// The end of a [`DraftStep::List`].
    Listed {
        /// The number of the ask.
        ask: DraftAsk,
        /// The drafts, the newest first, or the reason that the step failed.
        result: Result<Vec<ListedDraft>, String>,
    },
    /// The end of a [`DraftStep::Pull`].
    Pulled {
        /// The number of the ask.
        ask: DraftAsk,
        /// The draft, or why the editor did not get it.
        result: Result<Draft, DraftRefusal>,
        /// Whether this step or a write that ran again changed the file, or why a write that is
        /// left failed.
        writes: Result<bool, UnsavedDrafts>,
    },
    /// The end of a [`DraftStep::Remove`].
    Removed {
        /// The number of the ask.
        ask: DraftAsk,
        /// Nothing if the delete worked, or why it did not.
        result: Result<(), DraftRefusal>,
        /// Whether this step or a write that ran again changed the file, or why a write that is
        /// left failed.
        writes: Result<bool, UnsavedDrafts>,
    },
}

/// Why a [`DraftStep::Take`] failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The file is not open, for this reason. No step of this client works.
    NotOpen(String),
    /// The file is open, and the read failed for this reason.
    Failed(String),
}

impl DraftAnswer {
    /// Whether the file worked. A draft that is gone or in use is no failure of the file.
    #[must_use]
    pub const fn is_ok(&self) -> bool {
        match self {
            Self::Found { result, .. } => result.is_ok(),
            Self::Written(result) => result.is_ok(),
            Self::Listed { result, .. } => result.is_ok(),
            Self::Pulled { result, writes, .. } => {
                writes.is_ok() && !matches!(result, Err(DraftRefusal::Failed(_)))
            }
            Self::Removed { result, writes, .. } => {
                writes.is_ok() && !matches!(result, Err(DraftRefusal::Failed(_)))
            }
        }
    }
}

/// A choice of a layout in the settings of a surface of this device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceChoice {
    /// The surface.
    pub surface: SurfaceId,
    /// The entry or the field that names the layout.
    pub choice: Choice,
}

/// What the program must do for the state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Make the send to its world, and give the answer back as an [`Input::Answer`].
    Send(Send),
    /// Ask the server for the list of the worlds, and give it back as an [`Input::Listed`].
    ListWorlds,
    /// Ask the server to connect `world`, and give the result back as an [`Input::Control`].
    Connect {
        /// The world to connect.
        world: NamedWorld,
    },
    /// Ask the server to disconnect `world`, and give the result back as an [`Input::Control`].
    Disconnect {
        /// The world to disconnect.
        world: NamedWorld,
    },
    /// Ask the server for the list of the players of `world`, and give the result back as an
    /// [`Input::Control`].
    RefreshPlayerNames {
        /// The world of the list.
        world: NamedWorld,
    },
    /// Ask the server for the client configuration, and give it back as an [`Input::Config`].
    FetchConfig {
        /// The surface of the configuration, or none for the configuration of the device.
        surface: Option<SurfaceId>,
    },
    /// Wait `after`, then give back an [`Input::RetryConfig`].
    RetryConfig {
        /// The wait.
        after: Duration,
    },
    /// Wait `after`, then give back an [`Input::PacedWait`] with `world` and `run`.
    PacedWait {
        /// The world of the paced send.
        world: WorldId,
        /// The number of the paced send.
        run: u64,
        /// The wait.
        after: Duration,
    },
    /// Ask the server to write the layout file `name` with `plan`, and give the result back as
    /// an [`Input::LayoutSaved`].
    SaveLayout {
        /// The name of the layout file.
        name: String,
        /// The plan, the quiet streams and the tables.
        plan: LayoutFile,
        /// The version of the file that the save replaces, or none if no file may exist.
        base: Option<LayoutVersion>,
        /// The choice that then names the layout, or none if the settings stay as they are.
        then: Option<SurfaceChoice>,
        /// The name of the layout that was on the screen.
        started_from: String,
        /// The net renames of blocks, old and new, in their order.
        renames: Vec<(BlockName, BlockName)>,
    },
    /// Ask the server to set a choice of a layout, and give the result back as an
    /// [`Input::LayoutSaved`].
    UseLayout {
        /// The name of the layout, or none to remove the entry.
        name: Option<String>,
        /// The choice that takes the name.
        choice: SurfaceChoice,
    },
    /// Ask the server for the names of the layouts, and give them back as an [`Input::Layouts`].
    ListLayouts {
        /// The start of the step, if the core then uses the next layout. If not, it shows the names.
        next: Option<NextLayout>,
    },
    /// Ask the server for the names of the layouts, and give them back as an
    /// [`Input::LayoutNames`]. The core only keeps them.
    LearnLayouts,
    /// Ask the server for a picture, and give the answer back as an [`Input::Picture`].
    AskPicture {
        /// The number of the event that names the picture.
        event: u64,
        /// The URL of the picture.
        url: String,
    },
    /// Run the step on the file of the drafts, after each step before it, and give the end back as
    /// an [`Input::Draft`].
    Draft(DraftStep),
    /// Ask the server for lines of the journal, and give the answer back as an
    /// [`Input::Searched`]. The state has at most one of these calls out.
    SearchLines {
        /// The world of the lines, or none for the lines of each world.
        world: Option<NamedWorld>,
        /// The search text. An empty text matches each line.
        query: String,
        /// The kinds of line.
        kinds: SearchKinds,
        /// Where the read starts.
        from: SearchFrom,
        /// The most lines of the answer.
        limit: u32,
    },
    /// Ask the server to record `text`, which the player typed for `world`, and give the answer
    /// back as an [`Input::Typed`] with `call`.
    RecordTyped {
        /// The identity of the call.
        call: TypedId,
        /// The world of the text.
        world: NamedWorld,
        /// The text, as the editor held it.
        text: String,
        /// The persons that a bound editor had the text for, as their tab spells them. No name
        /// is the tab `all`, and none is an editor with no binding.
        to: Option<Vec<String>>,
    },
    /// Ask the server for the events of `kind` of `world` with a number below `before`, the
    /// newest first, and give the answer back as an [`Input::Searched`]. It shares the one call
    /// of [`Effect::SearchLines`].
    FillStep {
        /// The world of the history.
        world: NamedWorld,
        /// The kind of the events.
        kind: FillKind,
        /// The events have a number below this one.
        before: u64,
        /// The most events of the answer.
        limit: u32,
    },
}
