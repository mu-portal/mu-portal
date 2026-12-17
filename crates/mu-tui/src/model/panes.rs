//! The output panes of the client: the lines of each pane, and what each pane shows of them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mu_config::theme::Theme;
use mu_model::{Bounds, LineKind, Owner, PaneId, PaneKey, StyledText};

use crate::pane::{Caps, PaneState};
use crate::window::{Look, Source};

/// The output panes: their lines, and the state of each pane by its id.
#[derive(Debug)]
pub(crate) struct Panes {
    lines: Arc<Mutex<mu_model::Panes>>,
    states: HashMap<PaneId, PaneState>,
}

/// What each pane needs to draw a line.
fn look(key: &PaneKey, theme: &Arc<Theme>, caps: &Caps) -> Look {
    Look {
        theme: Arc::clone(theme),
        truecolor: caps.truecolor,
        all_worlds: key.owner == Owner::All,
    }
}

/// One past the newest line of `bounds`.
fn end(bounds: Bounds) -> u64 {
    bounds.newest.map_or(bounds.oldest, |newest| newest + 1)
}

impl Panes {
    /// The pane of `main` of no world alone.
    pub(crate) fn new(theme: &Arc<Theme>, caps: &Arc<Caps>) -> Self {
        let mut panes = Self {
            lines: Arc::new(Mutex::new(mu_model::Panes::new())),
            states: HashMap::new(),
        };
        panes.make(&PaneKey::main(None), theme, caps);
        panes
    }

    fn lines(&self) -> MutexGuard<'_, mu_model::Panes> {
        self.lines.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The id of the pane of `key`, or none for a pane that does not exist yet.
    pub(crate) fn id(&self, key: &PaneKey) -> Option<PaneId> {
        self.lines().id(key)
    }

    /// The id of the pane of `key`, which this makes if it does not exist yet.
    pub(crate) fn make(&mut self, key: &PaneKey, theme: &Arc<Theme>, caps: &Arc<Caps>) -> PaneId {
        let id = self.lines().make(key);
        self.states.entry(id).or_insert_with(|| {
            let lines = Arc::clone(&self.lines);
            let source = Source::new(move |before, count| {
                let lines = lines.lock().unwrap_or_else(PoisonError::into_inner);
                lines.page(id, before, count)
            });
            PaneState::of(source, look(key, theme, caps), Arc::clone(caps))
        });
        id
    }

    /// Adds a line of `owner` at the bottom of the pane `id`.
    pub(crate) fn push(&mut self, id: PaneId, owner: &Owner, kind: LineKind, text: &StyledText) {
        let mut lines = self.lines();
        let line = lines.push(id, owner, kind, text);
        let oldest = lines.bounds(id).map(|bounds| bounds.oldest);
        drop(lines);
        if let (Some(state), Some(line), Some(oldest)) = (self.states.get_mut(&id), line, oldest) {
            state.append(oldest, vec![line]);
        }
    }

    /// Shows `text` as the unfinished line of the pane `id`.
    pub(crate) fn set_unfinished(&mut self, id: PaneId, text: &StyledText) {
        self.lines().set_unfinished(id, text);
        if let Some(state) = self.states.get_mut(&id) {
            state.set_unfinished(Some(text));
        }
    }

    /// The state of the pane `id`.
    pub(crate) fn get(&self, id: PaneId) -> Option<&PaneState> {
        self.states.get(&id)
    }

    /// The state of the pane `id`, to change.
    pub(crate) fn get_mut(&mut self, id: PaneId) -> Option<&mut PaneState> {
        self.states.get_mut(&id)
    }

    /// Draws each pane with `theme` for a terminal with `caps`.
    pub(crate) fn draw_with(&mut self, theme: &Arc<Theme>, caps: &Arc<Caps>) {
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        let looks: Vec<(PaneId, Look)> = lines
            .iter()
            .map(|(id, key, _)| (id, look(key, theme, caps)))
            .collect();
        drop(lines);
        for (id, look) in looks {
            if let Some(state) = self.states.get_mut(&id) {
                state.set_caps(Arc::clone(caps));
                state.set_look(look);
            }
        }
    }

    /// Clears each pane whose key `wanted` takes.
    pub(crate) fn clear_where(&mut self, wanted: impl Fn(&PaneKey) -> bool) {
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        for id in lines.clear_where(wanted) {
            if let (Some(state), Some(bounds)) = (self.states.get_mut(&id), lines.bounds(id)) {
                state.clear(end(bounds));
            }
        }
    }
}
