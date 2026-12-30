//! The half of the core that the program which makes it holds: the first values, the inputs and the
//! effects, and [`drive`], which connects them to the server.

use std::future::pending;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::{FutureExt as _, Stream, StreamExt as _};
use jiff::tz::TimeZone;
use mu_client::{ClientEvent, NamedWorld, PortalClient, PresenceState, WorldId};
use mu_config::Kind;
use mu_proto::{GetClientConfigResponse, WatchPresenceResponse};
use tokio::sync::watch;

use crate::calls::{Answers, Calls, Panic, next_reply, reply_channel};
use crate::core::{Core, Listener, Shared};
use crate::drafts::DraftFile;
use crate::edge::{Change, NoticeInfo};
use crate::input::{Effect, Input};
use crate::state::State;
use crate::state::drafts::Drafts;
use crate::telemetry;

/// What a core starts with.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The kind of the client, which chooses its configuration.
    pub kind: Kind,
    /// The name of this device, which a save of the layout needs.
    pub device: String,
    /// Gives the time, in milliseconds since the Unix epoch. A program gives [`system_ms`].
    pub clock: fn() -> i64,
    /// The time zone of the client, for the date of a line.
    pub zone: TimeZone,
    /// The first configuration of the client, if the program has it.
    pub configuration: Option<GetClientConfigResponse>,
    /// The worlds that the program knows already. With none, the core asks the server for the
    /// list of the worlds, and there is no current world until the list comes.
    pub worlds: Option<Vec<NamedWorld>>,
    /// The data directory, which holds the file of the drafts. With none, the core finds no draft
    /// and saves none.
    pub drafts: Option<PathBuf>,
}

impl Setup {
    /// The setup of a client of `kind` on `device` with the clock of the system, the time zone UTC,
    /// no configuration, no known world and no file of the drafts.
    #[must_use]
    pub const fn new(kind: Kind, device: String) -> Self {
        Self {
            kind,
            device,
            clock: system_ms,
            zone: TimeZone::UTC,
            configuration: None,
            worlds: None,
            drafts: None,
        }
    }
}

/// A new core, with the port that drives it.
#[must_use]
pub fn core(setup: Setup) -> (Core, Port) {
    let Setup {
        kind,
        device,
        clock,
        zone,
        configuration,
        worlds,
        drafts,
    } = setup;
    let mut state = State::new(device.clone(), zone, configuration, worlds, clock());
    state.drafts = Drafts::new(drafts.is_some());
    let shared = Arc::new(Shared::new(state, clock));
    let port = Port {
        shared: Arc::clone(&shared),
        kind,
        device,
        drafts,
    };
    (Core { shared }, port)
}

/// The side of a core that gives it the events of the server and takes its effects. It belongs to
/// the program, and a view never gets it.
#[derive(Debug)]
pub struct Port {
    shared: Arc<Shared>,
    kind: Kind,
    device: String,
    drafts: Option<PathBuf>,
}

/// What [`Port::take`] gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// The effects to perform, in order.
    pub effects: Vec<Effect>,
    /// The next change for the listener.
    pub change: Option<Change>,
}

impl Port {
    /// Gives `input` to the core, at the time of its clock.
    pub fn feed(&self, input: Input) {
        self.shared.state().step(input, self.shared.now());
    }

    /// Takes the effects, and the next change.
    #[must_use]
    pub fn take(&self) -> Taken {
        self.shared.state().take_out()
    }

    /// The time of the next end of a notice, when the core needs an [`Input::Tick`].
    #[must_use]
    pub fn next_end(&self) -> Option<i64> {
        self.shared.state().next_end()
    }

    /// What the client tells the server about its use.
    #[must_use]
    pub fn presence(&self) -> PresenceState {
        self.shared.state().presence()
    }

    /// The notices whose lines come back after a Reset of the journal, oldest first. [`drive`] does
    /// not need them: a test reads them.
    #[must_use]
    pub fn kept_notices(&self) -> Vec<NoticeInfo> {
        self.shared.state().kept_notices()
    }

    /// The place of the open walk of `world` in its history, for a test.
    #[must_use]
    pub fn walk_place(&self, world: WorldId) -> Option<usize> {
        self.shared.state().walk_place(world)
    }
}

