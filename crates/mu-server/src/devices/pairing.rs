//! The one open pairing of the server, from the link to the answer of the user.

use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use mu_config::DeviceName;
use mu_identity::code::{Code, agree_as_server};
use mu_identity::key::PublicKey;
use mu_identity::message::{self, FromDevice, FromServer, Refusal};
use mu_identity::tls::{Accepted, ServerStream};
use mu_identity::token::Token;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::{Notify, mpsc, oneshot};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tracing::Span;
use uuid::Uuid;

use super::registry::{Paired, Registry};
use super::store::NewDevice;
use crate::access::Scope;
use crate::convert::time_ms;

/// How long a link works.
const LINK_MAX: Duration = Duration::from_mins(5);

/// How long the user has for the answer.
const ANSWER_MAX: Duration = Duration::from_mins(2);

/// How long the server waits until a device read the last message.
const LAST_MAX: Duration = Duration::from_secs(5);

/// What the pairing tells the user of the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// A device brought the token. The user compares the code and answers with the id.
    Question {
        id: String,
        name: DeviceName,
        code: String,
    },
    /// The pairing ended. No event follows.
    Ended(Ending),
}

/// How a pairing ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The server stored the device.
    Paired(DeviceName),
    /// The user said no.
    Refused(DeviceName),
    /// The user gave no answer in time.
    NoAnswer(DeviceName),
    /// The device went away before the answer.
    Gone(DeviceName),
    /// No device got a name in time.
    Expired,
    /// The server could not store the device.
    Failed(String),
}

/// The outcome of a pairing that ended with no decision.
const STOPPED: &str = "stopped";

impl Ending {
    /// The outcome in the telemetry.
    const fn outcome(&self) -> &'static str {
        match self {
            Self::Paired(_) => "paired",
            Self::Refused(_) => "refused",
            Self::NoAnswer(_) | Self::Expired => "expired",
            Self::Gone(_) | Self::Failed(_) => STOPPED,
        }
    }
}

/// The open pairing.
struct Open {
    number: u64,
    token: Token,
    scope: Scope,
    state: State,
    events: mpsc::Sender<Event>,
    /// Turns on when the pairing ends, for each outcome.
    stopped: CancellationToken,
    span: Span,
}

enum State {
    /// The link is free.
    Waiting,
    /// A device brought the token, and its name is open.
    Naming,
    /// The device has a name. The token is used.
    Asking(Option<Question>),
}

struct Question {
    id: String,
    answer: oneshot::Sender<bool>,
}

/// The pairings of a server: at most one is open.
pub(crate) struct Pairings {
    registry: Arc<Registry>,
    inner: Mutex<Inner>,
    /// Tells the owner of the endpoint that a pairing opened or ended.
    changed: Arc<Notify>,
}

#[derive(Default)]
struct Inner {
    open: Option<Open>,
    last_number: u64,
}

impl Inner {
    /// The open pairing, if it is still the one with `number`.
    fn current(&mut self, number: u64) -> Option<&mut Open> {
        self.open.as_mut().filter(|open| open.number == number)
    }
}

/// An open pairing for its user. A drop closes the pairing.
pub(crate) struct Opened {
    pub(crate) events: mpsc::Receiver<Event>,
    pairings: Arc<Pairings>,
    number: u64,
}

impl Drop for Opened {
    fn drop(&mut self) {
        // The pairing is open here only if `mu pair` or the server stops, or if the server could
        // not make the link.
        self.pairings.end(self.number, STOPPED);
    }
}

/// The hold of one device on the open pairing. A drop frees the link again, unless the token is
/// used.
pub(crate) struct Claim<'a> {
    pairings: &'a Pairings,
    number: u64,
    scope: Scope,
    events: mpsc::Sender<Event>,
    stopped: CancellationToken,
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        if let Some(open) = self.pairings.lock().current(self.number)
            && matches!(open.state, State::Naming)
        {
            open.state = State::Waiting;
        }
    }
}

