//! The client of one server.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll};
use std::time::Duration;

use connectrpc::client::{ClientConfig, Http2Connection, ServerStream, SharedHttp2Connection};
use connectrpc::{ConnectError, Spec};
use futures::Stream;
use futures::future::BoxFuture;
use hyper_util::rt::TokioIo;
use mu_proto as proto;
use proto::__buffa::oneof::get_image_response::Result as GetImageResult;
use proto::__buffa::oneof::get_secret_store_request::Scope as StoreScope;
use proto::__buffa::oneof::open_pairing_response::Message as PairingMessage;
use proto::__buffa::oneof::search_lines_request::Scope as SearchScope;
use tracing::Instrument as _;

use crate::config::LayoutVersion;
use crate::events::Items;
use crate::limit::{CALL_LIMIT, within};
use crate::telemetry::{Named, Opened, call_span, ended, no_answer, open_span, opened};
use crate::transport::{ApiStream, ApiTransport, NotAccepted, OpenError, UnixTransport};
use crate::{ClientError, Code, DeviceId, NamedWorld, SaveError, SendAnswer, SurfaceId, WorldId};

pub(crate) type Transport = SharedHttp2Connection;
pub(crate) type Events = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::SubscribeResponseView<'static>,
>;

pub(crate) type Hashes = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::WatchConfigResponseView<'static>,
>;
pub(crate) type Backups = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::BackupJournalResponseView<'static>,
>;

pub(crate) type Pairings = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::OpenPairingResponseView<'static>,
>;

pub(crate) type Surfaces = ServerStream<
    <Transport as connectrpc::client::ClientTransport>::ResponseBody,
    proto::__buffa::view::OpenSurfaceResponseView<'static>,
>;

/// The client of one server, over an [`ApiTransport`]. Its copies share one connection.
#[derive(Clone)]
pub struct PortalClient {
    pub(crate) services: Arc<Services>,
    /// The time limit of each call that gives one answer, or none.
    limit: Option<Duration>,
}

/// One client for each service of the API, over one connection.
pub(crate) struct Services {
    pub(crate) view: proto::ViewServiceClient<Transport>,
    pub(crate) play: proto::PlayServiceClient<Transport>,
    layout: proto::LayoutServiceClient<Transport>,
    world: proto::WorldServiceClient<Transport>,
    secret: proto::SecretServiceClient<Transport>,
    server: proto::ServerServiceClient<Transport>,
    pairing: proto::PairingServiceClient<Transport>,
    device: proto::DeviceServiceClient<Transport>,
    pub(crate) surface: proto::SurfaceServiceClient<Transport>,
}

/// Whose configuration a client asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigScope<'a> {
    /// The one of the device of this client.
    Own,
    /// The one of the device with this name.
    Device(&'a str),
    /// The one of a surface.
    Surface(SurfaceId),
}

/// The settings that a call for a layout changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsOf {
    /// The settings of the device of this client.
    Device,
    /// The settings of a surface of the device of this client.
    Surface(SurfaceId),
}

impl SettingsOf {
    /// The id of the surface as a request holds it. It is empty for the device.
    #[must_use]
    pub fn surface_id(self) -> String {
        match self {
            Self::Device => String::new(),
            Self::Surface(id) => id.to_string(),
        }
    }
}

/// What a save of a layout says about the change that it saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveFrom {
    /// The name of the layout that the player changed. Empty for the name of the save.
    pub started_from: String,
    /// The names that the change renamed, in their order.
    pub renames: Vec<proto::Rename>,
}

impl PortalClient {
    /// A client of the server at `socket`, over a [`UnixTransport`]. It connects at the first
    /// call.
    #[must_use]
    pub fn unix(socket: impl Into<PathBuf>) -> Self {
        Self::over(UnixTransport::new(socket))
    }

