//! How the client applies the part of its configuration that only this client knows: the keys and
//! the theme. It also leaves the edits that the screen cannot show.

use std::collections::BTreeMap;

use mu_config::KeyContext;
use mu_config::theme::Theme;

use crate::keymap::Keymap;
use crate::model::{Ended, Level, Model};
use crate::registry::EntryId;

/// The entries that leave arrange mode.
const LEAVES: [&str; 3] = ["arrange-save", "arrange-cancel", "client-quit"];

/// True if a key or a wheel step of `keymap` runs an entry that leaves arrange mode.
fn leaves(keymap: &Keymap) -> bool {
    LEAVES
        .iter()
        .filter_map(|name| EntryId::named(name))
        .any(|entry| !keymap.keys_of(entry).is_empty() || !keymap.wheel_of(entry).is_empty())
}

/// The warning of an arrange keymap that no key and no wheel step leaves.
fn no_leave_key() -> String {
    format!(
        "keys.arrange binds no key to {}, {} or {}, so arrange mode uses its default keys",
        LEAVES[0], LEAVES[1], LEAVES[2]
    )
}

impl Model {
    /// Applies the keys and the theme of the configuration of the core:
    ///
    /// - The keymap of each key context takes its bindings if they pass
    ///   [`mu_config::check_keys`]. Else that keymap stays, and a notice names the bad binding.
    ///   The keymap of the panes first loses each default that clashes with a shadowed key.
    /// - If no key and no wheel step of the arrange keymap runs an entry that leaves the mode,
    ///   arrange mode takes its default keys, and a warning names the table and the entries.
    /// - The theme takes its theme if [`Theme::from_reply`] reads it. Else the theme stays, and a
    ///   notice names the bad field.
    ///
    /// Each pane then draws its lines again, with the kinds of time divider of the configuration.
    pub(crate) fn configure(&mut self) {
        let mut errors = Vec::new();
        let mut refused = false;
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
        for context in [
            KeyContext::Panes,
            KeyContext::Modal,
            KeyContext::Completion,
            KeyContext::Arrange,
        ] {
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
                    if context == KeyContext::Arrange && !leaves(&keymap) {
                        self.keys.set_keymap(context, Keymap::arrange());
                        refused = true;
                    } else {
                        self.keys.set_keymap(context, keymap);
                    }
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
        if refused {
            self.say(Level::Warning, &no_leave_key(), true);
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
