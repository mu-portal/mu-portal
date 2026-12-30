//! The drafts of the editors: which draft an editor has, which text is its draft, and when the
//! client saves it. The core holds the file.

use std::time::Duration;

use mu_config::layout::BlockKind;
use mu_model::{Draft, DraftAsk, DraftId, DraftReply};

use crate::editor::EditorState;
use crate::model::{Model, Owner, PaneKey, TickWait};
use crate::update::{Effect, Timer};

/// The pause between a change of a text and its save, so a person who types causes at most one
/// save in this time.
const SAVE_PAUSE: Duration = Duration::from_secs(1);

/// What the client knows about the draft of one editor. It moves with the text of the editor.
#[derive(Clone, Debug, Default)]
pub(crate) struct EditorDraft {
    id: Known,
    /// The text that the client gave the core last, or none after an empty one.
    saved: Option<Saved>,
    /// The walk through the input history that the editor shows.
    walk: Option<Walk>,
    /// Whether the text, the world or the name can differ since the last message.
    touched: bool,
}

/// Whether the client knows the draft of an editor.
#[derive(Clone, Debug, Default)]
enum Known {
    /// The client did not ask the core yet.
    #[default]
    No,
    /// The client asked for the draft of the editor that had the key `of`.
    Asked { ask: DraftAsk, of: PaneKey },
    /// The id of the draft, or none if the next save makes a draft.
    Yes(Option<DraftId>),
}

/// The world, the name and the text of a save.
#[derive(Clone, Debug)]
struct Saved {
    key: PaneKey,
    text: String,
}

/// A walk through the input history in one editor.
#[derive(Clone, Debug)]
struct Walk {
    /// The text that the walk started with. The walk ends when it comes back.
    start: String,
    /// The draft while the entry has no edit.
    kept: String,
    /// The entry that the editor shows, or none after an edit of it.
    entry: Option<String>,
}

impl EditorDraft {
    /// Notes that the text, the world or the name of the editor can change now.
    pub(crate) const fn touch(&mut self) {
        self.touched = true;
    }

    /// Notes a new text that is no entry of the input history.
    pub(crate) fn set(&mut self) {
        self.touched = true;
        self.walk = None;
    }

    const fn is_known(&self) -> bool {
        matches!(self.id, Known::Yes(_))
    }

    /// Whether the save of `text` for the editor `key` changes the file.
    fn needs_save(&self, key: &PaneKey, text: &str) -> bool {
        match &self.saved {
            None => !text.is_empty(),
            Some(saved) => saved.text != text || saved.key != *key,
        }
    }
}

impl EditorState {
    /// Puts the entry `text` of the input history in the editor, with the cursor at the end. The
    /// draft stays, until an edit of the entry. If `text` is the text that the walk started with,
    /// it is the draft again.
    pub(crate) fn set_entry(&mut self, text: &str) {
        let kept = self.draft_text();
        let walk = self.draft.walk.take();
        let start = walk.map_or_else(|| self.text(), |walk| walk.start);
        self.set_text(text);
        if text != start {
            self.draft.walk = Some(Walk {
                start,
                kept,
                entry: Some(text.to_owned()),
            });
        }
    }

    /// Whether the editor shows an entry of the input history that has no edit.
    fn shows_entry(&self) -> bool {
        let entry = self
            .draft
            .walk
            .as_ref()
            .and_then(|walk| walk.entry.as_ref());
        entry.is_some_and(|entry| *entry == self.text())
    }

    /// The text that the client saves for the editor.
    fn draft_text(&self) -> String {
        match &self.draft.walk {
            Some(walk) if self.shows_entry() => walk.kept.clone(),
            _ => self.text(),
        }
    }

    /// Takes `found`, the draft of the editor that had the key `of`, or none. The draft goes above
    /// the text of the editor. An entry of the input history stays on the screen, and the
    /// draft stays in the file for a later start.
    fn take_draft(&mut self, found: Option<Draft>, of: PaneKey) {
        self.draft.touch();
        self.draft.id = Known::Yes(None);
        let Some(draft) = found else { return };
        if self.shows_entry() {
            return;
        }
        let typed = self.text();
        self.set_text(&draft.text);
        self.put_below(&typed);
        self.draft.id = Known::Yes(Some(draft.id));
        self.draft.saved = Some(Saved {
            key: of,
            text: draft.text,
        });
    }

