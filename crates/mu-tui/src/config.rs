//! How the client applies the part of its configuration that only this client knows: the keys and
//! the theme. It also leaves the edits that the screen cannot show.

use std::collections::BTreeMap;

use mu_config::KeyContext;
use mu_config::theme::Theme;

use crate::keymap::{Keymap, first_key};
use crate::model::{Ended, Level, Model};
use crate::question::ANSWERS;

/// The entries that leave arrange mode.
const LEAVES: [&str; 3] = ["arrange-save", "arrange-cancel", "client-quit"];

/// Why `keymap` cannot be the keymap of `context`, or none. It refuses an arrange keymap in which
/// no key and no wheel step leaves the mode, and a confirm keymap with no key for one of the two
/// answers.
fn refusal(context: KeyContext, keymap: &Keymap) -> Option<String> {
    let is_bound = |name: &&'static str| first_key(keymap, name).is_some();
    match context {
        KeyContext::Arrange if !LEAVES.iter().any(is_bound) => Some(format!(
            "keys.arrange binds no key to {}, {} or {}, so arrange mode uses its default keys",
            LEAVES[0], LEAVES[1], LEAVES[2]
        )),
        KeyContext::Confirm if !ANSWERS.iter().all(is_bound) => Some(format!(
            "keys.confirm binds no key to {} or no key to {}, so the box of a quit uses its \
             default keys",
            ANSWERS[0], ANSWERS[1]
        )),
        _ => None,
    }
}

impl Model {
    /// Applies the keys and the theme of the configuration of the core:
    ///
    /// - The keymap of each key context takes its bindings if they pass
    ///   [`mu_config::check_keys`]. Else that keymap stays, and a notice names the bad binding.
    ///   The keymap of the panes first loses each default that clashes with a shadowed key.
    /// - A keymap that [`refusal`] refuses gives place to the default keys of its context, and a
    ///   warning names the table and the entries.
    /// - The theme takes its theme if [`Theme::from_reply`] reads it. Else the theme stays, and a
    ///   notice names the bad field.
    ///
    /// Each pane then draws its lines again, with the kinds of time divider of the configuration.
    pub(crate) fn configure(&mut self) {
        let mut errors = Vec::new();
        let mut refused = Vec::new();
        let configuration = &self.seen.configuration;
        self.keys.end_sequence();
        let mut shadowed = Vec::new();
        for key in &configuration.shadowed_keys {
            match mu_config::KeySequence::parse(key) {
                Ok(sequence) => shadowed.push(sequence),
                Err(error) => errors.push(format!(
                    "the server sent the bad shadowed key {key}: {}",
                    error.reason
                )),
            }
        }
        for context in KeyContext::ALL {
            let keys: BTreeMap<String, String> = configuration
                .bindings
                .iter()
                .filter(|binding| binding.context == context)
                .map(|binding| (binding.key.clone(), binding.entry.clone()))
                .collect();
            match mu_config::check_keys(context, &keys) {
                Ok(bindings) => {
                    let shadowed = if context == KeyContext::Panes {
                        shadowed.as_slice()
                    } else {
                        &[]
                    };
                    let keymap = Keymap::with_bindings(context, shadowed, &bindings);
                    let why = refusal(context, &keymap);
                    let keymap = why.as_ref().map_or(keymap, |_| Keymap::default_of(context));
                    self.keys.set_keymap(context, keymap);
                    refused.extend(why);
                }
                Err(error) => errors.push(format!(
                    "the server sent the bad binding {}: {error}",
                    context.path(&error.key)
                )),
            }
        }
        match Theme::from_reply(&configuration.theme) {
            Ok(theme) => self.set_theme(theme),
            Err((path, error)) => {
                errors.push(format!(
                    "the server sent the bad theme field {path}: {error}"
                ));
            }
        }
        self.draw_panes();
        for error in errors {
            self.say(Level::Error, &error, true);
        }
        for why in refused {
            self.say(Level::Warning, &why, true);
        }
    }

    /// Leaves what a screen under the minimum cannot show, as [`Self::leave_edits`] says, and puts
    /// back the layout from before the edit, or the one of the last save while the edit ran.
    /// [`Model::grow`] says what ended.
    pub(crate) fn shrink(&mut self) {
        let ended = self.leave_edits();
        self.edits.keep_ended_small(ended);
        self.end_edit(false);
    }

    /// Leaves each edit on the screen: the modal, arrange mode, a drag, a press on a world tab, a
    /// selection under way and the steps of a key sequence. The result is what ended.
    pub(crate) fn leave_edits(&mut self) -> Ended {
        self.modal = None;
        let ended = self.edits.end();
        self.edits.take_pressed_tab();
        if let Some(state) = self
            .edits
            .take_pressed_pane()
            .and_then(|pane| self.panes.get_mut(pane))
        {
            state.clear_selection();
        }
        self.keys.end_sequence();
        ended
    }

    /// At the first frame that is big enough again, says which edit the small screen ended.
    pub(crate) fn grow(&mut self) {
        let why = "the screen was too small";
        match self.edits.take_ended_small() {
            Ended::Arrange => self.say(
                Level::Info,
                &format!("{why}, so arrange mode ended with no save"),
                true,
            ),
            Ended::Drag => self.say(
                Level::Info,
                &format!("{why}, so the drag ended with no save"),
                false,
            ),
            Ended::Nothing => {}
        }
    }
}
