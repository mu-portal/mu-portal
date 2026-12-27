//! The byte layout of a journal file of the format 1, and a new file of that format with old lines.

use std::path::Path;

use rusqlite::{Connection, named_params, params};
use sha3::{Digest as _, Sha3_512};
use ulid::Ulid;

use super::write_journal_fixture;

/// The journal id that the file at `path` stores.
pub fn journal_id(path: &Path) -> String {
    Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT value FROM meta WHERE key = 'journal_id'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

/// A row of the table `events` of a format 1 file.
pub struct OldRow {
    pub seq: i64,
    pub id: Vec<u8>,
    pub origin_journal: Vec<u8>,
    pub origin_seq: i64,
    pub world: String,
    pub kind: String,
    pub source: String,
    pub text: String,
    pub time_ns: i64,
    pub depth: i64,
    pub streams: String,
    pub hash: Vec<u8>,
}

/// The hash before the first event of the journal with the id `journal_id`.
pub fn genesis(journal_id: &str) -> Vec<u8> {
    let mut genesis = b"mu-journal-v1\0".to_vec();
    genesis.extend(Ulid::from_string(journal_id).unwrap().to_bytes());
    Sha3_512::digest(&genesis).to_vec()
}

/// The hash of `row` after `previous`, by the byte layout of the journal format 1: the hash
/// covers the name of the world as a text with its length.
pub fn hash_of_format_1(previous: &[u8], row: &OldRow) -> Vec<u8> {
    fn be(value: i64) -> [u8; 8] {
        value.to_be_bytes()
    }
    fn with_length(out: &mut Vec<u8>, value: &[u8]) {
        out.extend(be(i64::try_from(value.len()).unwrap()));
        out.extend(value);
    }
    let mut message = previous.to_vec();
    message.extend(be(row.seq));
    message.extend(&row.id);
    message.extend(&row.origin_journal);
    message.extend(be(row.origin_seq));
    for text in [&row.world, &row.kind, &row.source, &row.text] {
        with_length(&mut message, text.as_bytes());
    }
    message.extend(be(row.time_ns));
    message.extend(be(row.depth));
    let names: Vec<&str> = row.streams.split(' ').collect();
    message.extend(be(i64::try_from(names.len()).unwrap()));
    for name in names {
        with_length(&mut message, name.as_bytes());
    }
    Sha3_512::digest(&message).to_vec()
}

/// Writes a new journal of the format 1 to `path`. It holds `lines`, each a text of the game of
/// `world` and its time in seconds since the Unix epoch. The journal itself gives each event the
/// time of now, so this is the only way to a line with an old time.
pub fn write_old_lines(path: &Path, world: &str, lines: &[(&str, i64)]) {
    write_journal_fixture("journal-format-1-empty.db", path);
    let journal_id = journal_id(path);
    let origin_journal = Ulid::from_string(&journal_id).unwrap().to_bytes().to_vec();
    let conn = Connection::open(path).unwrap();
    let mut previous = genesis(&journal_id);
    for (seq, (text, time)) in (1..).zip(lines) {
        let id = Ulid::from_parts(u64::try_from(time * 1000).unwrap(), 0);
        let mut row = OldRow {
            seq,
            id: id.to_bytes().to_vec(),
            origin_journal: origin_journal.clone(),
            origin_seq: seq,
            world: world.to_owned(),
            kind: "line".to_owned(),
            source: "game".to_owned(),
            text: (*text).to_owned(),
            time_ns: time * 1_000_000_000,
            depth: 0,
            streams: "main".to_owned(),
            hash: Vec::new(),
        };
        row.hash = hash_of_format_1(&previous, &row);
        conn.execute(
            "INSERT INTO events (seq, id, origin_journal, origin_seq, world, kind, source, text, \
             time_ns, depth, streams, hash) \
             VALUES (:seq, :id, :origin_journal, :origin_seq, :world, :kind, :source, :text, \
             :time_ns, :depth, :streams, :hash)",
            named_params! {
                ":seq": row.seq,
                ":id": row.id,
                ":origin_journal": row.origin_journal,
                ":origin_seq": row.origin_seq,
                ":world": row.world,
                ":kind": row.kind,
                ":source": row.source,
                ":text": row.text,
                ":time_ns": row.time_ns,
                ":depth": row.depth,
                ":streams": row.streams,
                ":hash": row.hash,
            },
        )
        .unwrap();
        previous = row.hash;
    }
    let last_seq = i64::try_from(lines.len()).unwrap();
    let update = "UPDATE meta SET value = ?1 WHERE key = ?2";
    conn.execute(update, params![last_seq, "last_seq"]).unwrap();
    conn.execute(update, params![previous, "last_hash"])
        .unwrap();
}
