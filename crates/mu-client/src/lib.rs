//! API client of `mu`, with the resume of the event stream.

use std::path::PathBuf;
use std::time::Duration;

use backon::{BackoffBuilder as _, ExponentialBackoff, ExponentialBuilder};
use connectrpc::ConnectError;
use connectrpc::client::{ClientConfig, Http2Connection, ServerStream, SharedHttp2Connection};
use futures::{Stream, StreamExt as _};
use mu_proto as proto;
use proto::__buffa::oneof::subscribe_response::Message;
use thiserror::Error;
use ulid::Ulid;

/// A failed call. `code` is the name of the `ConnectRPC` code, for example `not_found`.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{code}: {message}")]
pub struct ClientError {
    /// The name of the code.
    pub code: &'static str,
    /// The message of the server.
    pub message: String,
}

impl From<ConnectError> for ClientError {
    fn from(error: ConnectError) -> Self {
        Self {
            code: error.code.as_str(),
            message: error.message.unwrap_or_default(),
        }
    }
}

/// One item of [`PortalClient::events`].
#[derive(Clone, Debug, PartialEq)]
pub enum ClientEvent {
    /// The stream reached a journal that this stream did not read before, or a journal that
    /// holds fewer events than this stream read. The events start again from `first_seq`.
    Reset {
        /// The id of the journal.
        journal_id: String,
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
    /// The stream ended. The client subscribes again by itself.
    Lost,
    /// The store hash of the client layers, from each message of the watch of the
    /// configuration. A hash can repeat.
    StoreHash(String),
    /// The number of changes of the list of the worlds, from each message of the watch of the
    /// configuration. A number can repeat. It starts at 0 with each start of the server, so it
    /// names a list only together with the instance id of the server.
    ListChanges {
        /// The instance id of the server that counted the changes.
        instance_id: String,
        /// The number of changes since the start of that instance.
        count: u64,
    },
}

/// The shortest wait between two subscribes.
const FIRST_WAIT: Duration = Duration::from_millis(100);
/// The longest wait between two subscribes.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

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

type Transport = SharedHttp2Connection;
type Events = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::SubscribeResponseView<'static>,
>;

type Hashes = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::WatchConfigResponseView<'static>,
>;
type Backups = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::BackupJournalResponseView<'static>,
>;

/// The client of one server, on its Unix socket.
#[derive(Clone)]
pub struct PortalClient {
    inner: proto::PortalServiceClient<Transport>,
}

impl PortalClient {
    /// A client of the server at `socket`. It connects at the first call.
    #[must_use]
    pub fn unix(socket: impl Into<PathBuf>) -> Self {
        let authority = http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(socket, authority.clone()).shared(1024);
        Self {
            inner: proto::PortalServiceClient::new(connection, ClientConfig::new(authority)),
        }
    }

    /// Each world with its state.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_worlds(&self) -> Result<Vec<proto::World>, ClientError> {
        Ok(self.list().await?.worlds)
    }

