//! The tests of the check of the scope.

use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderMap;
use cedar_policy::{Effect, Schema, ValidationMode, Validator};
use connectrpc::client::CallOptions;
use connectrpc::{ErrorCode, StreamType};
use futures::FutureExt as _;
use mu_core::ImagesMode;
use mu_proto as proto;
use proto::__buffa::oneof::subscribe_response::Message;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use super::*;
use crate::images::Images;
use crate::test_api::{Logs, Parts, TestApi, line};

/// How long a test waits for an answer of the API.
const BOUND: Duration = Duration::from_secs(15);

/// Each call of the API with the scope that it needs, by the tables of the spec `api-access`.
const CALLS: [(&str, Scope); 49] = [
    ("/mu.v1.ViewService/GetServerStatus", Scope::Read),
    ("/mu.v1.ViewService/Subscribe", Scope::Read),
    ("/mu.v1.ViewService/ListWorlds", Scope::Read),
    ("/mu.v1.ViewService/GetImage", Scope::Read),
    ("/mu.v1.ViewService/SearchLines", Scope::Read),
    ("/mu.v1.ViewService/GetClientConfig", Scope::Read),
    ("/mu.v1.ViewService/WatchConfig", Scope::Read),
    ("/mu.v1.ViewService/ListLayouts", Scope::Read),
    ("/mu.v1.ViewService/DescribeLayout", Scope::Read),
    ("/mu.v1.ViewService/WatchPresence", Scope::Read),
    ("/mu.v1.PlayService/Send", Scope::Play),
    ("/mu.v1.PlayService/RecordTyped", Scope::Play),
    ("/mu.v1.PlayService/Connect", Scope::Play),
    ("/mu.v1.PlayService/Disconnect", Scope::Play),
    ("/mu.v1.PlayService/RefreshPlayerNames", Scope::Play),
    ("/mu.v1.PlayService/ReloadConfig", Scope::Play),
    ("/mu.v1.PlayService/ReportPresence", Scope::Play),
    ("/mu.v1.LayoutService/SaveLayout", Scope::Play),
    ("/mu.v1.LayoutService/EditLayout", Scope::Play),
    ("/mu.v1.LayoutService/UseLayout", Scope::Play),
    ("/mu.v1.SurfaceService/OpenSurface", Scope::Play),
    ("/mu.v1.WorldService/AddWorld", Scope::Owner),
    ("/mu.v1.WorldService/RemoveWorld", Scope::Owner),
    ("/mu.v1.WorldService/RenameWorld", Scope::Owner),
    ("/mu.v1.SecretService/GetSecretStore", Scope::Owner),
    ("/mu.v1.SecretService/SetWorldPassword", Scope::Owner),
    ("/mu.v1.SecretService/SetServerSecret", Scope::Owner),
    ("/mu.v1.SecretService/ListServerSecrets", Scope::Owner),
    ("/mu.v1.SecretService/RemoveServerSecret", Scope::Owner),
    ("/mu.v1.SecretService/CheckSecret", Scope::Owner),
    ("/mu.v1.ServerService/StopServer", Scope::Owner),
    ("/mu.v1.ServerService/RestartServer", Scope::Owner),
    ("/mu.v1.ServerService/MigrateConfig", Scope::Owner),
    ("/mu.v1.ServerService/BackupJournal", Scope::Owner),
    ("/mu.v1.ServerService/RestoreJournal", Scope::Owner),
    ("/mu.v1.PairingService/OpenPairing", Scope::Owner),
    ("/mu.v1.PairingService/AnswerPairing", Scope::Owner),
    ("/mu.v1.DeviceService/ListDevices", Scope::Owner),
    ("/mu.v1.DeviceService/RevokeDevice", Scope::Owner),
    ("/mu.v1.DeviceService/RenameDevice", Scope::Owner),
    ("/mu.v1.DeviceService/GetDeviceSettings", Scope::Owner),
    ("/mu.v1.DeviceService/SaveDeviceSettings", Scope::Owner),
    ("/mu.v1.DeviceService/SetDeviceField", Scope::Owner),
    ("/mu.v1.SurfaceService/ListSurfaces", Scope::Owner),
    ("/mu.v1.SurfaceService/RenameSurface", Scope::Owner),
    ("/mu.v1.SurfaceService/GetSurfaceSettings", Scope::Owner),
    ("/mu.v1.SurfaceService/SaveSurfaceSettings", Scope::Owner),
    ("/mu.v1.SurfaceService/SetSurfaceField", Scope::Owner),
    ("/mu.v1.SurfaceService/RemoveSurface", Scope::Owner),
];