    /// Whether the save of the editor `key` has to wait for the pause. `None` if it needs no save.
    /// An edited entry is the draft from now on.
    fn next_save(&mut self, key: &PaneKey) -> Option<Save> {
        if !self.shows_entry()
            && let Some(walk) = &mut self.draft.walk
        {
            walk.entry = None;
        }
        let text = self.draft_text();
        if !self.draft.is_known() || !self.draft.needs_save(key, &text) {
            return None;
        }
        Some(if text.is_empty() {
            Save::Now
        } else {
            Save::AfterPause
        })
    }
}

/// When a save starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Save {
    /// The editor is empty, so its draft ends with no wait.
    Now,
    AfterPause,
}

impl Model {
    /// Asks for the draft of each new editor of a world, takes the answers of the core, and removes
    /// the draft of each editor that became empty. Gives the pause before a save if an editor needs
    /// one and no pause runs.
    pub(crate) fn follow_drafts(&mut self) -> Option<Effect> {
        self.ask_drafts();
        self.take_drafts();
        let mut waits = false;
        let mut ends = false;
        for (_, key, state) in self.editors.of_worlds() {
            if std::mem::take(&mut state.draft.touched) {
                match state.next_save(key) {
                    Some(Save::Now) => ends = true,
                    Some(Save::AfterPause) => waits = true,
                    None => {}
                }
            }
        }
        if ends {
            self.save_where(|state| state.draft.is_known() && state.draft_text().is_empty());
        }
        if !waits || self.saving == TickWait::Waiting {
            return None;
        }
        self.saving = TickWait::Waiting;
        Some(Effect::Wait {
            after: SAVE_PAUSE,
            then: Timer::Drafts,
        })
    }

    /// Saves each editor whose draft the client knows, if it differs from its last save.
    pub(crate) fn save_drafts(&mut self) {
        self.save_where(|state| state.draft.is_known());
    }

    /// Saves each editor of a world at the end of the client, and runs the saves that failed one more
    /// time. A text whose draft did not come yet becomes a draft of its own.
    pub(crate) fn save_last_drafts(&mut self) {
        self.save_where(|_| true);
        self.core().flush_drafts();
    }

    fn ask_drafts(&mut self) {
        if let Some(world) = self.seen.focus {
            for block in self.seen.layout.layout.names_of(BlockKind::Editor) {
                let key = PaneKey::new(Owner::World(world), block.clone());
                self.editors.at(key, &self.caps);
            }
        }
        let core = self.core().clone();
        for (world, key, state) in self.editors.of_worlds() {
            if matches!(state.draft.id, Known::No) {
                state.draft.id = Known::Asked {
                    ask: core.ask_draft(world, key.block.clone()),
                    of: key.clone(),
                };
            }
        }
    }

    fn take_drafts(&mut self) {
        let focus = PaneKey::new(Owner::of(self.seen.focus), self.input_block());
        for reply in self.core().take_drafts() {
            let DraftReply::Found { ask: found, draft } = reply else {
                continue;
            };
            let asked = self.editors.of_worlds().find_map(|(_, key, state)| {
                let Known::Asked { ask, of } = &state.draft.id else {
                    return None;
                };
                let of = (*ask == found).then(|| of.clone())?;
                Some((*key == focus, state, of))
            });
            // The editor can be gone, after its world got the id of another one.
            let Some((has_input, state, of)) = asked else {
                continue;
            };
            let comes = draft.is_some();
            state.take_draft(draft, of);
            if comes && has_input {
                self.editors.completion_mut().edited();
            }
        }
    }

    /// Saves each editor of a world for which `which` is true and whose draft differs from its last
    /// save.
    fn save_where(&mut self, which: impl Fn(&EditorState) -> bool) {
        let core = self.core().clone();
        for (world, key, state) in self.editors.of_worlds() {
            let text = state.draft_text();
            if !which(state) || !state.draft.needs_save(key, &text) {
                continue;
            }
            let id = match state.draft.id {
                Known::Yes(id) => id,
                Known::No | Known::Asked { .. } => None,
            };
            let id = core.save_draft(id, world, key.block.clone(), text.clone());
            state.draft.id = Known::Yes(id);
            state.draft.saved = (!text.is_empty()).then(|| Saved {
                key: key.clone(),
                text,
            });
        }
    }
}
