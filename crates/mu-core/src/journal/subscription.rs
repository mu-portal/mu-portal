//! The subscription: the backlog of a journal in pages, then its live events.

use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::Arc;

use futures::{FutureExt as _, Stream};
use thiserror::Error;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::watch;
use ulid::Ulid;

use super::{Journal, JournalError};
use crate::error::PortalError;
use crate::event::{Event, Seq};

/// The events that a subscription reads from the backlog in one page.
const PAGE: usize = 256;

/// Why a subscription cannot go on.
#[derive(Debug, Error)]
pub enum StreamError {
    /// The subscriber fell more live events behind than the channel holds.
    #[error("the subscriber fell {0} events behind")]
    Lagged(u64),
    /// The journal dropped the next number before the subscription sent it.
    #[error("the journal dropped event {expected}: the oldest event that it holds is {found}")]
    Gap {
        /// The number that the subscription needed next.
        expected: Seq,
        /// The number that the journal gave instead.
        found: Seq,
    },
    /// The journal failed to read. The text is the cause.
    #[error("{}", .0.cause())]
    Journal(#[from] JournalError),
}

/// The events of one subscriber: the backlog at the call, in pages, then the live events.
///
/// After its first event, a subscription sends each number in order with no gap. If it cannot,
/// it gives a [`StreamError`], and the subscriber subscribes again.
pub struct Subscription {
    journal: Arc<dyn Journal>,
    page: usize,
    first: Seq,
    last: Seq,
    /// The number that the subscription sends next.
    expected: Seq,
    backlog: VecDeque<Event>,
    live: broadcast::Receiver<Event>,
    /// The version of the streams of the first page.
    streams_version: Ulid,
    versions: watch::Receiver<Ulid>,
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription")
            .field("first", &self.first)
            .field("last", &self.last)
            .field("expected", &self.expected)
            .finish_non_exhaustive()
    }
}

impl Subscription {
    /// A subscription from `from` with pages of 256. 0 and 1 both mean the first event.
    ///
    /// A `from` below the oldest kept number starts at the oldest kept event.
    ///
    /// # Errors
    ///
    /// [`PortalError::PastEnd`] for a `from` past the next number, and
    /// [`PortalError::Journal`] when the journal fails.
    pub fn open(journal: &Arc<dyn Journal>, from: Seq) -> Result<Self, PortalError> {
        Self::open_paged(journal, from, NonZeroUsize::MIN.saturating_add(PAGE - 1))
    }

    /// Like [`Subscription::open`], with `page` events in each read of the backlog.
    ///
    /// # Errors
    ///
    /// As for [`Subscription::open`].
    pub fn open_paged(
        journal: &Arc<dyn Journal>,
        from: Seq,
        page: NonZeroUsize,
    ) -> Result<Self, PortalError> {
        let from = from.max(Seq(1));
        // Before the read, so no announcement after the first page is lost.
        let versions = journal.stream_versions().subscribe();
        let opened = journal
            .open(from, page.get())
            .map_err(|error| PortalError::Journal(error.cause()))?;
        if from > opened.last.next() {
            return Err(PortalError::PastEnd {
                from,
                first: opened.first,
                last: opened.last,
                streams_version: opened.streams_version,
            });
        }
        let expected = if from > opened.last {
            from
        } else {
            from.max(opened.first)
        };
        let backlog = opened
            .events
            .into_iter()
            .take_while(|event| event.seq <= opened.last)
            .collect();
        Ok(Self {
            journal: Arc::clone(journal),
            page: page.get(),
            first: opened.first,
            last: opened.last,
            expected,
            backlog,
            live: opened.live,
            streams_version: opened.streams_version,
            versions,
        })
    }

    /// The oldest number that the journal held when the subscription started, or 0 for an empty
    /// journal.
    #[must_use]
    pub fn first(&self) -> Seq {
        self.first
    }

    /// The last number in the journal when the subscription started, or 0 for an empty journal.
    #[must_use]
    pub fn last(&self) -> Seq {
        self.last
    }

    /// The version of the streams of the events when the subscription started.
    #[must_use]
    pub fn streams_version(&self) -> Ulid {
        self.streams_version
    }

    /// Waits for an announcement of another version than [`Subscription::streams_version`], and
    /// gives it. An announcement before the start does not count: while a guard holds the newest
    /// version back, the first page can be newer than the version of the channel.
    pub fn other_version(&self) -> impl Future<Output = Ulid> + Send + use<> {
        let mut versions = self.versions.clone();
        let own = self.streams_version;
        async move {
            while versions.changed().await.is_ok() {
                let version = *versions.borrow_and_update();
                if version != own {
                    return version;
                }
            }
            // The journal is gone, so nobody announces a version.
            std::future::pending().await
        }
    }

    /// The next event. `None` means the journal closed.
    ///
    /// # Errors
    ///
    /// A [`StreamError`] when the subscription cannot send the next number. The subscriber
    /// subscribes again.
    pub async fn next(&mut self) -> Option<Result<Event, StreamError>> {
        loop {
            if self.backlog.is_empty()
                && self.expected <= self.last
                && let Err(error) = self.read_more()
            {
                return Some(Err(error));
            }
            if let Some(event) = self.backlog.pop_front() {
                return Some(self.take(event));
            }
            match self.live.recv().await {
                // The receiver of a journal that keeps the contract of `open` holds only the events
                // after `last`, so it never sends a repeat. Skip one rather than report a false gap.
                Ok(event) if event.seq < self.expected => {}
                Ok(event) => return Some(self.take(event)),
                Err(RecvError::Lagged(n)) => return Some(Err(StreamError::Lagged(n))),
                Err(RecvError::Closed) => return None,
            }
        }
    }

    /// The next event if one is ready now. `None` means that no event is ready, or that the
    /// journal closed.
    ///
    /// # Errors
    ///
    /// As for [`Subscription::next`].
    pub fn try_next(&mut self) -> Option<Result<Event, StreamError>> {
        self.next().now_or_never().flatten()
    }

    /// The subscription as a stream. The stream ends after an error.
    pub fn into_stream(self) -> impl Stream<Item = Result<Event, StreamError>> + Send + 'static {
        futures::stream::unfold(Some(self), |state| async move {
            let mut subscription = state?;
            let item = subscription.next().await?;
            let state = item.is_ok().then_some(subscription);
            Some((item, state))
        })
    }

    /// Reads the next page of the backlog, without the events past `last`.
    fn read_more(&mut self) -> Result<(), StreamError> {
        let page = self.journal.read(self.expected, self.page)?;
        self.backlog = page
            .events
            .into_iter()
            .take_while(|event| event.seq <= self.last)
            .collect();
        if self.backlog.is_empty() {
            // The journal dropped each number up to `last`, so the next one is gone.
            return Err(StreamError::Gap {
                expected: self.expected,
                found: page.first,
            });
        }
        Ok(())
    }

    /// Checks that `event` has the next number, and moves on.
    fn take(&mut self, event: Event) -> Result<Event, StreamError> {
        if event.seq != self.expected {
            return Err(StreamError::Gap {
                expected: self.expected,
                found: event.seq,
            });
        }
        self.expected = event.seq.next();
        Ok(event)
    }
}
