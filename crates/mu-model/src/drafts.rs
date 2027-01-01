//! The thread of the drafts file. It runs the steps of the core in their order. It keeps each write
//! that failed until the write works, a newer write of its draft replaces it, or its draft goes.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use mu_drafts::{DraftId, DraftStore, DraftsError, TakeError};
use tokio::sync::mpsc::UnboundedSender;

use crate::edge::DraftRefusal;
use crate::input::{DraftAnswer, DraftStep, Input, ReadError, UnsavedDrafts};

/// The steps for the thread of the file. No thread keeps the process alive, so a write that does
/// not end cannot stop the exit of the client.
#[derive(Debug)]
pub(crate) struct DraftFile {
    /// The way to the thread, or why it did not start.
    steps: Result<mpsc::Sender<DraftStep>, String>,
    answers: UnboundedSender<Input>,
    /// The writes that no thread took.
    failed: FailedWrites,
}

impl DraftFile {
    /// Starts the thread, which opens the drafts in the data directory `dir` and gives its
    /// answers to `answers`.
    pub(crate) fn start(dir: PathBuf, answers: UnboundedSender<Input>) -> Self {
        let (steps, queue) = mpsc::channel();
        let out = answers.clone();
        let started = thread::Builder::new()
            .name("mu-drafts".to_owned())
            .spawn(move || {
                let mut writer = Writer::open(&dir);
                for step in queue {
                    if out.send(Input::Draft(writer.run(step))).is_err() {
                        return;
                    }
                }
            });
        Self {
            steps: started.map(|_| steps).map_err(|error| error.to_string()),
            answers,
            failed: FailedWrites::default(),
        }
    }

    /// Gives `step` to the thread. With no thread, the answer is the one of a file that is not
    /// open.
    pub(crate) fn perform(&mut self, step: DraftStep) {
        let (step, reason) = match &self.steps {
            Ok(steps) => match steps.send(step) {
                Ok(()) => return,
                Err(mpsc::SendError(step)) => (step, "the thread of the file ended".to_owned()),
            },
            Err(reason) => (step, reason.clone()),
        };
        let answer = self.failed.run_closed(step, &reason);
        // The driver holds the receiver until it returns.
        let _ = self.answers.send(Input::Draft(answer));
    }
}

/// The open store and the writes that failed.
#[derive(Debug)]
struct Writer {
    /// The store, or why it did not open.
    store: Result<DraftStore, String>,
    failed: FailedWrites,
}

impl Writer {
    fn open(dir: &Path) -> Self {
        Self {
            store: DraftStore::open(dir).map_err(|error| error.to_string()),
            failed: FailedWrites::default(),
        }
    }

    /// Runs `step`. A step that changes the file first runs each earlier write that failed.
    fn run(&mut self, step: DraftStep) -> DraftAnswer {
        let Self { store, failed } = self;
        let store = match store {
            Ok(store) => store,
            Err(reason) => return failed.run_closed(step, reason),
        };
        match step {
            DraftStep::Take {
                ask,
                world,
                editor,
                target,
            } => DraftAnswer::Found {
                ask,
                result: store
                    .take(world, &editor, target.as_ref())
                    .map_err(|error| ReadError::Failed(error.to_string())),
            },
            DraftStep::List { ask } => DraftAnswer::Listed {
                ask,
                result: store.list().map_err(|error| error.to_string()),
            },
            DraftStep::Put { id, .. } | DraftStep::End { id } => {
                failed.forget(id);
                let mut changed = failed.run(store);
                match write(store, &step) {
                    Ok(has_changed) => changed |= has_changed,
                    Err(error) => failed.keep(id, step, error.to_string()),
                }
                DraftAnswer::Written(failed.state(changed))
            }
            DraftStep::Flush => {
                let changed = failed.run(store);
                DraftAnswer::Written(failed.state(changed))
            }
            DraftStep::Pull {
                ask,
                id,
                world,
                editor,
                target,
                leave,
                now_ms,
            } => {
                let changed = failed.run(store);
                let unsaved = failed.reason_of(id);
                let result = match unsaved.or_else(|| failed.reason_of(leave?)) {
                    Some(reason) => Err(DraftRefusal::Failed(reason.to_owned())),
                    None => store
                        .pull(id, world, &editor, target.as_ref(), leave, now_ms)
                        .map_err(refusal),
                };
                let writes = failed.state(changed || result.is_ok());
                DraftAnswer::Pulled {
                    ask,
                    result,
                    writes,
                }
            }
            DraftStep::Remove { ask, id, shown } => {
                let changed = failed.run(store);
                let result = store.remove(id, &shown).map_err(refusal);
                if result.is_ok() {
                    failed.forget(id);
                }
                let writes = failed.state(changed || result.is_ok());
                DraftAnswer::Removed {
                    ask,
                    result,
                    writes,
                }
            }
        }
    }
}

