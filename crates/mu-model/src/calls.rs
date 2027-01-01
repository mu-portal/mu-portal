//! The calls of the client to the server: the task of each one, its answer, and its panic.

use std::fmt;
use std::io;

use mu_client::{
    ClientError, ConfigScope, LayoutVersion, NamedWorld, PortalClient, SaveError, SaveFrom,
    SettingsOf, SurfaceId,
};
use mu_config::layout::BlockName;
use mu_config::{Choice, Kind, Os};
use mu_convert::plan_message;
use mu_proto::__buffa::oneof::search_lines_request::Start;
use mu_proto::{LineKind, SearchLinesRequest};
use tokio::sync::mpsc;

use crate::drafts::DraftFile;
use crate::edge::{Picture, PictureAnswer, PictureFailure, PictureResult, SearchKinds};
use crate::input::{
    CallError, ControlError, DraftStep, Effect, FillKind, Input, LayoutError, SearchFrom,
    SurfaceChoice,
};

/// The kind of a task of the client: a call to the server, or a timer of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// A send of a line to a world.
    Send,
    /// A list of the worlds.
    List,
    /// A connect of a world.
    Connect,
    /// A disconnect of a world.
    Disconnect,
    /// A request for the list of the players of a world.
    RefreshPlayerNames,
    /// A fetch of the client configuration.
    Config,
    /// A save, a choice or a list of the layouts.
    Layout,
    /// A request for a picture.
    Picture,
    /// A read of lines of the journal.
    Search,
    /// A record of a typed text.
    Typed,
    /// A wait of the client: before the next fetch of its configuration, or before the next text
    /// of a paced send.
    Timer,
}

impl fmt::Display for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Send => "send",
            Self::List => "list",
            Self::Connect => "connect",
            Self::Disconnect => "disconnect",
            Self::RefreshPlayerNames => "refresh-player-names",
            Self::Config => "config",
            Self::Layout => "layout",
            Self::Picture => "picture",
            Self::Search => "search",
            Self::Typed => "typed",
            Self::Timer => "timer",
        })
    }
}

tokio::task_local! {
    static CALL: Call;
}

impl Call {
    /// Runs `future` as a task of this kind, so that [`Call::current`] gives the kind inside it.
    pub async fn scope<F: Future>(self, future: F) -> F::Output {
        CALL.scope(self, future).await
    }

    /// The kind of the call that runs now, or none outside a call. The panic hook
    /// reads it: a hook runs on the thread of the panic, inside the poll of the task.
    #[must_use]
    pub fn current() -> Option<Self> {
        CALL.try_get().ok()
    }
}

/// The task of the client whose panic ends the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panic {
    /// The task of a call.
    Call(Call),
    /// A task that is no call of the client.
    Task,
}

impl fmt::Display for Panic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Call(call) => write!(f, "the {call} call panicked"),
            Self::Task => f.write_str("a task of the client panicked"),
        }
    }
}

impl From<Panic> for io::Error {
    fn from(panic: Panic) -> Self {
        Self::other(panic.to_string())
    }
}

/// The sending ends of the replies of the tasks of the client.
#[derive(Clone, Debug)]
pub(crate) struct Replies {
    pub(crate) inputs: mpsc::UnboundedSender<Input>,
    panics: mpsc::UnboundedSender<Call>,
}

/// The receiving ends of the replies of the tasks of the client, which the driver reads.
#[derive(Debug)]
pub(crate) struct Answers {
    inputs: mpsc::UnboundedReceiver<Input>,
    panics: mpsc::UnboundedReceiver<Call>,
}

/// A new channel of the replies of the tasks of the client.
pub(crate) fn reply_channel() -> (Replies, Answers) {
    let (inputs, inputs_out) = mpsc::unbounded_channel();
    let (panics, panics_out) = mpsc::unbounded_channel();
    (
        Replies { inputs, panics },
        Answers {
            inputs: inputs_out,
            panics: panics_out,
        },
    )
}

