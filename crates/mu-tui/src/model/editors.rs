//! The editors of the client: their texts, the editor with the input focus, its completion, and
//! the holds of a send after a load of the journal.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use mu_config::layout::{BlockKind, BlockName};
use mu_model::WorldId;

use super::{Owner, PaneKey};
use crate::completion::Completion;
use crate::editor::EditorState;
use crate::pane::Caps;

/// The editors, by the key of each one.
#[derive(Debug)]
pub(crate) struct Editors {
    /// The state of each editor. The owner `Client` holds the editors while no world has the
    /// focus.
    states: HashMap<PaneKey, EditorState>,
    /// The editor that took the input focus last. [`Editors::input_in`] gives the editor of a
    /// layout that it stands for.
    input: BlockName,
    /// The ghost text and the undo steps of completion.
    completion: Completion,
    /// The editors whose next send does not go, because a load dropped text. None is for
    /// a load that ended with no current world, and holds the next send of any editor.
    holds: HashSet<Option<PaneKey>>,
}

impl Editors {
    /// The editor of the default layout, of no world, which has the input focus.
    pub(crate) fn new(caps: &Arc<Caps>) -> Self {
        let mut editors = Self {
            states: HashMap::new(),
            input: BlockName::of(BlockKind::Editor),
            completion: Completion::default(),
            holds: HashSet::new(),
        };
        let key = PaneKey::new(Owner::Client, editors.input.clone());
        editors.at(key, caps);
        editors
    }

