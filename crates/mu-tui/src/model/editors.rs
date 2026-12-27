//! The editors of the client: their texts, the editor with the input focus, its completion, and
//! the holds of a send after a load of the journal.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use mu_config::layout::{BlockKind, BlockName};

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
    pub(crate) fn give_to(&mut self, world: &str, caps: &Arc<Caps>) {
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
                let own = self.at(PaneKey::new(Owner::of(Some(world)), block), caps);
                let kept = own.text();
                if kept.is_empty() {
                    own.set_text(&text);
                } else {
                    own.set_text(&format!("{kept}\n{text}"));
                }
            }
        }
    }

    /// Exchanges what the editors of `from` and `to` hold, after a rename of a block. With
    /// `focused`, the keys are of the world on the screen, so the input focus goes along.
    pub(crate) fn swap(&mut self, from: &PaneKey, to: &PaneKey, focused: bool) {
        let old = self.states.remove(from);
        if let Some(state) = self.states.remove(to) {
            self.states.insert(from.clone(), state);
        }
        if let Some(state) = old {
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
}
