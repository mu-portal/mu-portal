//! The surface that a client runs: its open, and the loop that keeps it open.

use std::fmt;

use mu_proto as proto;
use proto::__buffa::oneof::open_surface_response::Message;
use tokio::sync::watch;
use ulid::Ulid;

use crate::client::Surfaces;
use crate::events::Reopen;
use crate::presence::{Reporter, gone};
use crate::telemetry::{Opened, opened};
use crate::{ClientError, Code, DeviceId, PortalClient, PresenceState, Refusal, WorldId};

/// The id of a surface: a ULID. The server makes it one time, and it never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SurfaceId(Ulid);

impl SurfaceId {
    /// The id of `text`, or none for each text that is not the 26 upper-case characters that mu
    /// writes for a ULID.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        mu_proto::written_ulid(text).map(Self)
    }

    /// The id with the number `number`, for a test of this crate.
    #[cfg(test)]
    pub(crate) const fn from_number(number: u128) -> Self {
        Self(Ulid(number))
    }
}

impl fmt::Display for SurfaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// The ids of a surface and of its device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SurfaceKey {
    /// The id of the device.
    pub device: DeviceId,
    /// The id of the surface.
    pub id: SurfaceId,
}

/// A surface of the device of this client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    /// The id, which a request holds.
    pub id: SurfaceId,
    /// The name, which a person reads. A rename changes it.
    pub name: String,
}

/// A surface as the server opened it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedSurface {
    /// The surface.
    pub surface: Surface,
    /// Whether the open made the surface.
    pub is_new: bool,
    /// The last current world of the surface.
    pub last_world: Option<WorldId>,
}

/// The answer to an open of a surface.
pub enum SurfaceAnswer {
    /// This client runs the surface as long as the [`OpenSurface`] lives.
    Opened(Box<OpenSurface>),
    /// Another client runs the surface with this name.
    InUse(String),
}

/// What happened to the surface of a client that runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurfaceNews {
    /// The client runs this surface: the server opened it again, or the surface has another name.
    Runs(Surface),
    /// Another client runs the surface with this name now, so this client lost it.
    Lost(String),
}

/// The open stream of a surface that this client runs.
pub struct OpenSurface {
    opened: OpenedSurface,
    stream: Opened<Surfaces>,
    /// The id of this client, which each open of it holds.
    client: Ulid,
}

impl OpenSurface {
    /// The surface as the server opened it.
    #[must_use]
    pub const fn opened(&self) -> &OpenedSurface {
        &self.opened
    }

    /// Gives each new name to `tell`, until the stream ends.
    async fn follow(&mut self, tell: &mut impl FnMut(SurfaceNews)) {
        while let Ok(Some(message)) = read(&mut self.stream).await {
            if let Message::Renamed(renamed) = message {
                self.opened.surface.name = renamed.name;
                tell(SurfaceNews::Runs(self.opened.surface.clone()));
            }
        }
    }
}

/// The next message of `stream`. None means a clean end.
async fn read(stream: &mut Opened<Surfaces>) -> Result<Option<Message>, ClientError> {
    let message = stream.stream.message().await;
    Ok(stream
        .read(message)?
        .and_then(|message| message.to_owned_message().message))
}

