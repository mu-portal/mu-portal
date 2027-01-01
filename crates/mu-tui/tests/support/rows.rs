//! [`Rows`]: the file of the drafts of a test. It keeps the rules of the file and of the thread
//! that writes it, and it can fail.

use mu_config::layout::BlockName;
use mu_model::{
    Draft, DraftAnswer, DraftHolder, DraftId, DraftRefusal, DraftStep, DraftTarget, Input,
    ListedDraft, Port, ReadError, UnsavedDrafts, WorldId,
};
use mu_tui::save_last;

use super::{Client, block, id};

/// Why each step fails while the file fails.
const FAULT: &str = "the disk is full";

/// A draft in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: DraftId,
    pub world: WorldId,
    pub editor: BlockName,
    pub target: Option<DraftTarget>,
    pub text: String,
    pub changed_ms: i64,
    pub holder: DraftHolder,
}

/// The file of the drafts of a test, in the order of the changes, the oldest first.
#[derive(Debug, Default)]
pub struct Rows {
    pub all: Vec<Row>,
    /// The count of the takes that the client gave.
    pub takes: usize,
    /// The count of the puts that the client gave.
    pub puts: usize,
    /// The count of the flushes that the client gave.
    pub flushes: usize,
    /// The count of the lists that the client gave.
    pub lists: usize,
    /// Whether the file takes no write.
    pub fails: bool,
    /// Why the file reads no draft, or none if it reads them.
    pub read_error: Option<fn(String) -> ReadError>,
    /// Whether the file takes writes again from the next flush on.
    pub is_flush_saving: bool,
    /// The writes that failed and did not work since then.
    left: Vec<DraftStep>,
}

impl Rows {
    /// A file with the free drafts `drafts`: the world, the editor and the text of each one, the
    /// oldest first.
    pub fn with(drafts: &[(&str, &str, &str)]) -> Self {
        let mut rows = Self::default();
        for (world, editor, text) in drafts {
            rows.add(id(world), editor, text, 0);
        }
        rows
    }

    /// Adds a free draft that changed at `changed_ms`. Gives its id.
    pub fn add(&mut self, world: WorldId, editor: &str, text: &str, changed_ms: i64) -> DraftId {
        let id = DraftId::generate();
        self.all.push(Row {
            id,
            world,
            editor: block(editor),
            target: None,
            text: text.to_owned(),
            changed_ms,
            holder: DraftHolder::Nobody,
        });
        id
    }

    /// The draft with the text `text`.
    pub fn row(&mut self, text: &str) -> &mut Row {
        let mut rows = self.all.iter_mut();
        rows.find(|row| row.text == text).expect("a draft")
    }

    /// The answer of the file to `step`.
    pub fn answer(&mut self, step: DraftStep) -> DraftAnswer {
        match step {
            DraftStep::Take {
                ask,
                world,
                editor,
                target,
            } => {
                self.takes += 1;
                DraftAnswer::Found {
                    ask,
                    result: self.take(world, &editor, target.as_ref()),
                }
            }
            DraftStep::List { ask } => {
                self.lists += 1;
                DraftAnswer::Listed {
                    ask,
                    result: if self.read_error.is_some() {
                        Err(FAULT.to_owned())
                    } else {
                        Ok(self.listed())
                    },
                }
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
                let changed = self.retry();
                let result = self.found(id).and_then(|at| {
                    let row = &self.all[at];
                    if let Some(theirs) = &row.target
                        && (row.world != world || Some(theirs) != target.as_ref())
                    {
                        return Err(DraftRefusal::OtherTarget(theirs.clone()));
                    }
                    let mut row = self.all.remove(at);
                    row.world = world;
                    row.editor = editor;
                    row.target = target;
                    row.changed_ms = now_ms;
                    row.holder = DraftHolder::ThisClient;
                    let text = row.text.clone();
                    self.all.push(row);
                    for row in &mut self.all {
                        if Some(row.id) == leave {
                            row.holder = DraftHolder::Nobody;
                        }
                    }
                    Ok(Draft { id, text })
                });
                let writes = self.written(changed || result.is_ok());
                DraftAnswer::Pulled {
                    ask,
                    result,
                    writes,
                }
            }
            DraftStep::Remove { ask, id, shown } => {
                let changed = self.retry();
                let result = self.found(id).and_then(|at| {
                    let row = &self.all[at];
                    if row.holder == DraftHolder::Nobody && row.text != shown {
                        return Err(DraftRefusal::Changed);
                    }
                    self.all.remove(at);
                    Ok(())
                });
                let writes = self.written(changed || result.is_ok());
                DraftAnswer::Removed {
                    ask,
                    result,
                    writes,
                }
            }
            DraftStep::Flush => {
                self.flushes += 1;
                self.fails &= !self.is_flush_saving;
                let changed = self.retry();
                DraftAnswer::Written(self.written(changed))
            }
            DraftStep::Put { id, .. } | DraftStep::End { id } => {
                self.puts += usize::from(matches!(step, DraftStep::Put { .. }));
                self.left.retain(|left| id_of(left) != Some(id));
                let changed = self.retry();
                let changed = self.write(step) || changed;
                DraftAnswer::Written(self.written(changed))
            }
        }
    }