/// Runs `call` on a task of the kind `kind`, and gives its input to `replies`. If the task
/// panics, a second task gives `kind` to the channel of panics.
pub(crate) fn spawn_reply(
    replies: &Replies,
    kind: Call,
    call: impl Future<Output = Input> + Send + 'static,
) {
    let inputs = replies.inputs.clone();
    let task = tokio::spawn(kind.scope(async move {
        // The driver holds the receiver until it returns.
        let _ = inputs.send(call.await);
    }));
    let panics = replies.panics.clone();
    tokio::spawn(async move {
        if task.await.is_err_and(|error| error.is_panic()) {
            let _ = panics.send(kind);
        }
    });
}

/// The next reply of a task of the client. A panic comes before any reply that waits.
///
/// # Errors
///
/// The [`Panic`] of a call whose task panicked.
pub(crate) async fn next_reply(answers: &mut Answers) -> Result<Input, Panic> {
    tokio::select! {
        biased;
        Some(call) = answers.panics.recv() => Err(Panic::Call(call)),
        Some(msg) = answers.inputs.recv() => Ok(msg),
        // With both channels closed, no reply comes, so the other sources of the driver decide.
        else => std::future::pending().await,
    }
}

/// What makes the calls of one client.
pub(crate) struct Calls {
    pub(crate) client: PortalClient,
    /// The kind of the client, which chooses its configuration.
    pub(crate) kind: Kind,
    /// The file of the drafts, if the program gave a place for it.
    pub(crate) drafts: Option<DraftFile>,
    pub(crate) replies: Replies,
}

impl Calls {
    /// Performs `effect` on a task, and a step of the drafts on the thread of their file. The
    /// answer goes to the replies.
    pub(crate) fn perform(&mut self, effect: Effect) {
        let client = self.client.clone();
        match effect {
            Effect::Send(send) => self.spawn(Call::Send, async move {
                let answer = client.send(&send).await;
                Input::Answer {
                    send: send.id(),
                    answer,
                }
            }),
            Effect::ListWorlds => self.spawn(Call::List, listed_of(client)),
            Effect::Connect { world } => self.spawn(Call::Connect, control(client, world, true)),
            Effect::Disconnect { world } => {
                self.spawn(Call::Disconnect, control(client, world, false));
            }
            Effect::RefreshPlayerNames { world } => {
                self.spawn(
                    Call::RefreshPlayerNames,
                    refresh_player_names(client, world),
                );
            }
            Effect::FetchConfig { surface } => {
                let call = config_of(client, self.kind, surface);
                self.spawn(Call::Config, call);
            }
            Effect::RetryConfig { after } => self.spawn(Call::Timer, async move {
                tokio::time::sleep(after).await;
                Input::RetryConfig
            }),
            Effect::PacedWait { world, run, after } => self.spawn(Call::Timer, async move {
                tokio::time::sleep(after).await;
                Input::PacedWait { world, run }
            }),
            Effect::SaveLayout {
                name,
                plan,
                base,
                then,
                started_from,
                renames,
            } => {
                let from = save_from(started_from, renames);
                let plan = plan_message(plan);
                let call = save_layout(client, name, plan, base, then, from);
                self.spawn(Call::Layout, call);
            }
            Effect::UseLayout { name, choice } => self.spawn(Call::Layout, async move {
                let name = name.as_deref().unwrap_or_default();
                let of = SettingsOf::Surface(choice.surface);
                let used = client.use_layout(name, key_of(&choice.choice), of).await;
                Input::LayoutSaved(used.map(|_| None).map_err(|error| failed(&error)))
            }),
            Effect::ListLayouts { next } => self.spawn(Call::Layout, async move {
                let names = layout_names(client).await;
                Input::Layouts { next, names }
            }),
            Effect::LearnLayouts => self.spawn(Call::Layout, async move {
                Input::LayoutNames(layout_names(client).await)
            }),
            Effect::AskPicture { event, url } => {
                self.spawn(Call::Picture, picture_of(client, event, url));
            }
            Effect::Draft(step) => self.draft(step),
            Effect::SearchLines {
                world,
                query,
                kinds,
                from,
                limit,
            } => self.spawn(Call::Search, async move {
                let request = search_request(query, kinds, from, limit);
                let found = client.search_lines(world.as_ref(), request).await;
                Input::Searched(found.map(Box::new).map_err(|error| CallError::of(&error)))
            }),
            Effect::FillStep {
                world,
                kind,
                before,
                limit,
            } => self.spawn(Call::Search, async move {
                let request = fill_request(kind, before, limit);
                let found = client.search_lines(Some(&world), request).await;
                Input::Searched(found.map(Box::new).map_err(|error| CallError::of(&error)))
            }),
            Effect::RecordTyped {
                call,
                world,
                text,
                to,
            } => self.spawn(Call::Typed, async move {
                let result = client.record_typed(&world, &text, to).await;
                Input::Typed {
                    call,
                    result: result.map_err(|error| CallError::of(&error)),
                }
            }),
        }
    }