impl Pairings {
    pub(crate) fn new(registry: Arc<Registry>, changed: Arc<Notify>) -> Self {
        Self {
            registry,
            inner: Mutex::default(),
            changed,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.lock().open.is_some()
    }

    /// Opens a pairing for a device with `scope` and the link with `token`. It gives none while
    /// another one is open.
    pub(crate) fn open(self: &Arc<Self>, scope: Scope, token: Token) -> Option<Opened> {
        let (events, received) = mpsc::channel(2);
        let stopped = CancellationToken::new();
        let number = {
            let mut inner = self.lock();
            if inner.open.is_some() {
                return None;
            }
            inner.last_number += 1;
            let number = inner.last_number;
            inner.open = Some(Open {
                number,
                token,
                scope,
                state: State::Waiting,
                events,
                stopped: stopped.clone(),
                span: tracing::info_span!("mu.pairing", mu.pairing.outcome = tracing::field::Empty),
            });
            number
        };
        self.changed.notify_one();
        let ends = Instant::now() + LINK_MAX;
        let pairings = Arc::clone(self);
        tokio::spawn(async move {
            tokio::select! {
                () = stopped.cancelled() => {}
                () = tokio::time::sleep_until(ends) => pairings.expire(number),
            }
        });
        Some(Opened {
            events: received,
            pairings: Arc::clone(self),
            number,
        })
    }

    /// Ends the pairing `number` at the end of its time. An open question has a time of its own.
    fn expire(&self, number: u64) {
        let mut inner = self.lock();
        let Some(open) = inner.current(number) else {
            return;
        };
        if matches!(open.state, State::Asking(_)) {
            return;
        }
        let events = open.events.clone();
        drop(inner);
        self.close(number, &events, Ending::Expired);
    }

    /// Ends the pairing `number`, and tells its user. The end comes first, because a user who
    /// knows the end drops the [`Opened`], which would else end the pairing as stopped.
    fn close(&self, number: u64, events: &mpsc::Sender<Event>, ending: Ending) {
        self.end(number, ending.outcome());
        // The channel has room for the question and the end. `mu pair` can be gone already.
        let _ = events.try_send(Event::Ended(ending));
    }

    /// Ends the pairing `number` with `outcome`, if it is open.
    fn end(&self, number: u64, outcome: &'static str) {
        let mut inner = self.lock();
        if inner.current(number).is_some()
            && let Some(open) = inner.open.take()
        {
            open.stopped.cancel();
            drop(inner);
            open.span.record("mu.pairing.outcome", outcome);
            tracing::event!(
                target: mu_core::METRICS_TARGET,
                tracing::Level::INFO,
                mu.pairing.outcome = outcome,
                "monotonic_counter.mu.pairings" = 1_u64,
            );
            self.changed.notify_one();
        }
    }

    /// Gives the answer of the user to the question `id`. An answer to another question counts
    /// for nothing.
    pub(crate) fn answer(&self, id: &str, is_yes: bool) {
        let mut inner = self.lock();
        let Some(State::Asking(question)) = inner.open.as_mut().map(|open| &mut open.state) else {
            return;
        };
        if let Some(question) = question.take_if(|question| question.id == id) {
            // The device can be gone already.
            let _ = question.answer.send(is_yes);
        }
    }

    /// Takes the open pairing for a device with `token`.
    pub(crate) fn claim(&self, token: &Token) -> Result<Claim<'_>, Refusal> {
        let mut inner = self.lock();
        let open = inner
            .open
            .as_mut()
            .filter(|open| open.token.matches(token))
            .ok_or(Refusal::Token)?;
        if !matches!(open.state, State::Waiting) {
            return Err(Refusal::Busy);
        }
        open.state = State::Naming;
        Ok(Claim {
            pairings: self,
            number: open.number,
            scope: open.scope,
            events: open.events.clone(),
            stopped: open.stopped.clone(),
        })
    }

