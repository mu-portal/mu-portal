//! Errors that the engine returns to the API.

use thiserror::Error;
use ulid::Ulid;

use crate::event::Seq;
use crate::world_name::WorldName;

/// Why a text with a line break cannot go to its world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum LineBreakError {
    /// The text holds a CR, which no world joins.
    #[error("the text holds a line break")]
    CarriageReturn,
    /// The text holds an LF, and the world has no `line_break` to put in its place.
    #[error("the text holds a line break, and the world sets no line_break")]
    NotJoined,
}

/// The error of a call on the `Portal` or the journal.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PortalError {
    /// No world has this name.
    #[error("unknown world {0}")]
    UnknownWorld(WorldName),
    /// The world sets no `names.who`.
    #[error("{0} has no list of players: set names.who for its game")]
    NoPlayerList(WorldName),
    /// The world is connecting, reconnecting or disconnected.
    #[error("{0} is not connected")]
    NotConnected(WorldName),
    /// The world has no transport, because this engine has no connection to a game.
    #[error("{0} has no connection to a game in this engine")]
    NoTransport(WorldName),
    /// The world has a login, and its secret cannot be read. The reason says why, and names the
    /// secret reference when there is one.
    #[error("{0} cannot read the secret of its login: {1}")]
    NoSecret(WorldName, String),
    /// The text holds a line break that the world cannot send.
    #[error("{0}")]
    LineBreak(LineBreakError),
    /// A subscribe starts after the next sequence number.
    #[error("sequence {from} is past the end of the journal at {last}")]
    PastEnd {
        /// The first number that the subscriber asked for.
        from: Seq,
        /// The oldest number that the journal holds, or 0 for an empty journal.
        first: Seq,
        /// The last number in the journal.
        last: Seq,
        /// The version of the streams of the events.
        streams_version: Ulid,
    },
    /// The journal failed. The text is the cause.
    #[error("the journal failed: {0}")]
    Journal(String),
    /// The line went to the game, and the journal failed to record it. The text is the cause.
    #[error("the line went to the game, but the journal failed to record it: {0}")]
    SentNotRecorded(String),
    /// The engine stopped.
    #[error("the server is stopping")]
    Stopped,
    /// The server waits for a restore of its journal, so no world connects or records yet.
    #[error("the server waits for a restore of its journal")]
    WaitsForRestore,
}