/// The path of each call of `service`.
fn calls_of(service: &str) -> Vec<&'static str> {
    let paths = CALLS.iter().map(|(path, _)| *path);
    paths.filter(|path| path.contains(service)).collect()
}

/// The place of `scope` in the order of the scopes.
fn rank(scope: Scope) -> usize {
    match scope {
        Scope::Read => 0,
        Scope::Play => 1,
        Scope::Owner => 2,
    }
}

/// The answer of the check to the head of a call of `path` by a caller with `scope`.
async fn checked(path: &'static str, scope: Scope) -> Result<(), ConnectError> {
    checked_by(&Access::new(), path, Caller::with_scope(scope)).await
}

/// The answer of `access` to the head of a call of `path` by `caller`.
async fn checked_by(
    access: &Access,
    path: &'static str,
    caller: Caller,
) -> Result<(), ConnectError> {
    let headers = HeaderMap::new();
    let mut extensions = Extensions::new();
    extensions.insert(ConnectInfo(caller));
    let spec = Spec::server(path, StreamType::Unary);
    let mut head = RequestHead::new(path, &headers, &mut extensions).with_spec(Some(spec));
    access.intercept_head(&mut head).await
}

/// The paired device `laptop` with `scope`.
fn laptop(scope: Scope) -> Caller {
    let name = watch::Sender::new(DeviceName::new("laptop").unwrap());
    Caller::device_over_iroh(DeviceId::generate(), name.subscribe(), scope)
}

/// A served API whose callers have `scope`, or whose listener gives no caller.
async fn served(scope: Option<Scope>) -> TestApi {
    TestApi::serve(
        Parts::new(ImagesMode::Off, 16).await,
        Images::new(None),
        scope,
    )
}

/// The code and the message of a refusal.
fn text(error: &ConnectError) -> (ErrorCode, Option<&str>) {
    (error.code, error.message.as_deref())
}

/// A send of `text`. Each test refuses it for its scope, so the server never reads its world.
fn a_send(text: &str) -> proto::SendRequest {
    proto::SendRequest {
        world_id: "01JG3ZK0A1B2C3D4E5F6G7H8J9".to_owned(),
        text: text.to_owned(),
        ..Default::default()
    }
}

#[test]
fn the_policy_fits_the_schema() {
    let (schema, warnings) =
        Schema::from_cedarschema_str(include_str!("schema.cedarschema")).unwrap();
    assert_eq!(warnings.count(), 0);
    let result = Validator::new(schema).validate(&Access::new().policies, ValidationMode::Strict);
    assert!(result.validation_passed_without_warnings(), "{result}");
}

#[test]
fn the_policy_only_permits() {
    let access = Access::new();
    let mut effects = access.policies.policies().map(cedar_policy::Policy::effect);
    assert!(effects.all(|effect| effect == Effect::Permit));
}