/// The most inputs that [`drive`] takes before it gives the changes to the listener.
const INPUTS_MAX: usize = 256;

/// Runs the core of `port` against the server of `client` until a task of it panics, and gives each
/// change to `listener`. The future makes each call of the server on its own task, so it needs a
/// runtime. Drop it to stop the core.
///
/// It holds no lock while `listener` runs. A listener that is slow slows the read of the events.
pub async fn drive(port: Port, client: PortalClient, listener: Arc<dyn Listener>) -> Panic {
    let (states, reported) = watch::channel(port.presence());
    let caller = client.clone();
    let (device, clock) = (port.device.clone(), port.shared.clock);
    let reports = async move {
        caller.report_presence(device, clock, reported).await;
        // A server that takes no report does not end the core.
        pending().await
    };
    tokio::select! {
        panic = run(port, client, listener, states) => panic,
        never = reports => never,
    }
}

/// [`drive`] with no report. It gives each new state of the presence to `states`.
async fn run(
    port: Port,
    client: PortalClient,
    listener: Arc<dyn Listener>,
    states: watch::Sender<PresenceState>,
) -> Panic {
    let events = Box::pin(client.events(None).fuse());
    let hashes = Box::pin(client.config_hashes().fuse());
    let presence = Box::pin(client.presence().fuse());
    let (replies, answers) = reply_channel();
    let drafts = port
        .drafts
        .clone()
        .map(|dir| DraftFile::start(dir, replies.inputs.clone()));
    let mut calls = Calls {
        client,
        kind: port.kind,
        device: port.device.clone(),
        drafts,
        replies,
    };
    let mut sources = Sources {
        events,
        hashes,
        presence,
        answers,
    };
    loop {
        // The listener can call the core, so the loop ends with no change and no effect.
        loop {
            let Taken { effects, change } = port.take();
            for effect in effects {
                calls.perform(effect);
            }
            let Some(change) = change else { break };
            let what = telemetry::kind_of(&change.what);
            let start = Instant::now();
            listener.changed(change);
            telemetry::heard(what, start.elapsed());
        }
        let presence = port.presence();
        states.send_if_modified(|last| {
            let is_new = *last != presence;
            if is_new {
                *last = presence;
            }
            is_new
        });
        let first = tokio::select! {
            // A call of the client made changes or effects. A call before this wait left a permit.
            () = port.shared.wake.notified() => continue,
            () = port.ends() => Ok(Input::Tick),
            input = sources.next() => input,
        };
        let mut next = Some(first);
        let mut taken = 0;
        while let Some(input) = next {
            match input {
                Ok(input) => {
                    if let Input::Draft(answer) = &input {
                        telemetry::drafted(answer.is_ok());
                    }
                    port.feed(input);
                }
                Err(panic) => return panic,
            }
            taken += 1;
            next = if taken < INPUTS_MAX {
                sources.next().now_or_never()
            } else {
                None
            };
        }
    }
}

/// Where the inputs of the core come from.
struct Sources<E, H, P> {
    events: E,
    hashes: H,
    presence: P,
    answers: Answers,
}

impl<E, H, P> Sources<E, H, P>
where
    E: Stream<Item = ClientEvent> + Unpin,
    H: Stream<Item = ClientEvent> + Unpin,
    P: Stream<Item = WatchPresenceResponse> + Unpin,
{
    /// The next input, or the panic of a call.
    async fn next(&mut self) -> Result<Input, Panic> {
        tokio::select! {
            Some(item) = self.events.next() => Ok(Input::Event(item)),
            Some(item) = self.hashes.next() => Ok(Input::Event(item)),
            Some(message) = self.presence.next() => Ok(Input::Presence(Box::new(message))),
            input = next_reply(&mut self.answers) => input,
        }
    }
}

impl Port {
    /// Waits until the next end of a notice. With none, it waits with no end.
    async fn ends(&self) {
        let Some(end) = self.next_end() else {
            return pending().await;
        };
        let wait = u64::try_from(end - self.shared.now()).unwrap_or(0);
        tokio::time::sleep(Duration::from_millis(wait)).await;
    }
}

/// The time of the system clock, in milliseconds since the Unix epoch.
#[must_use]
pub fn system_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(0)
}
