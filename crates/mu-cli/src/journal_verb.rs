//! The verb `mu journal`: a backup of the journal file of the server to a JSON Lines file, and
//! a restore of such a file into a server that waits for one.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};

use clap::{Args, Subcommand};
use futures::{Stream, StreamExt as _};
use mu_client::PortalClient;
use mu_proto as proto;
use proto::__buffa::oneof::backup_journal_response::Part as BackupPart;
use proto::__buffa::oneof::restore_journal_request::Part as RestorePart;
use tokio::runtime::Runtime;

use crate::backup_format::{self, LineError};
use crate::bootstrap::BootstrapArgs;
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
    /// Write the journal file of the server to a new JSON Lines file
    Backup {
        /// The file to make. The verb never replaces a file
        file: PathBuf,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Send a backup to a server that runs with `mu server --wait-for-restore`
    Restore {
        /// The backup file
        file: PathBuf,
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
        JournalCommand::Backup { file, bootstrap } => backup(file, bootstrap),
        JournalCommand::Restore { file, bootstrap } => restore(file, bootstrap),
    };
    match done {
        Ok(line) => crate::print_filtered("journal", &format!("{line}\n")),
        Err(error) => fail(&error),
    }
}

/// Writes the backup of the server of `bootstrap` to `file`, and gives the line to print.
fn backup(file: &Path, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let shown = file.display();
    match file.symlink_metadata() {
        Ok(_) => return Err(format!("{shown}: something is at the path")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{shown}: {error}")),
    }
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
        write_backup(file, messages).await
    })?;
    Ok(format!(
        "{shown}: {count} events of the journal {journal_id}"
    ))
}

/// Writes the messages of a backup to a new file at `file`: the header line, then one line for
/// each event. The lines go to a temporary file beside `file`, which takes the name only when
/// the stream ended at the last event of the header. So a failed backup leaves no file. The
/// answer is the count of the events and the journal id.
async fn write_backup(
    file: &Path,
    messages: impl Stream<Item = Result<proto::BackupJournalResponse, String>>,
) -> Result<(u64, String), String> {
    let shown = file.display();
    let failed = |error: &dyn std::fmt::Display| format!("{shown}: {error}");
    let dir = match file.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    // The temporary file has the mode 0600.
    let temporary = tempfile::NamedTempFile::new_in(dir).map_err(|error| failed(&error))?;
    let mut out = std::io::BufWriter::new(temporary);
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
            writeln!(out, "{}", backup_format::event_line(event)?)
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
    let temporary = out.into_inner().map_err(|error| failed(error.error()))?;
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
/// so it can never take a restore.
fn restore(file: &Path, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let shown = file.display();
    let mut lines =
        BufReader::new(std::fs::File::open(file).map_err(|error| format!("{shown}: {error}"))?)
            .lines();
    let first = lines
        .next()
        .transpose()
        .map_err(|error| format!("{shown}: {error}"))?
        .ok_or_else(|| format!("{shown}: the backup is empty"))?;
    let header =
        backup_format::read_header(1, &first).map_err(|error| format!("{shown}: {error}"))?;
    let server = bootstrap.server()?;
    let runtime = Runtime::new().map_err(|error| error.to_string())?;
    let client = {
        let _entered = runtime.enter();
        PortalClient::unix(&server.socket).without_limit()
    };
    let refused = Arc::new(Mutex::new(None::<LineError>));
    let (answer, reader) = runtime.block_on(async {
        let no_server = || {
            format!(
                "no server answers on {}: start one with mu server --wait-for-restore",
                server.url
            )
        };
        match listener(&server.socket).await {
            Ok(Found::Listener) => {}
            Ok(Found::Nothing) => return (Err(no_server()), None),
            Err(error) => return (Err(format!("{}: {error}", server.url)), None),
        }
        let (requests, reader) = requests(header, lines, Arc::clone(&refused));
        let answer = client
            .restore_journal(requests)
            .await
            .map_err(|error| error.to_string());
        (answer, Some(reader))
    });
    if let Some(Err(error)) = reader.map(|reader| runtime.block_on(reader))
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
    Ok(format!(
        "{shown}: {} events restored to the journal {}",
        answer.events, answer.journal_id
    ))
}

/// The messages of a restore: the header, then each event line of `lines`, from line 2. The
/// file is read on a blocking thread as the server takes the messages. If a line does not
/// read, its reason goes to `refused`, and the last message has no part, which the server
/// refuses, so the journal stays as it was. The task of the read comes with the stream.
fn requests(
    header: proto::JournalHeader,
    lines: std::io::Lines<BufReader<std::fs::File>>,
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
        let error = write_backup(&file, messages).await.unwrap_err();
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
        let error = write_backup(&file, messages).await.unwrap_err();
        assert!(error.contains("before event 5"), "{error}");
        assert_eq!(names_in(dir.path()), Vec::<String>::new());
    }

    #[tokio::test]
    async fn a_gap_in_the_stream_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.jsonl");
        let messages = futures::stream::iter([Ok(header(3)), Ok(events(&[1, 3]))]);
        let error = write_backup(&file, messages).await.unwrap_err();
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
        let (count, _) = write_backup(&file, messages).await.unwrap();
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        let lines = std::fs::read_to_string(&file).unwrap().lines().count();
        assert_eq!((count, mode, lines), (3, 0o600, 4));
    }
}
