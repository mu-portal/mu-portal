//! The keys of the client: the keymap of each key context, the key sequence that waits, and the
//! name of the key that runs.

use mu_config::{KeyContext, Step};
use termina::event::KeyEvent;

use crate::keymap::{Bound, Keymap, Next};

/// What a key did to the key sequence that waits: see [`Keys::step`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stepped {
    /// The key goes on with a sequence, which now waits for its next key.
    Waits,
    /// The key ended a sequence that runs this entry with this argument.
    Runs(Bound),
    /// The key is no next key of the sequence that waited, so that wait ended.
    Ended,
    /// No sequence waited, and the key starts none.
    Single,
}

/// The keymaps, and the state between two keys.
#[derive(Debug)]
pub(crate) struct Keys {
    /// The keymap of the panes, with no modal open.
    panes: Keymap,
    /// The keymap of the modal context, which applies while a modal is open.
    modal: Keymap,
    /// The keymap of the completion context, which applies while the completion menu is open.
    completion: Keymap,
    /// The keymap of the arrange context, which applies while arrange mode is on.
    arrange: Keymap,
    /// The keymap of the confirm context, which applies while a quit waits for its answer.
    confirm: Keymap,
    /// The steps of the key sequence that waits for its next key, empty with no wait.
    waiting: Vec<Step>,
    /// The name of the key, the key sequence or the wheel step that the client handles now, or
    /// none outside of one.
    press: Option<String>,
}

impl Keys {
    /// The default keymap of each context.
    pub(crate) fn new() -> Self {
        Self {
            panes: Keymap::default(),
            modal: Keymap::modal(),
            completion: Keymap::completion(),
            arrange: Keymap::arrange(),
            confirm: Keymap::default_of(KeyContext::Confirm),
            waiting: Vec::new(),
            press: None,
        }
    }

    /// The keymap of `context`.
    pub(crate) const fn keymap(&self, context: KeyContext) -> &Keymap {
        match context {
            KeyContext::Panes => &self.panes,
            KeyContext::Modal => &self.modal,
            KeyContext::Completion => &self.completion,
            KeyContext::Arrange => &self.arrange,
            KeyContext::Confirm => &self.confirm,
        }
    }

    /// Takes `keymap` as the keymap of `context`. A new keymap of the panes ends the wait of a key
    /// sequence, because the steps that wait belong to the old one.
    pub(crate) fn set_keymap(&mut self, context: KeyContext, keymap: Keymap) {
        let held = match context {
            KeyContext::Panes => &mut self.panes,
            KeyContext::Modal => &mut self.modal,
            KeyContext::Completion => &mut self.completion,
            KeyContext::Arrange => &mut self.arrange,
            KeyContext::Confirm => &mut self.confirm,
        };
        *held = keymap;
        if context == KeyContext::Panes {
            self.end_sequence();
        }
    }

    /// Starts to handle the key or the wheel step `name`, or an input with no name. [`Self::end`]
    /// ends it.
    pub(crate) fn begin(&mut self, name: Option<String>) {
        self.press = name;
    }

    /// Ends the handling of an input, so no later message runs with the name of its key.
    pub(crate) fn end(&mut self) {
        self.press = None;
    }

    /// Takes the name of the input that the client handles now. Only the first entry of the input
    /// gets it, so an entry that a modal runs, such as `client-quit` from the list of commands,
    /// runs with no key.
    pub(crate) fn take_press(&mut self) -> Option<String> {
        self.press.take()
    }

    /// The steps of the key sequence that waits for its next key, empty with no wait.
    pub(crate) fn waiting(&self) -> &[Step] {
        &self.waiting
    }

    /// Takes `key` as a step of the sequences of the panes. After the last key of a sequence,
    /// [`Self::take_press`] gives the name of the sequence.
    pub(crate) fn step(&mut self, key: &KeyEvent) -> Stepped {
        match self.panes.next(&self.waiting, key) {
            Next::Wait(step) => {
                self.waiting.push(step);
                Stepped::Waits
            }
            Next::Run(bound) => {
                let sequence = self.panes.run_by(&self.waiting, key);
                self.press = sequence.map(ToString::to_string);
                self.waiting.clear();
                Stepped::Runs(bound)
            }
            Next::Stop if self.waiting.is_empty() => Stepped::Single,
            Next::Stop => {
                self.waiting.clear();
                Stepped::Ended
            }
        }
    }

    /// Waits for the key after the leader, in place of a sequence that waits.
    pub(crate) fn lead(&mut self) {
        self.waiting = vec![Step::Leader];
    }

    /// Ends the wait of a key sequence.
    pub(crate) fn end_sequence(&mut self) {
        self.waiting.clear();
    }
}
