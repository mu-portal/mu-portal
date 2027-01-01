//! The event stream with its resume, and the watch of the configuration.

use std::time::Duration;

use backon::{BackoffBuilder as _, ExponentialBackoff, ExponentialBuilder};
use futures::stream::BoxStream;
use futures::{Stream, StreamExt as _};
use mu_proto as proto;
use proto::__buffa::oneof::subscribe_response::Message;
use ulid::Ulid;

use crate::client::{Events, Transport};
use crate::telemetry::{Opened, opened, stream_lost};
use crate::transport::NotAccepted;
use crate::{ClientError, PortalClient, StoreHash};

/// One item of [`PortalClient::events`].
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "nearly every item of the stream is an event, so a box adds an allocation to each \
              one and saves no memory"
)]
pub enum ClientEvent {
    /// The events start again from `first_seq`, for `cause`. The events that this stream gave
    /// before do not count any more.
    Reset {
        /// Why the events start again.
        cause: ResetCause,
        /// The id of the journal.
        journal_id: JournalId,
        /// The version of the streams of the events, for a [`Position`].
        streams_version: StreamsVersion,
        /// The number of the oldest event that the journal held when the stream started, or 0 for
        /// a journal with no event.
        first_seq: u64,
        /// The number of the last event that the journal held when the stream started, or 0 for
        /// a journal with no event. The events up to it are the replay.
        last_seq: u64,
    },
    /// The stream is back on the same journal, after the last event that this stream read. Events
    /// that the journal dropped since then are missing.
    Resumed {
        /// The number of the last event that the journal held when the stream started, or 0 for
        /// a journal with no event.
        last_seq: u64,
    },
    /// One event, in the order of its number.
    Event(proto::Event),
    /// The stream ended, with its cause. The client subscribes again by itself.
    Lost(LostCause),
    /// The server does not accept this client. This is the last item of the stream.
    NotAccepted(NotAccepted),
    /// The store hash of the client layers, from each message of the watch of the
    /// configuration. A hash can repeat.
    StoreHash(StoreHash),
    /// The number of changes of the list of the worlds, from each message of the watch of the
    /// configuration. A number can repeat. It starts at 0 with each start of the server, so it
    /// names a list only together with the instance id of the server.
    ListChanges {
        /// The instance id of the server that counted the changes.
        instance_id: InstanceId,
        /// The number of changes since the start of that instance.
        count: u64,
    },
    /// The name of the device of this client, from each message of the watch of the configuration.
    /// A name can repeat.
    DeviceName(String),
}

/// Why the events start again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResetCause {
    /// The stream reached a journal that this stream did not read before, or a journal that
    /// holds fewer events than this stream read.
    Journal,
    /// The journal has the same id and at least the events that this stream read. The line rules
    /// changed, so an event can have other streams. The numbers name the same events, unless the
    /// journal is a restored older copy that got new events.
    Streams,
}

/// Why the event stream ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LostCause {
    /// The server ended the stream with no error.
    Ended,
    /// The stream ended with an error.
    Failed(ClientError),
}

/// The id of a journal of the server. An older server gives an empty id.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct JournalId(String);

impl JournalId {
    /// The id as the server gives it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The id as a ULID, or none for an id that is not one, such as the empty id.
    fn ulid(&self) -> Option<Ulid> {
        self.0.parse().ok()
    }
}

impl From<String> for JournalId {
    fn from(id: String) -> Self {
        Self(id)
    }
}

impl std::fmt::Display for JournalId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The version of the streams of the events of a journal. An older server gives an empty version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct StreamsVersion(String);

impl StreamsVersion {
    /// The version as the server gives it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for StreamsVersion {
    fn from(version: String) -> Self {
        Self(version)
    }
}

/// The id of one start of the server.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct InstanceId(String);

impl InstanceId {
    /// The id as the server gives it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for InstanceId {
    fn from(id: String) -> Self {
        Self(id)
    }
}

impl std::fmt::Display for InstanceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where a client stopped reading: the journal, the version of its streams, and the number of the
/// last event that the client read of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    /// The journal of the events that the client read.
    pub journal: JournalId,
    /// The version of the streams of those events.
    pub streams_version: StreamsVersion,
    /// The number of the last event that the client read.
    pub last: u64,
}