    /// Runs the pairing of the device behind `accepted`, which holds `claim` and asks for `name`.
    /// The connection ends with it, so it never reaches the API.
    pub(crate) async fn run<S>(&self, accepted: Accepted<S>, claim: Claim<'_>, name: String)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        let Accepted {
            mut stream, peer, ..
        } = accepted;
        let answer = match self.named(&mut stream, &claim, &peer, name).await {
            Ok(Ok(name)) => self.asked(&mut stream, &claim, peer, name).await,
            Ok(Err(refusal)) => FromServer::Refused(refusal),
            // The device went away before it had a name, so the link stays good.
            Err(_) => return,
        };
        drop(claim);
        last(&mut stream, answer).await;
    }

    /// The name of the device: the first one that no other device has.
    async fn named<S>(
        &self,
        stream: &mut ServerStream<S>,
        claim: &Claim<'_>,
        peer: &PublicKey,
        mut name: String,
    ) -> io::Result<Result<DeviceName, Refusal>>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        loop {
            let Ok(checked) = DeviceName::new(&name) else {
                return Ok(Err(Refusal::Name));
            };
            match self.registry.is_taken(&name, &peer.hash()) {
                Ok(false) => return Ok(Ok(checked)),
                Ok(true) => {}
                Err(error) => {
                    tracing::warn!("the server cannot read the names of its devices: {error}");
                    return Ok(Err(Refusal::Store));
                }
            }
            let next = async {
                message::write(stream, &FromServer::NameInUse).await?;
                message::read(stream).await
            };
            let next = tokio::select! {
                biased;
                () = claim.stopped.cancelled() => return Ok(Err(Refusal::Token)),
                next = next => next?,
            };
            let FromDevice::Name { name: next } = next else {
                return Err(io::ErrorKind::InvalidData.into());
            };
            name = next;
        }
    }

    /// Asks the user about the device, and gives the last message for the device. The token is
    /// used from here on, so each way out ends the pairing.
    async fn asked<S>(
        &self,
        stream: &mut ServerStream<S>,
        claim: &Claim<'_>,
        key: PublicKey,
        name: DeviceName,
    ) -> FromServer
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        match self.lock().current(claim.number) {
            Some(open) => open.state = State::Asking(None),
            None => return FromServer::Refused(Refusal::Token),
        }
        let answer = tokio::select! {
            biased;
            () = claim.stopped.cancelled() => return FromServer::Refused(Refusal::Stopped),
            answer = tokio::time::timeout(ANSWER_MAX, self.answered(stream, claim, &name)) => answer,
        };
        let (ending, answer) = match answer {
            Err(_) => (
                Ending::NoAnswer(name),
                FromServer::Refused(Refusal::NoAnswer),
            ),
            Ok(None) => (Ending::Gone(name), FromServer::Refused(Refusal::Stopped)),
            Ok(Some(false)) => (Ending::Refused(name), FromServer::Refused(Refusal::No)),
            Ok(Some(true)) => {
                let device = NewDevice {
                    name,
                    key,
                    scope: claim.scope,
                    paired_ms: time_ms(SystemTime::now()),
                };
                match self.registry.pair(&device).await {
                    Ok(Paired::Done) => (Ending::Paired(device.name), FromServer::Paired),
                    Ok(Paired::Taken) => (
                        Ending::Failed(format!(
                            "the name {} is in use now: run mu pair again",
                            device.name
                        )),
                        FromServer::Refused(Refusal::Store),
                    ),
                    Ok(Paired::NoFile) => (
                        Ending::Failed("the server has no file for its devices".to_owned()),
                        FromServer::Refused(Refusal::Store),
                    ),
                    Err(error) => {
                        tracing::warn!("the server cannot store the device: {error}");
                        (
                            Ending::Failed(error.to_string()),
                            FromServer::Refused(Refusal::Store),
                        )
                    }
                }
            }
        };
        self.close(claim.number, &claim.events, ending);
        answer
    }

    /// The answer of the user, or none if the device went away or sent something.
    async fn answered<S>(
        &self,
        stream: &mut ServerStream<S>,
        claim: &Claim<'_>,
        name: &DeviceName,
    ) -> Option<bool>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        let code: Code = agree_as_server(stream).await.ok()?;
        let id = Uuid::new_v4().to_string();
        let (sender, answer) = oneshot::channel();
        self.lock().current(claim.number)?.state = State::Asking(Some(Question {
            id: id.clone(),
            answer: sender,
        }));
        let question = Event::Question {
            id,
            name: name.clone(),
            code: code.to_string(),
        };
        claim.events.try_send(question).ok()?;
        tokio::select! {
            answer = answer => answer.ok(),
            _ = stream.read_u8() => None,
        }
    }
}

/// Sends the last message, and waits until the device closed the connection.
pub(crate) async fn last<S>(stream: &mut ServerStream<S>, message: FromServer)
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    // A device that is gone needs no message.
    let _ = tokio::time::timeout(LAST_MAX, async {
        message::write(stream, &message).await?;
        stream.shutdown().await?;
        stream.read_u8().await
    })
    .await;
}

#[cfg(test)]
mod tests {
    use mu_identity::key::PrivateKey;
    use mu_identity::relays::Relays;
    use mu_identity::tls::Protocol;

    use super::*;
    use crate::devices::silent_relays;
    use crate::devices::test_door::{Joining, TestDoor};

    fn token() -> Token {
        Token::generate().unwrap()
    }

    /// The next event, which is a question.
    async fn question(opened: &mut Opened) -> (String, DeviceName, String) {
        match opened.events.recv().await {
            Some(Event::Question { id, name, code }) => (id, name, code),
            other => panic!("{other:?}"),
        }
    }