/// A write that failed.
#[derive(Debug)]
struct FailedWrite {
    id: DraftId,
    step: DraftStep,
    reason: String,
}

/// The last write of each draft that failed, oldest first.
#[derive(Debug, Default)]
struct FailedWrites(Vec<FailedWrite>);

impl FailedWrites {
    /// Runs each write one more time, and keeps each one that fails again. Gives whether one
    /// changed the file.
    fn run(&mut self, store: &DraftStore) -> bool {
        let mut changed = false;
        self.0.retain_mut(|each| match write(store, &each.step) {
            Ok(has_changed) => {
                changed |= has_changed;
                false
            }
            Err(error) => {
                each.reason = error.to_string();
                true
            }
        });
        changed
    }

    /// Answers `step` for a file that did not open for `reason`. The file never got a draft of this
    /// client, so the end of one is no write.
    fn run_closed(&mut self, step: DraftStep, reason: &str) -> DraftAnswer {
        match &step {
            DraftStep::Put { id, .. } => {
                self.forget(*id);
                self.keep(*id, step.clone(), reason.to_owned());
            }
            DraftStep::End { id } => self.forget(*id),
            _ => {}
        }
        step.not_open(reason.to_owned(), self.state(false))
    }

    fn keep(&mut self, id: DraftId, step: DraftStep, reason: String) {
        self.0.push(FailedWrite { id, step, reason });
    }

    fn forget(&mut self, id: DraftId) {
        self.0.retain(|each| each.id != id);
    }

    /// Why the last write of the draft `id` failed.
    fn reason_of(&self, id: DraftId) -> Option<&str> {
        let write = self.0.iter().find(|each| each.id == id)?;
        Some(&write.reason)
    }

    /// The state of the writes after a step that changed the file if `changed` is true: a write
    /// that is left makes it a failure.
    fn state(&self, changed: bool) -> Result<bool, UnsavedDrafts> {
        self.0.last().map_or(Ok(changed), |last| {
            Err(UnsavedDrafts {
                ids: self.0.iter().map(|each| each.id).collect(),
                reason: last.reason.clone(),
            })
        })
    }
}

/// Runs the write `step`. Gives whether it changed the file.
fn write(store: &DraftStore, step: &DraftStep) -> Result<bool, DraftsError> {
    match step {
        DraftStep::Put {
            id,
            world,
            editor,
            target,
            text,
            changed_ms,
        } => store
            .put(*id, *world, editor, target.as_ref(), text, *changed_ms)
            .map(|()| true),
        DraftStep::End { id } => store.end(*id),
        DraftStep::Take { .. }
        | DraftStep::Flush
        | DraftStep::List { .. }
        | DraftStep::Pull { .. }
        | DraftStep::Remove { .. } => Ok(false),
    }
}

fn refusal(error: TakeError) -> DraftRefusal {
    match error {
        TakeError::InUse => DraftRefusal::InUse,
        TakeError::Gone => DraftRefusal::Gone,
        TakeError::Changed => DraftRefusal::Changed,
        TakeError::OtherTarget(target) => DraftRefusal::OtherTarget(target),
        TakeError::Failed(error) => DraftRefusal::Failed(error.to_string()),
    }
}