#[tokio::test]
async fn each_call_is_in_one_table() {
    let router = Arc::new(Parts::new(ImagesMode::Off, 16).await.api).calls();
    let mut served: Vec<String> = router.methods().map(|path| format!("/{path}")).collect();
    served.sort_unstable();
    let mut named = CALLS.map(|(path, _)| path);
    named.sort_unstable();
    assert_eq!(served, named);

    for (path, needed) in CALLS {
        for scope in Scope::ALL {
            let code = checked(path, scope).await.map_err(|error| error.code);
            let expected = if rank(scope) >= rank(needed) {
                Ok(())
            } else {
                Err(ErrorCode::PermissionDenied)
            };
            assert_eq!(code, expected, "{path} at {scope:?}");
        }
    }
}

#[tokio::test]
async fn a_service_with_no_rule_is_refused() {
    for scope in Scope::ALL {
        let error = checked("/mu.v1.NewService/Call", scope).await.unwrap_err();
        assert_eq!(
            text(&error),
            (
                ErrorCode::PermissionDenied,
                Some("no scope allows this call")
            )
        );
    }
}

/// Each call about the devices and the surfaces that needs the scope `owner`.
fn owner_calls() -> Vec<&'static str> {
    let of_surfaces = calls_of("SurfaceService").into_iter();
    let of_surfaces = of_surfaces.filter(|path| !path.ends_with("/OpenSurface"));
    calls_of("DeviceService")
        .into_iter()
        .chain(of_surfaces)
        .collect()
}

#[tokio::test]
async fn an_owner_device_makes_each_call_about_the_devices() {
    for path in owner_calls() {
        let answer = checked_by(&Access::new(), path, laptop(Scope::Owner)).await;
        assert!(answer.is_ok(), "{path}");
    }
}

#[tokio::test]
async fn a_lower_scope_makes_no_call_about_the_devices() {
    let access = Access::new();
    let calls = owner_calls().into_iter();
    for (path, scope) in calls.flat_map(|path| [(path, Scope::Read), (path, Scope::Play)]) {
        let error = checked_by(&access, path, laptop(scope)).await.unwrap_err();
        let scope = scope.as_str();
        let expected = format!("this needs the scope owner, and this client has the scope {scope}");
        assert_eq!(
            text(&error),
            (ErrorCode::PermissionDenied, Some(expected.as_str())),
            "{path}"
        );
    }
}

#[tokio::test]
async fn an_owner_device_opens_no_pairing() {
    let access = Access::new();
    let calls = calls_of("PairingService").into_iter();
    for (path, scope) in calls.flat_map(|path| Scope::ALL.map(|scope| (path, scope))) {
        let error = checked_by(&access, path, laptop(scope)).await.unwrap_err();
        assert_eq!(
            text(&error),
            (
                ErrorCode::PermissionDenied,
                Some("this works only on the host of the server")
            ),
            "{path} at {scope:?}"
        );
    }
}

#[tokio::test]
async fn the_unix_socket_can_list_devices() {
    let answer = served(Some(Scope::Owner))
        .await
        .client(proto::DeviceServiceClient::new)
        .list_devices(proto::ListDevicesRequest::default())
        .await
        .unwrap();
    assert_eq!(answer.into_owned().devices, []);
}

#[tokio::test]
async fn a_refused_device_gets_both_scopes() {
    let stop = "/mu.v1.ServerService/StopServer";
    let error = checked_by(&Access::new(), stop, laptop(Scope::Play)).await;
    assert_eq!(
        text(&error.unwrap_err()),
        (
            ErrorCode::PermissionDenied,
            Some("this needs the scope owner, and this client has the scope play")
        )
    );
}

#[tokio::test]
async fn a_rule_that_fails_is_an_error() {
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let access = Access {
        authorizer: Authorizer::new(),
        policies: "permit (principal, action, resource) when { principal.missing };"
            .parse()
            .unwrap(),
        warnings: Warnings::default(),
    };
    let caller = Caller::with_scope(Scope::Owner);
    let error = checked_by(&access, "/mu.v1.ViewService/ListWorlds", caller)
        .await
        .unwrap_err();
    assert_eq!(
        text(&error),
        (
            ErrorCode::Internal,
            Some("the server could not check this call")
        )
    );
    let errors = logs.with("ERROR rpc");
    assert_eq!(errors.len(), 1, "{}", logs.text());
    assert!(errors[0].contains("`missing`"), "{errors:?}");
    assert_eq!(logs.with("WARN"), Vec::<String>::new());
}