    /// Gives `step` to the file of the drafts. The core gives no step without that file.
    fn draft(&mut self, step: DraftStep) {
        if let Some(drafts) = &mut self.drafts {
            drafts.perform(step);
        }
    }

    fn spawn(&self, kind: Call, call: impl Future<Output = Input> + Send + 'static) {
        spawn_reply(&self.replies, kind, call);
    }
}

/// What the server learns about the change of a save.
fn save_from(started_from: String, renames: Vec<(BlockName, BlockName)>) -> SaveFrom {
    let renames = renames.into_iter().map(|(from, to)| mu_proto::Rename {
        from: from.to_string(),
        to: to.to_string(),
        ..Default::default()
    });
    SaveFrom {
        started_from,
        renames: renames.collect(),
    }
}

/// The save of the layout `name` with `plan` over the version `base`. The settings of the
/// surface of `then` then name the layout.
async fn save_layout(
    client: PortalClient,
    name: String,
    plan: mu_proto::Plan,
    base: Option<LayoutVersion>,
    then: Option<SurfaceChoice>,
    from: SaveFrom,
) -> Input {
    // The server writes the layout file and the choice of the surface in one write.
    let of = then.as_ref().map(|then| SettingsOf::Surface(then.surface));
    let key = then.as_ref().and_then(|then| key_of(&then.choice));
    let call = async {
        client
            .save_layout(&name, plan, base.as_ref(), of, key, from)
            .await
            .map(Some)
            .map_err(|error| match error {
                SaveError::Conflict { existing, message } => LayoutError::Conflict {
                    existing,
                    reason: message,
                },
                SaveError::Call(error) => failed(&error),
            })
    };
    Input::LayoutSaved(call.await)
}

/// The end of the text of a save or a choice of a layout that got no answer in time. The
/// server can still do the write.
const UNKNOWN_RESULT: &str = ", so the server can have the change or not";

/// The error of a write of a layout that failed with `error`.
fn failed(error: &ClientError) -> LayoutError {
    LayoutError::Failed(text_of(error, UNKNOWN_RESULT))
}

/// The key of the entry of `choice`, or none for the field `layout`.
fn key_of(choice: &Choice) -> Option<&str> {
    match choice {
        Choice::Entry(key) => Some(key.as_str()),
        Choice::Default => None,
    }
}

/// The text of `error`, by [`ClientError::reason`]. For a call with no answer, `late` ends the
/// text, so it can say what the server can still do.
fn text_of(error: &ClientError, late: &str) -> String {
    match error {
        ClientError::NoAnswer { .. } => format!("{error}{late}"),
        ClientError::Refused { .. } | ClientError::Failed { .. } | ClientError::NotAccepted(_) => {
            error.reason()
        }
    }
}

/// The name of each layout of the server.
async fn layout_names(client: PortalClient) -> Result<Vec<String>, String> {
    let reply = client.list_layouts().await;
    reply
        .map(|reply| reply.layouts.into_iter().map(|each| each.name).collect())
        .map_err(|error| error.to_string())
}

