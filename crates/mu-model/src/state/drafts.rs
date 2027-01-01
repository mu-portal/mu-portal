//! The drafts of the editors: the asks of the client, the answers that wait for it, the writes
//! that run, and the warnings.

use std::collections::{HashSet, VecDeque};

use mu_client::WorldId;
use mu_config::layout::BlockName;
use mu_drafts::{DraftId, DraftTarget, ListedDraft};

use crate::edge::{AlertId, DraftAsk, DraftRefusal, DraftReply, Level, StatePart, other_target};
use crate::input::{DraftAnswer, DraftStep, Effect, ReadError, UnsavedDrafts};
use crate::state::State;

/// The most bytes of a draft.
pub const DRAFT_MAX: usize = 1024 * 1024;

/// Why no draft is saved, listed, pulled or deleted without a file.
const NO_FILE: &str = "this client has no file for the drafts";

/// Why a text is not saved while its save still runs.
const NO_END: &str = "the last save did not end";

/// The drafts of one client.
#[derive(Debug, Default)]
pub(crate) struct Drafts {
    /// Whether the program gave a place for the drafts.
    has_file: bool,
    /// The number of the last ask.
    asked: u64,
    /// The answers that the client did not take yet, oldest first.
    replies: Vec<DraftReply>,
    /// The writes that run, oldest first: whether each one saves or ends a draft.
    writes: VecDeque<bool>,
    /// Whether the person knows that a write failed. It goes when a step changes the file and no
    /// failed write is left.
    failed: bool,
    /// Whether the last read of a draft for an editor failed, so the person knows of it.
    read_failed: bool,
    /// The drafts whose failed write is left.
    unsaved: Option<UnsavedDrafts>,
    /// Why no save can work: the client has no file for the drafts, or the file did not open.
    closed: Option<String>,
    /// The drafts with a text that the client saved after it knew that no save can work.
    without_file: HashSet<DraftId>,
    /// The warning of a write that failed. It goes when a step changes the file and no failed write
    /// is left.
    warning: Option<AlertId>,
    /// The editors whose text is over the limit, so the person knows of each one. A bound editor
    /// has one text for each target.
    too_large: HashSet<(WorldId, BlockName, Option<DraftTarget>)>,
}

impl Drafts {
    /// The drafts of a client that has a file for them if `has_file` is true.
    pub(crate) fn new(has_file: bool) -> Self {
        Self {
            has_file,
            closed: (!has_file).then(|| NO_FILE.to_owned()),
            ..Self::default()
        }
    }

    /// The count of the answers that wait for the client.
    pub(crate) const fn found(&self) -> usize {
        self.replies.len()
    }

    /// The count of the writes that run.
    pub(crate) fn waiting(&self) -> usize {
        self.writes.len()
    }

    /// The drafts that are not saved, and why: the ones whose failed write is left, and each one of
    /// a client whose saves cannot work. Any other write that still runs is no failure.
    fn not_saved(&self) -> Option<(HashSet<DraftId>, &str)> {
        let left = self.unsaved.as_ref();
        let reason = left.map(|left| left.reason.as_str());
        let reason = reason.or(self.closed.as_deref())?;
        let ids = left.into_iter().flat_map(|left| &left.ids);
        let ids: HashSet<_> = ids.chain(&self.without_file).copied().collect();
        (!ids.is_empty()).then_some((ids, reason))
    }

    /// The ids of the drafts that are not saved.
    pub(crate) fn unsaved_ids(&self) -> HashSet<DraftId> {
        self.not_saved().map_or_default(|(ids, _)| ids)
    }

    /// Why a draft is not saved, or that a write did not end.
    pub(crate) fn unsaved(&self) -> Option<String> {
        let no_end = || self.writes.contains(&true).then_some(NO_END);
        self.not_saved()
            .map(|(_, reason)| reason)
            .or_else(no_end)
            .map(str::to_owned)
    }

    /// Takes out the answers, oldest first.
    pub(crate) fn take(&mut self) -> Vec<DraftReply> {
        std::mem::take(&mut self.replies)
    }

    /// The number of a new ask.
    fn ask(&mut self) -> DraftAsk {
        self.asked += 1;
        DraftAsk(self.asked)
    }
}