#[tokio::test]
async fn a_request_with_no_caller_is_refused() {
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let api = served(None).await;
    let error = api
        .client(proto::ViewServiceClient::new)
        .list_worlds(proto::ListWorldsRequest::default())
        .await
        .unwrap_err();
    assert_eq!(
        text(&error),
        (
            ErrorCode::Unauthenticated,
            Some("the server does not know the caller of this call")
        )
    );
    let spans = logs.with("close");
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert!(
        spans[0].contains(r#"rpc.connect_rpc.error_code="unauthenticated""#),
        "{}",
        spans[0]
    );
    assert!(!spans[0].contains("mu.scope"), "{}", spans[0]);
    assert_eq!(logs.with("WARN"), Vec::<String>::new());
}

#[tokio::test]
async fn a_refusal_names_both_scopes() {
    let send = served(Some(Scope::Read))
        .await
        .client(proto::PlayServiceClient::new)
        .send(a_send("hello"))
        .await
        .unwrap_err();
    assert_eq!(
        text(&send),
        (
            ErrorCode::PermissionDenied,
            Some("this needs the scope play, and this client has the scope read")
        )
    );
    let stop = served(Some(Scope::Play))
        .await
        .client(proto::ServerServiceClient::new)
        .stop_server(proto::StopServerRequest::default())
        .await
        .unwrap_err();
    assert_eq!(
        text(&stop),
        (
            ErrorCode::PermissionDenied,
            Some("this needs the scope owner, and this client has the scope play")
        )
    );
}

#[tokio::test]
async fn a_header_does_not_raise_the_scope() {
    let api = served(Some(Scope::Read)).await;
    let options = CallOptions::default()
        .with_header("authorization", "owner")
        .with_header("mu-scope", "owner");
    let error = api
        .client(proto::PlayServiceClient::new)
        .send_with_options(a_send("hello"), options)
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::PermissionDenied);
}

#[tokio::test]
async fn a_refused_stop_changes_nothing() {
    let api = served(Some(Scope::Play)).await;
    let error = api
        .client(proto::ServerServiceClient::new)
        .stop_server(proto::StopServerRequest::default())
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::PermissionDenied);
    assert!(api.control.accepted().now_or_never().is_none());
    api.client(proto::ViewServiceClient::new)
        .list_worlds(proto::ListWorldsRequest::default())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_refusal_does_not_wait_for_the_body() {
    let api = served(Some(Scope::Play)).await;
    let mut stream = UnixStream::connect(&api.socket).await.unwrap();
    stream
        .write_all(
            b"POST /mu.v1.ServerService/RestoreJournal HTTP/1.1\r\n\
              host: localhost\r\n\
              content-type: application/connect+proto\r\n\
              content-length: 100\r\n\r\n",
        )
        .await
        .unwrap();
    let mut answer = String::new();
    tokio::time::timeout(BOUND, async {
        while !answer.contains("permission_denied") {
            let mut bytes = [0; 1024];
            let count = stream.read(&mut bytes).await.unwrap();
            assert_ne!(count, 0, "the connection closed: {answer}");
            answer.push_str(&String::from_utf8_lossy(&bytes[..count]));
        }
    })
    .await
    .expect("the refusal comes with no body");
}

