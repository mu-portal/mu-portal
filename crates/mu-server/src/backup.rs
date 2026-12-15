//! The backup and the restore of the journal file through the API: the messages of
//! `BackupJournal` and `RestoreJournal`, and the stream of a backup.

use std::sync::Arc;

use connectrpc::{ConnectError, InboundStream, ServiceStream};
use futures::StreamExt as _;
use mu_config::stream::{StreamName, Streams};
use mu_core::journal::file::{Hash, time_ns, time_of};
use mu_core::{Event, EventKind, Head, Journal, RestoreError, Seq, Source, StoredEvent, Ulid};
use mu_proto as proto;
use proto::__buffa::oneof::backup_journal_response::Part as BackupPart;
use proto::__buffa::oneof::restore_journal_request::Part as RestorePart;

/// The number of events in one message of a backup.
pub(crate) const PAGE: usize = 256;

/// The header message of `head`, made by the server of version `mu`.
fn header(head: &Head, mu: &str) -> proto::JournalHeader {
    proto::JournalHeader {
        journal_id: head.journal_id.to_string(),
        created_ms: head.created_ms,
        anchor_seq: head.anchor_seq.0,
        anchor_hash: head.anchor_hash.to_vec(),
        last_seq: head.last_seq.0,
        last_hash: head.last_hash.to_vec(),
        mu_version: mu.to_owned(),
        ..Default::default()
    }
}

/// The message of the stored event `row`.
fn stored_event(row: &StoredEvent) -> proto::StoredEvent {
    let event = &row.event;
    proto::StoredEvent {
        seq: event.seq.0,
        id: event.id.to_string(),
        origin_journal: row.origin_journal.to_string(),
        origin_seq: row.origin_seq.0,
        world: event.world.to_string(),
        kind: event.kind.name().to_owned(),
        source: event.source.name().to_owned(),
        text: event.text.clone(),
        time_ns: time_ns(event.time),
        depth: u32::from(event.depth),
        streams: event.streams.to_wire(),
        hash: row.hash.to_vec(),
        ..Default::default()
    }
}

fn ulid(field: &str, text: &str) -> Result<Ulid, String> {
    Ulid::from_string(text).map_err(|_| format!("{field} is not a ULID: {text:?}"))
}

fn hash(field: &str, bytes: &[u8]) -> Result<Hash, String> {
    bytes
        .try_into()
        .map_err(|_| format!("{field} has {} bytes, and a hash has 64", bytes.len()))
}

/// The head of the header message `header`.
fn head_of(header: &proto::JournalHeader) -> Result<Head, String> {
    Ok(Head {
        journal_id: ulid("journal_id", &header.journal_id)?,
        created_ms: header.created_ms,
        anchor_seq: Seq(header.anchor_seq),
        anchor_hash: hash("anchor_hash", &header.anchor_hash)?,
        last_seq: Seq(header.last_seq),
        last_hash: hash("last_hash", &header.last_hash)?,
    })
}