impl State {
    /// Asks for the newest free draft of `editor` of `world`. The client asks for each new editor,
    /// so the person does not know yet of a text over the limit in it.
    pub(crate) fn ask_draft(
        &mut self,
        world: WorldId,
        editor: BlockName,
        target: Option<DraftTarget>,
    ) -> DraftAsk {
        let ask = self.drafts.ask();
        if self.drafts.has_file {
            let world = self.session.moved(world);
            let place = (world, editor, target);
            self.drafts.too_large.remove(&place);
            let (world, editor, target) = place;
            self.draft_step(DraftStep::Take {
                ask,
                world,
                editor,
                target,
            });
        } else {
            self.drafts
                .replies
                .push(DraftReply::Found { ask, draft: None });
        }
        ask
    }

    /// Asks for each draft of the file.
    pub(crate) fn list_drafts(&mut self) -> DraftAsk {
        let ask = self.drafts.ask();
        self.draft_ask(DraftStep::List { ask });
        ask
    }

    /// Asks to give the draft `id` to `editor` of `world`, which held the draft `leave`.
    pub(crate) fn pull_draft(
        &mut self,
        id: DraftId,
        world: WorldId,
        editor: BlockName,
        target: Option<DraftTarget>,
        leave: Option<DraftId>,
    ) -> DraftAsk {
        let ask = self.drafts.ask();
        let world = self.session.moved(world);
        self.draft_ask(DraftStep::Pull {
            ask,
            id,
            world,
            editor,
            target,
            leave,
            now_ms: self.now,
        });
        ask
    }

    /// Asks to delete the draft `id`, whose text in the list is `shown`.
    pub(crate) fn delete_draft(&mut self, id: DraftId, shown: String) -> DraftAsk {
        let ask = self.drafts.ask();
        self.draft_ask(DraftStep::Remove { ask, id, shown });
        ask
    }

    /// Saves `text` as the draft `id` of `editor` of `world`, or as a new draft. Gives the id for
    /// the next save, also if no save can work, so that [`Drafts::unsaved`] knows of the text.
    pub(crate) fn save_draft(
        &mut self,
        id: Option<DraftId>,
        world: WorldId,
        editor: BlockName,
        target: Option<DraftTarget>,
        text: String,
    ) -> Option<DraftId> {
        let world = self.session.moved(world);
        let place = (world, editor, target);
        let closed = self.drafts.closed.clone();
        let fits = !over_draft_max(text.len());
        if !fits && closed.is_none() {
            let warning = draft_too_large(&place.1);
            if self.drafts.too_large.insert(place) {
                self.notice(Level::Warning, &warning);
            }
            return id;
        }
        self.drafts.too_large.remove(&place);
        if text.is_empty() {
            if let Some(id) = id {
                self.drafts.without_file.remove(&id);
                if self.drafts.has_file {
                    self.draft_write(DraftStep::End { id });
                }
            }
            return None;
        }
        let id = id.unwrap_or_else(DraftId::generate);
        if let Some(reason) = closed {
            self.drafts.without_file.insert(id);
            self.warn_not_saved(&reason);
        }
        if self.drafts.has_file && fits {
            let (world, editor, target) = place;
            self.draft_write(DraftStep::Put {
                id,
                world,
                editor,
                target,
                text,
                changed_ms: self.now,
            });
        }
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
        let reply = match answer {
            DraftAnswer::Written(result) => {
                self.drafts.writes.pop_front();
                self.drafts_written(result);
                return;
            }
            DraftAnswer::Found { ask, result } => {
                let draft = match result {
                    Ok(draft) => {
                        self.drafts.read_failed = false;
                        draft
                    }
                    Err(error) => {
                        self.draft_not_read(error);
                        None
                    }
                };
                DraftReply::Found { ask, draft }
            }
            DraftAnswer::Listed { ask, result } => {
                if let Err(reason) = &result {
                    self.notice(
                        Level::Warning,
                        &format!("the drafts did not load: {reason}"),
                    );
                }
                let result = result.map(|drafts| {
                    let moved = |draft: ListedDraft| ListedDraft {
                        world: self.session.moved(draft.world),
                        ..draft
                    };
                    drafts.into_iter().map(moved).collect()
                });
                DraftReply::Listed { ask, result }
            }
            DraftAnswer::Pulled {
                ask,
                result,
                writes,
            } => {
                self.drafts_written(writes);
                if let Err(refusal) = &result {
                    self.draft_refused("the draft did not move", refusal);
                }
                DraftReply::Pulled { ask, result }
            }
            DraftAnswer::Removed {
                ask,
                result,
                writes,
            } => {
                self.drafts_written(writes);
                if let Err(refusal) = &result {
                    self.draft_refused("the draft is not deleted", refusal);
                }
                DraftReply::Deleted { ask, result }
            }
        };
        self.drafts.replies.push(reply);
    }

