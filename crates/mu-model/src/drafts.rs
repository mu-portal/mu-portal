//! The thread of the drafts file. It runs the steps of the core in their order. It keeps each write
//! that failed until the write works or a newer write of its draft replaces it.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use mu_drafts::{DraftId, DraftStore, DraftsError};
use tokio::sync::mpsc::UnboundedSender;

use crate::input::{DraftAnswer, DraftStep, Input};

/// The steps for the thread of the file. No thread keeps the process alive, so a write that does
/// not end cannot stop the exit of the client.
#[derive(Debug)]
pub(crate) struct DraftFile {
    /// The way to the thread, or why it did not start.
    steps: Result<mpsc::Sender<DraftStep>, String>,
    answers: UnboundedSender<Input>,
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
        }
    }

    /// Gives `step` to the thread. With no thread, the answer is a failure.
    pub(crate) fn perform(&self, step: DraftStep) {
        let (step, reason) = match &self.steps {
            Ok(steps) => match steps.send(step) {
                Ok(()) => return,
                Err(mpsc::SendError(step)) => (step, "the thread of the file ended".to_owned()),
            },
            Err(reason) => (step, reason.clone()),
        };
        // The driver holds the receiver until it returns.
        let _ = self.answers.send(Input::Draft(step.failed(reason)));
    }
}

/// A write of one draft.
#[derive(Debug)]
struct Write {
    id: DraftId,
    step: DraftStep,
}

/// The open store and the writes that failed.
#[derive(Debug)]
struct Writer {
    /// The store, or why it did not open.
    store: Result<DraftStore, String>,
    /// The last write of each draft that failed, oldest first.
    failed: Vec<Write>,
}

impl Writer {
    fn open(dir: &Path) -> Self {
        Self {
            store: DraftStore::open(dir).map_err(|error| error.to_string()),
            failed: Vec::new(),
        }
    }

    /// Runs `step`. A write also runs each earlier write that failed.
    fn run(&mut self, step: DraftStep) -> DraftAnswer {
        let store = match &mut self.store {
            Ok(store) => store,
            Err(reason) => return step.failed(reason.clone()),
        };
        let id = match &step {
            DraftStep::Take { ask, world, editor } => {
                let result = store.take(*world, editor);
                return DraftAnswer::Found {
                    ask: *ask,
                    result: result.map_err(|error| error.to_string()),
                };
            }
            DraftStep::Put { id, .. } | DraftStep::End { id } => Some(*id),
            DraftStep::Flush => None,
        };
        let mut writes = std::mem::take(&mut self.failed);
        if let Some(id) = id {
            writes.retain(|write| write.id != id);
            writes.push(Write { id, step });
        }
        let mut changed = false;
        let mut reason = None;
        for each in writes {
            match write(store, &each.step) {
                Ok(has_changed) => changed |= has_changed,
                Err(error) => {
                    reason = Some(error.to_string());
                    self.failed.push(each);
                }
            }
        }
        DraftAnswer::Written(reason.map_or(Ok(changed), Err))
    }
}

/// Runs the write `step`. Gives whether it changed the file.
fn write(store: &DraftStore, step: &DraftStep) -> Result<bool, DraftsError> {
    match step {
        DraftStep::Put {
            id,
            world,
            editor,
            text,
            changed_ms,
        } => store
            .put(*id, *world, editor, text, *changed_ms)
            .map(|()| true),
        DraftStep::End { id } => store.end(*id),
        DraftStep::Take { .. } | DraftStep::Flush => Ok(false),
    }
}
