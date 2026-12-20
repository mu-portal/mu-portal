//! The keys of the client: the keymap of each key context, the key sequence that waits, the name
//! of the key that runs, and the armed quit.

use mu_config::{KeyContext, Step};
use termina::event::KeyEvent;

use super::line_count;
use crate::keymap::{Keymap, Next};
use crate::registry::EntryId;

/// How long a quit that a key armed stays armed, in milliseconds. A second press of a key of
/// `client-quit` in this time quits.
const QUIT_WINDOW_MS: i64 = 2_000;

/// The form of the hint of a quit that a key armed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HintForm {
    /// The text of the alert bar.
    Bar,
    /// The short text of the one row of a screen under the minimum.
    Row,
}

/// What set the arm of a quit, which decides what cancels it. The start and the end of a catch-up
/// cancel each kind.
#[derive(Clone, Debug, PartialEq, Eq)]
enum QuitArm {
    /// A press of a key of `client-quit` at the time `since_ms`, by the name `key` of the key, the
    /// key sequence or the wheel step. It runs out after [`QUIT_WINDOW_MS`]. The next key or action
    /// that is not a quit cancels it, except `leader-start` and a key that a sequence waits for.
    Key { since_ms: i64, key: String },
    /// A run of `client-quit` with no key, by `/client-quit` or the list of commands, while lines
    /// wait to be sent. A second quit of any kind leaves. Any other submitted text or command
    /// cancels it, and another key does not, except on a screen under the minimum or during a
    /// catch-up.
    Command,
}

/// What a key did to the key sequence that waits: see [`Keys::step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stepped {
    /// The key goes on with a sequence, which now waits for its next key.
    Waits,
    /// The key ended a sequence that runs this entry.
    Runs(EntryId),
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
    /// The steps of the key sequence that waits for its next key, empty with no wait.
    waiting: Vec<Step>,
    /// The name of the key, the key sequence or the wheel step that the client handles now, or
    /// none outside of one.
    press: Option<String>,
    /// The armed quit, if any.
    quit: Option<QuitArm>,
}

impl Keys {
    /// The default keymap of each context.
    pub(crate) fn new() -> Self {
        Self {
            panes: Keymap::default(),
            modal: Keymap::modal(),
            completion: Keymap::completion(),
            arrange: Keymap::arrange(),
            waiting: Vec::new(),
            press: None,
            quit: None,
        }
    }

    /// The keymap of `context`.
    pub(crate) const fn keymap(&self, context: KeyContext) -> &Keymap {
        match context {
            KeyContext::Panes => &self.panes,
            KeyContext::Modal => &self.modal,
            KeyContext::Completion => &self.completion,
            KeyContext::Arrange => &self.arrange,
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
            Next::Run(entry) => {
                let sequence = self.panes.run_by(&self.waiting, key);
                self.press = sequence.map(ToString::to_string);
                self.waiting.clear();
                Stepped::Runs(entry)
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

    /// Arms the quit at the time `now` by a press of the key with the name `key`.
    pub(crate) fn arm_key(&mut self, now: i64, key: String) {
        self.quit = Some(QuitArm::Key { since_ms: now, key });
    }

    /// Arms the quit by a run of `client-quit` with no key.
    pub(crate) fn arm_command(&mut self) {
        self.quit = Some(QuitArm::Command);
    }

    /// Ends a quit that a key armed. A quit that a run with no key armed stays.
    pub(crate) fn disarm_key(&mut self) {
        if matches!(self.quit, Some(QuitArm::Key { .. })) {
            self.quit = None;
        }
    }

    /// Ends an armed quit of each kind.
    pub(crate) fn disarm(&mut self) {
        self.quit = None;
    }

    /// Whether the next quit leaves at once at the time `now`: a run of `client-quit` with no key
    /// armed the quit, or a key armed it less than [`QUIT_WINDOW_MS`] ago.
    pub(crate) fn armed(&self, now: i64) -> bool {
        self.armed_by_command() || self.armed_by_key(now)
    }

    /// Whether a run of `client-quit` with no key armed the quit.
    pub(crate) fn armed_by_command(&self) -> bool {
        self.quit == Some(QuitArm::Command)
    }

    /// Whether a key armed the quit less than [`QUIT_WINDOW_MS`] before `now`.
    pub(crate) fn armed_by_key(&self, now: i64) -> bool {
        self.armed_key(now).is_some()
    }

    /// The name of the key of a quit that a key armed, while it is armed.
    fn armed_key(&self, now: i64) -> Option<&str> {
        match &self.quit {
            Some(QuitArm::Key { since_ms, key }) if now - since_ms < QUIT_WINDOW_MS => Some(key),
            _ => None,
        }
    }

    /// The hint of a quit that a key armed, in `form`, while it is armed at the time `now`. `lines`
    /// is the count of the lines that wait to be sent.
    pub(crate) fn hint(&self, form: HintForm, now: i64, lines: usize) -> Option<String> {
        let key = self.armed_key(now)?;
        Some(match (lines, form) {
            (0, _) => format!("press {key} again to quit"),
            (count, HintForm::Bar) => format!(
                "{} not sent yet; press {key} again to quit and drop them",
                line_count(count)
            ),
            (count, HintForm::Row) => format!("{count} unsent; {key} again quits"),
        })
    }
}