    /// Gives this client the newest free draft of `editor` of `world` with `target`.
    fn take(
        &mut self,
        world: WorldId,
        editor: &BlockName,
        target: Option<&DraftTarget>,
    ) -> Result<Option<Draft>, ReadError> {
        if let Some(error) = self.read_error {
            return Err(error(FAULT.to_owned()));
        }
        let mut rows = self.all.iter_mut().rev();
        let found = rows.find(|row| {
            let is_place = row.world == world && row.editor == *editor;
            row.holder == DraftHolder::Nobody && is_place && row.target.as_ref() == target
        });
        Ok(found.map(|row| {
            row.holder = DraftHolder::ThisClient;
            Draft {
                id: row.id,
                text: row.text.clone(),
            }
        }))
    }

    /// Each draft, the newest first.
    fn listed(&self) -> Vec<ListedDraft> {
        let mut rows: Vec<&Row> = self.all.iter().rev().collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.changed_ms));
        rows.into_iter()
            .cloned()
            .map(|row| ListedDraft {
                target: row.target,
                id: row.id,
                world: row.world,
                editor: row.editor,
                text: row.text,
                changed_ms: row.changed_ms,
                holder: row.holder,
            })
            .collect()
    }

    /// The place of the draft `id`, if a pull or a delete can change it.
    fn found(&self, id: DraftId) -> Result<usize, DraftRefusal> {
        if self.fails {
            return Err(DraftRefusal::Failed(FAULT.to_owned()));
        }
        let at = self.all.iter().position(|row| row.id == id);
        let at = at.ok_or(DraftRefusal::Gone)?;
        if self.all[at].holder == DraftHolder::Another {
            return Err(DraftRefusal::InUse);
        }
        Ok(at)
    }

    /// Runs `step`, which is a put or an end. Gives whether the file changed.
    fn write(&mut self, step: DraftStep) -> bool {
        if self.fails {
            self.left.push(step);
            return false;
        }
        match step {
            DraftStep::Put {
                id,
                world,
                editor,
                target,
                text,
                changed_ms,
            } => {
                self.all.retain(|row| row.id != id);
                self.all.push(Row {
                    id,
                    world,
                    editor,
                    target,
                    text,
                    changed_ms,
                    holder: DraftHolder::ThisClient,
                });
                true
            }
            DraftStep::End { id } => {
                let count = self.all.len();
                // A client ends only a draft that it holds.
                let is_own = |row: &Row| row.id == id && row.holder == DraftHolder::ThisClient;
                self.all.retain(|row| !is_own(row));
                self.all.len() < count
            }
            other => panic!("no write of one draft: {other:?}"),
        }
    }

    /// Runs each write that failed again. Gives whether the file changed.
    fn retry(&mut self) -> bool {
        let mut changed = false;
        for step in std::mem::take(&mut self.left) {
            changed |= self.write(step);
        }
        changed
    }

    fn written(&self, changed: bool) -> Result<bool, UnsavedDrafts> {
        if self.left.is_empty() {
            return Ok(changed);
        }
        Err(UnsavedDrafts {
            ids: self.left.iter().filter_map(id_of).collect(),
            reason: FAULT.to_owned(),
        })
    }

    /// Runs the steps of `app` until none is left.
    pub fn run(&mut self, app: &mut Client) {
        loop {
            let steps = app.take_draft_steps();
            if steps.is_empty() {
                return;
            }
            for step in steps {
                let answer = self.answer(step);
                app.answer_draft(answer);
            }
        }
    }

    /// Runs the steps that wait in `port`.
    pub fn serve(&mut self, port: &Port) {
        for effect in port.take().effects {
            if let mu_model::Effect::Draft(step) = effect {
                port.feed(Input::Draft(self.answer(step)));
            }
        }
    }

    /// Quits `app`, whose steps this file answers, also the ones that it did not answer yet. Gives
    /// the line of the quit.
    pub async fn quit(&mut self, app: &mut Client) -> Option<String> {
        let mut left = app.take_draft_steps();
        let (model, port) = app.split();
        save_last(model, async || {
            for step in left.drain(..) {
                port.feed(Input::Draft(self.answer(step)));
            }
            self.serve(port);
            true
        })
        .await
    }

    /// The world, the editor and the text of each draft, the oldest first.
    pub fn texts(&self) -> Vec<(WorldId, &str, &str)> {
        let rows = self.all.iter();
        rows.map(|row| (row.world, row.editor.as_str(), row.text.as_str()))
            .collect()
    }

    /// The text of each draft, in the order of the alphabet.
    pub fn sorted(&self) -> Vec<&str> {
        let mut texts: Vec<&str> = self.all.iter().map(|row| row.text.as_str()).collect();
        texts.sort_unstable();
        texts
    }

    /// The text of the only draft, or none with no draft.
    pub fn only(&self) -> Option<&str> {
        assert!(self.all.len() < 2, "{:?}", self.all);
        self.all.first().map(|row| row.text.as_str())
    }
}

/// The draft that a write names.
const fn id_of(step: &DraftStep) -> Option<DraftId> {
    match step {
        DraftStep::Put { id, .. } | DraftStep::End { id } => Some(*id),
        _ => None,
    }
}
