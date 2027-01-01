//! The backup and the restore of the journal file through the API: the messages of
//! `BackupJournal` and `RestoreJournal`, and the stream of a backup.

use std::collections::BTreeMap;
use std::sync::Arc;

use connectrpc::{ConnectError, InboundStream, ServiceStream};
use futures::StreamExt as _;
use mu_config::stream::{StreamName, Streams};
use mu_core::journal::file::{Hash, time_ns, time_of};
use mu_core::{
    Chain, Event, EventKind, Head, Journal, JournalError, Metadata, NoTurn, Portal, RestoreError,
    RestoreTurn, Restored, Seq, Source, StoredEvent, Ulid, VersionsHold, WorldName,
};
use mu_proto as proto;
use proto::__buffa::oneof::backup_journal_response::Part as BackupPart;
use proto::__buffa::oneof::restore_journal_request::Part as RestorePart;
use tokio::sync::OwnedRwLockWriteGuard;

use crate::presence::Presence;

/// The number of events in one message of a backup.
pub(crate) const PAGE: usize = 256;

/// The version of the backup that this server writes.
const VERSION: u32 = 3;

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
        version: VERSION,
        ..Default::default()
    }
}

/// The message of the stored event `row`. The name of its world comes from `worlds`, the names
/// at the start of the backup, so a rename during the backup changes no line.
fn stored_event(row: &StoredEvent, worlds: &BTreeMap<Ulid, WorldName>) -> proto::StoredEvent {
    let event = &row.event;
    let world = row
        .world_id
        .and_then(|id| worlds.get(&id))
        .unwrap_or(&event.world);
    proto::StoredEvent {
        seq: event.seq.0,
        id: event.id.to_string(),
        origin_journal: row.origin_journal.to_string(),
        origin_seq: row.origin_seq.0,
        world: world.to_string(),
        kind: event.kind.name().to_owned(),
        source: event.source.name().to_owned(),
        text: event.text.clone(),
        time_ns: time_ns(event.time),
        depth: u32::from(event.depth),
        metadata: event
            .metadata
            .iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
        hash: row.hash.to_vec(),
        world_id: row
            .world_id
            .map_or_else(Vec::new, |id| id.to_bytes().to_vec()),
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

/// The encoding of the hashes of a backup with the header message `header`.
fn chain_of(header: &proto::JournalHeader) -> Result<Chain, String> {
    match header.version {
        0 | 1 => Ok(Chain::V1),
        2 => Ok(Chain::V2),
        VERSION => Ok(Chain::V3),
        other => Err(format!(
            "the backup has the version {other}, and this server reads the versions 1 to {VERSION}"
        )),
    }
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
        worlds: BTreeMap::new(),
    })
}

/// The metadata and the streams of the message `event` of a backup with the hashes of `chain`. The
/// hashes of an older backup cover the streams, and the restore makes the metadata from them.
fn metadata_and_streams(
    event: &proto::StoredEvent,
    chain: Chain,
) -> Result<(Metadata, Streams), String> {
    if chain == Chain::V3 {
        let pairs = event
            .metadata
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()));
        let metadata = Metadata::new(pairs).map_err(|error| error.to_string())?;
        let streams = metadata.streams(Streams::main());
        return Ok((metadata, streams));
    }
    let names = event
        .streams
        .iter()
        .map(|name| StreamName::stored(name).map_err(|error| format!("streams: {error}")))
        .collect::<Result<Vec<_>, _>>()?;
    let streams = Streams::new(names).map_err(|error| format!("streams: {error}"))?;
    Ok((Metadata::default(), streams))
}