/// The shortest wait between two subscribes.
const FIRST_WAIT: Duration = Duration::from_millis(100);
/// The longest wait of [`backoff`].
pub(crate) const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// The waits between two tries: from 100 milliseconds, twice as long each time, to at most
/// 5 seconds, with no end.
#[must_use]
pub fn backoff() -> ExponentialBackoff {
    ExponentialBuilder::new()
        .with_min_delay(FIRST_WAIT)
        .with_max_delay(LONGEST_WAIT)
        .with_factor(2.0)
        .without_max_times()
        .build()
}

impl PortalClient {
    /// The events after `from`, or from the first one with no position. The stream ends only after a
    /// [`ClientEvent::NotAccepted`]. After an
    /// error or a clean end, the stream yields one [`ClientEvent::Lost`], waits by [`backoff`] and
    /// subscribes again from the next number, until a [`ClientEvent::Resumed`] or a
    /// [`ClientEvent::Reset`] says that it is back. A position of another journal, past the end of
    /// the journal of the server, or with another version of the streams starts again from the
    /// first event with a [`ClientEvent::Reset`]. A change of the streams while the stream is open
    /// does the same, with no [`ClientEvent::Lost`] and no wait.
    pub fn events(
        &self,
        from: Option<Position>,
    ) -> impl Stream<Item = ClientEvent> + Send + 'static {
        let resume = Resume {
            client: self.services.view.clone(),
            cursor: Cursor::new(from),
            stream: None,
            reopen: Reopen::new(),
            lost: false,
        };
        futures::stream::unfold(Some(resume), |resume| async move {
            let mut resume = resume?;
            let event = resume.next().await;
            let is_last = matches!(event, ClientEvent::NotAccepted(_));
            Some((event, (!is_last).then_some(resume)))
        })
    }

    /// The watch of the configuration, which ends only when the server does not accept this
    /// client: each message gives a [`ClientEvent::StoreHash`], a [`ClientEvent::ListChanges`] and
    /// a [`ClientEvent::DeviceName`], in this order. After an error or a clean end, the watch waits
    /// by [`backoff`] and opens again, and its first message holds the current values.
    pub fn config_hashes(&self) -> impl Stream<Item = ClientEvent> + Send + 'static {
        let client = self.clone();
        let messages = watch(move || {
            let client = client.clone();
            async move { Ok(client.watch_config().await?.into_stream()) }
        });
        messages.flat_map(|message| futures::stream::iter(watch_events(message)))
    }
}

/// The events of one message of the watch of the configuration.
fn watch_events(message: proto::WatchConfigResponse) -> [ClientEvent; 3] {
    [
        ClientEvent::StoreHash(message.store_hash.into()),
        ClientEvent::ListChanges {
            instance_id: message.instance_id.into(),
            count: message.list_changes,
        },
        ClientEvent::DeviceName(message.device_name),
    ]
}

/// The stream of one open of a watch with messages of `T`.
pub(crate) type Items<T> = BoxStream<'static, Result<T, ClientError>>;

/// Each message of the streams that `open` gives. A failed open, an error and a clean end each open
/// again after a wait by [`backoff`]. Only a client that is not accepted ends it.
pub(crate) fn watch<T, O, F>(open: O) -> impl Stream<Item = T> + Send
where
    T: Send + 'static,
    O: FnMut() -> F + Send,
    F: Future<Output = Result<Items<T>, ClientError>> + Send,
{
    let state = (open, None::<Items<T>>, Reopen::new());
    futures::stream::unfold(state, |(mut open, mut stream, mut reopen)| async move {
        loop {
            let Some(items) = stream.as_mut() else {
                reopen.pause().await;
                match open().await {
                    Ok(items) => stream = Some(items),
                    Err(ClientError::NotAccepted(_)) => return None,
                    Err(_) => reopen.failed(),
                }
                continue;
            };
            if let Some(Ok(message)) = items.next().await {
                reopen.reached();
                return Some((message, (open, stream, reopen)));
            }
            stream = None;
            reopen.failed();
        }
    })
}

/// The wait before a stream opens again.
pub(crate) struct Reopen {
    backoff: ExponentialBackoff,
    /// The next open waits first.
    wait: bool,
}