    /// A client of the server that `transport` reaches. It opens a stream at the first call, and
    /// again after the stream ends.
    #[must_use]
    pub fn over(transport: impl ApiTransport) -> Self {
        let authority = http::Uri::from_static("http://localhost");
        let connector = Connector {
            transport: Arc::new(transport),
            refused: Arc::default(),
        };
        let connection =
            Http2Connection::lazy_with_connector(connector, authority.clone()).shared(1024);
        let config = ClientConfig::new(authority);
        let services = Services {
            view: proto::ViewServiceClient::new(connection.clone(), config.clone()),
            play: proto::PlayServiceClient::new(connection.clone(), config.clone()),
            layout: proto::LayoutServiceClient::new(connection.clone(), config.clone()),
            world: proto::WorldServiceClient::new(connection.clone(), config.clone()),
            secret: proto::SecretServiceClient::new(connection.clone(), config.clone()),
            server: proto::ServerServiceClient::new(connection.clone(), config.clone()),
            pairing: proto::PairingServiceClient::new(connection.clone(), config.clone()),
            device: proto::DeviceServiceClient::new(connection.clone(), config.clone()),
            surface: proto::SurfaceServiceClient::new(connection, config),
        };
        Self {
            services: Arc::new(services),
            limit: Some(CALL_LIMIT),
        }
    }

    /// A copy of this client whose calls have the time limit `limit`. The copy shares the
    /// connection.
    #[must_use]
    pub fn with_limit(&self, limit: Duration) -> Self {
        Self {
            limit: Some(limit),
            ..self.clone()
        }
    }

    /// A copy of this client whose calls have no time limit, for a caller that bounds its own
    /// steps with [`within`](crate::within). The copy shares the connection.
    #[must_use]
    pub fn without_limit(&self) -> Self {
        Self {
            limit: None,
            ..self.clone()
        }
    }

    /// The time limit of each call that gives one answer, or none.
    #[must_use]
    pub const fn limit(&self) -> Option<Duration> {
        self.limit
    }

    /// Runs one call that gives one answer, under the limit of the client.
    pub(crate) async fn call<T>(
        &self,
        spec: Spec,
        world: Option<Named<'_>>,
        call: impl Future<Output = Result<T, ConnectError>>,
    ) -> Result<T, ClientError> {
        let span = call_span(spec, world);
        // The future of a call is large, so it goes in a box.
        let call = Box::pin(call.instrument(span.clone()));
        let result = match self.limit {
            Some(limit) => within(limit, call)
                .await
                .and_then(|answer| answer.map_err(ClientError::from)),
            None => call.await.map_err(ClientError::from),
        };
        if matches!(result, Err(ClientError::NoAnswer { .. })) {
            no_answer(spec.method());
        }
        ended(&span, result)
    }

