//! What a client tells the server about its use, and what the server tells about the others.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::JournalId;

/// The number of the last event that the person read, by the world and the stream.
pub type ReadPositions = BTreeMap<(String, String), u64>;

/// What a client tells the server about its use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresenceState {
    /// The journal of the positions, or an empty id before the client knows it.
    pub journal_id: JournalId,
    /// The time of the last use, in milliseconds since the Unix epoch.
    pub used_ms: i64,
    /// The current world.
    pub current_world: Option<String>,
    /// Each position that this client has. A clone shares them.
    pub positions: Arc<ReadPositions>,
}
