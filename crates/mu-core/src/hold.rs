//! The hold of a server that waits for a restore of its journal, and the turn of the one restore
//! that runs.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// The worlds can connect. This state is the last one.
    Released,
    /// The server waits for a restore.
    Waiting,
    /// One restore has the turn.
    Restoring,
}

/// Whether the worlds are held for a restore. The portal and each session share it.
#[derive(Debug)]
pub(crate) struct Hold(Mutex<State>);

/// A restore that gets no turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum NoTurn {
    /// The server started with no wait for a restore, or it released its worlds.
    #[error("the server does not wait for a restore")]
    NotWaiting,
    /// Another restore has the turn.
    #[error("another restore of the journal runs")]
    Busy,
}

/// The turn of the one restore that runs. A drop before the release makes the server wait for
/// another restore.
#[derive(Debug)]
#[must_use = "the drop ends the turn"]
pub struct RestoreTurn(Arc<Hold>);

impl Hold {
    /// A hold that waits for a restore if `waits` is set, and else holds nothing.
    pub(crate) fn new(waits: bool) -> Self {
        Self(Mutex::new(if waits {
            State::Waiting
        } else {
            State::Released
        }))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether no world can connect yet.
    pub(crate) fn is_held(&self) -> bool {
        *self.lock() != State::Released
    }

    /// Takes the turn of the restore.
    pub(crate) fn take(self: &Arc<Self>) -> Result<RestoreTurn, NoTurn> {
        let mut state = self.lock();
        match *state {
            State::Released => Err(NoTurn::NotWaiting),
            State::Restoring => Err(NoTurn::Busy),
            State::Waiting => {
                *state = State::Restoring;
                Ok(RestoreTurn(Arc::clone(self)))
            }
        }
    }

    /// Ends the hold for good, and gives whether there was one.
    pub(crate) fn release(&self) -> bool {
        std::mem::replace(&mut *self.lock(), State::Released) != State::Released
    }
}

impl Drop for RestoreTurn {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        if *state == State::Restoring {
            *state = State::Waiting;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_restore_has_the_turn() {
        let hold = Arc::new(Hold::new(true));
        let turn = hold.take().unwrap();
        assert_eq!(hold.take().unwrap_err(), NoTurn::Busy);
        assert!(hold.is_held());
        drop(turn);
    }

    #[test]
    fn a_released_hold_gives_no_turn() {
        let never = Arc::new(Hold::new(false));
        assert!(!never.is_held());
        assert_eq!(never.take().unwrap_err(), NoTurn::NotWaiting);
        assert!(!never.release());
        let released = Arc::new(Hold::new(true));
        assert!(released.release());
        assert_eq!(released.take().unwrap_err(), NoTurn::NotWaiting);
    }

    #[test]
    fn a_dropped_turn_waits_again() {
        let hold = Arc::new(Hold::new(true));
        drop(hold.take().unwrap());
        assert!(hold.is_held());
        assert!(hold.take().is_ok());
    }

    #[test]
    fn a_turn_that_drops_after_the_release() {
        let hold = Arc::new(Hold::new(true));
        let turn = hold.take().unwrap();
        assert!(hold.release());
        drop(turn);
        assert!(!hold.is_held());
    }
}