    /// Each world with its state.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_worlds(&self) -> Result<Vec<proto::World>, ClientError> {
        Ok(self.list().await?.worlds)
    }

    /// The world that the server lists with exactly the name `name`, or none. A name with
    /// another case is another name. A world that the server gives no id for gives none.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn world_named(&self, name: &str) -> Result<Option<NamedWorld>, ClientError> {
        Ok(named_in(self.list_worlds().await?, name))
    }

    /// What the server process is.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn server_status(&self) -> Result<proto::GetServerStatusResponse, ClientError> {
        let request = proto::GetServerStatusRequest::default();
        Ok(self
            .call(
                proto::VIEW_SERVICE_GET_SERVER_STATUS_SPEC,
                None,
                self.services.view.get_server_status(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::SERVER_SERVICE_STOP_SERVER_SPEC,
                None,
                self.services.server.stop_server(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::SERVER_SERVICE_RESTART_SERVER_SPEC,
                None,
                self.services.server.restart_server(request),
            )
            .await?
            .into_owned())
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
        let request = proto::ListWorldsRequest::default();
        let reply = self
            .call(
                proto::VIEW_SERVICE_LIST_WORLDS_SPEC,
                None,
                self.services.view.list_worlds(request),
            )
            .await?;
        Ok(reply.into_owned())
    }

    /// Sends the text of `send` to its world. A refusal, a failed call and a call with no
    /// answer in time all give [`SendAnswer::Refused`].
    pub async fn send(&self, send: &crate::Send) -> SendAnswer {
        let request = proto::SendRequest {
            world_id: send.world().id().to_string(),
            text: send.text().to_owned(),
            ..Default::default()
        };
        match self
            .call(
                proto::PLAY_SERVICE_SEND_SPEC,
                Some(Named::World(send.world())),
                self.services.play.send(request),
            )
            .await
        {
            Ok(reply) => SendAnswer::Taken(reply.into_owned().seq),
            Err(error) => SendAnswer::Refused(error),
        }
    }

    /// Records `text`, which the player typed and sent or ran as a client command, in the input
    /// history of `world`, and gives the number of its event. The game never gets it. `to` holds
    /// the persons that a bound editor had the text for: an empty list is the tab `all`, and `None`
    /// is an editor with no binding.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, such as `not_found` for a world that the server does
    /// not have, or `invalid_argument` for a text or for names that the server refuses.
    pub async fn record_typed(
        &self,
        world: &NamedWorld,
        text: &str,
        to: Option<Vec<String>>,
    ) -> Result<u64, ClientError> {
        let to = to.map(|names| proto::TypedTo {
            names,
            ..Default::default()
        });
        let request = proto::RecordTypedRequest {
            world_id: world.id().to_string(),
            text: text.to_owned(),
            to: to.into(),
            ..Default::default()
        };
        let reply = self
            .call(
                proto::PLAY_SERVICE_RECORD_TYPED_SPEC,
                Some(Named::World(world)),
                self.services.play.record_typed(request),
            )
            .await?;
        Ok(reply.into_owned().seq)
    }

    /// Connects `world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn connect(&self, world: &NamedWorld) -> Result<(), ClientError> {
        let request = proto::ConnectRequest {
            world_id: world.id().to_string(),
            ..Default::default()
        };
        self.call(
            proto::PLAY_SERVICE_CONNECT_SPEC,
            Some(Named::World(world)),
            self.services.play.connect(request),
        )
        .await?;
        Ok(())
    }

    /// Asks the game of `world` for the list of its players, and hides the reply.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn refresh_player_names(&self, world: &NamedWorld) -> Result<(), ClientError> {
        let request = proto::RefreshPlayerNamesRequest {
            world_id: world.id().to_string(),
            ..Default::default()
        };
        self.call(
            proto::PLAY_SERVICE_REFRESH_PLAYER_NAMES_SPEC,
            Some(Named::World(world)),
            self.services.play.refresh_player_names(request),
        )
        .await?;
        Ok(())
    }

    /// The picture at `url`, which the event `seq` names, or why the server has none.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, such as `not_found` for a URL that the event does not
    /// name.
    pub async fn image(
        &self,
        seq: u64,
        url: &str,
    ) -> Result<Result<proto::Image, proto::ImageFailure>, ClientError> {
        let request = proto::GetImageRequest {
            seq,
            url: url.to_owned(),
            ..Default::default()
        };
        let reply = self
            .call(
                proto::VIEW_SERVICE_GET_IMAGE_SPEC,
                None,
                self.services.view.get_image(request),
            )
            .await?
            .into_owned();
        Ok(match reply.result {
            Some(GetImageResult::Image(image)) => Ok(*image),
            Some(GetImageResult::Failure(failure)) => Err(*failure),
            None => Err(proto::ImageFailure {
                reason: "the server gave no picture and no reason".to_owned(),
                ..Default::default()
            }),
        })
    }

    /// The lines of the journal that `request` asks for: one page of a search of `world`, or of
    /// each world with none. The call sets the scope of `request`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, such as `not_found` for a world that the server does
    /// not have, or `invalid_argument` for a query above its limit.
    pub async fn search_lines(
        &self,
        world: Option<&NamedWorld>,
        request: proto::SearchLinesRequest,
    ) -> Result<proto::SearchLinesResponse, ClientError> {
        let scope = match world {
            Some(world) => SearchScope::WorldId(world.id().to_string()),
            None => proto::EachWorld::default().into(),
        };
        let request = proto::SearchLinesRequest {
            scope: Some(scope),
            ..request
        };
        let reply = self
            .call(
                proto::VIEW_SERVICE_SEARCH_LINES_SPEC,
                world.map(Named::World),
                self.services.view.search_lines(request),
            )
            .await?;
        Ok(reply.into_owned())
    }

    /// Disconnects `world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn disconnect(&self, world: &NamedWorld) -> Result<(), ClientError> {
        let request = proto::DisconnectRequest {
            world_id: world.id().to_string(),
            ..Default::default()
        };
        self.call(
            proto::PLAY_SERVICE_DISCONNECT_SPEC,
            Some(Named::World(world)),
            self.services.play.disconnect(request),
        )
        .await?;
        Ok(())
    }

    /// The configuration of the client of `kind` and `os` for `scope`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, such as `invalid_argument` for a bad name.
    pub async fn client_config(
        &self,
        kind: &str,
        os: &str,
        scope: ConfigScope<'_>,
    ) -> Result<proto::GetClientConfigResponse, ClientError> {
        let (device, surface_id) = match scope {
            ConfigScope::Own => (String::new(), String::new()),
            ConfigScope::Device(name) => (name.to_owned(), String::new()),
            ConfigScope::Surface(id) => (String::new(), id.to_string()),
        };
        let request = proto::GetClientConfigRequest {
            kind: kind.to_owned(),
            os: os.to_owned(),
            device,
            surface_id,
            ..Default::default()
        };
        Ok(self
            .call(
                proto::VIEW_SERVICE_GET_CLIENT_CONFIG_SPEC,
                None,
                self.services.view.get_client_config(request),
            )
            .await?
            .into_owned())
    }

    /// Asks the server to read its configuration directory again.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn reload_config(&self) -> Result<proto::ReloadConfigResponse, ClientError> {
        let request = proto::ReloadConfigRequest::default();
        Ok(self
            .call(
                proto::PLAY_SERVICE_RELOAD_CONFIG_SPEC,
                None,
                self.services.play.reload_config(request),
            )
            .await?
            .into_owned())
    }

    /// Runs the migration of the configuration directory of the server, or with `restore` puts
    /// back each migrated file.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the run fails at a file.
    pub async fn migrate_config(
        &self,
        restore: bool,
    ) -> Result<proto::MigrateConfigResponse, ClientError> {
        let request = proto::MigrateConfigRequest {
            restore,
            ..Default::default()
        };
        Ok(self
            .call(
                proto::SERVER_SERVICE_MIGRATE_CONFIG_SPEC,
                None,
                self.services.server.migrate_config(request),
            )
            .await?
            .into_owned())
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
        let world = request.world.clone();
        Ok(self
            .call(
                proto::WORLD_SERVICE_ADD_WORLD_SPEC,
                Some(Named::Name(&world)),
                self.services.world.add_world(request),
            )
            .await?
            .into_owned())
    }

    /// Asks the server to delete the character file of `world` with the scripts of its
    /// character, and to remove the world from the engine.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the removal.
    pub async fn remove_world(
        &self,
        world: &NamedWorld,
    ) -> Result<proto::RemoveWorldResponse, ClientError> {
        let request = proto::RemoveWorldRequest {
            world_id: world.id().to_string(),
            ..Default::default()
        };
        Ok(self
            .call(
                proto::WORLD_SERVICE_REMOVE_WORLD_SPEC,
                Some(Named::World(world)),
                self.services.world.remove_world(request),
            )
            .await?
            .into_owned())
    }

    /// Asks the server to give the world `world` the name `new_world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the rename.
    pub async fn rename_world(
        &self,
        world: &NamedWorld,
        new_world: &str,
    ) -> Result<proto::RenameWorldResponse, ClientError> {
        let request = proto::RenameWorldRequest {
            world_id: world.id().to_string(),
            new_world: new_world.to_owned(),
            ..Default::default()
        };
        Ok(self
            .call(
                proto::WORLD_SERVICE_RENAME_WORLD_SPEC,
                Some(Named::World(world)),
                self.services.world.rename_world(request),
            )
            .await?
            .into_owned())
    }

    /// The store of the passwords that the server gets, or the reason that it has none. With
    /// `world`, the store of the item that the server made for that world.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also for an unknown world or a world with no login.
    pub async fn get_secret_store(
        &self,
        world: Option<&NamedWorld>,
    ) -> Result<proto::GetSecretStoreResponse, ClientError> {
        let scope = match world {
            Some(world) => StoreScope::WorldId(world.id().to_string()),
            None => proto::GeneralStore::default().into(),
        };
        let request = proto::GetSecretStoreRequest {
            scope: Some(scope),
            ..Default::default()
        };
        Ok(self
            .call(
                proto::SECRET_SERVICE_GET_SECRET_STORE_SPEC,
                world.map(Named::World),
                self.services.secret.get_secret_store(request),
            )
            .await?
            .into_owned())
    }

    /// Writes `password` over the item that the server made for `world`.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails, also when the server refuses the password.
    pub async fn set_world_password(
        &self,
        world: &NamedWorld,
        password: String,
    ) -> Result<proto::SetWorldPasswordResponse, ClientError> {
        let request = proto::SetWorldPasswordRequest {
            world_id: world.id().to_string(),
            password,
            ..Default::default()
        };
        Ok(self
            .call(
                proto::SECRET_SERVICE_SET_WORLD_PASSWORD_SPEC,
                Some(Named::World(world)),
                self.services.secret.set_world_password(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::SECRET_SERVICE_SET_SERVER_SECRET_SPEC,
                None,
                self.services.secret.set_server_secret(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::SECRET_SERVICE_LIST_SERVER_SECRETS_SPEC,
                None,
                self.services.secret.list_server_secrets(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::SECRET_SERVICE_REMOVE_SERVER_SECRET_SPEC,
                None,
                self.services.secret.remove_server_secret(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::SECRET_SERVICE_CHECK_SECRET_SPEC,
                None,
                self.services.secret.check_secret(request),
            )
            .await?
            .into_owned())
    }

    /// Each layout that the server has, and the notice of each bad layout file.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_layouts(&self) -> Result<proto::ListLayoutsResponse, ClientError> {
        let request = proto::ListLayoutsRequest::default();
        Ok(self
            .call(
                proto::VIEW_SERVICE_LIST_LAYOUTS_SPEC,
                None,
                self.services.view.list_layouts(request),
            )
            .await?
            .into_owned())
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
        Ok(self
            .call(
                proto::VIEW_SERVICE_DESCRIBE_LAYOUT_SPEC,
                None,
                self.services.view.describe_layout(request),
            )
            .await?
            .into_owned())
    }

    /// Writes the layout file `name` with `plan`, which started from the version `base` of the
    /// file, or from no file. The settings of `then`, if given, then name the layout, for the entry
    /// `key` if one is given. It gives the version of the file that the server wrote.
    ///
    /// # Errors
    ///
    /// A [`SaveError::Conflict`] if the server holds another version of the file than `base`, and a
    /// [`SaveError::Call`] if the call fails for another cause, or if its reply holds no version.
    pub async fn save_layout(
        &self,
        name: &str,
        plan: proto::Plan,
        base: Option<&LayoutVersion>,
        then: Option<SettingsOf>,
        key: Option<&str>,
        from: SaveFrom,
    ) -> Result<LayoutVersion, SaveError> {
        let request = proto::SaveLayoutRequest {
            name: name.to_owned(),
            plan: plan.into(),
            for_device: then.is_some(),
            surface_id: then.map_or_else(String::new, SettingsOf::surface_id),
            key: key.unwrap_or_default().to_owned(),
            base_version: base.map_or_else(String::new, |base| base.as_str().to_owned()),
            started_from: from.started_from,
            renames: from.renames,
            ..Default::default()
        };
        // A `ClientError` holds no detail, so the call reads the detail of the error first.
        let mut conflict = None;
        let call = async {
            let answer = self.services.layout.save_layout(request).await;
            conflict = answer.as_ref().err().and_then(SaveError::conflict);
            answer
        };
        match self
            .call(proto::LAYOUT_SERVICE_SAVE_LAYOUT_SPEC, world_of(key), call)
            .await
        {
            Ok(reply) => LayoutVersion::named(reply.into_owned().version).ok_or_else(|| {
                SaveError::Call(ClientError::Failed {
                    code: Code::Internal,
                    message: "the server gave no version, so it can have the change or not"
                        .to_owned(),
                })
            }),
            Err(error) => Err(conflict.unwrap_or(SaveError::Call(error))),
        }
    }

    /// Sets the layout in the settings `of` to `name`. With `key`, a world name or the name of a
    /// game, it sets that entry, and an empty `name` removes the entry. It gives the names of the
    /// surfaces of the device that keep their own choice.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn use_layout(
        &self,
        name: &str,
        key: Option<&str>,
        of: SettingsOf,
    ) -> Result<Vec<String>, ClientError> {
        let request = proto::UseLayoutRequest {
            name: name.to_owned(),
            key: key.unwrap_or_default().to_owned(),
            surface_id: of.surface_id(),
            ..Default::default()
        };
        let answer = self
            .call(
                proto::LAYOUT_SERVICE_USE_LAYOUT_SPEC,
                world_of(key),
                self.services.layout.use_layout(request),
            )
            .await?;
        Ok(answer.into_owned().kept_by)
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
        let world = request.world.clone();
        let world = (!world.is_empty()).then_some(Named::Name(&world));
        Ok(self
            .call(
                proto::LAYOUT_SERVICE_EDIT_LAYOUT_SPEC,
                world,
                self.services.layout.edit_layout(request),
            )
            .await?
            .into_owned())
    }

    /// One watch of the configuration, with no resume: the current store hash, the count of the
    /// changes of the list and the name of the device of this client, then each of them again after
    /// a change of one.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn watch_config(&self) -> Result<HashStream, ClientError> {
        let request = proto::WatchConfigRequest::default();
        let open = self.services.view.watch_config(request);
        Ok(HashStream(
            opened(proto::VIEW_SERVICE_WATCH_CONFIG_SPEC, open).await?,
        ))
    }

    /// The stream of a backup of the journal file: the header, then the stored events. A refusal
    /// of the server, for example `failed_precondition` for a journal in memory, is the first
    /// item of the stream.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream does not open.
    pub async fn backup_journal(&self) -> Result<BackupStream, ClientError> {
        let request = proto::BackupJournalRequest::default();
        let open = self.services.server.backup_journal(request);
        Ok(BackupStream(
            opened(proto::SERVER_SERVICE_BACKUP_JOURNAL_SPEC, open).await?,
        ))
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
        Ok(self
            .call(
                proto::SERVER_SERVICE_RESTORE_JOURNAL_SPEC,
                None,
                self.services.server.restore_journal(requests),
            )
            .await?
            .into_owned())
    }

    /// Opens a pairing, and gives its link and the stream of its messages. A drop of the stream
    /// ends the pairing. The server can wait for a relay before it gives the link.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the server opens no pairing or the call fails.
    pub async fn open_pairing(
        &self,
        request: proto::OpenPairingRequest,
    ) -> Result<(proto::PairingLink, PairingStream), ClientError> {
        let open = self.services.pairing.open_pairing(request);
        let mut stream =
            PairingStream(opened(proto::PAIRING_SERVICE_OPEN_PAIRING_SPEC, open).await?);
        match stream.next().await? {
            Some(PairingMessage::Link(link)) => Ok((*link, stream)),
            _ => Err(ClientError::Failed {
                code: Code::Internal,
                message: "the server gave no link".to_owned(),
            }),
        }
    }

    /// Answers the question `id` of an open pairing.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn answer_pairing(&self, id: &str, accept: bool) -> Result<(), ClientError> {
        let request = proto::AnswerPairingRequest {
            id: id.to_owned(),
            accept,
            ..Default::default()
        };
        self.call(
            proto::PAIRING_SERVICE_ANSWER_PAIRING_SPEC,
            None,
            self.services.pairing.answer_pairing(request),
        )
        .await?;
        Ok(())
    }

    /// The host, if it is a device, and the paired devices, in the order of their names.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn list_devices(&self) -> Result<Vec<proto::Device>, ClientError> {
        let request = proto::ListDevicesRequest::default();
        Ok(self
            .call(
                proto::DEVICE_SERVICE_LIST_DEVICES_SPEC,
                None,
                self.services.device.list_devices(request),
            )
            .await?
            .into_owned()
            .devices)
    }

    /// Gives the device `id` the name `new_name`. Its connections stay.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no device has the id, if the server refuses the new name, or if the
    /// call fails.
    pub async fn rename_device(&self, id: DeviceId, new_name: &str) -> Result<(), ClientError> {
        let request = proto::RenameDeviceRequest {
            id: id.to_string(),
            new_name: new_name.to_owned(),
            ..Default::default()
        };
        self.call(
            proto::DEVICE_SERVICE_RENAME_DEVICE_SPEC,
            None,
            self.services.device.rename_device(request),
        )
        .await?;
        Ok(())
    }

    /// The text of the settings of the device `id`, or none, and its version for
    /// [`Self::save_device_settings`].
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no device has the id, if the server cannot read the settings, or if
    /// the call fails.
    pub async fn device_settings(
        &self,
        id: DeviceId,
    ) -> Result<proto::GetDeviceSettingsResponse, ClientError> {
        let request = proto::GetDeviceSettingsRequest {
            id: id.to_string(),
            ..Default::default()
        };
        Ok(self
            .call(
                proto::DEVICE_SERVICE_GET_DEVICE_SETTINGS_SPEC,
                None,
                self.services.device.get_device_settings(request),
            )
            .await?
            .into_owned())
    }

    /// Writes `text` as the settings of the device `id`, which had the version `base_version`.
    /// The version is empty for a device with no settings.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no device has the id, if the server refuses the text, if the settings
    /// changed since that version, or if the call fails.
    pub async fn save_device_settings(
        &self,
        id: DeviceId,
        text: &str,
        base_version: &str,
    ) -> Result<(), ClientError> {
        let request = proto::SaveDeviceSettingsRequest {
            id: id.to_string(),
            text: text.to_owned(),
            base_version: base_version.to_owned(),
            ..Default::default()
        };
        self.call(
            proto::DEVICE_SERVICE_SAVE_DEVICE_SETTINGS_SPEC,
            None,
            self.services.device.save_device_settings(request),
        )
        .await?;
        Ok(())
    }

    /// Sets the field `path` in the settings of the device `id` to `value`, or removes it for no
    /// value. Each other field and each comment stays.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no device has the id, if the server refuses the path, the value or the
    /// settings, or if the call fails.
    pub async fn set_device_field(
        &self,
        id: DeviceId,
        path: &str,
        value: Option<&str>,
    ) -> Result<proto::SetDeviceFieldResponse, ClientError> {
        let request = proto::SetDeviceFieldRequest {
            id: id.to_string(),
            path: path.to_owned(),
            value: value.map(ToOwned::to_owned),
            ..Default::default()
        };
        Ok(self
            .call(
                proto::DEVICE_SERVICE_SET_DEVICE_FIELD_SPEC,
                None,
                self.services.device.set_device_field(request),
            )
            .await?
            .into_owned())
    }

    /// Removes the paired device `id` with its surfaces and the settings of each, and ends its
    /// connections.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if no device has the id, if the device is the host or the device of this
    /// client, or if the call fails. If a copy of the device file or the settings stay on the
    /// server, the device is revoked, and the error says so and names the file.
    pub async fn revoke_device(&self, id: DeviceId) -> Result<(), ClientError> {
        let request = proto::RevokeDeviceRequest {
            id: id.to_string(),
            ..Default::default()
        };
        self.call(
            proto::DEVICE_SERVICE_REVOKE_DEVICE_SPEC,
            None,
            self.services.device.revoke_device(request),
        )
        .await?;
        Ok(())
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
        let open = self.services.view.subscribe(request);
        Ok(EventStream(
            opened(proto::VIEW_SERVICE_SUBSCRIBE_SPEC, open).await?,
        ))
    }
}

