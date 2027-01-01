//! The file of a backup of the journal: JSON Lines, a header line and then one line for each
//! event. `crates/mu-cli/schemas/journal-backup-v3.schema.json` defines the lines of the version 3.
//! A restore still reads the versions 1 and 2, whose files are beside it.

use mu_core::{Metadata, Ulid};
use mu_proto as proto;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::error::Category;
use thiserror::Error;

/// The `format` text of the header.
pub const FORMAT: &str = "mu-journal-backup";

/// The format version of a server of this build. Its event lines hold the metadata of their event.
pub const VERSION: u64 = 3;

/// The first format version whose event lines hold the id of their world.
const WORLD_KEYS: u32 = 2;

/// The first format version whose event lines hold metadata in the place of streams.
const METADATA: u32 = 3;

/// The oldest format version that this build reads.
pub const OLDEST_VERSION: u64 = 1;

/// A line of a backup that does not read. The text names the line.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("line {line}: {reason}")]
pub struct LineError {
    /// The number of the line, from 1.
    pub line: u64,
    /// What is wrong with the line.
    pub reason: String,
}

/// The header line.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HeaderLine {
    format: String,
    version: u64,
    mu: String,
    journal_id: String,
    created_ms: i64,
    anchor_seq: u64,
    anchor_hash: String,
    last_seq: u64,
    last_hash: String,
}

/// An event line.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EventLine {
    seq: u64,
    id: String,
    origin_journal: String,
    origin_seq: u64,
    world: String,
    /// The id of the world, a ULID. A line of the version 1 has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    world_key: Option<String>,
    kind: String,
    source: String,
    text: String,
    #[serde(serialize_with = "decimal", deserialize_with = "from_decimal")]
    time_ns: i64,
    depth: u8,
    /// The streams, which only a line of the versions 1 and 2 has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    streams: Option<Vec<String>>,
    /// The metadata, which a line of the versions 1 and 2 does not have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    metadata: Option<Metadata>,
    hash: String,
}

/// Writes `value` as a decimal string, so a reader that reads numbers as doubles does not
/// round it.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde gives a serialize_with function a reference"
)]
fn decimal<S: Serializer>(value: &i64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}

fn from_decimal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let text = String::deserialize(deserializer)?;
    text.parse().map_err(|_| {
        serde::de::Error::custom(format!("time_ns is not a decimal integer: {text:?}"))
    })
}

/// The line of the header `header`, with no line end. A header with no version is a header
/// of the version 1.
///
/// # Errors
///
/// The reason of a header that does not serialize.
pub fn header_line(header: &proto::JournalHeader) -> Result<String, String> {
    line(&HeaderLine {
        format: FORMAT.to_owned(),
        version: u64::from(header.version).max(OLDEST_VERSION),
        mu: header.mu_version.clone(),
        journal_id: header.journal_id.clone(),
        created_ms: header.created_ms,
        anchor_seq: header.anchor_seq,
        anchor_hash: hex::encode(&header.anchor_hash),
        last_seq: header.last_seq,
        last_hash: hex::encode(&header.last_hash),
    })
}

/// The line of the stored event `event` in the version `version` of its header, with no line end.
/// The server gives the version, so a server that is older than this build gives an older one.
///
/// # Errors
///
/// The reason of an event with a depth above 255, with a world id that is not 16 bytes or with
/// metadata that breaks a rule, which the journal never holds, or of an event that does not
/// serialize.
pub fn event_line(event: &proto::StoredEvent, version: u32) -> Result<String, String> {
    let depth = u8::try_from(event.depth).map_err(|_| {
        format!(
            "event {} has the depth {}, past 255",
            event.seq, event.depth
        )
    })?;
    let world_key = match event.world_id.as_slice() {
        [] => None,
        bytes => Some(
            <[u8; 16]>::try_from(bytes)
                .map(|bytes| Ulid::from_bytes(bytes).to_string())
                .map_err(|_| {
                    format!(
                        "event {} has a world id of {} bytes, and an id has 16",
                        event.seq,
                        bytes.len()
                    )
                })?,
        ),
    };
    let pairs = event
        .metadata
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()));
    let metadata = Metadata::new(pairs).map_err(|error| format!("event {}: {error}", event.seq))?;
    line(&EventLine {
        seq: event.seq,
        id: event.id.clone(),
        origin_journal: event.origin_journal.clone(),
        origin_seq: event.origin_seq,
        world: event.world.clone(),
        world_key,
        kind: event.kind.clone(),
        source: event.source.clone(),
        text: event.text.clone(),
        time_ns: event.time_ns,
        depth,
        streams: (version < METADATA).then(|| event.streams.clone()),
        metadata: (version >= METADATA).then_some(metadata),
        hash: hex::encode(&event.hash),
    })
}