    /// Takes the state of the writes after a step. A first failure gives a warning. The warning
    /// goes when a step changed the file and no failed write is left.
    fn drafts_written(&mut self, writes: Result<bool, UnsavedDrafts>) {
        match writes {
            Ok(changed) => {
                self.drafts.unsaved = None;
                if !changed {
                    return;
                }
                self.drafts.failed = false;
                if let Some(warning) = self.drafts.warning.take() {
                    self.notices.dismiss(warning);
                    self.outbox.mark(StatePart::Notices);
                }
            }
            Err(unsaved) => {
                if self.warn_not_saved(&unsaved.reason) {
                    self.drafts.warning = Some(self.notices.last_alert());
                }
                self.drafts.unsaved = Some(unsaved);
            }
        }
    }

    /// Warns about the read of a draft that failed, if the person does not know of it yet. With no
    /// open file, no save works either, so the warning is the one of a save.
    fn draft_not_read(&mut self, error: ReadError) {
        match error {
            ReadError::NotOpen(reason) => {
                self.warn_not_saved(&reason);
                self.drafts.closed = Some(reason);
            }
            ReadError::Failed(reason) => {
                if !std::mem::replace(&mut self.drafts.read_failed, true) {
                    self.notice(
                        Level::Warning,
                        &format!("a stored draft did not load: {reason}"),
                    );
                }
            }
        }
    }

    /// Warns that no draft is saved, if the person does not know of it yet. Gives whether it
    /// warned.
    fn warn_not_saved(&mut self, reason: &str) -> bool {
        let is_new = !std::mem::replace(&mut self.drafts.failed, true);
        if is_new {
            self.notice(
                Level::Warning,
                &format!("the drafts are not saved: {reason}"),
            );
        }
        is_new
    }

    /// Warns that a pull or a delete changed nothing. `what` says it for a failure of the file.
    fn draft_refused(&mut self, what: &str, refusal: &DraftRefusal) {
        let text = match refusal {
            DraftRefusal::InUse => "another client uses this draft".to_owned(),
            DraftRefusal::Gone => "this draft is gone".to_owned(),
            DraftRefusal::Changed => "another client changed this draft".to_owned(),
            DraftRefusal::OtherTarget(target) => other_target(target.clone()),
            DraftRefusal::Failed(reason) => format!("{what}: {reason}"),
        };
        self.notice(Level::Warning, &text);
    }

    /// Gives a step with an ask to the file. With no file, it did not work.
    fn draft_ask(&mut self, step: DraftStep) {
        if self.drafts.has_file {
            self.draft_step(step);
        } else {
            self.draft_answered(step.not_open(NO_FILE.to_owned(), Ok(false)));
        }
    }

    fn draft_write(&mut self, step: DraftStep) {
        let saves = matches!(step, DraftStep::Put { .. } | DraftStep::End { .. });
        self.drafts.writes.push_back(saves);
        self.draft_step(step);
    }

    fn draft_step(&mut self, step: DraftStep) {
        self.outbox.effect(Effect::Draft(step));
    }
}

/// Whether a text of `bytes` bytes is over [`DRAFT_MAX`], so no draft of it is saved.
#[must_use]
pub const fn over_draft_max(bytes: usize) -> bool {
    bytes > DRAFT_MAX
}

/// The warning for a text over [`DRAFT_MAX`] in the editor `editor`.
#[must_use]
pub fn draft_too_large(editor: &BlockName) -> String {
    format!("the text of the editor {editor} is over 1 MiB, so its draft is not saved")
}
