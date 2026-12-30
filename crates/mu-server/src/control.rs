//! The stop and the restart that the API can ask for: one accepted request, the force rule and
//! the check of a restart.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::future::BoxFuture;
use mu_core::{WorldName, WorldState};
use tokio::sync::watch;

/// The bound of the check of a restart.
pub const CHECK_BOUND: Duration = Duration::from_secs(4);

/// What a server says about itself.
#[derive(Clone, Debug, Default)]
pub struct Identity {
    /// The version line.
    pub version: String,
    /// The size of the binary file at the start, in bytes.
    pub binary_size: u64,
    /// The modification time of the binary file at the start, in nanoseconds since the epoch.
    pub binary_modified_ns: i64,
}

/// The check of a restart: success, or the reason of the failure.
pub type Preflight = Box<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>;

/// How a server stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The server stopped for good.
    Exit,
    /// The command runs again. Each world is up or down, as it was before the stop. A world that
    /// the server was about to connect is up. A world that the list leaves out follows its
    /// `autoconnect`: while the server waits for a restore, the list is empty.
    Restart(Vec<(WorldName, bool)>),
}

/// An accepted request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Stop,
    Restart,
}

/// The answer to a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The server stops.
    Accepted,
    /// Refused without force: these worlds are not disconnected.
    Live(Vec<WorldName>),
    /// Refused: the check of the restart failed.
    CheckFailed(String),
}

/// Another stop or restart is accepted or under check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Busy;

/// The worlds in any state but disconnected. The force rule and the record of a restart use it.
#[must_use]
pub fn up_worlds(worlds: &[(WorldName, WorldState)]) -> BTreeSet<WorldName> {
    worlds
        .iter()
        .filter(|(_, state)| *state != WorldState::Disconnected)
        .map(|(world, _)| world.clone())
        .collect()
}

/// Each world, with whether it is up. A world of `to_connect`, which the server connects by itself
/// soon, counts as up. With none, the server does not know these worlds yet, so the record leaves
/// out each disconnected world, and that world follows its `autoconnect`.
pub(crate) fn records(
    worlds: &[(WorldName, WorldState)],
    to_connect: Option<&BTreeSet<WorldName>>,
) -> Vec<(WorldName, bool)> {
    let up = up_worlds(worlds);
    worlds
        .iter()
        .filter_map(|(world, _)| {
            if up.contains(world) {
                return Some((world.clone(), true));
            }
            to_connect.map(|soon| (world.clone(), soon.contains(world)))
        })
        .collect()
}

/// The control of one server instance.
pub struct Control {
    identity: Identity,
    preflight: Preflight,
    taken: AtomicBool,
    accepted: watch::Sender<Option<Kind>>,
}

impl std::fmt::Debug for Control {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Control")
            .field("identity", &self.identity)
            .finish_non_exhaustive()
    }
}

/// The one slot of the accepted request. A drop before `accept` gives it back.
struct Claim<'a> {
    control: &'a Control,
    kept: bool,
}

impl Claim<'_> {
    fn accept(mut self, kind: Kind) -> Answer {
        self.kept = true;
        self.control.accepted.send_replace(Some(kind));
        Answer::Accepted
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        if !self.kept {
            self.control.taken.store(false, Ordering::Release);
        }
    }
}

impl Control {
    /// The control of a server with `identity`, which runs `preflight` before a restart.
    #[must_use]
    pub fn new(identity: Identity, preflight: Preflight) -> Self {
        Self {
            identity,
            preflight,
            taken: AtomicBool::new(false),
            accepted: watch::Sender::new(None),
        }
    }

    /// What the server says about itself.
    #[must_use]
    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    fn claim(&self) -> Result<Claim<'_>, Busy> {
        if self.taken.swap(true, Ordering::AcqRel) {
            return Err(Busy);
        }
        Ok(Claim {
            control: self,
            kept: false,
        })
    }

    /// Asks for a stop. Without `force`, a world that `up` gives refuses it.
    ///
    /// # Errors
    ///
    /// [`Busy`] while another request holds the slot.
    pub fn stop(&self, force: bool, up: impl Fn() -> BTreeSet<WorldName>) -> Result<Answer, Busy> {
        let claim = self.claim()?;
        Ok(match refusal(force, &up) {
            Some(refused) => refused,
            None => claim.accept(Kind::Stop),
        })
    }

    /// Asks for a restart: the force rule, then the check within [`CHECK_BOUND`], then the
    /// force rule again, because a world can connect while the check runs.
    ///
    /// # Errors
    ///
    /// [`Busy`] while another request holds the slot.
    pub async fn restart(
        &self,
        force: bool,
        up: impl Fn() -> BTreeSet<WorldName> + Send,
    ) -> Result<Answer, Busy> {
        let claim = self.claim()?;
        if let Some(refused) = refusal(force, &up) {
            return Ok(refused);
        }
        let checked = tokio::time::timeout(CHECK_BOUND, (self.preflight)()).await;
        match checked {
            Ok(Ok(())) => {}
            Ok(Err(reason)) => return Ok(Answer::CheckFailed(reason)),
            Err(_) => {
                return Ok(Answer::CheckFailed(format!(
                    "the check did not end in {} seconds",
                    CHECK_BOUND.as_secs()
                )));
            }
        }
        Ok(match refusal(force, &up) {
            Some(refused) => refused,
            None => claim.accept(Kind::Restart),
        })
    }

    /// Resolves when a request is accepted.
    pub(crate) async fn accepted(&self) -> Kind {
        let mut accepted = self.accepted.subscribe();
        loop {
            if let Some(kind) = *accepted.borrow_and_update() {
                return kind;
            }
            // The sender lives as long as `self`, so the channel does not close.
            if accepted.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    }
}

