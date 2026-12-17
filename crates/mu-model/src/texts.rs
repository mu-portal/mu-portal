//! The texts that a user typed: their way to a world, the ones that come back, and the walk
//! through the history.

use std::collections::BTreeMap;

use crate::edge::{Held, Level, Owner, Returned, SendMode};
use crate::history::History;
use crate::input::Effect;
use crate::state::session::Returns;
use crate::state::{State, line_count};

/// The text `no world has the focus, so <what>`.
pub(crate) fn no_world(what: &str) -> String {
    format!("no world has the focus, so {what}")
}

/// The text of a notice for a name that no world that shows has.
pub(crate) fn unknown_world(world: &str) -> String {
    format!("no world is named {world}")
}

impl State {
    /// Sends `text` to `world`: as one command, or each line as its own one. A text of one line
    /// that starts with `//` goes without its first `/`.
    ///
    /// # Errors
    ///
    /// The text of a notice if there is no `world`, or if it does not show.
    pub(crate) fn send_text(
        &mut self,
        world: Option<&str>,
        text: &str,
        mode: SendMode,
    ) -> Result<(), String> {
        let nowhere = "the line goes nowhere";
        let id = world.ok_or_else(|| no_world(nowhere))?.to_owned();
        let index = self.session.find_shown(&id);
        let index = index.ok_or_else(|| format!("{}, so {nowhere}", unknown_world(&id)))?;
        self.session.at_mut(index).record(text);
        let text = match text.strip_prefix('/') {
            Some(rest) if rest.starts_with('/') && !text.contains('\n') => rest,
            _ => text,
        };
        let released = match mode {
            SendMode::Whole => self.session.send(&id, [text.to_owned()]),
            SendMode::EachLine => self.session.send(&id, text.split('\n').map(str::to_owned)),
        };
        if let Some(send) = released {
            self.outbox.effect(Effect::Send(send));
        }
        Ok(())
    }

    /// Keeps `returns` until the client takes the texts. Each of their worlds that does not have
    /// the focus gets its unseen mark.
    pub(crate) fn give_back(&mut self, returns: Returns) {
        for world in returns.worlds() {
            if let Some(index) = self.session.find(world) {
                self.session.mark_unseen(index);
            }
        }
        self.session.give_back(returns);
    }

    /// Takes out the returned texts of the worlds of `held`, the texts of their editors. The first
    /// text of a world goes into its editor. The others and the text that the editor held go into
    /// the history of the world, as `World::take_back` says.
    /// During a walk, the held text is the draft of the walk. A notice names the reason, and the
    /// count of the entries that the history kept.
    pub(crate) fn take_returned(&mut self, held: Vec<Held>) -> Vec<Returned> {
        let mut editors: BTreeMap<String, String> = held
            .into_iter()
            .map(|held| (held.world, held.text))
            .collect();
        let batches = self
            .session
            .take_returned(|world| editors.contains_key(world));
        let mut changed = Vec::new();
        for batch in batches {
            for world in batch.worlds() {
                if !changed.iter().any(|each| each == world) {
                    changed.push(world.to_owned());
                }
            }
            match batch {
                Returns::Refused {
                    world,
                    texts,
                    reason,
                } => {
                    let kept = self.put_back(&world, &texts, &mut editors);
                    // The notice is about a line of `world`, so it goes to the notices of it.
                    self.keep_notice(
                        Owner::World(world),
                        Level::Warning,
                        &format!("{reason}{}", in_history(kept)),
                    );
                }
                Returns::Waited { texts, why } => {
                    let total = texts.iter().map(|(_, texts)| texts.len()).sum();
                    let counts: Vec<String> = texts
                        .iter()
                        .map(|(world, texts)| format!("{} of {world}", line_count(texts.len())))
                        .collect();
                    let kept = texts
                        .iter()
                        .map(|(world, texts)| self.put_back(world, texts, &mut editors))
                        .sum();
                    self.hint(
                        Level::Error,
                        &format!(
                            "{why}, so {} that waited went back to the editor: {}{}",
                            line_count(total),
                            counts.join(", "),
                            in_history(kept)
                        ),
                    );
                }
            }
        }
        changed
            .into_iter()
            .filter_map(|world| {
                let text = editors.remove(&world)?;
                Some(Returned { world, text })
            })
            .collect()
    }

    /// Puts the first of `texts` into the editor of `world` in `editors`, and the others and the
    /// text that the editor held into its history. Gives the count of entries that the history
    /// kept.
    fn put_back(
        &mut self,
        world: &str,
        texts: &[String],
        editors: &mut BTreeMap<String, String>,
    ) -> usize {
        let (Some(index), [first, rest @ ..]) = (self.session.find(world), texts) else {
            return 0;
        };
        let typed = editors
            .insert(world.to_owned(), first.clone())
            .unwrap_or_default();
        let world = self.session.at_mut(index);
        let held = world.history_mut().end_walk().unwrap_or(typed);
        world.take_back(&held, rest)
    }

    /// The input history of `world`, the oldest entry first.
    pub(crate) fn history(&self, world: &str) -> Vec<String> {
        self.session.find(world).map_or_else(Vec::new, |index| {
            let history = self.session.at(index).history();
            history.iter().map(str::to_owned).collect()
        })
    }

    /// The entry before the one of the walk of `world`. The first step keeps `draft`.
    pub(crate) fn older(&mut self, world: &str, draft: String) -> Option<String> {
        let history = self.history_mut(world)?;
        history.older(|| draft).map(str::to_owned)
    }

    /// The entry after the one of the walk of `world`, or its draft after the newest entry.
    pub(crate) fn newer(&mut self, world: &str) -> Option<String> {
        self.history_mut(world)?.newer()
    }

    /// The entry at `place` of the history of `world`, where the walk then is. An open walk keeps
    /// its draft, and a new one keeps `draft`.
    pub(crate) fn walk_to(&mut self, world: &str, place: u32, draft: String) -> Option<String> {
        let place = usize::try_from(place).ok()?;
        let history = self.history_mut(world)?;
        history.walk_to(place, || draft).map(str::to_owned)
    }

    fn history_mut(&mut self, world: &str) -> Option<&mut History> {
        let index = self.session.find(world)?;
        Some(self.session.at_mut(index).history_mut())
    }
}

/// The text ` (<kept> in history)`, or nothing if the history kept no entry.
fn in_history(kept: usize) -> String {
    if kept > 0 {
        format!(" ({kept} in history)")
    } else {
        String::new()
    }
}