/// One stream of [`PortalClient::subscribe`].
pub struct EventStream(Opened<Events>);

impl EventStream {
    /// The next message. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<proto::SubscribeResponse>, ClientError> {
        let message = self.0.stream.message().await;
        Ok(self
            .0
            .read(message)?
            .map(|message| message.to_owned_message()))
    }
}

/// One stream of [`PortalClient::backup_journal`].
pub struct BackupStream(Opened<Backups>);

impl BackupStream {
    /// The next message. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<proto::BackupJournalResponse>, ClientError> {
        let message = self.0.stream.message().await;
        Ok(self
            .0
            .read(message)?
            .map(|message| message.to_owned_message()))
    }
}

/// The messages of one pairing after its link.
pub struct PairingStream(Opened<Pairings>);

impl PairingStream {
    /// The next message. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<PairingMessage>, ClientError> {
        let message = self.0.stream.message().await;
        Ok(self
            .0
            .read(message)?
            .and_then(|message| message.to_owned_message().message))
    }
}

/// One stream of [`PortalClient::watch_config`].
pub struct HashStream(Opened<Hashes>);

impl HashStream {
    /// The next message: the store hash and the count of the changes of the list of the
    /// worlds. None means a clean end.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the stream ends with an error.
    pub async fn next(&mut self) -> Result<Option<proto::WatchConfigResponse>, ClientError> {
        let message = self.0.stream.message().await;
        Ok(self
            .0
            .read(message)?
            .map(|message| message.to_owned_message()))
    }

