//! The verb `mu journal`: a backup of the journal file of the server to a JSON Lines file, which
//! can be encrypted, and a restore of such a file into a server that waits for one.

use std::io::{self, BufRead as _, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};

use age::Encryptor;
use age::stream::StreamWriter;
use clap::{Args, Subcommand};
use futures::{Stream, StreamExt as _};
use mu_client::PortalClient;
use mu_core::journal::migrate::empty_prompts;
use mu_proto as proto;
use proto::__buffa::oneof::backup_journal_response::Part as BackupPart;
use proto::__buffa::oneof::restore_journal_request::Part as RestorePart;
use tempfile::NamedTempFile;
use tokio::runtime::Runtime;

use crate::backup_age::{Backup, EncryptArgs, Identity, Source};
use crate::backup_format::{self, LineError};
use crate::bootstrap::{BootstrapArgs, Place, Server};
use crate::client::{Found, listener};
use crate::reached::Reached;

/// Arguments of `mu journal`.
#[derive(Clone, Debug, Args)]
pub struct JournalVerbArgs {
    #[command(subcommand)]
    command: JournalCommand,
}

/// The commands of `mu journal`.
#[derive(Clone, Debug, Subcommand)]
enum JournalCommand {
    /// Write the journal file of the server to a new JSON Lines file. The file is plain text,
    /// unless an option encrypts it
    Backup {
        /// The file to make. The verb never replaces a file
        file: PathBuf,
        #[command(flatten)]
        encrypt: EncryptArgs,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Send a backup to a server that runs with `mu server --wait-for-restore`
    Restore {
        /// The backup file, plain or encrypted with age
        file: PathBuf,
        /// A file with the post-quantum age secret key of an encrypted backup. Can repeat
        #[arg(long, value_name = "FILE")]
        identity: Vec<PathBuf>,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("journal", error)
}

/// Runs `mu journal`.
pub fn run(args: &JournalVerbArgs) -> ExitCode {
    let done = match &args.command {
        JournalCommand::Backup {
            file,
            encrypt,
            bootstrap,
        } => backup(file, encrypt, bootstrap),
        JournalCommand::Restore {
            file,
            identity,
            bootstrap,
        } => restore(file, identity, bootstrap),
    };
    match done {
        Ok(line) => crate::print_filtered("journal", &format!("{line}\n")),
        Err(error) => fail(&error),
    }
}

/// Writes the backup of the server of `bootstrap` to `file`, and gives the line to print. The
/// keys come before the call, so a bad key starts no server, and no stream waits for a person.
fn backup(file: &Path, encrypt: &EncryptArgs, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let shown = file.display();
    match file.symlink_metadata() {
        Ok(_) => return Err(format!("{shown}: something is at the path")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{shown}: {error}")),
    }
    let encryptor = encrypt.encryptor(file)?;
    let (reached, stream) =
        Reached::first(bootstrap, async |client| client.backup_journal().await)?;
    let late = reached.late();
    let (count, journal_id) = reached.unbounded(async |_: &PortalClient, wait| {
        // A large journal takes longer than one wait, so each message has the wait instead.
        let messages = futures::stream::unfold(stream, move |mut stream| {
            let late = late.clone();
            async move {
                let next = crate::client::timed(
                    async { stream.next().await.map_err(|error| error.to_string()) },
                    wait,
                    || late,
                )
                .await;
                match next {
                    Ok(Some(message)) => Some((Ok(message), stream)),
                    Ok(None) => None,
                    Err(error) => Some((Err(error), stream)),
                }
            }
        });
        write_backup(file, encryptor, messages).await
    })?;
    Ok(format!(
        "{shown}: {count} events of the journal {journal_id}"
    ))
}

/// The temporary file of a backup. The lines of an encrypted backup reach the file only as age
/// data, in parts of 64 KiB.
enum Sink {
    Plain(BufWriter<NamedTempFile>),
    Encrypted(StreamWriter<BufWriter<NamedTempFile>>),
}

impl Sink {
    fn new(temporary: NamedTempFile, encryptor: Option<Encryptor>) -> io::Result<Self> {
        let out = BufWriter::new(temporary);
        match encryptor {
            Some(encryptor) => encryptor.wrap_output(out).map(Self::Encrypted),
            None => Ok(Self::Plain(out)),
        }
    }

    /// Writes what the sink holds, and the end of an age file. The file comes back.
    fn finish(self) -> io::Result<NamedTempFile> {
        let out = match self {
            Self::Plain(out) => out,
            Self::Encrypted(out) => out.finish()?,
        };
        out.into_inner().map_err(io::IntoInnerError::into_error)
    }
}

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(out) => out.write(buf),
            Self::Encrypted(out) => out.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(out) => out.flush(),
            Self::Encrypted(out) => out.flush(),
        }
    }
}