    /// What the server process is.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn server_status(&self) -> Result<proto::GetServerStatusResponse, ClientError> {
        let request = proto::GetServerStatusRequest::default();
        Ok(self.inner.get_server_status(request).await?.into_owned())
    }

    /// Asks the server to stop. The reply names the worlds that made it refuse.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn stop_server(&self, force: bool) -> Result<proto::StopServerResponse, ClientError> {
        let request = proto::StopServerRequest {
            force,
            ..Default::default()
        };
        Ok(self.inner.stop_server(request).await?.into_owned())
    }

    /// Asks the server to restart. The reply names why the server refused.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn restart_server(
        &self,
        force: bool,
    ) -> Result<proto::RestartServerResponse, ClientError> {
        let request = proto::RestartServerRequest {
            force,
            ..Default::default()
        };
        Ok(self.inner.restart_server(request).await?.into_owned())
    }

    /// The configuration directory that the server read its worlds from, or `None` for a
    /// server with no directory.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn config_dir(&self) -> Result<Option<String>, ClientError> {
        Ok(self.list().await?.config_dir)
    }

    /// The reply of one `ListWorlds` call.
    async fn list(&self) -> Result<proto::ListWorldsResponse, ClientError> {
        let reply = self
            .inner
            .list_worlds(proto::ListWorldsRequest::default())
            .await?;
        Ok(reply.into_owned())
    }

    /// Sends one line to `world`. No number means that a hook gagged the line.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn send(&self, world: &str, text: &str) -> Result<Option<u64>, ClientError> {
        let request = proto::SendRequest {
            world: world.to_owned(),
            text: text.to_owned(),
            ..Default::default()
        };
        Ok(self.inner.send(request).await?.into_owned().seq)
    }

    /// Connects `world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn connect(&self, world: &str) -> Result<(), ClientError> {
        let request = proto::ConnectRequest {
            world: world.to_owned(),
            ..Default::default()
        };
        self.inner.connect(request).await?;
        Ok(())
    }

    /// Asks the game of `world` for the list of its players, and hides the reply.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn refresh_player_names(&self, world: &str) -> Result<(), ClientError> {
        let request = proto::RefreshPlayerNamesRequest {
            world: world.to_owned(),
            ..Default::default()
        };
        self.inner.refresh_player_names(request).await?;
        Ok(())
    }

    /// Disconnects `world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn disconnect(&self, world: &str) -> Result<(), ClientError> {
        let request = proto::DisconnectRequest {
            world: world.to_owned(),
            ..Default::default()
        };
        self.inner.disconnect(request).await?;
        Ok(())
    }

    /// The configuration of the client of `kind`, `os` and `device`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, such as `invalid_argument` for a bad name.
    pub async fn client_config(
        &self,
        kind: &str,
        os: &str,
        device: &str,
    ) -> Result<proto::GetClientConfigResponse, ClientError> {
        let request = proto::GetClientConfigRequest {
            kind: kind.to_owned(),
            os: os.to_owned(),
            device: device.to_owned(),
            ..Default::default()
        };
        Ok(self.inner.get_client_config(request).await?.into_owned())
    }

    /// Asks the server to read its configuration directory again.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn reload_config(&self) -> Result<proto::ReloadConfigResponse, ClientError> {
        let request = proto::ReloadConfigRequest::default();
        Ok(self.inner.reload_config(request).await?.into_owned())
    }

    /// Adds a world with the fields of `request`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the world.
    pub async fn add_world(
        &self,
        request: proto::AddWorldRequest,
    ) -> Result<proto::AddWorldResponse, ClientError> {
        Ok(self.inner.add_world(request).await?.into_owned())
    }

    /// Asks the server to delete the character file of `world` with the scripts of its
    /// character, and to remove the world from the
    /// engine.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the removal.
    pub async fn remove_world(
        &self,
        world: &str,
    ) -> Result<proto::RemoveWorldResponse, ClientError> {
        let request = proto::RemoveWorldRequest {
            world: world.to_owned(),
            ..Default::default()
        };
        Ok(self.inner.remove_world(request).await?.into_owned())
    }

    /// Asks the server to give the world `world` the id `new_world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the rename.
    pub async fn rename_world(
        &self,
        world: &str,
        new_world: &str,
    ) -> Result<proto::RenameWorldResponse, ClientError> {
        let request = proto::RenameWorldRequest {
            world: world.to_owned(),
            new_world: new_world.to_owned(),
            ..Default::default()
        };
        Ok(self.inner.rename_world(request).await?.into_owned())
    }

    /// The store of the passwords that the server gets, or the reason that it has none. With
    /// `world`, the store of the item that the server made for that world.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also for an unknown world or a world with no login.
    pub async fn get_secret_store(
        &self,
        world: Option<&str>,
    ) -> Result<proto::GetSecretStoreResponse, ClientError> {
        let request = proto::GetSecretStoreRequest {
            world: world.map(str::to_owned),
            ..Default::default()
        };
        Ok(self.inner.get_secret_store(request).await?.into_owned())
    }

    /// Writes `password` over the item that the server made for `world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the password.
    pub async fn set_world_password(
        &self,
        world: &str,
        password: String,
    ) -> Result<proto::SetWorldPasswordResponse, ClientError> {
        let request = proto::SetWorldPasswordRequest {
            world: world.to_owned(),
            password,
            ..Default::default()
        };
        Ok(self.inner.set_world_password(request).await?.into_owned())
    }

    /// Stores `value` as the secret `name` of the server.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the name or the value.
    pub async fn set_server_secret(
        &self,
        name: &str,
        value: String,
    ) -> Result<proto::SetServerSecretResponse, ClientError> {
        let request = proto::SetServerSecretRequest {
            name: name.to_owned(),
            value,
            ..Default::default()
        };
        Ok(self.inner.set_server_secret(request).await?.into_owned())
    }

    /// The names of the secrets of the server.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_server_secrets(
        &self,
    ) -> Result<proto::ListServerSecretsResponse, ClientError> {
        let request = proto::ListServerSecretsRequest::default();
        Ok(self.inner.list_server_secrets(request).await?.into_owned())
    }

    /// Deletes the secret `name` of the server.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when no secret has the name.
    pub async fn remove_server_secret(
        &self,
        name: &str,
    ) -> Result<proto::RemoveServerSecretResponse, ClientError> {
        let request = proto::RemoveServerSecretRequest {
            name: name.to_owned(),
            ..Default::default()
        };
        Ok(self.inner.remove_server_secret(request).await?.into_owned())
    }

    /// Asks the server to read `reference` as a connect reads it.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the read fails.
    pub async fn check_secret(
        &self,
        reference: &str,
    ) -> Result<proto::CheckSecretResponse, ClientError> {
        let request = proto::CheckSecretRequest {
            reference: reference.to_owned(),
            ..Default::default()
        };
        Ok(self.inner.check_secret(request).await?.into_owned())
    }

    /// Each layout that the server has, and the notice of each bad layout file.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_layouts(&self) -> Result<proto::ListLayoutsResponse, ClientError> {
        let request = proto::ListLayoutsRequest::default();
        Ok(self.inner.list_layouts(request).await?.into_owned())
    }

    /// Each block of the layout `name` on a screen of `width` columns and `height` rows.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn describe_layout(
        &self,
        name: &str,
        width: u32,
        height: u32,
    ) -> Result<proto::DescribeLayoutResponse, ClientError> {
        let request = proto::DescribeLayoutRequest {
            name: name.to_owned(),
            width,
            height,
            ..Default::default()
        };
        Ok(self.inner.describe_layout(request).await?.into_owned())
    }

    /// Writes the layout file `name` with `lines`. With `device`, the layer of that device then
    /// names the layout.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn save_layout(
        &self,
        name: &str,
        plan: proto::Plan,
        device: Option<&str>,
        key: Option<&str>,
    ) -> Result<(), ClientError> {
        let request = proto::SaveLayoutRequest {
            name: name.to_owned(),
            plan: plan.into(),
            device: device.unwrap_or_default().to_owned(),
            key: key.unwrap_or_default().to_owned(),
            ..Default::default()
        };
        self.inner.save_layout(request).await?;
        Ok(())
    }

    /// Sets the layout of `device` to `name`. With `key`, a world id or the name of a game, it
    /// sets that entry, and an empty `name` removes the entry.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn use_layout(
        &self,
        device: &str,
        name: &str,
        key: Option<&str>,
    ) -> Result<(), ClientError> {
        let request = proto::UseLayoutRequest {
            device: device.to_owned(),
            name: name.to_owned(),
            key: key.unwrap_or_default().to_owned(),
            ..Default::default()
        };
        self.inner.use_layout(request).await?;
        Ok(())
    }

    /// Applies one change to a layout, and saves the result.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn edit_layout(
        &self,
        request: proto::EditLayoutRequest,
    ) -> Result<proto::EditLayoutResponse, ClientError> {
        Ok(self.inner.edit_layout(request).await?.into_owned())
    }

    /// One watch of the configuration, with no resume: the current store hash and count of the
    /// changes of the list, then both again after a change of either.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn watch_config(&self) -> Result<HashStream, ClientError> {
        let request = proto::WatchConfigRequest::default();
        Ok(HashStream(self.inner.watch_config(request).await?))
    }

    /// The stream of a backup of the journal file: the header, then the stored events.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, for example `failed_precondition` for a journal in
    /// memory.
    pub async fn backup_journal(&self) -> Result<BackupStream, ClientError> {
        let request = proto::BackupJournalRequest::default();
        Ok(BackupStream(self.inner.backup_journal(request).await?))
    }

    /// Sends a backup to the server, which puts it in the place of its journal. `requests`
    /// gives the header first, then each event. The answer holds the count of the events and
    /// the journal id.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the server refuses the backup or the call fails.
    pub async fn restore_journal(
        &self,
        requests: impl Stream<Item = proto::RestoreJournalRequest> + Send + 'static,
    ) -> Result<proto::RestoreJournalResponse, ClientError> {
        Ok(self.inner.restore_journal(requests).await?.into_owned())
    }

    /// One stream from `from_seq`, with no resume: the `Hello`, then each event.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn subscribe(&self, from_seq: u64) -> Result<EventStream, ClientError> {
        let request = proto::SubscribeRequest {
            from_seq,
            ..Default::default()
        };
        Ok(EventStream(self.inner.subscribe(request).await?))
    }

    /// The events from the first one, with no end. After an error or a clean end, the
    /// stream yields [`ClientEvent::Lost`], waits by [`backoff`] and subscribes again from
    /// the next number.
    pub fn events(&self) -> impl Stream<Item = ClientEvent> + Send + 'static {
        let resume = Resume {
            client: self.inner.clone(),
            last: 0,
            journal: None,
            stream: None,
            opened_from: 0,
            reopen: Reopen::new(),
        };
        futures::stream::unfold(resume, |mut resume| async move {
            let event = resume.next().await;
            Some((event, resume))
        })
    }

    /// The watch of the configuration, with no end: each message gives a
    /// [`ClientEvent::StoreHash`] and then a [`ClientEvent::ListChanges`]. After an error or a
    /// clean end, the watch waits by [`backoff`] and opens again, and its first message holds
    /// the current values.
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
fn watch_events(message: proto::WatchConfigResponse) -> [ClientEvent; 2] {
    [
        ClientEvent::StoreHash(message.store_hash),
        ClientEvent::ListChanges {
            instance_id: message.instance_id,
            count: message.list_changes,
        },
    ]
}