/// The stored event of the message `event`.
fn event_of(event: &proto::StoredEvent) -> Result<StoredEvent, String> {
    let names = event
        .streams
        .iter()
        .map(|name| StreamName::stored(name).map_err(|error| format!("streams: {error}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(StoredEvent {
        event: Event {
            seq: Seq(event.seq),
            id: ulid("id", &event.id)?,
            world: event
                .world
                .parse()
                .map_err(|error| format!("world: {error}"))?,
            kind: EventKind::from_name(&event.kind)
                .ok_or_else(|| format!("kind: no kind {:?}", event.kind))?,
            source: Source::from_name(&event.source)
                .ok_or_else(|| format!("source: no source {:?}", event.source))?,
            text: event.text.clone(),
            time: time_of(event.time_ns),
            depth: u8::try_from(event.depth)
                .map_err(|_| format!("depth: {} is above 255", event.depth))?,
            streams: Streams::new(names).map_err(|error| format!("streams: {error}"))?,
        },
        origin_journal: ulid("origin_journal", &event.origin_journal)?,
        origin_seq: Seq(event.origin_seq),
        hash: hash("hash", &event.hash)?,
    })
}

/// The API error of a refused backup or restore. `line` is the line of the backup that the
/// error is about, if there is one.
pub(crate) fn status(error: &RestoreError, line: Option<u64>) -> ConnectError {
    let at = |text: String| match line {
        Some(line) => format!("line {line}: {text}"),
        None => text,
    };
    match error {
        RestoreError::InMemory | RestoreError::HoldsEvents => {
            ConnectError::failed_precondition(error.to_string())
        }
        RestoreError::BadHead(_) | RestoreError::BadEvent { .. } => {
            ConnectError::invalid_argument(at(error.to_string()))
        }
        RestoreError::EndsEarly(_) => ConnectError::invalid_argument(error.to_string()),
        RestoreError::Busy => ConnectError::aborted(error.to_string()),
        RestoreError::Journal(_) => ConnectError::unavailable(error.to_string()),
        RestoreError::Swapped(_) => ConnectError::internal(error.to_string()),
    }
}

/// The stream of a backup of `journal` with the header `head`: the header, then the stored
/// events up to the last event of `head`, `page` events in each message. The pages are read
/// as the stream is read. The stream stops at the last event of `head`, so an event that the
/// journal records later is never in it.
pub(crate) fn backup_stream(
    journal: Arc<dyn Journal>,
    head: &Head,
    mu: &str,
    page: usize,
) -> ServiceStream<proto::BackupJournalResponse> {
    let first = proto::BackupJournalResponse {
        part: Some(BackupPart::from(header(head, mu))),
        ..Default::default()
    };
    let last = head.last_seq;
    let events = futures::stream::unfold(Some(head.anchor_seq.next()), move |next| {
        let journal = Arc::clone(&journal);
        async move {
            let from = next.filter(|from| *from <= last)?;
            let rows = match journal.stored(from, page) {
                Ok(rows) => rows,
                Err(error) => return Some((Err(status(&error, None)), None)),
            };
            let rows: Vec<_> = rows
                .iter()
                .take_while(|row| row.event.seq <= last)
                .map(stored_event)
                .collect();
            let Some(end) = rows.last().map(|row| Seq(row.seq)) else {
                let gap = ConnectError::internal(format!("the journal holds no event {from}"));
                return Some((Err(gap), None));
            };
            let message = proto::BackupJournalResponse {
                part: Some(BackupPart::Events(Box::new(proto::StoredEvents {
                    events: rows,
                    ..Default::default()
                }))),
                ..Default::default()
            };
            Some((Ok(message), Some(end.next())))
        }
    });
    Box::pin(futures::stream::once(async { Ok(first) }).chain(events))
}

/// Feeds each message of `requests` to a restore of `journal`. The first message is the
/// header. Each error about a header or an event names its line. Gives the head of the
/// restored journal and the count of its events.
pub(crate) async fn restore(
    journal: &Arc<dyn Journal>,
    mut requests: InboundStream<proto::RestoreJournalRequest>,
) -> Result<(Head, u64), ConnectError> {
    let Some(first) = requests.next().await else {
        return Err(ConnectError::invalid_argument("the backup is empty"));
    };
    let first = first?.to_owned_message();
    let header_line = first.line;
    let bad =
        |line: u64, text: String| ConnectError::invalid_argument(format!("line {line}: {text}"));
    let Some(RestorePart::Header(header)) = first.part else {
        return Err(bad(
            header_line,
            "the first line is not a header".to_owned(),
        ));
    };
    let head = head_of(&header).map_err(|text| bad(header_line, text))?;
    let mut restore = journal
        .restore(&head)
        .map_err(|error| status(&error, Some(header_line)))?;
    let mut count = 0_u64;
    while let Some(message) = requests.next().await {
        let message = message?.to_owned_message();
        let line = message.line;
        let event = match message.part {
            Some(RestorePart::Event(event)) => event,
            Some(RestorePart::Header(_)) => return Err(bad(line, "a second header".to_owned())),
            None => return Err(bad(line, "the line holds no event".to_owned())),
        };
        let stored = event_of(&event).map_err(|text| bad(line, text))?;
        restore
            .event(&stored)
            .map_err(|error| status(&error, Some(line)))?;
        count += 1;
    }
    let head = restore
        .finish()
        .map_err(|error| status(&error, Some(header_line)))?;
    Ok((head, count))
}

#[cfg(test)]
mod tests {
    use mu_core::{FileJournal, NewEvent};

    use super::*;

    fn append(journal: &dyn Journal, text: &str) {
        journal
            .append(&NewEvent {
                world: "alpha/aria".parse().unwrap(),
                kind: EventKind::Line,
                source: Source::Game,
                text: text.to_owned(),
                depth: 0,
                streams: Streams::main(),
            })
            .unwrap();
    }

    fn seqs(message: &proto::BackupJournalResponse) -> Vec<u64> {
        match &message.part {
            Some(BackupPart::Events(events)) => {
                events.events.iter().map(|event| event.seq).collect()
            }
            other => panic!("not events: {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_backup_stops_at_its_head() {
        let dir = tempfile::tempdir().unwrap();
        let journal: Arc<dyn Journal> =
            Arc::new(FileJournal::open(&dir.path().join("j.db")).unwrap());
        for n in 1..=5 {
            append(&*journal, &n.to_string());
        }
        let head = journal.head().unwrap();
        let mut stream = backup_stream(Arc::clone(&journal), &head, "test", 2);
        let first = stream.next().await.unwrap().unwrap();
        let Some(BackupPart::Header(header)) = first.part else {
            panic!("not a header: {first:?}");
        };
        assert_eq!(header.last_seq, 5);
        append(&*journal, "6");
        let mut all = Vec::new();
        while let Some(message) = stream.next().await {
            all.extend(seqs(&message.unwrap()));
        }
        assert_eq!(all, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_message_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
        append(&journal, "one");
        let row = journal.stored(Seq(1), 1).unwrap().remove(0);
        assert_eq!(event_of(&stored_event(&row)).unwrap(), row);
        let head = journal.head().unwrap();
        assert_eq!(head_of(&header(&head, "test")).unwrap(), head);
    }
}