/// The [`Input::Control`] of a connect of `world` if `connect` is true, else of a disconnect.
async fn control(client: PortalClient, world: NamedWorld, connect: bool) -> Input {
    let result = if connect {
        client.connect(&world).await
    } else {
        client.disconnect(&world).await
    };
    let result = result.map_err(|error| control_error(&error));
    Input::Control {
        world: world.id(),
        result,
    }
}

/// The [`Input::Control`] of a request for the list of the players of `world`.
async fn refresh_player_names(client: PortalClient, world: NamedWorld) -> Input {
    let result = client.refresh_player_names(&world).await;
    let result = result.map_err(|error| control_error(&error));
    Input::Control {
        world: world.id(),
        result,
    }
}

/// The list of the worlds of `client`.
async fn listed_of(client: PortalClient) -> Input {
    let call = async {
        client
            .list_worlds()
            .await
            .map_err(|error| error.to_string())
    };
    Input::Listed(call.await)
}

/// The client configuration of `kind` and the OS of the machine for `surface`, or for the device
/// with none.
async fn config_of(client: PortalClient, kind: Kind, surface: Option<SurfaceId>) -> Input {
    let scope = surface.map_or(ConfigScope::Own, ConfigScope::Surface);
    let call = async {
        client
            .client_config(kind.name(), Os::current().name(), scope)
            .await
            .map(Box::new)
    };
    Input::Config(call.await)
}

/// The answer for the picture at `url`, which the event `event` names. After a call that failed, a
/// later one can work.
async fn picture_of(client: PortalClient, event: u64, url: String) -> Input {
    let result = match client.image(event, &url).await {
        Ok(Ok(image)) => PictureResult::Picture(Picture {
            content_id: image.content_id,
            width: image.width,
            height: image.height,
            png: image.png,
        }),
        Ok(Err(failure)) => PictureResult::Failure(PictureFailure {
            reason: failure.reason,
            can_retry: failure.can_retry,
        }),
        Err(error) => PictureResult::Failure(PictureFailure {
            reason: error.reason(),
            can_retry: true,
        }),
    };
    Input::Picture(PictureAnswer { url, result })
}

/// The request of `SearchLines` for the lines that match `query`. The call of the client gives
/// it its scope: one world or each world.
fn search_request(
    query: String,
    kinds: SearchKinds,
    from: SearchFrom,
    limit: u32,
) -> SearchLinesRequest {
    SearchLinesRequest {
        query,
        // No kind means both kinds. A call for the IC lines names no kind.
        kinds: match kinds {
            SearchKinds::All | SearchKinds::Ic => Vec::new(),
            SearchKinds::Game => vec![LineKind::LINE_KIND_GAME.into()],
            SearchKinds::Sent => vec![LineKind::LINE_KIND_SENT.into()],
        },
        ic: kinds == SearchKinds::Ic,
        start: match from {
            SearchFrom::Newest => None,
            SearchFrom::Before(seq) => Some(Start::Before(seq)),
            SearchFrom::After(seq) => Some(Start::After(seq)),
        },
        limit,
        ..Default::default()
    }
}

/// The request of a step of the fill of a history. The call of the client gives it its scope.
fn fill_request(kind: FillKind, before: u64, limit: u32) -> SearchLinesRequest {
    let kind = match kind {
        FillKind::Typed => LineKind::LINE_KIND_TYPED,
        FillKind::Sent => LineKind::LINE_KIND_SENT,
    };
    SearchLinesRequest {
        kinds: vec![kind.into()],
        start: Some(Start::Before(before)),
        limit,
        ..Default::default()
    }
}