#[tokio::test]
async fn a_stream_keeps_its_scope() {
    let api = served(Some(Scope::Read)).await;
    let mut stream = api
        .client(proto::ViewServiceClient::new)
        .subscribe(proto::SubscribeRequest::default())
        .await
        .unwrap();
    let hello = stream.message().await.unwrap().unwrap().to_owned_message();
    assert!(matches!(hello.message, Some(Message::Hello(_))));
    let seq = api.record(&line("The rain stops."));
    tokio::time::timeout(BOUND, async {
        loop {
            let message = stream.message().await.unwrap().unwrap().to_owned_message();
            if let Some(Message::Event(event)) = message.message
                && event.seq == seq
            {
                break;
            }
        }
    })
    .await
    .expect("the stream gives the new event");
}

#[tokio::test]
async fn an_unknown_path_is_unimplemented() {
    let api = served(Some(Scope::Owner)).await;
    let mut stream = UnixStream::connect(&api.socket).await.unwrap();
    stream
        .write_all(
            b"POST /mu.v1.PortalService/Send HTTP/1.1\r\n\
              host: localhost\r\n\
              content-type: application/proto\r\n\
              content-length: 0\r\n\
              connection: close\r\n\r\n",
        )
        .await
        .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    assert!(answer.contains(r#""code":"unimplemented""#), "{answer}");
    assert!(
        answer.contains("method not found: mu.v1.PortalService/Send"),
        "{answer}"
    );
}

#[tokio::test]
async fn a_refused_call_leaves_a_span() {
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    served(Some(Scope::Play))
        .await
        .client(proto::ServerServiceClient::new)
        .stop_server(proto::StopServerRequest::default())
        .await
        .unwrap_err();
    let spans = logs.with("close");
    assert_eq!(spans.len(), 1, "{spans:?}");
    for field in [
        r#"otel.name="mu.v1.ServerService/StopServer""#,
        r#"mu.listener="unix""#,
        r#"mu.scope="play""#,
        r#"otel.status_code="ERROR""#,
        r#"rpc.connect_rpc.error_code="permission_denied""#,
    ] {
        assert!(spans[0].contains(field), "{field} is not in {}", spans[0]);
    }
}

#[tokio::test]
async fn the_warning_of_a_refusal_holds_no_text() {
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    served(Some(Scope::Read))
        .await
        .client(proto::PlayServiceClient::new)
        .send(a_send("marker-4b7d"))
        .await
        .unwrap_err();
    let warnings = logs.with("WARN");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains(
            "the server refused a call for its scope: \
             service mu.v1.PlayService, method Send, listener unix, scope read"
        ),
        "{}",
        warnings[0]
    );
    let log = logs.text();
    assert!(!log.contains("marker-4b7d"), "{log}");
    let spans = logs.with("close");
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert!(!spans[0].contains("mu.world"), "{}", spans[0]);
}

#[tokio::test]
async fn an_allowed_call_writes_no_warning() {
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    served(Some(Scope::Read))
        .await
        .client(proto::ViewServiceClient::new)
        .list_worlds(proto::ListWorldsRequest::default())
        .await
        .unwrap();
    // The span of the call shows that the log works.
    assert_eq!(logs.with("mu.v1.ViewService/ListWorlds").len(), 1);
    assert_eq!(logs.with("WARN"), Vec::<String>::new());
}

#[tokio::test(start_paused = true)]
async fn many_refused_calls_write_eleven_warnings() {
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let access = Access::new();
    for (wait, calls, lines) in [(0, 15, 10), (6, 5, 10), (53, 5, 10), (2, 1, 11)] {
        tokio::time::advance(Duration::from_secs(wait)).await;
        for _ in 0..calls {
            let send = "/mu.v1.PlayService/Send";
            let answer = checked_by(&access, send, laptop(Scope::Read)).await;
            answer.unwrap_err();
        }
        assert_eq!(logs.with("WARN").len(), lines, "{}", logs.text());
    }
    let last = logs.with("WARN").pop().unwrap();
    assert!(last.contains("scope read, device laptop"), "{last}");
    assert!(last.ends_with("no line: 15"), "{last}");
    assert_eq!(logs.with("close").len(), 26, "{}", logs.text());
}