/// The stored event of the message `event` of a backup with the hashes of `chain`.
fn event_of(event: &proto::StoredEvent, chain: Chain) -> Result<StoredEvent, String> {
    let (metadata, streams) = metadata_and_streams(event, chain)?;
    let world_id = match event.world_id.as_slice() {
        [] => None,
        bytes => Some(Ulid::from_bytes(bytes.try_into().map_err(|_| {
            format!("world_id has {} bytes, and an id has 16", bytes.len())
        })?)),
    };
    Ok(StoredEvent {
        event: Event {
            seq: Seq(event.seq),
            id: ulid("id", &event.id)?,
            world: event
                .world
                .parse()
                .map_err(|error| format!("world: {error}"))?,
            world_id,
            kind: EventKind::from_name(&event.kind)
                .ok_or_else(|| format!("kind: no kind {:?}", event.kind))?,
            source: Source::from_name(&event.source)
                .ok_or_else(|| format!("source: no source {:?}", event.source))?,
            text: event.text.clone(),
            time: time_of(event.time_ns),
            depth: u8::try_from(event.depth)
                .map_err(|_| format!("depth: {} is above 255", event.depth))?,
            metadata,
            streams,
            ways: mu_config::Ways::NONE,
        },
        origin_journal: ulid("origin_journal", &event.origin_journal)?,
        origin_seq: Seq(event.origin_seq),
        hash: hash("hash", &event.hash)?,
        world_id,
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
    let worlds = Arc::new(head.worlds.clone());
    let events = futures::stream::unfold(Some(head.anchor_seq.next()), move |next| {
        let journal = Arc::clone(&journal);
        let worlds = Arc::clone(&worlds);
        async move {
            let from = next.filter(|from| *from <= last)?;
            let rows = match journal.stored(from, page) {
                Ok(rows) => rows,
                Err(error) => return Some((Err(status(&error, None)), None)),
            };
            let rows: Vec<_> = rows
                .iter()
                .take_while(|row| row.event.seq <= last)
                .map(|row| stored_event(row, &worlds))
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

/// The API error of a restore that gets no turn.
fn refused(refusal: NoTurn) -> ConnectError {
    match refusal {
        NoTurn::Busy => status(&RestoreError::Busy, None),
        NoTurn::NotWaiting => ConnectError::failed_precondition(format!(
            "{refusal}: start it with mu server --wait-for-restore"
        )),
    }
}

/// The API error of a restore after which the journal gives no id for the worlds of `failed`, or
/// none for no such world.
pub(crate) fn failed_ids(failed: &[(WorldName, JournalError)]) -> Option<ConnectError> {
    let (_, first) = failed.first()?;
    let names: Vec<&str> = failed.iter().map(|(world, _)| world.as_str()).collect();
    Some(ConnectError::internal(format!(
        "the restored journal is in place, but it cannot store the id of {}: {}. Remove the cause, and then start the server again with mu server restart",
        mu_config::listed(&names),
        first.cause()
    )))
}

/// A restore that replaced the journal.
pub(crate) struct Swapped {
    pub(crate) restored: Restored,
    /// The count of the events of the restored journal.
    pub(crate) events: u64,
    /// The turn of the restore, for the release of the worlds.
    pub(crate) turn: RestoreTurn,
    /// Keeps the reports of the devices out. The caller drops it when the server has the new ids.
    pub(crate) reports: OwnedRwLockWriteGuard<()>,
    /// Holds the version of the streams back. The caller drops it when each world judged its lines.
    pub(crate) versions: VersionsHold,
}

/// Feeds each message of `requests` to a restore of the journal of `portal`. The first message
/// is the header. Each error about a header or an event names its line.
pub(crate) async fn restore(
    portal: &Portal,
    presence: &Presence,
    mut requests: InboundStream<proto::RestoreJournalRequest>,
) -> Result<Swapped, ConnectError> {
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
    let chain = chain_of(&header).map_err(|text| bad(header_line, text))?;
    let head = head_of(&header).map_err(|text| bad(header_line, text))?;
    let mut restore = portal
        .journal()
        .restore(&head, chain)
        .map_err(|error| status(&error, Some(header_line)))?;
    // The journal refuses a second restore until `finish` ends, and the turn refuses it until the
    // release. The turn starts here, so the two times overlap.
    let turn = portal.take_restore().map_err(refused)?;
    let mut count = 0_u64;
    while let Some(message) = requests.next().await {
        let message = message?.to_owned_message();
        let line = message.line;
        let event = match message.part {
            Some(RestorePart::Event(event)) => event,
            Some(RestorePart::Header(_)) => return Err(bad(line, "a second header".to_owned())),
            None => return Err(bad(line, "the line holds no event".to_owned())),
        };
        let stored = event_of(&event, chain).map_err(|text| bad(line, text))?;
        restore
            .event(&stored)
            .map_err(|error| status(&error, Some(line)))?;
        count += 1;
    }
    let reports = presence.hold_reports().await;
    let versions = portal.journal().stream_versions().hold();
    let restored = restore
        .finish()
        .map_err(|error| status(&error, Some(header_line)))?;
    let events = count.saturating_sub(restored.dropped_prompts);
    Ok(Swapped {
        restored,
        events,
        turn,
        reports,
        versions,
    })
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
                metadata: Metadata::default(),
                streams: Streams::main(),
                ways: mu_config::Ways::NONE,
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
        journal
            .append(&NewEvent {
                world: "alpha/aria".parse().unwrap(),
                kind: EventKind::Line,
                source: Source::Game,
                text: "Bob".to_owned(),
                depth: 0,
                metadata: Metadata::player_names(),
                streams: Streams::player_names(),
                ways: mu_config::Ways::NONE,
            })
            .unwrap();
        let rows = journal.stored(Seq(1), 2).unwrap();
        let head = journal.head().unwrap();
        for row in rows {
            let message = stored_event(&row, &head.worlds);
            assert_eq!(event_of(&message, Chain::V3).unwrap(), row);
        }
        let message = header(&head, "test");
        assert_eq!(chain_of(&message), Ok(Chain::V3));
        // The header of a backup names no world: its events do.
        let named = Head {
            worlds: BTreeMap::new(),
            ..head
        };
        assert_eq!(head_of(&message).unwrap(), named);
    }

    #[test]
    fn the_version_names_the_chain() {
        let of = |version| {
            chain_of(&proto::JournalHeader {
                version,
                ..Default::default()
            })
        };
        assert_eq!(
            (of(0), of(1), of(2), of(3)),
            (Ok(Chain::V1), Ok(Chain::V1), Ok(Chain::V2), Ok(Chain::V3))
        );
        assert!(of(4).unwrap_err().contains("version 4"));
    }

    #[tokio::test]
    async fn a_rename_between_two_pages_keeps_the_first_name() {
        let dir = tempfile::tempdir().unwrap();
        let journal: Arc<dyn Journal> =
            Arc::new(FileJournal::open(&dir.path().join("j.db")).unwrap());
        for n in 1..=4 {
            append(&*journal, &n.to_string());
        }
        let head = journal.head().unwrap();
        let mut stream = backup_stream(Arc::clone(&journal), &head, "test", 2);
        let mut worlds = Vec::new();
        let mut keys = Vec::new();
        let mut renamed = false;
        while let Some(message) = stream.next().await {
            if let Some(BackupPart::Events(events)) = message.unwrap().part {
                worlds.extend(events.events.iter().map(|event| event.world.clone()));
                keys.extend(events.events.iter().map(|event| event.world_id.clone()));
                if !renamed {
                    journal
                        .rename_world(
                            &"alpha/aria".parse().unwrap(),
                            &"gamma/gil".parse().unwrap(),
                        )
                        .unwrap();
                    renamed = true;
                }
            }
        }
        assert_eq!(worlds, ["alpha/aria"; 4]);
        assert_eq!(keys.len(), 4);
        assert_eq!(keys[0].len(), 16);
        assert!(keys.iter().all(|key| *key == keys[0]));
    }
}