fn refusal(force: bool, up: &impl Fn() -> BTreeSet<WorldName>) -> Option<Answer> {
    if force {
        return None;
    }
    let up = up();
    (!up.is_empty()).then(|| Answer::Live(up.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tokio::sync::Notify;

    use super::*;

    fn world(name: &str) -> WorldName {
        name.parse().unwrap()
    }

    fn none() -> BTreeSet<WorldName> {
        BTreeSet::new()
    }

    fn one() -> BTreeSet<WorldName> {
        BTreeSet::from([world("alpha/aria")])
    }

    /// A control whose check gives `result` at once.
    fn control(result: Result<(), String>) -> Control {
        Control::new(
            Identity::default(),
            Box::new(move || Box::pin(std::future::ready(result.clone()))),
        )
    }

    #[tokio::test]
    async fn second_request_is_refused() {
        let gate = Arc::new(Notify::new());
        let held = Arc::clone(&gate);
        let control = Control::new(
            Identity::default(),
            Box::new(move || {
                let held = Arc::clone(&held);
                Box::pin(async move {
                    held.notified().await;
                    Ok(())
                })
            }),
        );
        let during = async {
            tokio::task::yield_now().await;
            let second = control.stop(true, none);
            gate.notify_one();
            second
        };
        let (first, second) = tokio::join!(control.restart(false, none), during);
        assert_eq!(first, Ok(Answer::Accepted));
        assert_eq!(second, Err(Busy));
        assert_eq!(control.stop(true, none), Err(Busy));
        assert_eq!(control.accepted().await, Kind::Restart);
    }

    #[tokio::test]
    async fn refused_request_keeps_the_slot() {
        let control = control(Err("bad file".to_owned()));
        let live = Answer::Live(vec![world("alpha/aria")]);
        assert_eq!(control.stop(false, one), Ok(live.clone()));
        assert_eq!(control.restart(false, one).await, Ok(live));
        assert_eq!(
            control.restart(true, one).await,
            Ok(Answer::CheckFailed("bad file".to_owned()))
        );
        assert_eq!(control.stop(true, one), Ok(Answer::Accepted));
    }

    #[tokio::test(start_paused = true)]
    async fn a_check_past_its_bound_is_refused() {
        let control = Control::new(
            Identity::default(),
            Box::new(|| Box::pin(std::future::pending())),
        );
        let answer = control.restart(false, none).await.unwrap();
        assert!(
            matches!(&answer, Answer::CheckFailed(reason) if reason.contains("4 seconds")),
            "{answer:?}"
        );
        assert_eq!(control.stop(false, none), Ok(Answer::Accepted));
    }

    #[test]
    fn only_disconnected_records_down() {
        let worlds: Vec<(WorldName, WorldState)> = WorldState::ALL
            .into_iter()
            .map(|state| (world(&format!("alpha/{}", state.name())), state))
            .collect();
        let down: Vec<WorldName> = records(&worlds, Some(&BTreeSet::new()))
            .into_iter()
            .filter(|(_, up)| !up)
            .map(|(world, _)| world)
            .collect();
        assert_eq!(down, [world("alpha/disconnected")]);
    }

    #[test]
    fn a_world_that_the_server_connects_soon_records_up() {
        let worlds =
            ["alpha/aria", "beta/bryn"].map(|name| (world(name), WorldState::Disconnected));
        let to_connect = BTreeSet::from([world("alpha/aria")]);
        assert_eq!(
            records(&worlds, Some(&to_connect)),
            [(world("alpha/aria"), true), (world("beta/bryn"), false)]
        );
    }

    #[test]
    fn a_record_before_the_release_found_its_worlds_holds_only_the_worlds_that_are_up() {
        let worlds = [
            (world("alpha/aria"), WorldState::Disconnected),
            (world("beta/bryn"), WorldState::Connected),
        ];
        assert_eq!(records(&worlds, None), [(world("beta/bryn"), true)]);
    }
}