    /// The messages as a stream that ends after a clean end or an error.
    pub(crate) fn into_stream(self) -> Items<proto::WatchConfigResponse> {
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

/// The world that the key of a layout entry names: a key with a `/` is a world name, and another
/// key is the name of a game.
fn world_of(key: Option<&str>) -> Option<Named<'_>> {
    key.filter(|key| key.contains('/')).map(Named::Name)
}

/// The world of `worlds` with exactly the name `name`, or none. An entry whose id is no
/// [`WorldId`] gives none.
fn named_in(worlds: Vec<proto::World>, name: &str) -> Option<NamedWorld> {
    let world = worlds.into_iter().find(|world| world.name == name)?;
    Some(NamedWorld::new(WorldId::parse(&world.id)?, world.name))
}

/// The connector that `connectrpc` calls for each new connection: one open of the transport.
#[derive(Clone)]
struct Connector {
    transport: Arc<dyn ApiTransport>,
    /// The refusal of the server. After it, the connector opens nothing more.
    refused: Arc<OnceLock<NotAccepted>>,
}

impl tower_service::Service<http::Uri> for Connector {
    type Response = TokioIo<Box<dyn ApiStream>>;
    type Error = ConnectError;
    type Future = BoxFuture<'static, Result<Self::Response, ConnectError>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), ConnectError>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: http::Uri) -> Self::Future {
        if let Some(refused) = self.refused.get() {
            return Box::pin(std::future::ready(Err(not_accepted(refused.clone()))));
        }
        let refused = Arc::clone(&self.refused);
        let span = open_span(self.transport.name());
        let open = self.transport.open().instrument(span.clone());
        Box::pin(async move {
            let error = match open.await {
                Ok(stream) => return Ok(TokioIo::new(stream)),
                Err(error) => error,
            };
            span.record("otel.status_code", "ERROR");
            Err(match error {
                OpenError::Failed { context, source } => {
                    ConnectError::unavailable_from_transport(context, source)
                }
                OpenError::NotAccepted(error) => {
                    not_accepted(refused.get_or_init(|| error).clone())
                }
            })
        })
    }
}