impl Reopen {
    pub(crate) fn new() -> Self {
        Self {
            backoff: backoff(),
            wait: false,
        }
    }

    /// Waits by the backoff, if the last open failed or the last stream ended.
    pub(crate) async fn pause(&mut self) {
        if self.wait {
            tokio::time::sleep(self.backoff.next().unwrap_or(LONGEST_WAIT)).await;
        }
    }

    /// The open failed or the stream ended, so the next open waits.
    pub(crate) const fn failed(&mut self) {
        self.wait = true;
    }

    /// A message of the open stream came: the next open does not wait, and the backoff starts
    /// again.
    pub(crate) fn reached(&mut self) {
        self.backoff = backoff();
        self.wait = false;
    }
}

struct Resume {
    client: proto::ViewServiceClient<Transport>,
    cursor: Cursor,
    stream: Option<Opened<Events>>,
    reopen: Reopen,
    /// The client reported a loss, and no `Hello` resumed or reset it since then.
    lost: bool,
}

impl Resume {
    async fn next(&mut self) -> ClientEvent {
        loop {
            let Some(opened) = self.stream.as_mut() else {
                match self.open().await {
                    Ok(None) => continue,
                    Ok(Some(cause)) => return lost(cause),
                    Err(refused) => return ClientEvent::NotAccepted(refused),
                }
            };
            let message = opened.stream.message().await;
            let cause = match opened.read(message) {
                Ok(Some(message)) => {
                    if let Some(event) = self.message(message.to_owned_message()) {
                        return event;
                    }
                    continue;
                }
                Ok(None) => LostCause::Ended,
                Err(error) => LostCause::Failed(error),
            };
            self.stream = None;
            self.reopen.failed();
            if !std::mem::replace(&mut self.lost, true) {
                return lost(cause);
            }
        }
    }

    /// The answer to one message of the open stream, or none if the caller gets no event for it.
    fn message(&mut self, message: proto::SubscribeResponse) -> Option<ClientEvent> {
        match message.message? {
            Message::Hello(hello) => {
                self.reopen.reached();
                let answer = self.cursor.hello(*hello);
                if answer.is_some() {
                    self.lost = false;
                } else {
                    self.stream = None;
                }
                answer
            }
            Message::Event(event) => self.cursor.event(*event),
            Message::StreamsChanged(_) => {
                self.cursor.start_again();
                self.stream = None;
                None
            }
        }
    }

    /// Subscribes from the next number. After a failure, the next open waits by the backoff. Only a
    /// client that is not accepted gives an error.
    ///
    /// Gives the cause of a loss if the client ended its stream itself, to read the events again, and
    /// then cannot open the next one. No end of a stream reports that loss.
    async fn open(&mut self) -> Result<Option<LostCause>, NotAccepted> {
        self.reopen.pause().await;
        let from = self.cursor.open_from();
        let request = proto::SubscribeRequest {
            from_seq: from,
            ..Default::default()
        };
        match opened(
            proto::VIEW_SERVICE_SUBSCRIBE_SPEC,
            self.client.subscribe(request),
        )
        .await
        {
            Ok(stream) => self.stream = Some(stream),
            Err(ClientError::NotAccepted(refused)) => return Err(refused),
            Err(error) => {
                self.reopen.failed();
                if self.cursor.starts_again && !std::mem::replace(&mut self.lost, true) {
                    return Ok(Some(LostCause::Failed(error)));
                }
            }
        }
        Ok(None)
    }
}

/// Counts the loss of the event stream by `cause`, and gives its event.
fn lost(cause: LostCause) -> ClientEvent {
    stream_lost(match cause {
        LostCause::Ended => "ended",
        LostCause::Failed(_) => "failed",
    });
    ClientEvent::Lost(cause)
}

/// The state of a resume, with no IO: the events that the client holds, and the number that the open
/// stream started from.
#[derive(Debug)]
struct Cursor {
    /// The journal of the events that the client holds. It is none before a `Hello` with an id.
    journal: Option<Ulid>,
    /// The version of the streams of those events.
    streams_version: StreamsVersion,
    /// The number of the last one of them.
    last: u64,
    /// Whether the client must drop those events, so the next `Hello` of a stream from 1 resets it.
    starts_again: bool,
    opened_from: u64,
}