/// The stream of one open of a watch.
type HashItems =
    std::pin::Pin<Box<dyn Stream<Item = Result<proto::WatchConfigResponse, ClientError>> + Send>>;

/// Each message of the streams that `open` gives, with no end. A failed open, an error and a clean
/// end each open again after a wait by [`backoff`].
fn watch<O, F>(open: O) -> impl Stream<Item = proto::WatchConfigResponse> + Send
where
    O: FnMut() -> F + Send,
    F: Future<Output = Result<HashItems, ClientError>> + Send,
{
    let state = (open, None::<HashItems>, Reopen::new());
    futures::stream::unfold(state, |(mut open, mut stream, mut reopen)| async move {
        loop {
            let Some(items) = stream.as_mut() else {
                reopen.pause().await;
                match open().await {
                    Ok(items) => stream = Some(items),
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
struct Reopen {
    backoff: ExponentialBackoff,
    /// The next open waits first.
    wait: bool,
}

impl Reopen {
    fn new() -> Self {
        Self {
            backoff: backoff(),
            wait: false,
        }
    }

    /// Waits by the backoff, if the last open failed or the last stream ended.
    async fn pause(&mut self) {
        if self.wait {
            tokio::time::sleep(self.backoff.next().unwrap_or(LONGEST_WAIT)).await;
        }
    }

    /// The open failed or the stream ended, so the next open waits.
    const fn failed(&mut self) {
        self.wait = true;
    }

    /// A message of the open stream came: the next open does not wait, and the backoff starts
    /// again.
    fn reached(&mut self) {
        self.backoff = backoff();
        self.wait = false;
    }
}

/// One stream of [`PortalClient::subscribe`].
pub struct EventStream(Events);

impl EventStream {
    /// The next message. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<proto::SubscribeResponse>, ClientError> {
        Ok(self
            .0
            .message()
            .await?
            .map(|message| message.to_owned_message()))
    }
}

/// One stream of [`PortalClient::backup_journal`].
pub struct BackupStream(Backups);

impl BackupStream {
    /// The next message. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<proto::BackupJournalResponse>, ClientError> {
        Ok(self
            .0
            .message()
            .await?
            .map(|message| message.to_owned_message()))
    }
}

/// One stream of [`PortalClient::watch_config`].
pub struct HashStream(Hashes);

impl HashStream {
    /// The next message: the store hash and the count of the changes of the list of the
    /// worlds. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<proto::WatchConfigResponse>, ClientError> {
        Ok(self
            .0
            .message()
            .await?
            .map(|message| message.to_owned_message()))
    }

    /// The messages as a stream that ends after a clean end or an error.
    fn into_stream(self) -> HashItems {
        Box::pin(futures::stream::unfold(Some(self), |hashes| async move {
            let mut hashes = hashes?;
            match hashes.next().await {
                Ok(Some(message)) => Some((Ok(message), Some(hashes))),
                Ok(None) => None,
                Err(error) => Some((Err(error), None)),
            }
        }))
    }
}

struct Resume {
    client: proto::PortalServiceClient<Transport>,
    last: u64,
    /// The journal of the events that this client read. It is none before a `Hello` with an id,
    /// and from a `Hello` of another journal to the `Hello` of the subscribe from 1.
    journal: Option<Ulid>,
    stream: Option<Events>,
    opened_from: u64,
    reopen: Reopen,
}

impl Resume {
    async fn next(&mut self) -> ClientEvent {
        loop {
            let Some(stream) = self.stream.as_mut() else {
                self.open().await;
                continue;
            };
            let Ok(Some(message)) = stream.message().await else {
                self.stream = None;
                self.reopen.failed();
                return ClientEvent::Lost;
            };
            let message = message.to_owned_message().message;
            match message {
                Some(Message::Hello(hello)) => {
                    if let Some(event) =
                        self.hello(hello.journal_id, hello.first_seq, hello.last_seq)
                    {
                        return event;
                    }
                }
                // A number at or below the last one is already read.
                Some(Message::Event(event)) if event.seq > self.last => {
                    self.last = event.seq;
                    return ClientEvent::Event(*event);
                }
                Some(Message::Event(_)) | None => {}
            }
        }
    }

    /// Subscribes from the next number. A failure waits by the backoff and tries again.
    async fn open(&mut self) {
        self.reopen.pause().await;
        let from = self.last + 1;
        let request = proto::SubscribeRequest {
            from_seq: from,
            ..Default::default()
        };
        match self.client.subscribe(request).await {
            Ok(stream) => {
                self.stream = Some(stream);
                self.opened_from = from;
            }
            Err(_) => self.reopen.failed(),
        }
    }

    /// The answer to a `Hello` of the journal `journal_id`, which holds the events `first_seq` to
    /// `last_seq`. The same journal with at least the events that this client read resumes. Each
    /// other journal resets the client. An id that is not a ULID, such as the empty id of an
    /// older server, matches no journal, so it always resets.
    ///
    /// A stream that the client opened from a number past 1 gives no answer for another journal. The
    /// client then subscribes from 1, and the `Hello` of that stream resets it. So a reset always names
    /// the journal of the events that follow it.
    fn hello(&mut self, journal_id: String, first_seq: u64, last_seq: u64) -> Option<ClientEvent> {
        self.reopen.reached();
        let id = journal_id.parse::<Ulid>().ok();
        if id.is_some() && self.journal == id && last_seq >= self.last {
            return Some(ClientEvent::Resumed { last_seq });
        }
        self.last = 0;
        if self.opened_from > 1 {
            self.journal = None;
            self.stream = None;
            return None;
        }
        self.journal = id;
        Some(ClientEvent::Reset {
            journal_id,
            first_seq,
            last_seq,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A resume that read the events 1 to `last` of the journal `journal`, on a stream that
    /// it opened from `last + 1`. Its client never connects, but it needs a Tokio runtime.
    fn resume_at(journal: &str, last: u64) -> Resume {
        Resume {
            client: PortalClient::unix("/nonexistent/s.sock").inner,
            last,
            journal: journal.parse().ok(),
            stream: None,
            opened_from: last + 1,
            reopen: Reopen::new(),
        }
    }

    const J1: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
    const J2: &str = "01BX5ZZKBKACTAV9WEVGEMMVRZ";
    const J3: &str = "01BX5ZZKBKACTAV9WEVGEMMVS0";

    #[test]
    fn a_watch_message_names_its_instance() {
        let events = watch_events(proto::WatchConfigResponse {
            store_hash: "h".to_owned(),
            list_changes: 3,
            instance_id: "instance-a".to_owned(),
            ..Default::default()
        });
        assert_eq!(
            events,
            [
                ClientEvent::StoreHash("h".to_owned()),
                ClientEvent::ListChanges {
                    instance_id: "instance-a".to_owned(),
                    count: 3
                }
            ]
        );
    }

    /// Gives `resume` the `Hello` of a stream from its next number, of a journal `id` that holds
    /// the events 1 to `last_seq`.
    fn hello(resume: &mut Resume, id: &str, last_seq: u64) -> Option<ClientEvent> {
        resume.opened_from = resume.last + 1;
        resume.hello(id.to_owned(), 1, last_seq)
    }

    fn reset(id: &str, last_seq: u64) -> ClientEvent {
        ClientEvent::Reset {
            journal_id: id.to_owned(),
            first_seq: 1,
            last_seq,
        }
    }

    #[tokio::test]
    async fn an_id_that_is_no_ulid_resets() {
        for id in ["", "j1"] {
            let mut resume = resume_at(id, 6);
            assert_eq!(hello(&mut resume, id, 9), None, "{id:?}");
            assert_eq!(resume.last, 0, "{id:?}");
            assert_eq!(hello(&mut resume, id, 9), Some(reset(id, 9)), "{id:?}");
        }
    }

    #[tokio::test]
    async fn a_new_instance_with_the_same_journal_resumes() {
        let mut resume = resume_at(J1, 6);
        assert_eq!(
            hello(&mut resume, J1, 6),
            Some(ClientEvent::Resumed { last_seq: 6 })
        );
        assert_eq!((resume.last, resume.opened_from), (6, 7));
    }

    #[tokio::test]
    async fn a_resume_names_the_last_number() {
        let mut resume = resume_at(J1, 6);
        assert_eq!(
            hello(&mut resume, J1, 9),
            Some(ClientEvent::Resumed { last_seq: 9 })
        );
    }

    #[tokio::test]
    async fn a_new_journal_resets() {
        let mut resume = resume_at(J1, 6);
        assert_eq!(hello(&mut resume, J2, 9), None);
        assert_eq!(resume.last, 0);
        assert_eq!(hello(&mut resume, J2, 9), Some(reset(J2, 9)));
    }

    #[tokio::test]
    async fn a_reset_names_the_oldest_number() {
        let mut resume = resume_at("", 0);
        assert_eq!(
            resume.hello(J1.to_owned(), 901, 1000),
            Some(ClientEvent::Reset {
                journal_id: J1.to_owned(),
                first_seq: 901,
                last_seq: 1000
            })
        );
    }

    #[tokio::test]
    async fn the_journal_changes_again_before_the_new_subscribe() {
        let mut resume = resume_at(J1, 6);
        assert_eq!(hello(&mut resume, J2, 500), None);
        assert_eq!(hello(&mut resume, J3, 2), Some(reset(J3, 2)));
    }

    #[tokio::test]
    async fn a_journal_behind_the_client() {
        let mut resume = resume_at(J1, 6);
        assert_eq!(hello(&mut resume, J1, 4), None);
        assert_eq!(resume.last, 0);
        assert_eq!(hello(&mut resume, J1, 4), Some(reset(J1, 4)));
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
                    )) as HashItems),
                    Some(None) => Err(ClientError {
                        code: "unavailable",
                        message: String::new(),
                    }),
                    None => Ok(Box::pin(futures::stream::pending()) as HashItems),
                }
            }
        });
        messages.map(|message| ClientEvent::StoreHash(message.store_hash))
    }

    fn hash(text: &str) -> ClientEvent {
        ClientEvent::StoreHash(text.to_owned())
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