impl PortalClient {
    /// The surfaces of all devices, in the order of the names of the devices and then of their own,
    /// and the name of the device of this client.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_surfaces(&self) -> Result<proto::ListSurfacesResponse, ClientError> {
        let request = proto::ListSurfacesRequest::default();
        Ok(self
            .call(
                proto::SURFACE_SERVICE_LIST_SURFACES_SPEC,
                None,
                self.services.surface.list_surfaces(request),
            )
            .await?
            .into_owned())
    }

    /// Gives the surface `key` the name `new_name`. A client that runs it goes on.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no surface has the ids, if the server refuses the new name, or if the
    /// call fails.
    pub async fn rename_surface(&self, key: SurfaceKey, new_name: &str) -> Result<(), ClientError> {
        let request = proto::RenameSurfaceRequest {
            device_id: key.device.to_string(),
            id: key.id.to_string(),
            new_name: new_name.to_owned(),
            ..Default::default()
        };
        self.call(
            proto::SURFACE_SERVICE_RENAME_SURFACE_SPEC,
            None,
            self.services.surface.rename_surface(request),
        )
        .await?;
        Ok(())
    }

    /// The text of the settings of the surface `key`, or none, and its version for
    /// [`Self::save_surface_settings`].
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no surface has the ids, if the server cannot read the settings, or if
    /// the call fails.
    pub async fn surface_settings(
        &self,
        key: SurfaceKey,
    ) -> Result<proto::GetSurfaceSettingsResponse, ClientError> {
        let request = proto::GetSurfaceSettingsRequest {
            device_id: key.device.to_string(),
            id: key.id.to_string(),
            ..Default::default()
        };
        Ok(self
            .call(
                proto::SURFACE_SERVICE_GET_SURFACE_SETTINGS_SPEC,
                None,
                self.services.surface.get_surface_settings(request),
            )
            .await?
            .into_owned())
    }

    /// Writes `text` as the settings of the surface `key`, which had the version `base_version`.
    /// The version is empty for a surface with no settings.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no surface has the ids, if the server refuses the text, if the settings
    /// changed since that version, or if the call fails.
    pub async fn save_surface_settings(
        &self,
        key: SurfaceKey,
        text: &str,
        base_version: &str,
    ) -> Result<(), ClientError> {
        let request = proto::SaveSurfaceSettingsRequest {
            device_id: key.device.to_string(),
            id: key.id.to_string(),
            text: text.to_owned(),
            base_version: base_version.to_owned(),
            ..Default::default()
        };
        self.call(
            proto::SURFACE_SERVICE_SAVE_SURFACE_SETTINGS_SPEC,
            None,
            self.services.surface.save_surface_settings(request),
        )
        .await?;
        Ok(())
    }

    /// Sets the field `path` in the settings of the surface `key` to `value`, or removes it for no
    /// value. Each other field and each comment stays. It says whether the settings changed.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no surface has the ids, if the server refuses the path, the value or
    /// the settings, or if the call fails.
    pub async fn set_surface_field(
        &self,
        key: SurfaceKey,
        path: &str,
        value: Option<&str>,
    ) -> Result<bool, ClientError> {
        let request = proto::SetSurfaceFieldRequest {
            device_id: key.device.to_string(),
            id: key.id.to_string(),
            path: path.to_owned(),
            value: value.map(ToOwned::to_owned),
            ..Default::default()
        };
        let answer = self
            .call(
                proto::SURFACE_SERVICE_SET_SURFACE_FIELD_SPEC,
                None,
                self.services.surface.set_surface_field(request),
            )
            .await?;
        Ok(answer.into_owned().changed)
    }

    /// Removes the surface `key` and its settings.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no surface has the ids, if a client runs the surface, or if the call
    /// fails. If the settings stay on the server, the surface is removed, and the error says so and
    /// names the file.
    pub async fn remove_surface(&self, key: SurfaceKey) -> Result<(), ClientError> {
        let request = proto::RemoveSurfaceRequest {
            device_id: key.device.to_string(),
            id: key.id.to_string(),
            ..Default::default()
        };
        self.call(
            proto::SURFACE_SERVICE_REMOVE_SURFACE_SPEC,
            None,
            self.services.surface.remove_surface(request),
        )
        .await?;
        Ok(())
    }

    /// Opens the surface `name` of the device of this client. If the device has none with that
    /// name, the server makes it.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, such as `permission_denied` for a device without the
    /// scope `play`.
    pub async fn open_surface(&self, name: &str) -> Result<SurfaceAnswer, ClientError> {
        self.open_again(None, name, Ulid::generate()).await
    }

    /// Opens the surface `id`, or the surface `name` if the device has none with that id, for the
    /// client `client`.
    async fn open_again(
        &self,
        id: Option<SurfaceId>,
        name: &str,
        client: Ulid,
    ) -> Result<SurfaceAnswer, ClientError> {
        let request = proto::OpenSurfaceRequest {
            name: name.to_owned(),
            id: id.map_or_else(String::new, |id| id.to_string()),
            client_id: client.to_string(),
            ..Default::default()
        };
        let open = self.services.surface.open_surface(request);
        let mut stream = opened(proto::SURFACE_SERVICE_OPEN_SURFACE_SPEC, open).await?;
        let first = read(&mut stream).await?;
        let internal = |message: &str| ClientError::Failed {
            code: Code::Internal,
            message: message.to_owned(),
        };
        match first {
            Some(Message::Opened(opened)) => {
                let id = SurfaceId::parse(&opened.id)
                    .ok_or_else(|| internal("the server gave a surface with no id"))?;
                Ok(SurfaceAnswer::Opened(Box::new(OpenSurface {
                    opened: OpenedSurface {
                        surface: Surface {
                            id,
                            name: opened.name,
                        },
                        is_new: opened.created,
                        last_world: WorldId::parse(&opened.last_world_id),
                    },
                    stream,
                    client,
                })))
            }
            Some(Message::InUse(used)) => Ok(SurfaceAnswer::InUse(used.name)),
            Some(Message::Renamed(_)) | None => Err(internal("the server gave no surface")),
        }
    }

    /// Runs the surface of `open` until the sender of `states` is gone, and gives each change of it
    /// to `tell`. While the surface is open, it reports each change of `states` to the server, with
    /// the times of the clock `clock`. After each end of the stream, it opens the surface again by
    /// its id and its name, with the waits of [`backoff`](crate::backoff).
    ///
    /// After the end of the sender, the newest state goes out if the server does not have it, and
    /// this waits at most 500 milliseconds for the answer. It also ends when another client runs
    /// the surface, and when the server refuses the scope of this client or does not accept it.
    pub async fn keep_surface(
        &self,
        mut open: Box<OpenSurface>,
        clock: fn() -> i64,
        states: watch::Receiver<PresenceState>,
        mut tell: impl FnMut(SurfaceNews),
    ) {
        loop {
            let reporter = Reporter {
                clock,
                surface: open.opened.surface.id,
            };
            tokio::select! {
                () = self.report_presence(reporter, states.clone()) => return,
                () = open.follow(&mut tell) => {}
            }
            open = tokio::select! {
                biased;
                () = gone(states.clone()) => return,
                again = self.reopened(&open, &mut tell) => match again {
                    Some(open) => open,
                    None => return,
                },
            };
        }
    }

    /// The surface of `ended` after its next open, or none if no later open can work.
    async fn reopened(
        &self,
        ended: &OpenSurface,
        tell: &mut impl FnMut(SurfaceNews),
    ) -> Option<Box<OpenSurface>> {
        let Surface { id, name } = &ended.opened.surface;
        let mut reopen = Reopen::new();
        loop {
            reopen.failed();
            reopen.pause().await;
            match self.open_again(Some(*id), name, ended.client).await {
                Ok(SurfaceAnswer::Opened(open)) => {
                    tell(SurfaceNews::Runs(open.opened.surface.clone()));
                    return Some(open);
                }
                Ok(SurfaceAnswer::InUse(name)) => {
                    tell(SurfaceNews::Lost(name));
                    return None;
                }
                Err(
                    ClientError::NotAccepted(_)
                    | ClientError::Refused {
                        refusal: Refusal::PermissionDenied,
                        ..
                    },
                ) => return None,
                Err(_) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use proto::{SurfaceInUse, SurfaceOpened, SurfaceRenamed};
    use tokio::sync::mpsc;
    use tokio::task::JoinHandle;
    use tokio::time::Instant;

    use super::*;
    use crate::fake::{FakeServer, Opening, Talk};

    const CHAT: SurfaceId = SurfaceId::from_number(7);

    fn opened_as(id: SurfaceId, name: &str) -> SurfaceOpened {
        SurfaceOpened {
            id: id.to_string(),
            name: name.to_owned(),
            ..Default::default()
        }
    }

    fn runs(id: SurfaceId, name: &str) -> SurfaceNews {
        SurfaceNews::Runs(Surface {
            id,
            name: name.to_owned(),
        })
    }

    /// The side of the test of a client that keeps the surface `chat` open.
    struct Kept {
        opens: mpsc::UnboundedReceiver<Opening>,
        reports: mpsc::UnboundedReceiver<proto::ReportPresenceRequest>,
        states: watch::Sender<PresenceState>,
        news: Arc<Mutex<Vec<SurfaceNews>>>,
        task: JoinHandle<()>,
    }

    impl Kept {
        async fn next_open(&mut self) -> Opening {
            self.opens.recv().await.expect("an open")
        }

        fn news(&self) -> Vec<SurfaceNews> {
            self.news.lock().expect("the news").clone()
        }
    }

    /// A client that keeps the surface `chat` open, with its first open and the id of its first
    /// report.
    async fn keeping() -> (Kept, Opening) {
        let (opens, mut opens_came) = mpsc::unbounded_channel();
        let (reports, mut reports_came) = mpsc::unbounded_channel();
        let client = PortalClient::over(FakeServer::new(Talk {
            events: mpsc::unbounded_channel().1,
            presence: mpsc::unbounded_channel().1,
            report_ends: Vec::new(),
            opens,
            reports,
            asked: mpsc::unbounded_channel().0,
        }));
        let first = async {
            let first = opens_came.recv().await.expect("the first open");
            first.say(opened_as(CHAT, "chat"));
            first
        };
        let (answer, first) = tokio::join!(client.open_surface("chat"), first);
        let Ok(SurfaceAnswer::Opened(open)) = answer else {
            panic!("the surface is not open");
        };
        let (states, receiver) = watch::channel(PresenceState::default());
        let news = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&news);
        let tell = move |each| told.lock().expect("the news").push(each);
        let task =
            tokio::spawn(async move { client.keep_surface(open, || 0, receiver, tell).await });
        let report = reports_came.recv().await.expect("the first report");
        assert_eq!(report.surface_id, CHAT.to_string());
        let kept = Kept {
            opens: opens_came,
            reports: reports_came,
            states,
            news,
            task,
        };
        (kept, first)
    }

    #[tokio::test(start_paused = true)]
    async fn the_next_open_names_the_surface_and_the_client() {
        let (mut kept, first) = keeping().await;
        let request = first.request.clone();
        assert_eq!((request.name.as_str(), request.id.as_str()), ("chat", ""));
        first.say(SurfaceRenamed {
            name: "pages".to_owned(),
            ..Default::default()
        });
        drop(first);
        let second = kept.next_open().await;
        let expected = proto::OpenSurfaceRequest {
            name: "pages".to_owned(),
            id: CHAT.to_string(),
            ..request
        };
        assert_eq!(second.request, expected);
        // The server lost the surface and made another one.
        let other = SurfaceId::from_number(8);
        second.say(opened_as(other, "pages"));
        let report = kept.reports.recv().await.expect("a report");
        assert_eq!(report.surface_id, other.to_string());
        assert_eq!(kept.news(), [runs(CHAT, "pages"), runs(other, "pages")]);
    }

    #[tokio::test(start_paused = true)]
    async fn an_open_that_fails_waits_and_runs_again() {
        let (mut kept, first) = keeping().await;
        first.refuse("unavailable");
        for code in ["failed_precondition", "unavailable", "internal"] {
            kept.next_open().await.refuse(code);
        }
        let start = Instant::now();
        let last = kept.next_open().await;
        last.say(opened_as(CHAT, "chat"));
        // The waits are 100, 200, 400 and 800 milliseconds. A timer rounds up to the next one.
        let wait = start.elapsed();
        assert!((800..810).contains(&wait.as_millis()), "{wait:?}");
        assert!(kept.reports.recv().await.is_some());
        assert_eq!(kept.news(), [runs(CHAT, "chat")]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_surface_in_use_ends_the_loop() {
        let (mut kept, first) = keeping().await;
        drop(first);
        kept.next_open().await.say(SurfaceInUse {
            name: "chat".to_owned(),
            ..Default::default()
        });
        (&mut kept.task).await.expect("the end of the loop");
        assert_eq!(kept.news(), [SurfaceNews::Lost("chat".to_owned())]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_refusal_for_the_scope_ends_the_loop() {
        let (mut kept, first) = keeping().await;
        drop(first);
        kept.next_open().await.refuse("permission_denied");
        (&mut kept.task).await.expect("the end of the loop");
        assert_eq!(kept.news(), []);
    }

    #[tokio::test(start_paused = true)]
    async fn the_end_of_the_client_ends_the_loop() {
        let (mut kept, first) = keeping().await;
        kept.states.send_modify(|state| state.used_ms = 1);
        drop(kept.states);
        assert!(kept.reports.recv().await.is_some());
        kept.task.await.expect("the end of the loop");
        // The surface was open until the end.
        assert!(kept.opens.try_recv().is_err());
        drop(first);
    }

    #[tokio::test(start_paused = true)]
    async fn the_end_of_the_client_waits_for_no_open() {
        let (kept, first) = keeping().await;
        let mut kept = kept;
        drop(first);
        let _open = kept.next_open().await;
        let end = Instant::now();
        drop(kept.states);
        kept.task.await.expect("the end of the loop");
        assert_eq!(end.elapsed(), Duration::ZERO);
    }
}
