//! The drafts of the editors: the asks of the client, the answers that wait for it, the writes
//! that run, and the warnings.

use std::collections::HashSet;

use mu_client::WorldId;
use mu_config::layout::BlockName;
use mu_drafts::DraftId;

use crate::edge::{AlertId, DraftAsk, FoundDraft, Level, StatePart};
use crate::input::{DraftAnswer, DraftStep, Effect};
use crate::state::State;

/// The most bytes of a draft.
pub const DRAFT_MAX: usize = 1024 * 1024;

/// The drafts of one client.
#[derive(Debug, Default)]
pub(crate) struct Drafts {
    /// Whether the program gave a place for the drafts.
    has_file: bool,
    /// The number of the last ask.
    asked: u64,
    /// The answers that the client did not take yet, oldest first.
    found: Vec<FoundDraft>,
    /// The count of the writes that run.
    waiting: usize,
    /// Whether a step of the file failed and no write changed the file after it, so the person
    /// knows of it.
    failed: bool,
    /// The warning of a write that failed. It goes when a write changes the file and no failed write
    /// is left.
    warning: Option<AlertId>,
    /// The editors whose text is over the limit, so the person knows of each one.
    too_large: HashSet<(WorldId, BlockName)>,
}

impl Drafts {
    /// The drafts of a client that has a file for them if `has_file` is true.
    pub(crate) fn new(has_file: bool) -> Self {
        Self {
            has_file,
            ..Self::default()
        }
    }

    /// The count of the answers that wait for the client.
    pub(crate) const fn found(&self) -> usize {
        self.found.len()
    }

    /// The count of the writes that run.
    pub(crate) const fn waiting(&self) -> usize {
        self.waiting
    }

    /// Takes out the answers, oldest first.
    pub(crate) fn take(&mut self) -> Vec<FoundDraft> {
        std::mem::take(&mut self.found)
    }
}

impl State {
    /// Asks for the newest free draft of `editor` of `world`. The client asks for each new editor,
    /// so the person does not know yet of a text over the limit in it.
    pub(crate) fn ask_draft(&mut self, world: WorldId, editor: BlockName) -> DraftAsk {
        self.drafts.asked += 1;
        let ask = DraftAsk(self.drafts.asked);
        if self.drafts.has_file {
            let world = self.session.moved(world);
            self.drafts.too_large.remove(&(world, editor.clone()));
            self.draft_step(DraftStep::Take { ask, world, editor });
        } else {
            self.drafts.found.push(FoundDraft { ask, draft: None });
        }
        ask
    }

    /// Saves `text` as the draft `id` of `editor` of `world`, or as a new draft. Gives the id of
    /// the draft that the file then holds.
    pub(crate) fn save_draft(
        &mut self,
        id: Option<DraftId>,
        world: WorldId,
        editor: BlockName,
        text: String,
    ) -> Option<DraftId> {
        if !self.drafts.has_file {
            return None;
        }
        let world = self.session.moved(world);
        let place = (world, editor);
        if text.len() > DRAFT_MAX {
            let warning = too_large(&place.1);
            if self.drafts.too_large.insert(place) {
                self.notice(Level::Warning, &warning);
            }
            return id;
        }
        self.drafts.too_large.remove(&place);
        if text.is_empty() {
            if let Some(id) = id {
                self.draft_write(DraftStep::End { id });
            }
            return None;
        }
        let id = id.unwrap_or_else(DraftId::generate);
        let (world, editor) = place;
        self.draft_write(DraftStep::Put {
            id,
            world,
            editor,
            text,
            changed_ms: self.now,
        });
        Some(id)
    }

    /// Runs each write that failed one more time.
    pub(crate) fn flush_drafts(&mut self) {
        if self.drafts.has_file {
            self.draft_write(DraftStep::Flush);
        }
    }

    /// Takes the answer to a step of the file.
    pub(crate) fn draft_answered(&mut self, answer: DraftAnswer) {
        match answer {
            DraftAnswer::Found { ask, result } => {
                let draft = result.unwrap_or_else(|reason| {
                    let _ = self.draft_failed(&reason);
                    None
                });
                self.drafts.found.push(FoundDraft { ask, draft });
            }
            DraftAnswer::Written(result) => {
                self.drafts.waiting = self.drafts.waiting.saturating_sub(1);
                match result {
                    Ok(true) => {
                        self.drafts.failed = false;
                        if let Some(warning) = self.drafts.warning.take() {
                            self.notices.dismiss(warning);
                            self.outbox.mark(StatePart::Notices);
                        }
                    }
                    Ok(false) => {}
                    Err(reason) => {
                        if self.draft_failed(&reason) {
                            self.drafts.warning = Some(self.notices.last_alert());
                        }
                    }
                }
            }
        }
    }

    /// Warns about a step of the file that failed, if the person does not know of it yet. Gives
    /// whether it warned.
    fn draft_failed(&mut self, reason: &str) -> bool {
        let is_new = !std::mem::replace(&mut self.drafts.failed, true);
        if is_new {
            self.notice(
                Level::Warning,
                &format!("the drafts are not saved: {reason}"),
            );
        }
        is_new
    }

    fn draft_write(&mut self, step: DraftStep) {
        self.drafts.waiting += 1;
        self.draft_step(step);
    }

    fn draft_step(&mut self, step: DraftStep) {
        self.outbox.effect(Effect::Draft(step));
    }
}

/// The warning for a text over the limit in the editor `editor`.
fn too_large(editor: &BlockName) -> String {
    format!("the text of the editor {editor} is over 1 MiB, so its draft is not saved")
}