    /// The editor of `editors`, the editors of a layout, that has the input focus: the stored one if
    /// the layout holds it, and the first one if not.
    pub(crate) fn input_in<'a>(
        &self,
        editors: impl IntoIterator<Item = &'a BlockName>,
    ) -> BlockName {
        let mut first = None;
        for block in editors {
            if *block == self.input {
                return block.clone();
            }
            first = first.or(Some(block));
        }
        first.unwrap_or(&self.input).clone()
    }

    /// Gives the input focus to the editor `next`. `now` is the editor that has it in the layout
    /// on the screen. Another editor makes the completion wrong, so it goes then.
    pub(crate) fn focus_on(&mut self, now: &BlockName, next: BlockName) {
        if next != *now {
            self.completion.edited();
        }
        self.input = next;
    }

    /// The state of the editor of `key`, or none for an editor with no state yet.
    pub(crate) fn get(&self, key: &PaneKey) -> Option<&EditorState> {
        self.states.get(key)
    }

    /// The state of the editor of `key`, made with `caps` if it does not exist yet.
    pub(crate) fn at(&mut self, key: PaneKey, caps: &Arc<Caps>) -> &mut EditorState {
        self.states
            .entry(key)
            .or_insert_with(|| EditorState::with_caps(Arc::clone(caps)))
    }

    /// Draws every editor for a terminal with `caps`.
    pub(crate) fn set_caps(&mut self, caps: &Arc<Caps>) {
        for editor in self.states.values_mut() {
            editor.set_caps(Arc::clone(caps));
        }
    }

    /// Moves each text of no world into the editor with the same name of `world`.
    pub(crate) fn give_to(&mut self, world: WorldId, caps: &Arc<Caps>) {
        let mut loose = Vec::new();
        for (key, state) in &mut self.states {
            if key.owner == Owner::Client {
                loose.push((key.block.clone(), state.text()));
                state.set_text("");
            }
        }
        for (block, text) in loose {
            if !text.is_empty() {
                // The editor of the world can already hold text. The loose text goes below it.
                self.at(PaneKey::new(Owner::of(Some(world)), block), caps)
                    .put_below(&text);
            }
        }
    }

    /// Exchanges what the editors of `from` and `to` hold, after a rename of a block. With
    /// `focused`, the keys are of the world on the screen, so the input focus goes along.
    pub(crate) fn swap(&mut self, from: &PaneKey, to: &PaneKey, focused: bool) {
        let old = self.states.remove(from);
        if let Some(mut state) = self.states.remove(to) {
            state.draft.touch();
            self.states.insert(from.clone(), state);
        }
        if let Some(mut state) = old {
            state.draft.touch();
            self.states.insert(to.clone(), state);
        }
        // A held send follows the text that it guards.
        let held = self.holds.remove(&Some(from.clone()));
        if self.holds.remove(&Some(to.clone())) {
            self.holds.insert(Some(from.clone()));
        }
        if held {
            self.holds.insert(Some(to.clone()));
        }
        if focused && self.input == from.block {
            self.input = to.block.clone();
            self.completion.edited();
        }
    }

    /// Each editor, with its key and its state.
    pub(crate) fn all(&self) -> impl Iterator<Item = (&PaneKey, &EditorState)> {
        self.states.iter()
    }

    /// Each editor of a world, with that world and its state.
    pub(crate) fn of_worlds(
        &mut self,
    ) -> impl Iterator<Item = (WorldId, &PaneKey, &mut EditorState)> {
        self.states
            .iter_mut()
            .filter_map(|(key, state)| match key.owner {
                Owner::World(world) => Some((world, key, state)),
                Owner::Client | Owner::Worlds(_) => None,
            })
    }

    /// Gives the world `to` each editor of the world `from` with its held send, after a move of
    /// that world to another id. An editor that `to` held before goes.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        let owner = Owner::World(from);
        let moved = |key: PaneKey| PaneKey::new(Owner::World(to), key.block);
        let states: Vec<_> = self
            .states
            .extract_if(|key, _| key.owner == owner)
            .collect();
        for (key, mut state) in states {
            state.draft.touch();
            self.states.insert(moved(key), state);
        }
        let of_from = |key: &Option<PaneKey>| key.as_ref().is_some_and(|key| key.owner == owner);
        let holds: Vec<_> = self.holds.extract_if(of_from).collect();
        for key in holds.into_iter().flatten() {
            self.holds.insert(Some(moved(key)));
        }
    }

    /// The completion of the editor with the input focus.
    pub(crate) const fn completion(&self) -> &Completion {
        &self.completion
    }

    /// The completion, for its steps. [`Completion`] holds their rules.
    pub(crate) const fn completion_mut(&mut self) -> &mut Completion {
        &mut self.completion
    }

    /// Holds the next send of `editor`, or with none the next send of any editor.
    pub(crate) fn hold(&mut self, editor: Option<PaneKey>) {
        self.holds.insert(editor);
    }

    /// Takes the holds that a send of `editor` answers: its own, and the one of any editor.
    /// `true` if there was one, so the send does not go. Both go, so one send answers both.
    #[must_use]
    pub(crate) fn take_hold(&mut self, editor: PaneKey) -> bool {
        self.holds.remove(&Some(editor)) | self.holds.remove(&None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_send_follows_its_renamed_editor() {
        let mut editors = Editors::new(&Arc::default());
        let key = |name| PaneKey::new(Owner::of(None), BlockName::new(name).expect("a name"));
        let (input, say) = (key("input"), key("say"));
        editors.hold(Some(input.clone()));
        editors.swap(&input, &say, true);
        assert!(!editors.take_hold(input));
        assert!(editors.take_hold(say));
    }

    #[test]
    fn a_held_send_follows_its_world_to_another_id() {
        let mut editors = Editors::new(&Arc::default());
        let [from, to] = ["01ARZ3NDEKTSV4RRFFQ69G5FAV", "01BX5ZZKBKACTAV9WEVGEMMVRZ"]
            .map(|text| WorldId::parse(text).expect("an id"));
        let key = |world| PaneKey::new(Owner::World(world), BlockName::of(BlockKind::Editor));
        editors.hold(Some(key(from)));
        editors.move_world(from, to);
        assert!(!editors.take_hold(key(from)));
        assert!(editors.take_hold(key(to)));
    }
}