/// Writes the messages of a backup to a new file at `file`: the header line, then one line for
/// each event, encrypted if there is an `encryptor`. The lines go to a temporary file beside
/// `file`, which takes the name only when the stream ended at the last event of the header. So a
/// failed backup leaves no file. The answer is the count of the events and the journal id.
async fn write_backup(
    file: &Path,
    encryptor: Option<Encryptor>,
    messages: impl Stream<Item = Result<proto::BackupJournalResponse, String>>,
) -> Result<(u64, String), String> {
    let shown = file.display();
    let failed = |error: &dyn std::fmt::Display| format!("{shown}: {error}");
    let dir = match file.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    // The temporary file has the mode 0600.
    let temporary = NamedTempFile::new_in(dir).map_err(|error| failed(&error))?;
    let mut out = Sink::new(temporary, encryptor).map_err(|error| failed(&error))?;
    let mut messages = std::pin::pin!(messages);
    let Some(BackupPart::Header(header)) = messages
        .next()
        .await
        .transpose()?
        .and_then(|message| message.part)
    else {
        return Err("the server sent no header".to_owned());
    };
    writeln!(out, "{}", backup_format::header_line(&header)?).map_err(|error| failed(&error))?;
    let mut last = header.anchor_seq;
    let mut count = 0_u64;
    while let Some(message) = messages.next().await.transpose()? {
        let Some(BackupPart::Events(events)) = message.part else {
            return Err("the server sent a second header".to_owned());
        };
        for event in &events.events {
            if event.seq != last + 1 {
                return Err(format!(
                    "the server sent event {} after event {last}",
                    event.seq
                ));
            }
            writeln!(out, "{}", backup_format::event_line(event, header.version)?)
                .map_err(|error| failed(&error))?;
            last = event.seq;
            count += 1;
        }
    }
    if last != header.last_seq {
        return Err(format!(
            "the backup ended at event {last}, before event {}",
            header.last_seq
        ));
    }
    let temporary = out.finish().map_err(|error| failed(&error))?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| failed(&error))?;
    temporary.persist_noclobber(file).map_err(|error| {
        if error.error.kind() == std::io::ErrorKind::AlreadyExists {
            failed(&"something is at the path")
        } else {
            failed(&error.error)
        }
    })?;
    Ok((count, header.journal_id))
}

/// Sends the backup in `file` to the server of `bootstrap`, and gives the line to print. It
/// starts no server: a server that this verb started connects its worlds and records events,
/// so it can never take a restore. It asks for a passphrase only after a server answers.
fn restore(
    file: &Path,
    identity_files: &[PathBuf],
    bootstrap: &BootstrapArgs,
) -> Result<String, String> {
    let shown = file.display();
    let input = std::fs::File::open(file).map_err(|error| format!("{shown}: {error}"))?;
    let backup = Backup::read(input).map_err(|error| format!("{shown}: {error}"))?;
    let identities = backup.identities(file, identity_files)?;
    let server = bootstrap.server()?;
    let runtime = Runtime::new().map_err(|error| error.to_string())?;
    let restored = restore_on(&server, &runtime, file, backup, &identities);
    runtime.block_on(server.close());
    restored
}

/// Sends `backup`, which comes from `file`, to `server`, and gives the line to print.
fn restore_on(
    server: &Server,
    runtime: &Runtime,
    file: &Path,
    backup: Backup,
    identities: &[Identity],
) -> Result<String, String> {
    let shown = file.display();
    let client = {
        let _entered = runtime.enter();
        server.client()
    };
    let found = match &server.place {
        Place::Local(socket) => runtime.block_on(listener(socket)),
        Place::Joined(_) => Ok(Found::Listener),
    };
    match found {
        Ok(Found::Listener) => {}
        Ok(Found::Nothing) => {
            return Err(format!(
                "no server answers on {}: start one with mu server --wait-for-restore",
                server.url
            ));
        }
        Err(error) => return Err(format!("{}: {error}", server.url)),
    }
    let mut lines = backup.open(file, identities)?.lines();
    let first = lines
        .next()
        .transpose()
        .map_err(|error| format!("{shown}: {error}"))?
        .ok_or_else(|| format!("{shown}: the backup is empty"))?;
    let header =
        backup_format::read_header(1, &first).map_err(|error| format!("{shown}: {error}"))?;
    let refused = Arc::new(Mutex::new(None::<LineError>));
    let (answer, reader) = runtime.block_on(async {
        let (requests, reader) = requests(header, lines, Arc::clone(&refused));
        let answer = client
            .restore_journal(requests)
            .await
            .map_err(|error| error.to_string());
        (answer, reader)
    });
    if let Err(error) = runtime.block_on(reader)
        && error.is_panic()
    {
        return Err(format!("{shown}: the read of the backup failed: {error}"));
    }
    let answer = answer.map_err(|error| {
        // A line that the verb cannot read ends the stream with a message that holds no event,
        // which the server refuses. That refusal gets the reason of the verb. The server can
        // also refuse an earlier line or the header first: its own reason then stands.
        let unread = refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .filter(|line| error.contains(&format!("line {}: the line holds no event", line.line)));
        match unread {
            Some(line) => format!("{shown}: {line}"),
            None => format!("{shown}: {error}"),
        }
    })?;
    let restored = format!(
        "{shown}: {} events restored to the journal {}",
        answer.events, answer.journal_id
    );
    if answer.dropped_prompts == 0 {
        return Ok(restored);
    }
    let prompts = empty_prompts(answer.dropped_prompts);
    Ok(format!("{restored}\n{shown}: left out {prompts}"))
}

