//! The half of the core that the program which makes it holds: the first values, the inputs and the
//! effects.

use std::sync::Arc;

use mu_proto::GetClientConfigResponse;

use crate::core::{Core, Shared};
use crate::edge::{Change, NoticeInfo};
use crate::input::{Effect, Input};
use crate::state::State;

/// What a core starts with.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The name of this device, which a save of the layout needs.
    pub device: String,
    /// Gives the time, in milliseconds since the Unix epoch. A program gives [`system_ms`].
    pub clock: fn() -> i64,
    /// The first configuration of the client, if the program has it.
    pub configuration: Option<GetClientConfigResponse>,
    /// The worlds that the program knows already. With none, the core asks the server for the
    /// list of the worlds, and no world has the focus until the list comes.
    pub worlds: Option<Vec<String>>,
}

impl Setup {
    /// The setup of `device` with the clock of the system, no configuration and no known world.
    #[must_use]
    pub const fn new(device: String) -> Self {
        Self {
            device,
            clock: system_ms,
            configuration: None,
            worlds: None,
        }
    }
}

/// A new core, with the port that drives it.
#[must_use]
pub fn core(setup: Setup) -> (Core, Port) {
    let Setup {
        device,
        clock,
        configuration,
        worlds,
    } = setup;
    let state = State::new(device, configuration, worlds, clock());
    let shared = Arc::new(Shared::new(state, clock));
    let port = Port {
        shared: Arc::clone(&shared),
    };
    (Core { shared }, port)
}

/// The side of a core that gives it the events of the server and takes its effects. It belongs to
/// the program, and a view never gets it.
#[derive(Debug)]
pub struct Port {
    shared: Arc<Shared>,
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

    /// The notices whose lines come back after a Reset of the journal, oldest first.
    #[must_use]
    pub fn kept_notices(&self) -> Vec<NoticeInfo> {
        self.shared.state().kept_notices()
    }

    /// The place of the open walk of `world` in its history.
    #[must_use]
    pub fn walk_place(&self, world: &str) -> Option<usize> {
        self.shared.state().walk_place(world)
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
