//! The streams that a journal keeps beside its events: which rules gave them, and their version.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mu_config::stream::Streams;
use tokio::sync::watch;
use ulid::Ulid;

use crate::event::Seq;

/// What names the rules that gave a world its streams. Two sets of rules with the same
/// fingerprint give each line the same streams.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint(Vec<u8>);

impl Fingerprint {
    /// The fingerprint with the hash `hash`.
    #[must_use]
    pub fn new(hash: [u8; 32]) -> Self {
        Self(hash.to_vec())
    }

    /// The fingerprint of no rules at all. It says that the streams come from more than one set of
    /// rules, or from ones that nobody knows, so it is not the one of any rules in use.
    pub(crate) const fn unknown() -> Self {
        Self(Vec::new())
    }

    /// The bytes that a journal file stores.
    pub(crate) fn stored(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// A change of the streams of the lines of one world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamsChange {
    /// Each line whose streams differ, with its new streams.
    pub lines: Vec<(Seq, Streams)>,
    /// The rules that gave the new streams, or none for a world with no rules.
    pub rules: Option<Fingerprint>,
}

#[derive(Debug, Default)]
struct Held {
    /// The count of the open guards.
    guards: usize,
    /// The version that the last guard announces.
    waiting: Option<Ulid>,
}

/// Tells each reader of a journal the version of the streams.
#[derive(Clone, Debug)]
pub struct StreamVersions(Arc<Shared>);

#[derive(Debug)]
struct Shared {
    announced: watch::Sender<Ulid>,
    held: Mutex<Held>,
}

impl StreamVersions {
    pub(crate) fn new(version: Ulid) -> Self {
        Self(Arc::new(Shared {
            announced: watch::Sender::new(version),
            held: Mutex::default(),
        }))
    }

    /// A receiver of the announced version.
    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<Ulid> {
        self.0.announced.subscribe()
    }

    /// Holds each announcement back until the last open guard drops, which then announces only
    /// the newest version. So a change of many worlds resets a reader one time.
    #[must_use]
    pub fn hold(&self) -> VersionsHold {
        self.held().guards += 1;
        VersionsHold(self.clone())
    }

    /// Announces `version`, now or at the drop of the last guard.
    pub(crate) fn announce(&self, version: Ulid) {
        let mut held = self.held();
        if held.guards > 0 {
            held.waiting = Some(version);
        } else {
            self.0.announced.send_replace(version);
        }
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        // No code panics between two writes under this lock.
        self.0.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A guard of [`StreamVersions::hold`].
#[derive(Debug)]
pub struct VersionsHold(StreamVersions);

impl Drop for VersionsHold {
    fn drop(&mut self) {
        let mut held = self.0.held();
        held.guards -= 1;
        if held.guards == 0
            && let Some(version) = held.waiting.take()
        {
            self.0.0.announced.send_replace(version);
        }
    }
}