impl Cursor {
    /// A cursor at `position`, or before the first event with no position.
    fn new(position: Option<Position>) -> Self {
        let (journal, streams_version, last) = position.map_or_else(Default::default, |position| {
            let journal = position.journal.ulid();
            (journal, position.streams_version, position.last)
        });
        Self {
            journal,
            streams_version,
            last,
            starts_again: false,
            opened_from: 0,
        }
    }

    /// Notes that the events which the client holds are not valid any more.
    const fn start_again(&mut self) {
        self.starts_again = true;
    }

    /// The number of the next subscribe: the number after the last one. It is 1 if the cursor starts
    /// again, or if the last number is the largest one and has no next one. The `Hello` of that
    /// subscribe then resets the client.
    fn open_from(&mut self) -> u64 {
        let next = self.last.checked_add(1).filter(|_| !self.starts_again);
        self.opened_from = next.unwrap_or_else(|| {
            self.start_again();
            1
        });
        self.opened_from
    }

    /// The answer to the `Hello` of a stream. The same journal with the same version of the streams
    /// and at least the events that this client read resumes. Each other one resets the client. An
    /// id that is not a ULID, such as the empty id of an older server, matches no journal, so it
    /// always resets.
    ///
    /// A stream that the client opened from a number past 1 gives no answer for a `Hello` that
    /// does not resume: none means that the client subscribes again, from 1, and the `Hello` of that
    /// stream resets it. A reset always names the journal of the events that follow it.
    fn hello(&mut self, hello: proto::Hello) -> Option<ClientEvent> {
        let journal_id = JournalId::from(hello.journal_id);
        let streams_version = StreamsVersion::from(hello.streams_version);
        let (first_seq, last_seq) = (hello.first_seq, hello.last_seq);
        let id = journal_id.ulid();
        let same_events = id.is_some() && self.journal == id && last_seq >= self.last;
        let same_streams = self.streams_version == streams_version;
        if same_events && same_streams && !self.starts_again {
            return Some(ClientEvent::Resumed { last_seq });
        }
        if self.opened_from > 1 {
            self.start_again();
            return None;
        }
        self.journal = id;
        self.streams_version.clone_from(&streams_version);
        self.last = 0;
        self.starts_again = false;
        Some(ClientEvent::Reset {
            cause: if same_events && !same_streams {
                ResetCause::Streams
            } else {
                ResetCause::Journal
            },
            journal_id,
            streams_version,
            first_seq,
            last_seq,
        })
    }