/// The messages of a restore: the header, then each event line of `lines`, from line 2. The
/// file is read on a blocking thread as the server takes the messages. If a line does not
/// read, its reason goes to `refused`, and the last message has no part, which the server
/// refuses, so the journal stays as it was. The task of the read comes with the stream.
fn requests(
    header: proto::JournalHeader,
    lines: io::Lines<Source>,
    refused: Arc<Mutex<Option<LineError>>>,
) -> (
    impl Stream<Item = proto::RestoreJournalRequest> + Send + 'static,
    tokio::task::JoinHandle<()>,
) {
    let (send, receive) = tokio::sync::mpsc::channel(256);
    // The version of the header says which fields each event line holds.
    let version = header.version;
    let reader = tokio::task::spawn_blocking(move || {
        for (number, line) in (2_u64..).zip(lines) {
            let event = line
                .map_err(|error| LineError {
                    line: number,
                    reason: error.to_string(),
                })
                .and_then(|text| backup_format::read_event(number, &text, version));
            let message = match event {
                Ok(event) => proto::RestoreJournalRequest {
                    part: Some(RestorePart::Event(Box::new(event))),
                    line: number,
                    ..Default::default()
                },
                Err(error) => {
                    *refused.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
                    proto::RestoreJournalRequest {
                        line: number,
                        ..Default::default()
                    }
                }
            };
            let last = message.part.is_none();
            // A closed channel means that the call ended: nothing more to send.
            if send.blocking_send(message).is_err() || last {
                return;
            }
        }
    });
    let first = proto::RestoreJournalRequest {
        part: Some(RestorePart::from(header)),
        line: 1,
        ..Default::default()
    };
    let stream = futures::stream::once(async { first })
        .chain(futures::stream::unfold(receive, |mut receive| async move {
            receive.recv().await.map(|message| (message, receive))
        }));
    (stream, reader)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(last_seq: u64) -> proto::BackupJournalResponse {
        proto::BackupJournalResponse {
            part: Some(BackupPart::from(proto::JournalHeader {
                journal_id: "01KCA6WZ4S8N7Q5Y3B2X1V0T9R".to_owned(),
                anchor_hash: vec![0; 64],
                last_seq,
                last_hash: vec![0; 64],
                ..Default::default()
            })),
            ..Default::default()
        }
    }

    fn events(seqs: &[u64]) -> proto::BackupJournalResponse {
        let events = seqs
            .iter()
            .map(|&seq| proto::StoredEvent {
                seq,
                hash: vec![0; 64],
                ..Default::default()
            })
            .collect();
        proto::BackupJournalResponse {
            part: Some(BackupPart::Events(Box::new(proto::StoredEvents {
                events,
                ..Default::default()
            }))),
            ..Default::default()
        }
    }

    /// An encryption to a new key.
    fn encryptor() -> Encryptor {
        let key = age::pq::Identity::generate().to_public();
        Encryptor::with_recipients(std::iter::once(&key as _)).unwrap()
    }

    fn names_in(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[tokio::test]
    async fn a_failed_stream_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.jsonl");
        let messages = futures::stream::iter([
            Ok(header(5)),
            Ok(events(&[1, 2])),
            Err("the stream ended".to_owned()),
        ]);
        let error = write_backup(&file, None, messages).await.unwrap_err();
        assert_eq!(
            (error.as_str(), names_in(dir.path())),
            ("the stream ended", Vec::new())
        );
    }

    #[tokio::test]
    async fn a_stream_that_ends_before_its_head_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.jsonl");
        let messages = futures::stream::iter([Ok(header(5)), Ok(events(&[1, 2]))]);
        let error = write_backup(&file, None, messages).await.unwrap_err();
        assert!(error.contains("before event 5"), "{error}");
        assert_eq!(names_in(dir.path()), Vec::<String>::new());
    }

    #[tokio::test]
    async fn a_gap_in_the_stream_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.jsonl");
        let messages = futures::stream::iter([Ok(header(3)), Ok(events(&[1, 3]))]);
        let error = write_backup(&file, None, messages).await.unwrap_err();
        assert!(error.contains("event 3 after event 1"), "{error}");
        assert_eq!(names_in(dir.path()), Vec::<String>::new());
    }

    #[tokio::test]
    async fn a_whole_stream_makes_a_private_file() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.jsonl");
        let messages =
            futures::stream::iter([Ok(header(3)), Ok(events(&[1, 2])), Ok(events(&[3]))]);
        let (count, _) = write_backup(&file, None, messages).await.unwrap();
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        let lines = std::fs::read_to_string(&file).unwrap().lines().count();
        assert_eq!((count, mode, lines), (3, 0o600, 4));
    }

    #[tokio::test]
    async fn a_backup_from_an_older_server_has_the_lines_of_its_version() {
        for version in [1, 2] {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("b.jsonl");
            let mut first = header(1);
            if let Some(BackupPart::Header(header)) = &mut first.part {
                header.version = version;
            }
            let world_id = if version == 1 { vec![] } else { vec![7; 16] };
            let event = proto::StoredEvent {
                seq: 1,
                hash: vec![0; 64],
                world_id,
                streams: vec!["pages".to_owned(), "main".to_owned()],
                ..Default::default()
            };
            let part = proto::BackupJournalResponse {
                part: Some(BackupPart::Events(Box::new(proto::StoredEvents {
                    events: vec![event.clone()],
                    ..Default::default()
                }))),
                ..Default::default()
            };
            let messages = futures::stream::iter([Ok(first), Ok(part)]);
            write_backup(&file, None, messages).await.unwrap();
            let text = std::fs::read_to_string(&file).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            let header = backup_format::read_header(1, lines[0]).unwrap();
            assert_eq!(header.version, version);
            assert_eq!(
                backup_format::read_event(2, lines[1], version),
                Ok(event),
                "{text}"
            );
        }
    }

    #[tokio::test]
    async fn an_encrypted_backup_writes_only_age_data() {
        const PARTS: u64 = 16;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.age");
        let text = "marker ".repeat(64 * 1024 / "marker ".len() + 1);
        let event = |seq| proto::StoredEvent {
            seq,
            hash: vec![0; 64],
            text: text.clone(),
            ..Default::default()
        };
        let part = |seq| proto::BackupJournalResponse {
            part: Some(BackupPart::Events(Box::new(proto::StoredEvents {
                events: vec![event(seq)],
                ..Default::default()
            }))),
            ..Default::default()
        };
        // The writer asks for the last message after it wrote each message before it.
        let seen = async {
            let names = names_in(dir.path());
            let [name] = names.as_slice() else {
                panic!("not one file: {names:?}");
            };
            let bytes = std::fs::read(dir.path().join(name)).unwrap();
            assert!(bytes.starts_with(b"age-encryption.org/v1\n"));
            assert!(bytes.len() >= 512 * 1024, "{} bytes", bytes.len());
            assert!(!bytes.windows(6).any(|window| window == b"marker"));
            Ok(part(PARTS + 1))
        };
        let messages = futures::stream::once(async { Ok(header(PARTS + 1)) })
            .chain(futures::stream::iter((1..=PARTS).map(|seq| Ok(part(seq)))))
            .chain(futures::stream::once(seen));
        let (count, _) = write_backup(&file, Some(encryptor()), messages)
            .await
            .unwrap();
        assert_eq!(
            (count, names_in(dir.path())),
            (PARTS + 1, vec!["b.age".to_owned()])
        );
    }

    #[tokio::test]
    async fn a_failed_encrypted_stream_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.age");
        let messages = futures::stream::iter([
            Ok(header(5)),
            Ok(events(&[1, 2])),
            Err("the stream ended".to_owned()),
        ]);
        let error = write_backup(&file, Some(encryptor()), messages)
            .await
            .unwrap_err();
        assert_eq!(
            (error.as_str(), names_in(dir.path())),
            ("the stream ended", Vec::new())
        );
    }
}