/// The error of the connector for `refused`. [`ClientError`] reads it from the source.
fn not_accepted(refused: NotAccepted) -> ConnectError {
    ConnectError::unauthenticated(refused.to_string()).with_source(refused)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use futures::StreamExt as _;

    use super::*;

    /// A transport of a server that does not accept the client. It counts its opens.
    struct Refusing(Arc<AtomicUsize>);

    impl ApiTransport for Refusing {
        fn name(&self) -> &'static str {
            "refusing"
        }

        fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
            self.0.fetch_add(1, Ordering::SeqCst);
            let refused = NotAccepted("run mu pair".to_owned());
            Box::pin(std::future::ready(Err(refused.into())))
        }
    }

    #[tokio::test]
    async fn a_refused_open_is_the_last_one() {
        let opens = Arc::new(AtomicUsize::new(0));
        let client = PortalClient::over(Refusing(Arc::clone(&opens)));
        let refused = NotAccepted("run mu pair".to_owned());
        for _ in 0..2 {
            let error = client.list_worlds().await.unwrap_err();
            assert_eq!(error, ClientError::NotAccepted(refused.clone()));
        }
        let events: Vec<_> = client.events(None).collect().await;
        assert_eq!(events, [crate::ClientEvent::NotAccepted(refused)]);
        assert_eq!(client.config_hashes().count().await, 0);
        assert_eq!(opens.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_client_that_is_not_accepted_is_a_kind() {
        let client = PortalClient::over(Refusing(Arc::default()));
        let error = client.list_worlds().await.unwrap_err();
        assert!(matches!(error, ClientError::NotAccepted(_)), "{error:?}");
        assert_eq!(error.to_string(), "run mu pair");
        assert_eq!(error.reason(), "run mu pair");
    }

    #[test]
    fn a_world_by_its_exact_name() {
        let id = "01JG3ZK0A1B2C3D4E5F6G7H8J9";
        let listed = |name: &str, id: &str| proto::World {
            name: name.to_owned(),
            id: id.to_owned(),
            ..Default::default()
        };
        // An older server gives no id for `beta/bryn`.
        let worlds = || vec![listed("alpha/aria", id), listed("beta/bryn", "")];
        let names = ["alpha/aria", "alpha/Aria", "beta/bryn", "gamma/gil"];
        let aria = NamedWorld::new(WorldId::parse(id).expect("an id"), "alpha/aria");
        assert_eq!(
            names.map(|name| named_in(worlds(), name)),
            [Some(aria), None, None, None]
        );
    }

    #[tokio::test]
    async fn a_failed_connect_names_the_socket_path() {
        let dir = std::env::temp_dir().join("mu-client-no-socket");
        let path = dir.join("missing.sock");
        let error = PortalClient::unix(&path).list_worlds().await.unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "unavailable: unix socket connect to {} failed: No such file or directory (os error 2)",
                path.display()
            )
        );
    }
}