    /// The answer to one event: the event, or none for a number at or below the last one, which
    /// the client read already.
    fn event(&mut self, event: proto::Event) -> Option<ClientEvent> {
        if event.seq <= self.last {
            return None;
        }
        self.last = event.seq;
        Some(ClientEvent::Event(event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use proptest::prelude::*;

    /// A cursor that read the events 1 to `last` of the journal `journal`, on a stream that it
    /// opened from `last + 1`.
    fn cursor_at(journal: &str, last: u64) -> Cursor {
        let mut cursor = Cursor::new(Some(Position {
            journal: journal.to_owned().into(),
            streams_version: V1.to_owned().into(),
            last,
        }));
        cursor.open_from();
        cursor
    }

    const V1: &str = "01ARZ3NDEKTSV4RRFFQ69G5FB1";
    const V2: &str = "01ARZ3NDEKTSV4RRFFQ69G5FB2";
    const J1: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
    const J2: &str = "01BX5ZZKBKACTAV9WEVGEMMVRZ";
    const J3: &str = "01BX5ZZKBKACTAV9WEVGEMMVS0";

    #[test]
    fn a_watch_message_names_its_instance_and_the_device() {
        let events = watch_events(proto::WatchConfigResponse {
            store_hash: "h".to_owned(),
            list_changes: 3,
            instance_id: "instance-a".to_owned(),
            device_name: "laptop".to_owned(),
            ..Default::default()
        });
        assert_eq!(
            events,
            [
                ClientEvent::StoreHash("h".to_owned().into()),
                ClientEvent::ListChanges {
                    instance_id: "instance-a".to_owned().into(),
                    count: 3
                },
                ClientEvent::DeviceName("laptop".to_owned()),
            ]
        );
    }

    /// The `Hello` of a journal `id` that holds the events 1 to `last_seq` with the streams of
    /// `version`.
    fn message(id: &str, version: &str, last_seq: u64) -> proto::Hello {
        proto::Hello {
            journal_id: id.to_owned(),
            streams_version: version.to_owned(),
            first_seq: 1,
            last_seq,
            ..Default::default()
        }
    }

    /// Gives `cursor` the `Hello` of a stream from its next number, of a journal `id` that holds
    /// the events 1 to `last_seq` with the streams of [`V1`].
    fn hello(cursor: &mut Cursor, id: &str, last_seq: u64) -> Option<ClientEvent> {
        cursor.open_from();
        cursor.hello(message(id, V1, last_seq))
    }

    fn reset(id: &str, last_seq: u64) -> ClientEvent {
        ClientEvent::Reset {
            cause: ResetCause::Journal,
            journal_id: id.to_owned().into(),
            streams_version: V1.to_owned().into(),
            first_seq: 1,
            last_seq,
        }
    }

    fn event(seq: u64) -> proto::Event {
        proto::Event {
            seq,
            ..Default::default()
        }
    }

    #[test]
    fn an_id_that_is_no_ulid_resets() {
        for id in ["", "j1"] {
            let mut cursor = cursor_at(id, 6);
            assert_eq!(hello(&mut cursor, id, 9), None, "{id:?}");
            assert_eq!(cursor.open_from(), 1, "{id:?}");
            assert_eq!(hello(&mut cursor, id, 9), Some(reset(id, 9)), "{id:?}");
        }
    }

    #[test]
    fn a_new_instance_with_the_same_journal_resumes() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(
            hello(&mut cursor, J1, 6),
            Some(ClientEvent::Resumed { last_seq: 6 })
        );
        assert_eq!((cursor.last, cursor.opened_from), (6, 7));
    }

    #[test]
    fn a_resume_names_the_last_number() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(
            hello(&mut cursor, J1, 9),
            Some(ClientEvent::Resumed { last_seq: 9 })
        );
    }

    #[test]
    fn a_new_journal_resets() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(hello(&mut cursor, J2, 9), None);
        assert_eq!(cursor.open_from(), 1);
        assert_eq!(hello(&mut cursor, J2, 9), Some(reset(J2, 9)));
    }

    #[test]
    fn a_reset_names_the_oldest_number() {
        let mut cursor = Cursor::new(None);
        cursor.open_from();
        assert_eq!(
            cursor.hello(proto::Hello {
                first_seq: 901,
                ..message(J1, V1, 1000)
            }),
            Some(ClientEvent::Reset {
                cause: ResetCause::Journal,
                journal_id: J1.to_owned().into(),
                streams_version: V1.to_owned().into(),
                first_seq: 901,
                last_seq: 1000
            })
        );
    }