/// The [`ControlError`] of a control call, such as a connect, that gave `error`: a refusal of what the
/// user asked, else a failed call. The reason is [`ClientError::reason`].
fn control_error(error: &ClientError) -> ControlError {
    let reason = error.reason();
    match error {
        ClientError::Refused { refusal, .. } => ControlError::Refused {
            refusal: *refusal,
            reason,
        },
        ClientError::Failed { .. } | ClientError::NoAnswer { .. } | ClientError::NotAccepted(_) => {
            ControlError::Failed(reason)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use futures::future::BoxFuture;
    use mu_client::fake::{Asked, FakeServer, Talk};
    use mu_client::{ApiStream, ApiTransport, CALL_LIMIT, Code, OpenError, Refusal, WorldId};
    use mu_config::layout::LayoutFile;
    use mu_proto::__buffa::oneof::search_lines_request::Scope;
    use mu_proto::EachWorld;

    use super::*;
    use crate::core::Core;
    use crate::drive::{Port, Setup, Taken, core};
    use crate::edge::{SendMode, Sent};

    #[test]
    fn the_code_of_a_control_error_names_a_refusal_or_a_failure() {
        for &refusal in Refusal::ALL {
            let error = ClientError::Refused {
                refusal,
                message: "m".to_owned(),
            };
            let reason = "m".to_owned();
            assert_eq!(
                control_error(&error),
                ControlError::Refused { refusal, reason }
            );
        }
        for &code in Code::ALL {
            let error = ClientError::Failed {
                code,
                message: "m".to_owned(),
            };
            assert_eq!(
                control_error(&error),
                ControlError::Failed(format!("{code}: m"))
            );
        }
    }

    #[test]
    fn a_refused_layout_write_shows_the_message_alone() {
        for &refusal in Refusal::ALL {
            let error = ClientError::Refused {
                refusal,
                message: "m".to_owned(),
            };
            assert_eq!(failed(&error), LayoutError::Failed("m".to_owned()));
        }
        let error = ClientError::Failed {
            code: Code::Unavailable,
            message: "m".to_owned(),
        };
        assert_eq!(
            failed(&error),
            LayoutError::Failed("unavailable: m".to_owned())
        );
    }

    #[test]
    fn a_call_for_the_ic_lines_sets_ic_and_names_no_kind() {
        let request = |kinds| {
            let request = search_request(String::new(), kinds, SearchFrom::Newest, 1);
            (request.ic, request.kinds)
        };
        assert_eq!(
            [SearchKinds::Ic, SearchKinds::Game, SearchKinds::All].map(request),
            [
                (true, vec![]),
                (false, vec![LineKind::LINE_KIND_GAME.into()]),
                (false, vec![])
            ]
        );
    }

    #[test]
    fn a_control_error_with_no_answer_is_a_failure() {
        let error = ClientError::NoAnswer {
            limit: Duration::from_secs(30),
        };
        assert_eq!(
            control_error(&error),
            ControlError::Failed("the server gave no answer in 30 s".to_owned())
        );
    }

    #[test]
    fn the_words_of_the_calls() {
        let words = [
            (Call::Send, "send"),
            (Call::List, "list"),
            (Call::Connect, "connect"),
            (Call::Disconnect, "disconnect"),
            (Call::Config, "config"),
            (Call::Layout, "layout"),
            (Call::Picture, "picture"),
            (Call::Search, "search"),
            (Call::Timer, "timer"),
        ];
        for (call, word) in words {
            assert_eq!(call.to_string(), word);
        }
    }

    /// A transport whose opens never end.
    struct Silent;

    impl ApiTransport for Silent {
        fn name(&self) -> &'static str {
            "silent"
        }

        fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
            Box::pin(std::future::pending())
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_paced_wait_gives_its_input_after_its_time() {
        let (replies, mut answers) = reply_channel();
        let mut calls = Calls {
            client: PortalClient::over(Silent),
            kind: Kind::Tui,
            drafts: None,
            replies,
        };
        let start = tokio::time::Instant::now();
        let aria = WorldId::parse("01JG3ZK0A1B2C3D4E5F6G7H8J9").expect("an id");
        calls.perform(Effect::PacedWait {
            world: aria,
            run: 7,
            after: Duration::from_millis(1000),
        });
        let input = next_reply(&mut answers).await.expect("no panic");
        let Input::PacedWait { world, run } = input else {
            panic!("not the end of a paced wait: {input:?}");
        };
        // The paused clock moves only to the next timer, so the wait took its whole time.
        assert_eq!(
            (world, run, start.elapsed()),
            (aria, 7, Duration::from_millis(1000))
        );
    }

    const ARIA: &str = "01JG3ZK0A1B2C3D4E5F6G7H8J9";

    /// A core with the calls of a client, whose server gives each request of `Send`, `Connect`,
    /// `SearchLines` or `SaveLayout` to the test.
    struct Served {
        core: Core,
        port: Port,
        calls: Calls,
        answers: Answers,
        requests: mpsc::UnboundedReceiver<Asked>,
    }

    impl Served {
        /// A core that lists `alpha/aria` with the id [`ARIA`] as the current world. No effect
        /// waits.
        fn new() -> Self {
            let aria = NamedWorld::new(WorldId::parse(ARIA).expect("an id"), "alpha/aria");
            let (core, port) = core(Setup {
                worlds: Some(vec![aria]),
                ..Setup::new(Kind::Tui)
            });
            while port.take() != Taken::default() {}
            // The test makes only calls with one answer, so each stream of the server stays
            // closed.
            let (_, events) = mpsc::unbounded_channel();
            let (_, presence) = mpsc::unbounded_channel();
            let (reports, _) = mpsc::unbounded_channel();
            let (opens, _) = mpsc::unbounded_channel();
            let (asked, requests) = mpsc::unbounded_channel();
            let server = FakeServer::new(Talk {
                events,
                presence,
                report_ends: Vec::new(),
                opens,
                reports,
                asked,
            });
            let (replies, answers) = reply_channel();
            let calls = Calls {
                client: PortalClient::over(server),
                kind: Kind::Tui,
                drafts: None,
                replies,
            };
            Self {
                core,
                port,
                calls,
                answers,
                requests,
            }
        }

        /// Makes each call that the core asks for, and gives the next request that the server
        /// took.
        async fn asked(&mut self) -> Asked {
            for effect in self.port.take().effects {
                self.calls.perform(effect);
            }
            self.requests.recv().await.expect("a request of the core")
        }

        /// Gives the next answer of a call to the core.
        async fn answer(&mut self) {
            let answer = next_reply(&mut self.answers).await.expect("no panic");
            self.port.feed(answer);
        }
    }

    #[tokio::test]
    async fn a_save_with_no_version_in_its_reply_fails() {
        let mut served = Served::new();
        served.calls.perform(Effect::SaveLayout {
            name: "mine".to_owned(),
            plan: LayoutFile::default(),
            base: None,
            then: None,
            started_from: "default".to_owned(),
            renames: Vec::new(),
        });

        let answer = next_reply(&mut served.answers).await.expect("no panic");

        assert!(
            matches!(
                &answer,
                Input::LayoutSaved(Err(LayoutError::Failed(reason))) if reason.contains("gave no version")
            ),
            "{answer:?}"
        );
    }

    /// A choice of the field `layout` in the settings of the surface `id`.
    fn chosen(id: &str) -> SurfaceChoice {
        SurfaceChoice {
            surface: SurfaceId::parse(id).expect("an id"),
            choice: Choice::Default,
        }
    }

    #[tokio::test]
    async fn each_layout_call_names_the_surface() {
        let mut served = Served::new();
        served.calls.perform(Effect::UseLayout {
            name: Some("bare".to_owned()),
            choice: chosen(ARIA),
        });
        let Some(Asked::UseLayout(used)) = served.requests.recv().await else {
            panic!("no request of UseLayout");
        };
        served.calls.perform(Effect::SaveLayout {
            name: "mine".to_owned(),
            plan: LayoutFile::default(),
            base: None,
            then: Some(chosen(ARIA)),
            started_from: "default".to_owned(),
            renames: Vec::new(),
        });
        let Some(Asked::SaveLayout(saved)) = served.requests.recv().await else {
            panic!("no request of SaveLayout");
        };
        assert_eq!(
            (used.name.as_str(), used.surface_id.as_str()),
            ("bare", ARIA)
        );
        assert_eq!((saved.for_device, saved.surface_id.as_str()), (true, ARIA));
    }

    #[tokio::test]
    async fn a_fetch_of_the_configuration_names_the_surface() {
        let mut served = Served::new();
        for surface in [None, SurfaceId::parse(ARIA)] {
            served.calls.perform(Effect::FetchConfig { surface });
            let Some(Asked::GetClientConfig(request)) = served.requests.recv().await else {
                panic!("no request of GetClientConfig");
            };
            let expected = surface.map_or_else(String::new, |id| id.to_string());
            assert_eq!(request.surface_id, expected);
        }
    }

    #[tokio::test]
    async fn a_send() {
        let mut served = Served::new();
        let seen = served.core.snapshot().seen();
        let sent = served.core.send(seen, "look".to_owned(), SendMode::Whole);
        let Asked::Send(request) = served.asked().await else {
            panic!("no request of Send");
        };
        assert_eq!(
            (sent, request.world_id.as_str(), request.text.as_str()),
            (Sent::Taken, ARIA, "look")
        );
    }

    #[tokio::test]
    async fn a_search_of_one_world_and_of_each_world() {
        let mut served = Served::new();
        let mut scopes = Vec::new();
        for world in [WorldId::parse(ARIA), None] {
            let text = "dragon".to_owned();
            served.core.search(world, text, SearchKinds::All);
            let Asked::SearchLines(request) = served.asked().await else {
                panic!("no request of SearchLines");
            };
            scopes.push(request.scope);
            // The core asks for the next search after the answer of this one.
            served.answer().await;
        }
        assert_eq!(
            scopes,
            [
                Some(Scope::WorldId(ARIA.to_owned())),
                Some(EachWorld::default().into())
            ]
        );
    }

    /// A call whose task panics.
    async fn panicking_call() -> Input {
        tokio::task::yield_now().await;
        panic!("a call that panics");
    }

    /// The error of `next_reply` after a task of the kind `kind` panics. If `next_reply` waits for
    /// the time limit of a call, the test fails.
    async fn panic_of(kind: Call) -> String {
        let (replies, mut answers) = reply_channel();
        spawn_reply(&replies, kind, panicking_call());
        tokio::time::timeout(CALL_LIMIT, next_reply(&mut answers))
            .await
            .expect("an end before the time limit")
            .expect_err("a panic")
            .to_string()
    }

    #[tokio::test(start_paused = true)]
    async fn a_send_whose_task_panics() {
        assert_eq!(panic_of(Call::Send).await, "the send call panicked");
    }

    #[tokio::test(start_paused = true)]
    async fn a_list_whose_task_panics() {
        assert_eq!(panic_of(Call::List).await, "the list call panicked");
    }

    #[tokio::test(start_paused = true)]
    async fn a_panic_wins_over_a_reply() {
        // If `next_reply` used an unbiased select, it would pick a ready branch at random, so 32
        // rounds fail on almost every run.
        let mut errors = Vec::new();
        for _ in 0..32 {
            let (replies, mut answers) = reply_channel();
            spawn_reply(&replies, Call::List, async { Input::Tick });
            spawn_reply(&replies, Call::Send, panicking_call());
            // The paused clock moves only when no task can run, so both calls ended before the read.
            tokio::time::sleep(Duration::from_millis(1)).await;
            errors.push(
                next_reply(&mut answers)
                    .await
                    .map_err(|error| error.to_string()),
            );
        }
        assert!(
            errors.iter().all(|error| error
                .as_ref()
                .is_err_and(|text| text == "the send call panicked")),
            "{errors:?}"
        );
    }
}
