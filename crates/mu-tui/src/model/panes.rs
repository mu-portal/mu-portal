//! The output panes of the client, by the key of each pane.

use std::collections::HashMap;
use std::sync::Arc;

use super::PaneKey;
use crate::pane::{Caps, PaneState};

/// The handle of an output pane. A [`PaneKey`] names the pane that it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PaneId(usize);

/// The handle of the pane of `main` of no world, which the model makes at its start.
pub(crate) const CLIENT_MAIN: PaneId = PaneId(0);

/// The output panes: the state of each pane, and the handle of each pane by its key. A new
/// handle comes only from [`Panes::make`], and [`CLIENT_MAIN`] is the handle of the first pane. No
/// pane goes away, so each handle names a state.
#[derive(Debug)]
pub(crate) struct Panes {
    /// The state of each pane, at the index of its handle.
    states: Vec<PaneState>,
    keys: HashMap<PaneKey, PaneId>,
}

impl Panes {
    /// The pane of `main` of no world alone.
    pub(crate) fn new() -> Self {
        Self {
            states: vec![PaneState::default()],
            keys: HashMap::from([(PaneKey::main(None), CLIENT_MAIN)]),
        }
    }

    /// The handle of the pane of `key`, or none for a pane that does not exist yet.
    pub(crate) fn id(&self, key: &PaneKey) -> Option<PaneId> {
        self.keys.get(key).copied()
    }

    /// The handle of the pane of `key`, made with `caps` if it does not exist yet.
    pub(crate) fn make(&mut self, key: &PaneKey, caps: &Arc<Caps>) -> PaneId {
        if let Some(pane) = self.keys.get(key) {
            return *pane;
        }
        let pane = PaneId(self.states.len());
        self.states.push(PaneState::with_caps(Arc::clone(caps)));
        self.keys.insert(key.clone(), pane);
        pane
    }

    /// The state of the pane of `key`, made with `caps` if it does not exist yet.
    pub(crate) fn at(&mut self, key: &PaneKey, caps: &Arc<Caps>) -> &mut PaneState {
        let pane = self.make(key, caps);
        &mut self.states[pane.0]
    }

    /// The state of the pane `id`.
    pub(crate) fn get(&self, id: PaneId) -> Option<&PaneState> {
        self.states.get(id.0)
    }

    /// The state of the pane `id`, to change.
    pub(crate) fn get_mut(&mut self, id: PaneId) -> Option<&mut PaneState> {
        self.states.get_mut(id.0)
    }

    /// The state of each pane, to change.
    pub(crate) fn states_mut(&mut self) -> impl Iterator<Item = &mut PaneState> {
        self.states.iter_mut()
    }

    /// Clears each pane whose key `wanted` takes.
    pub(crate) fn clear_where(&mut self, wanted: impl Fn(&PaneKey) -> bool) {
        for (key, pane) in &self.keys {
            if wanted(key) {
                self.states[pane.0].clear();
            }
        }
    }
}
