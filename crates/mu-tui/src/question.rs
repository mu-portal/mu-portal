//! The question of a quit: what the quit loses and the keys that answer it, for the confirm box
//! and for the short row of a small screen and of a catch-up.

use crate::keymap::{Keymap, key_names};

/// The title of the confirm box.
pub(crate) const TITLE: &str = "leave the client?";

/// The entries of the confirm context that end the client and that keep it.
pub(crate) const ANSWERS: [&str; 2] = ["modal-run", "modal-close"];

/// What a quit loses now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Losses {
    /// The count of the lines that wait to be sent, in all the worlds.
    pub(crate) lines: usize,
    /// Whether an editor holds a text that no file keeps.
    pub(crate) draft: bool,
}

impl Losses {
    /// Whether the quit loses nothing.
    pub(crate) const fn is_empty(self) -> bool {
        self.lines == 0 && !self.draft
    }

    /// The rows of the confirm box that name the losses.
    pub(crate) fn rows(self) -> Vec<String> {
        let lines = match self.lines {
            0 => None,
            1 => Some("1 line not sent yet is dropped".to_owned()),
            count => Some(format!("{count} lines not sent yet are dropped")),
        };
        let draft = self.draft.then(|| "unsaved drafts are lost".to_owned());
        lines.into_iter().chain(draft).collect()
    }

    /// The whole question in one short row, with the first key of each answer in `keymap`.
    pub(crate) fn short(self, keymap: &Keymap) -> String {
        let [yes, no] = ANSWERS.map(|name| key_names(keymap, name).next().unwrap_or_default());
        let losses = match (self.lines, self.draft) {
            (0, false) => String::new(),
            (0, true) => "unsaved draft; ".to_owned(),
            (count, false) => format!("{count} unsent; "),
            (count, true) => format!("{count} unsent, unsaved draft; "),
        };
        format!("{losses}leave? {yes} yes, {no} no")
    }
}

/// The last row of the confirm box: the first two keys of `keymap` that end the client, and the
/// first one that keeps it.
pub(crate) fn keys_row(keymap: &Keymap) -> String {
    let [run, close] = ANSWERS;
    let leaves: Vec<String> = key_names(keymap, run).take(2).collect();
    let stays = key_names(keymap, close).next().unwrap_or_default();
    format!("{} leaves, {stays} stays", leaves.join(" or "))
}