fn line(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string(value).map_err(|error| error.to_string())
}

/// The reason of a line that `serde_json` refuses.
fn reason(error: &serde_json::Error) -> String {
    match error.classify() {
        Category::Syntax | Category::Eof | Category::Io => format!("the line is not JSON: {error}"),
        Category::Data => format!("the line does not have the fields of its format: {error}"),
    }
}

fn hash_of(field: &str, text: &str) -> Result<Vec<u8>, String> {
    if text.len() != 128 || text.bytes().any(|byte| byte.is_ascii_uppercase()) {
        return Err(format!("{field} is not 128 lowercase hexadecimal digits"));
    }
    hex::decode(text).map_err(|_| format!("{field} is not 128 lowercase hexadecimal digits"))
}

/// Reads the header at line `number`.
///
/// # Errors
///
/// A [`LineError`] for a line that is not JSON, another format or version, or a line that does
/// not have the fields of a header.
pub fn read_header(number: u64, text: &str) -> Result<proto::JournalHeader, LineError> {
    let bad = |reason: String| LineError {
        line: number,
        reason,
    };
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| bad(reason(&error)))?;
    match value.get("format").and_then(serde_json::Value::as_str) {
        Some(FORMAT) => {}
        Some(other) => return Err(bad(format!("the format is {other:?}, not {FORMAT:?}"))),
        None => return Err(bad(format!("the line has no format {FORMAT:?}"))),
    }
    let version = match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(version @ OLDEST_VERSION..=VERSION) => version,
        Some(other) => {
            return Err(bad(format!(
                "the version is {other}, and this mu reads the versions {OLDEST_VERSION} to {VERSION}"
            )));
        }
        None => return Err(bad("the line has no version".to_owned())),
    };
    let header: HeaderLine = serde_json::from_value(value).map_err(|error| bad(reason(&error)))?;
    Ok(proto::JournalHeader {
        journal_id: header.journal_id,
        created_ms: header.created_ms,
        anchor_seq: header.anchor_seq,
        anchor_hash: hash_of("anchor_hash", &header.anchor_hash).map_err(bad)?,
        last_seq: header.last_seq,
        last_hash: hash_of("last_hash", &header.last_hash).map_err(bad)?,
        mu_version: header.mu,
        version: u32::try_from(version).unwrap_or(u32::MAX),
        ..Default::default()
    })
}

