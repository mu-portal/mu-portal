//! What the state takes from the program that drives it, and what the program must do for it.

use std::time::Duration;

use mu_client::{ClientError, ClientEvent, LayoutVersion, Send, SendAnswer, SendId};
use mu_config::layout::BlockName;
use mu_config::{Choice, layout::LayoutFile};
use mu_proto::{GetClientConfigResponse, SearchLinesResponse, WatchPresenceResponse, World};

use crate::edge::{PictureAnswer, SearchKinds};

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
        world: String,
        /// `Ok` if the server took the call, else why it did not.
        result: Result<(), ControlError>,
    },
    /// The client configuration after an [`Effect::FetchConfig`], or the error of the
    /// call.
    Config(Result<Box<GetClientConfigResponse>, ClientError>),
    /// A message of the watch of the presence.
    Presence(Box<WatchPresenceResponse>),
    /// The wait of an [`Effect::RetryConfig`] ended.
    RetryConfig,
    /// The wait of an [`Effect::PacedWait`] ended.
    PacedWait {
        /// The world of the paced send.
        world: String,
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
    Searched(Result<Box<SearchLinesResponse>, String>),
    /// The answer to an [`Effect::RecordTyped`].
    Typed {
        /// The world of the call.
        world: String,
        /// The count of the Resets of the effect.
        resets: u64,
        /// The number of the `typed` event, or the reason that the call failed.
        result: Result<u64, String>,
    },
    /// Time passed, so a notice can go.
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
    Refused(String),
    /// The call failed: an error of the connection, an error of the server, or no answer in
    /// time.
    Failed(String),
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
        world: String,
    },
    /// Ask the server to disconnect `world`, and give the result back as an [`Input::Control`].
    Disconnect {
        /// The world to disconnect.
        world: String,
    },
    /// Ask the server for the list of the players of `world`, and give the result back as an
    /// [`Input::Control`].
    RefreshPlayerNames {
        /// The world of the list.
        world: String,
    },
    /// Ask the server for the client configuration, and give it back as an [`Input::Config`].
    FetchConfig,
    /// Wait `after`, then give back an [`Input::RetryConfig`].
    RetryConfig {
        /// The wait.
        after: Duration,
    },
    /// Wait `after`, then give back an [`Input::PacedWait`] with `world` and `run`.
    PacedWait {
        /// The world of the paced send.
        world: String,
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
        /// The name of this device.
        device: String,
        /// The choice of the device layer that then names the layout, or none if the layers
        /// stay as they are.
        then: Option<Choice>,
        /// The name of the layout that was on the screen.
        started_from: String,
        /// The net renames of blocks, old and new, in their order.
        renames: Vec<(BlockName, BlockName)>,
    },
    /// Ask the server to set a layout choice of the device layer, and give the result back as an
    /// [`Input::LayoutSaved`].
    UseLayout {
        /// The name of this device.
        device: String,
        /// The name of the layout, or none to remove the entry.
        name: Option<String>,
        /// The choice that takes the name.
        choice: Choice,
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
    /// Ask the server for lines of the journal, and give the answer back as an
    /// [`Input::Searched`]. The state has at most one of these calls out.
    SearchLines {
        /// The world of the lines, or none for the lines of each world.
        world: Option<String>,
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
    /// back as an [`Input::Typed`] with `world` and `resets`.
    RecordTyped {
        /// The world of the text.
        world: String,
        /// The text, as the editor held it.
        text: String,
        /// The count of the Resets of the stream when the state made the effect.
        resets: u64,
    },
    /// Ask the server for the events of `kind` of `world` with a number below `before`, the
    /// newest first, and give the answer back as an [`Input::Searched`]. It shares the one call
    /// of [`Effect::SearchLines`].
    FillStep {
        /// The world of the history.
        world: String,
        /// The kind of the events.
        kind: FillKind,
        /// The events have a number below this one.
        before: u64,
        /// The most events of the answer.
        limit: u32,
    },
}