    #[test]
    fn the_journal_changes_again_before_the_new_subscribe() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(hello(&mut cursor, J2, 500), None);
        assert_eq!(hello(&mut cursor, J3, 2), Some(reset(J3, 2)));
    }

    #[test]
    fn a_journal_behind_the_client() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(hello(&mut cursor, J1, 4), None);
        assert_eq!(cursor.open_from(), 1);
        assert_eq!(hello(&mut cursor, J1, 4), Some(reset(J1, 4)));
    }

    #[test]
    fn a_position_at_the_largest_number_subscribes_from_the_first_event() {
        let mut cursor = Cursor::new(Some(Position {
            journal: J1.to_owned().into(),
            streams_version: V1.to_owned().into(),
            last: u64::MAX,
        }));
        assert_eq!(
            (cursor.open_from(), cursor.hello(message(J1, V1, 5))),
            (1, Some(reset(J1, 5)))
        );
    }

    #[test]
    fn another_version_of_the_streams_resets() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(cursor.hello(message(J1, V2, 9)), None);
        assert_eq!(cursor.open_from(), 1);
        assert_eq!(
            cursor.hello(message(J1, V2, 9)),
            Some(ClientEvent::Reset {
                cause: ResetCause::Streams,
                journal_id: J1.to_owned().into(),
                streams_version: V2.to_owned().into(),
                first_seq: 1,
                last_seq: 9,
            })
        );
    }

    #[test]
    fn an_old_copy_of_the_journal_with_another_version_of_the_streams() {
        let mut cursor = cursor_at(J1, 6);
        assert_eq!(cursor.hello(message(J1, V2, 4)), None);
        cursor.open_from();
        let answer = cursor.hello(message(J1, V2, 4));
        assert!(
            matches!(
                answer,
                Some(ClientEvent::Reset {
                    cause: ResetCause::Journal,
                    ..
                })
            ),
            "{answer:?}"
        );
    }

    #[test]
    fn a_change_of_the_streams_waits_for_nothing() {
        let client = PortalClient::unix("/nonexistent/s.sock");
        let mut resume = Resume {
            client: client.services.view.clone(),
            cursor: cursor_at(J1, 6),
            stream: None,
            reopen: Reopen::new(),
            lost: false,
        };
        let changed = proto::StreamsChanged {
            streams_version: V2.to_owned(),
            ..Default::default()
        };
        let answer = resume.message(proto::SubscribeResponse {
            message: Some(Message::StreamsChanged(Box::new(changed))),
            ..Default::default()
        });
        assert_eq!(
            (
                answer,
                resume.reopen.wait,
                resume.lost,
                resume.cursor.open_from()
            ),
            (None, false, false, 1)
        );
    }

    #[tokio::test]
    async fn a_server_that_goes_away_after_a_change_of_the_streams() {
        let client = PortalClient::unix("/nonexistent/s.sock");
        let mut resume = Resume {
            client: client.services.view.clone(),
            cursor: cursor_at(J1, 6),
            stream: None,
            reopen: Reopen::new(),
            lost: false,
        };
        resume.message(proto::SubscribeResponse {
            message: Some(Message::StreamsChanged(Box::default())),
            ..Default::default()
        });
        // No server listens, so the next subscribe fails.
        let answer = resume.next().await;
        assert!(
            matches!(answer, ClientEvent::Lost(LostCause::Failed(_))),
            "{answer:?}"
        );
    }

    #[test]
    fn an_event_at_or_below_the_last_one_is_dropped() {
        let mut cursor = cursor_at(J1, 6);
        let answers = [6, 5, 7].map(|seq| cursor.event(event(seq)));
        assert_eq!(answers, [None, None, Some(ClientEvent::Event(event(7)))]);
    }

    /// One step of a stream of the server, as the resume sees it.
    #[derive(Clone, Debug)]
    enum Step {
        /// The client subscribes again.
        Open,
        /// The `Hello` of a stream: the journal, of three, the version of its streams, of two, and
        /// the number of its last event.
        Hello(usize, usize, u64),
        /// The server says that the streams changed, which ends the stream.
        Changed,
        /// An event with its number.
        Event(u64),
    }

    fn step() -> impl Strategy<Value = Step> {
        prop_oneof![
            Just(Step::Open),
            (0..3usize, 0..2usize, 0..20u64)
                .prop_map(|(journal, version, last)| Step::Hello(journal, version, last)),
            Just(Step::Changed),
            (0..20u64).prop_map(Step::Event),
        ]
    }

    proptest! {
        /// Since the last reset, the stream gives no event with a number at or below the last
        /// one, and each event has the journal and the version of the streams of that reset. A
        /// stream gives its `Hello` before its events, so an event before the first `Hello`
        /// of a stream, or after a `Hello` that ends the stream, never reaches the cursor.
        #[test]
        fn events_rise_between_resets(steps in prop::collection::vec(step(), 0..60)) {
            let mut cursor = Cursor::new(None);
            let mut open = false;
            let mut last_given = None::<u64>;
            let mut held = None;
            for step in steps {
                match step {
                    Step::Open => {
                        cursor.open_from();
                        open = false;
                    }
                    Step::Hello(journal, version, last) => {
                        let hello = message([J1, J2, J3][journal], [V1, V2][version], last);
                        match cursor.hello(hello) {
                            Some(ClientEvent::Reset { .. }) => {
                                last_given = None;
                                held = Some((journal, version));
                            }
                            Some(_) => prop_assert_eq!(held, Some((journal, version))),
                            None => {
                                open = false;
                                continue;
                            }
                        }
                        open = true;
                    }
                    Step::Changed => {
                        cursor.start_again();
                        cursor.open_from();
                        open = false;
                    }
                    Step::Event(seq) if open => {
                        if let Some(ClientEvent::Event(given)) = cursor.event(event(seq)) {
                            prop_assert!(last_given.is_none_or(|last| given.seq > last));
                            last_given = Some(given.seq);
                        }
                    }
                    Step::Event(_) => {}
                }
            }
        }
    }

    /// Sleeps each wait of the backoff on the paused clock, as the resume does, and returns
    /// each wait.
    async fn waits(count: usize) -> Vec<Duration> {
        let mut backoff = backoff();
        let mut waits = Vec::new();
        for _ in 0..count {
            let wait = backoff.next().unwrap();
            tokio::time::sleep(wait).await;
            waits.push(wait);
        }
        waits
    }

    #[tokio::test(start_paused = true)]
    async fn backoff_schedule() {
        let millis: Vec<u128> = waits(8).await.iter().map(Duration::as_millis).collect();
        assert_eq!(millis, [100, 200, 400, 800, 1600, 3200, 5000, 5000]);
    }

    /// A watch whose opens give `opens` in order: a list of hashes for a stream that ends after
    /// them, or `None` for a failed open. The count of opens comes back in `count`.
    fn scripted(
        opens: Vec<Option<Vec<&'static str>>>,
        count: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> impl Stream<Item = ClientEvent> {
        let mut opens = opens.into_iter();
        let messages = watch(move || {
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let next = opens.next();
            async move {
                match next {
                    Some(Some(hashes)) => Ok(Box::pin(futures::stream::iter(
                        hashes.into_iter().map(|hash| {
                            Ok(proto::WatchConfigResponse {
                                store_hash: hash.to_owned(),
                                ..Default::default()
                            })
                        }),
                    )) as Items<_>),
                    Some(None) => Err(ClientError::Failed {
                        code: crate::Code::Unavailable,
                        message: String::new(),
                    }),
                    None => Ok(Box::pin(futures::stream::pending()) as Items<_>),
                }
            }
        });
        messages.map(|message: proto::WatchConfigResponse| {
            ClientEvent::StoreHash(message.store_hash.into())
        })
    }

    fn hash(text: &str) -> ClientEvent {
        ClientEvent::StoreHash(text.to_owned().into())
    }

    #[tokio::test(start_paused = true)]
    async fn the_watch_reports_each_hash() {
        let count = std::sync::Arc::default();
        let hashes: Vec<ClientEvent> = scripted(vec![Some(vec!["a", "b"])], count)
            .take(2)
            .collect()
            .await;
        assert_eq!(hashes, [hash("a"), hash("b")]);
    }

    #[tokio::test(start_paused = true)]
    async fn the_watch_opens_again() {
        let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let opens = vec![Some(vec!["a"]), None, Some(vec!["b"])];
        let hashes: Vec<ClientEvent> = scripted(opens, std::sync::Arc::clone(&count))
            .take(2)
            .collect()
            .await;
        assert_eq!(
            (hashes, count.load(std::sync::atomic::Ordering::SeqCst)),
            (vec![hash("a"), hash("b")], 3)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_watch_waits_before_each_open_after_a_loss() {
        let count = std::sync::Arc::default();
        let opens = vec![Some(vec!["a"]), None, Some(vec!["b"])];
        let start = tokio::time::Instant::now();
        let hashes: Vec<ClientEvent> = scripted(opens, count).take(2).collect().await;
        // The timer of the paused clock rounds each sleep up to the next millisecond.
        let waited = start.elapsed();
        assert_eq!(
            (
                hashes,
                waited >= Duration::from_millis(300),
                waited < Duration::from_millis(310)
            ),
            (vec![hash("a"), hash("b")], true, true)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn backoff_runs_past_four_tries() {
        let waits = waits(100).await;
        assert_eq!(waits.len(), 100);
        assert_eq!(waits[99], LONGEST_WAIT);
    }
}