/// Reads the event at line `number` of a backup whose header has the version `version`.
///
/// # Errors
///
/// A [`LineError`] for a line that is not JSON or does not have the fields of its version: only a
/// line of the version 1 has no id of its world, and only a line of the version 3 holds metadata
/// in the place of streams.
pub fn read_event(number: u64, text: &str, version: u32) -> Result<proto::StoredEvent, LineError> {
    let bad = |reason: String| LineError {
        line: number,
        reason,
    };
    let event: EventLine = serde_json::from_str(text).map_err(|error| bad(reason(&error)))?;
    for (field, held, needed) in [
        (
            "world_key",
            event.world_key.is_some(),
            version >= WORLD_KEYS,
        ),
        ("streams", event.streams.is_some(), version < METADATA),
        ("metadata", event.metadata.is_some(), version >= METADATA),
    ] {
        if held != needed {
            let (does, must) = if needed {
                ("has no", "each")
            } else {
                ("has a", "no")
            };
            return Err(bad(format!(
                "the line {does} field {field}, and {must} line of the version {version} has one"
            )));
        }
    }
    let world_id = match &event.world_key {
        None => Vec::new(),
        Some(key) => Ulid::from_string(key)
            .map_err(|_| bad(format!("world_key is not a ULID: {key:?}")))?
            .to_bytes()
            .to_vec(),
    };
    Ok(proto::StoredEvent {
        seq: event.seq,
        id: event.id,
        origin_journal: event.origin_journal,
        origin_seq: event.origin_seq,
        world: event.world,
        kind: event.kind,
        source: event.source,
        text: event.text,
        time_ns: event.time_ns,
        depth: u32::from(event.depth),
        streams: event.streams.unwrap_or_default(),
        metadata: event
            .metadata
            .iter()
            .flat_map(Metadata::iter)
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
        hash: hash_of("hash", &event.hash).map_err(bad)?,
        world_id,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn header() -> proto::JournalHeader {
        proto::JournalHeader {
            journal_id: "01KCA6WZ4S8N7Q5Y3B2X1V0T9R".to_owned(),
            created_ms: 1_765_000_000_123,
            anchor_seq: 0,
            anchor_hash: vec![0xab; 64],
            last_seq: 1,
            last_hash: vec![0x0c; 64],
            mu_version: "0.2.0".to_owned(),
            version: 3,
            ..Default::default()
        }
    }

    /// The id of the world of [`event`].
    const KEY: &str = "01KCA6WZ4S8N7Q5Y3B2X1V0T9T";

    fn event(text: &str, time_ns: i64, depth: u32) -> proto::StoredEvent {
        proto::StoredEvent {
            seq: 1,
            id: "01KCA6WZ4S8N7Q5Y3B2X1V0T9S".to_owned(),
            origin_journal: "01KCA6WZ4S8N7Q5Y3B2X1V0T9R".to_owned(),
            origin_seq: 1,
            world: "alpha/aria".to_owned(),
            kind: "line".to_owned(),
            source: "game".to_owned(),
            text: text.to_owned(),
            time_ns,
            depth,
            hash: vec![0x0c; 64],
            world_id: Ulid::from_string(KEY).unwrap().to_bytes().to_vec(),
            ..Default::default()
        }
    }

    fn schema() -> jsonschema::Validator {
        let text = include_str!("../schemas/journal-backup-v3.schema.json");
        jsonschema::validator_for(&serde_json::from_str(text).unwrap()).unwrap()
    }

    #[test]
    fn the_time_is_a_string() {
        let line = event_line(&event("one", 1_765_000_000_123_456_789, 0), 3).unwrap();
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value["time_ns"], "1765000000123456789");
    }

    #[test]
    fn a_depth_past_255_is_refused() {
        let error = event_line(&event("one", 0, 256), 3).unwrap_err();
        assert!(error.contains("256"), "{error}");
    }

    #[test]
    fn a_header_round_trips() {
        let line = header_line(&header()).unwrap();
        assert_eq!(read_header(1, &line), Ok(header()));
    }

    #[test]
    fn a_later_version_is_refused() {
        let line = header_line(&header())
            .unwrap()
            .replace("\"version\":3", "\"version\":4");
        let error = read_header(1, &line).unwrap_err();
        assert_eq!(error.line, 1);
        assert!(error.to_string().contains("version is 4"), "{error}");
    }

    #[test]
    fn a_version_1_header_reads() {
        let line = header_line(&header())
            .unwrap()
            .replace("\"version\":3", "\"version\":1");
        let old = proto::JournalHeader {
            version: 1,
            ..header()
        };
        assert_eq!(read_header(1, &line), Ok(old.clone()));
        // A header from a server before the version 2 names no version.
        let unnamed = proto::JournalHeader {
            version: 0,
            ..header()
        };
        assert_eq!(header_line(&unnamed), header_line(&old));
    }

    /// The line of [`event`] with the text `one`, in the version `version`.
    fn line_of(version: u32) -> serde_json::Value {
        let mut value: serde_json::Value =
            serde_json::from_str(&event_line(&event("one", 0, 0), 3).unwrap()).unwrap();
        let fields = value.as_object_mut().unwrap();
        if version < METADATA {
            fields.remove("metadata");
            fields.insert("streams".to_owned(), vec!["main"].into());
        }
        if version < WORLD_KEYS {
            fields.remove("world_key");
        }
        value
    }

    #[test]
    fn a_line_of_each_older_version_reads() {
        let two = proto::StoredEvent {
            streams: vec!["main".to_owned()],
            ..event("one", 0, 0)
        };
        let one = proto::StoredEvent {
            world_id: Vec::new(),
            ..two.clone()
        };
        assert_eq!(read_event(2, &line_of(1).to_string(), 1), Ok(one));
        assert_eq!(read_event(2, &line_of(2).to_string(), 2), Ok(two));
    }

    #[test]
    fn a_line_with_the_fields_of_another_version_is_refused() {
        for (line, header, field) in [
            (1, 2, "world_key"),
            (2, 1, "world_key"),
            (2, 3, "streams"),
            (3, 2, "streams"),
        ] {
            let error = read_event(3, &line_of(line).to_string(), header).unwrap_err();
            assert_eq!(error.line, 3);
            assert!(error.reason.contains(field), "{error}");
            let version = format!("version {header}");
            assert!(error.reason.contains(&version), "{error}");
        }
    }

    #[test]
    fn a_key_two_times_is_refused() {
        let line = line_of(3).to_string();
        let twice = line.replace(
            r#""metadata":{}"#,
            r#""metadata":{"x.a":"secret","x.a":"secret"}"#,
        );
        assert_ne!(line, twice);
        let error = read_event(3, &twice, 3).unwrap_err();
        assert!(error.reason.contains("x.a two times"), "{error}");
        assert!(!error.reason.contains("secret"), "{error}");
    }

    #[test]
    fn another_format_names_line_1() {
        let line = header_line(&header())
            .unwrap()
            .replace(FORMAT, "mu-journal-export");
        let error = read_header(1, &line).unwrap_err();
        assert_eq!(error.line, 1);
        assert!(error.to_string().contains("mu-journal-export"), "{error}");
    }

    #[test]
    fn a_line_without_its_hash_names_its_line() {
        let mut value: serde_json::Value =
            serde_json::from_str(&event_line(&event("one", 0, 0), 3).unwrap()).unwrap();
        value.as_object_mut().unwrap().remove("hash");
        let error = read_event(3, &value.to_string(), 3).unwrap_err();
        assert_eq!(error.line, 3);
        assert!(error.reason.contains("fields of its format"), "{error}");
    }

    #[test]
    fn a_line_that_is_not_json_names_its_line() {
        let error = read_event(3, "{\"seq\":", 3).unwrap_err();
        assert_eq!(error.line, 3);
        assert!(error.reason.contains("not JSON"), "{error}");
    }

    #[test]
    fn an_uppercase_hash_is_refused() {
        let line = event_line(&event("one", 0, 0), 3)
            .unwrap()
            .replace(&"0c".repeat(64), &"0C".repeat(64));
        assert_eq!(read_event(2, &line, 3).unwrap_err().line, 2);
    }

    #[test]
    fn edge_lines_match_the_schema() {
        let schema = schema();
        let header = serde_json::from_str(&header_line(&header()).unwrap()).unwrap();
        assert!(schema.is_valid(&header));
        for time_ns in [i64::MIN, -1, 0, i64::MAX] {
            for depth in [0, 255] {
                for text in ["", "a \"quoted\"\nline\r\twith a break", "é"] {
                    let line = event_line(&event(text, time_ns, depth), 3).unwrap();
                    assert!(!line.contains('\n'));
                    let value = serde_json::from_str(&line).unwrap();
                    let errors: Vec<String> = schema
                        .iter_errors(&value)
                        .map(|error| error.to_string())
                        .collect();
                    assert_eq!(errors, Vec::<String>::new(), "{line}");
                    assert_eq!(read_event(2, &line, 3), Ok(event(text, time_ns, depth)));
                }
            }
        }
    }

    #[test]
    fn each_kind_and_source_matches_the_schema() {
        let schema = schema();
        for kind in mu_core::EventKind::ALL {
            for source in mu_core::Source::ALL {
                let stored = proto::StoredEvent {
                    kind: kind.name().to_owned(),
                    source: source.name().to_owned(),
                    ..event("one", 0, 0)
                };
                let line = event_line(&stored, 3).unwrap();
                let value = serde_json::from_str(&line).unwrap();
                assert!(schema.is_valid(&value), "{line}");
                assert_eq!(read_event(2, &line, 3), Ok(stored));
            }
        }
    }

    #[test]
    fn the_schema_refuses_a_line_without_its_hash() {
        let mut value: serde_json::Value =
            serde_json::from_str(&event_line(&event("one", 0, 0), 3).unwrap()).unwrap();
        value.as_object_mut().unwrap().remove("hash");
        assert!(!schema().is_valid(&value));
    }

    proptest! {
        #[test]
        fn a_line_round_trips(
            text in any::<String>(),
            time_ns in any::<i64>(),
            depth in 0_u32..=255,
            metadata in proptest::collection::hash_map("[a-z][a-z0-9_.-]{0,15}[a-z]", any::<String>(), 0..=4),
        ) {
            let mut stored = event(&text, time_ns, depth);
            // The strategy also gives a key with an empty part, which no event has.
            prop_assume!(Metadata::new(metadata.clone()).is_ok());
            stored.metadata = metadata.into_iter().collect();
            let line = event_line(&stored, 3).unwrap();
            prop_assert!(!line.contains('\n'));
            prop_assert_eq!(read_event(2, &line, 3), Ok(stored));
        }
    }
}
