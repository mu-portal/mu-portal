//! The output panes of the client: what each pane shows of the lines that the core holds.

use std::collections::HashMap;
use std::sync::Arc;

use mu_config::theme::Theme;
use mu_model::{Core, NewLines, PaneId, PaneInfo};

use crate::pane::{Caps, PaneState};
use crate::pictures::Pictures;
use crate::window::{Look, Source};

/// An output pane.
#[derive(Debug)]
struct Pane {
    state: PaneState,
}

/// The state of each output pane, by the id of the pane.
#[derive(Debug, Default)]
pub(crate) struct Panes {
    panes: HashMap<PaneId, Pane>,
}

/// What each pane needs to draw a line.
fn look(theme: &Arc<Theme>, caps: &Caps) -> Look {
    Look {
        theme: Arc::clone(theme),
        truecolor: caps.truecolor,
    }
}

impl Panes {
    /// Takes the numbers and the unfinished line of the pane `info` from `core`. A new pane gets
    /// its state. The window of the pane then copies a line when it draws it.
    pub(crate) fn follow(
        &mut self,
        core: &Core,
        info: &PaneInfo,
        theme: &Arc<Theme>,
        caps: &Arc<Caps>,
        pictures: &Arc<Pictures>,
    ) {
        let id = info.id;
        let pane = self.panes.entry(id).or_insert_with(|| {
            let core = core.clone();
            let source = Source::new(move |before, count| core.lines(id, before, count));
            let look = look(theme, caps);
            let mut state = PaneState::of(source, look, Arc::clone(caps));
            state.set_pictures(Arc::clone(pictures));
            Pane { state }
        });
        let state = &mut pane.state;
        let oldest = info.bounds.oldest;
        // A pane that lost each line that it held starts again at the bottom.
        if oldest > state.first().0 && oldest >= state.end().0 {
            state.clear(oldest);
        }
        let end = info.bounds.newest.map_or(oldest, |newest| newest + 1);
        state.set_bounds(oldest, end);
        state.set_unfinished(core.lines(id, None, 1).unfinished.as_ref());
    }

    /// Drops the state of each pane that `keep` refuses, such as a pane of a tab that the core
    /// dropped.
    pub(crate) fn retain(&mut self, keep: impl Fn(PaneId) -> bool) {
        self.panes.retain(|id, _| keep(*id));
    }

    /// Adds `new`, the lines that directly follow the last known line of their pane.
    pub(crate) fn append(&mut self, new: NewLines) {
        if let Some(pane) = self.panes.get_mut(&new.pane) {
            pane.state.append(new.oldest, new.lines);
        }
    }

    /// The state of the pane `id`.
    pub(crate) fn get(&self, id: PaneId) -> Option<&PaneState> {
        self.panes.get(&id).map(|pane| &pane.state)
    }

    /// The state of the pane `id`, to change.
    pub(crate) fn get_mut(&mut self, id: PaneId) -> Option<&mut PaneState> {
        self.panes.get_mut(&id).map(|pane| &mut pane.state)
    }

    /// Draws each image line with `pictures`.
    pub(crate) fn set_pictures(&mut self, pictures: &Arc<Pictures>) {
        for pane in self.panes.values_mut() {
            pane.state.set_pictures(Arc::clone(pictures));
        }
    }

    /// Draws each pane with `theme` for a terminal with `caps`.
    pub(crate) fn draw_with(&mut self, theme: &Arc<Theme>, caps: &Arc<Caps>) {
        for pane in self.panes.values_mut() {
            pane.state.set_caps(Arc::clone(caps));
            pane.state.set_look(look(theme, caps));
        }
    }
}