    async fn ending(opened: &mut Opened) -> Ending {
        match opened.events.recv().await {
            Some(Event::Ended(ending)) => ending,
            other => panic!("{other:?}"),
        }
    }

    fn name(text: &str) -> DeviceName {
        DeviceName::new(text).unwrap()
    }

    /// An open pairing whose question about `laptop` waits for its answer.
    async fn asking(test: &TestDoor) -> (Opened, Joining, String) {
        let token = token();
        let mut opened = test.pairings.open(Scope::Play, token.clone()).unwrap();
        let mut device = test.join(&token, "laptop").await;
        let shown = device.code().await;
        let (id, asked, code) = question(&mut opened).await;
        assert_eq!((asked, code), (name("laptop"), shown.to_string()));
        (opened, device, id)
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_yes_stores_the_device() {
        let test = TestDoor::new();
        let (mut opened, mut device, id) = asking(&test).await;
        assert_eq!(test.stored(), []);
        test.pairings.answer(&id, false);
        assert_eq!(device.read().await, FromServer::Refused(Refusal::No));
        assert_eq!(ending(&mut opened).await, Ending::Refused(name("laptop")));
        assert_eq!(test.stored(), []);

        let (mut opened, mut device, id) = asking(&test).await;
        test.pairings.answer(&id, true);
        assert_eq!(device.read().await, FromServer::Paired);
        assert_eq!(ending(&mut opened).await, Ending::Paired(name("laptop")));
        assert_eq!(test.stored(), [("laptop".to_owned(), Scope::Play)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_yes_needs_its_question() {
        let test = TestDoor::new();
        test.pairings.answer("", true);
        let (mut opened, _device, old) = asking(&test).await;
        assert_eq!(ending(&mut opened).await, Ending::NoAnswer(name("laptop")));
        test.pairings.answer(&old, true);
        assert_eq!(test.stored(), []);

        let (mut opened, _device, id) = asking(&test).await;
        test.pairings.answer(&old, true);
        test.pairings.answer(&id, false);
        assert_eq!(ending(&mut opened).await, Ending::Refused(name("laptop")));
        assert_eq!(test.stored(), []);
    }

    #[tokio::test(start_paused = true)]
    async fn an_old_token_is_refused() {
        let test = TestDoor::new();
        let (old, start) = (token(), Instant::now());
        let mut opened = test.pairings.open(Scope::Play, old.clone()).unwrap();
        assert_eq!(ending(&mut opened).await, Ending::Expired);
        assert_eq!(start.elapsed(), LINK_MAX);
        assert!(!test.pairings.is_open());

        let _next = test.pairings.open(Scope::Play, token()).unwrap();
        let mut device = test.join(&old, "laptop").await;
        assert_eq!(device.read().await, FromServer::Refused(Refusal::Token));
    }

    #[tokio::test(start_paused = true)]
    async fn a_second_device_is_refused_during_the_pairing() {
        let test = TestDoor::new();
        let token = token();
        let mut opened = test.pairings.open(Scope::Play, token.clone()).unwrap();
        let mut first = test.join(&token, "laptop").await;
        first.code().await;
        let (id, ..) = question(&mut opened).await;
        let mut second = test.join(&token, "tablet").await;
        assert_eq!(second.read().await, FromServer::Refused(Refusal::Busy));
        test.pairings.answer(&id, true);
        assert_eq!(first.read().await, FromServer::Paired);
        assert_eq!(test.stored(), [("laptop".to_owned(), Scope::Play)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_used_token_is_refused() {
        let test = TestDoor::new();
        let used = token();
        let mut opened = test.pairings.open(Scope::Play, used.clone()).unwrap();
        let mut device = test.join(&used, "laptop").await;
        device.code().await;
        let (id, ..) = question(&mut opened).await;
        test.pairings.answer(&id, true);
        assert_eq!(device.read().await, FromServer::Paired);

        // `mu pair` still reads its last event, and the pairing is closed.
        assert!(!test.pairings.is_open());
        let key = PrivateKey::generate().unwrap();
        assert!(test.connect(&key, Protocol::Pairing).await.is_err());
        let _next = test.pairings.open(Scope::Play, token()).unwrap();
        let mut second = test.join(&used, "tablet").await;
        assert_eq!(second.read().await, FromServer::Refused(Refusal::Token));
    }

    #[tokio::test(start_paused = true)]
    async fn a_wrong_token_leaves_the_pairing_open() {
        let test = TestDoor::new();
        let right = token();
        let mut opened = test.pairings.open(Scope::Play, right.clone()).unwrap();
        let mut stranger = test.join(&token(), "stranger").await;
        assert_eq!(stranger.read().await, FromServer::Refused(Refusal::Token));
        let mut device = test.join(&right, "laptop").await;
        device.code().await;
        assert_eq!(question(&mut opened).await.1, name("laptop"));
    }

    #[tokio::test(start_paused = true)]
    async fn two_minutes_with_no_answer() {
        let test = TestDoor::new();
        let start = Instant::now();
        let (mut opened, mut device, _) = asking(&test).await;
        assert_eq!(device.read().await, FromServer::Refused(Refusal::NoAnswer));
        assert_eq!(start.elapsed(), ANSWER_MAX);
        assert_eq!(ending(&mut opened).await, Ending::NoAnswer(name("laptop")));
        assert!(!test.pairings.is_open());
        assert_eq!(test.stored(), []);
    }

    #[tokio::test(start_paused = true)]
    async fn a_device_that_goes_away_ends_the_pairing() {
        let test = TestDoor::new();
        let (mut opened, device, id) = asking(&test).await;
        drop(device.stream);
        assert_eq!(ending(&mut opened).await, Ending::Gone(name("laptop")));
        test.pairings.answer(&id, true);
        assert!(!test.pairings.is_open());
        assert_eq!(test.stored(), []);
    }

    #[tokio::test(start_paused = true)]
    async fn a_taken_name_is_refused_before_the_code() {
        let test = TestDoor::new();
        test.paired("laptop", Scope::Read);
        let token = token();
        let mut opened = test.pairings.open(Scope::Play, token.clone()).unwrap();
        let mut device = test.join(&token, "laptop").await;
        assert_eq!(device.read().await, FromServer::NameInUse);
        device.rename("calm-otter").await;
        device.code().await;
        assert_eq!(question(&mut opened).await.1, name("calm-otter"));
    }

    #[tokio::test(start_paused = true)]
    async fn a_name_that_another_device_takes_during_the_question() {
        let test = TestDoor::new();
        let (_, tablet) = test.paired("tablet", Scope::Read);
        let (mut opened, mut device, id) = asking(&test).await;
        test.registry.rename(tablet.id, &name("laptop")).unwrap();
        test.pairings.answer(&id, true);
        assert_eq!(device.read().await, FromServer::Refused(Refusal::Store));
        let ending = ending(&mut opened).await;
        assert!(
            matches!(&ending, Ending::Failed(why) if why.contains("the name laptop is in use")),
            "{ending:?}"
        );
        assert_eq!(test.stored(), [("laptop".to_owned(), Scope::Read)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_device_that_leaves_at_the_name_frees_the_link() {
        let test = TestDoor::new();
        test.paired("laptop", Scope::Read);
        let token = token();
        let mut opened = test.pairings.open(Scope::Play, token.clone()).unwrap();
        let mut first = test.join(&token, "laptop").await;
        assert_eq!(first.read().await, FromServer::NameInUse);
        drop(first.stream);
        first.task.await.unwrap();
        let mut second = test.join(&token, "tablet").await;
        second.code().await;
        assert_eq!(question(&mut opened).await.1, name("tablet"));
    }

    #[tokio::test(start_paused = true)]
    async fn a_second_pairing_is_refused() {
        let test = TestDoor::new();
        let first = test.pairings.open(Scope::Play, token()).unwrap();
        assert!(test.pairings.open(Scope::Play, token()).is_none());
        drop(first);
        assert!(test.pairings.open(Scope::Play, token()).is_some());
    }

    #[tokio::test(start_paused = true)]
    async fn the_end_of_the_stream_closes_the_pairing() {
        let test = TestDoor::new();
        let (opened, mut device, id) = asking(&test).await;
        drop(opened);
        assert!(!test.pairings.is_open());
        test.pairings.answer(&id, true);
        assert_eq!(device.read().await, FromServer::Refused(Refusal::Stopped));
        assert_eq!(test.stored(), []);
    }

    #[tokio::test(start_paused = true)]
    async fn no_relay_after_ten_seconds_gives_a_warning() {
        let relay: iroh::RelayUrl = "https://relay.example.org".parse().unwrap();
        let relays = Relays::Named(vec![relay.clone()]);
        let start = Instant::now();
        let silent = silent_relays(&relays, std::future::pending()).await;
        assert_eq!(
            (silent, start.elapsed()),
            (vec![relay], Duration::from_secs(10))
        );
        assert_eq!(silent_relays(&relays, async {}).await, []);
    }
}
