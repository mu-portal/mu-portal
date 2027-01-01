//! The texts that a user typed: their way to a world, the ones that come back, and the walk
//! through the history.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use mu_client::{NO_ID, NamedWorld, WorldId};
use mu_config::layout::BlockName;

use crate::edge::{
    FoundLine, Held, Level, Owner, Place, QuoteEnds, QuotePlan, Returned, SendMode, StatePart,
    TabKey, WorldStatus,
};
use crate::history::History;
use crate::input::Effect;
use crate::quote::{QuoteValues, quote};
use crate::state::paced::{Ended, Stop, TEXTS_MAX, WAIT_MAX_MS};
use crate::state::session::Returns;
use crate::state::{State, line_count};
use crate::target::page_command;
use crate::target::{Line, Origin, Target, Typed};

/// The text `there is no current world, so <what>`.
pub(crate) fn no_world(what: &str) -> String {
    format!("there is no current world, so {what}")
}

/// The text of a notice for the name of a world that holds a space.
pub(crate) const NAME_WITH_SPACE: &str = "no world has a name with a space";

/// The text of a notice for a name that no world that shows has.
pub(crate) fn unknown_world(world: &str) -> String {
    format!("no world is named {world}")
}

/// The warning of a list of the worlds with an entry whose id is no id of a world. The core does
/// not list such an entry.
pub(crate) fn no_world_id() -> String {
    format!("the server gave no id for a world, {NO_ID}")
}

/// The warning after the server refused a call for the world with the name `world` because it
/// does not know that world. It holds no text of the server.
pub(crate) fn not_listed(world: &str) -> String {
    format!("{world}: the server no longer lists this world")
}

/// The warning of a command of a tab when the tab on the screen changed.
pub(crate) const TAB_CHANGED: &str =
    "the tab on the screen changed first, so this command sent nothing";

/// The warning of the tab step `entry` with no pane of a group on the screen.
pub(crate) fn no_tabs(entry: &str) -> String {
    format!("the screen shows no tabs, so /{entry} changed nothing")
}

/// The warning of the tab step `entry` with the text `name`, which names no block of the layout.
pub(crate) fn no_block_to_step(name: &str, entry: &str) -> String {
    format!("no block on the screen is named {name}, so /{entry} changed nothing")
}

/// The warning of the tab step `entry` for the block `name`, which is not in front of its stack.
pub(crate) fn step_behind(name: &str, entry: &str) -> String {
    format!("{name} is behind another block, so /{entry} changed nothing")
}

/// The warning of the tab step `entry` for the block `name`, which has no group.
pub(crate) fn step_without_tabs(name: &str, entry: &str) -> String {
    format!("{name} has no tabs, so /{entry} changed nothing")
}

/// The warning of `/pane-tab-send` with no text.
pub(crate) fn reply_without_text() -> String {
    "/pane-tab-send needs a text, so it sent nothing".to_owned()
}

/// The warning of `/pane-tab-send` with the panes of persons `panes` on the screen, none or more
/// than one.
pub(crate) fn persons_panes(panes: &[BlockName]) -> String {
    if panes.is_empty() {
        return "no pane on the screen has group = \"player\", so /pane-tab-send sent nothing"
            .to_owned();
    }
    let names: Vec<String> = panes.iter().map(ToString::to_string).collect();
    format!(
        "the panes {} each have group = \"player\", so /pane-tab-send sent nothing",
        names.join(" and ")
    )
}

/// The warning of `/pane-tab-send` with the tab `all` in front.
pub(crate) fn all_in_front() -> String {
    "the tab all is in front, so /pane-tab-send sent nothing; show the tab of a person first"
        .to_owned()
}

/// The warning of `/pane-tab-send` for a tab in front that names no person.
pub(crate) fn no_persons() -> String {
    "the tab in front names no person, so /pane-tab-send sent nothing".to_owned()
}

/// The warning of a bound editor with no target.
pub(crate) const NO_TARGET: &str = "the editor has no target, so nothing was sent";

/// The warning of a bound editor for a text that starts no page with the tab `all` in front.
pub(crate) const NO_NAME: &str =
    "write `name=text` on the first line to start a page, so nothing was sent";

/// The warning of `by` for a tab of the world `world`, which does not show.
pub(crate) fn tab_world_gone(world: &str, by: &str) -> String {
    format!("{}, so {by} sent nothing", unknown_world(world))
}

/// The editors of one take of the returned texts.
#[derive(Default)]
struct Editors {
    /// The text of each editor, by its world and its place.
    held: HashMap<(WorldId, Option<Place>), String>,
    /// The editors that took a returned text, in the order of the first one.
    filled: Vec<(WorldId, Option<Place>)>,
}

/// The texts that `lines` give back, for the editor of the texts that no bound editor sent, and
/// for each place of a bound editor. The lines of one send of a bound editor give one text: the
/// names that the typed text had, and then the page text of each line.
fn typed_texts(lines: &[Line]) -> Vec<(Option<Place>, Vec<String>)> {
    let mut places: Vec<(Option<Place>, Vec<String>)> = Vec::new();
    let mut last = None;
    for line in lines {
        let origin = line.origin.as_ref();
        let place = origin.map(|origin| &origin.place);
        let at = places.iter().position(|(of, _)| of.as_ref() == place);
        let at = at.unwrap_or_else(|| {
            places.push((place.cloned(), Vec::new()));
            places.len() - 1
        });
        let Some(origin) = origin else {
            places[at].1.push(line.text.clone());
            continue;
        };
        let press = Some((at, origin.press));
        if let Some(text) = places[at].1.last_mut().filter(|_| last == press) {
            text.push('\n');
            text.push_str(&origin.page);
        } else {
            // Without names, a text that starts with `/` is a command, and a page command goes as
            // typed, to the names that it holds.
            let lead = match (origin.names.is_empty(), &origin.page) {
                (true, page) if page.starts_with('/') => "/",
                (true, page) if page_command(page).is_some() => "/pane-tab-send ",
                _ => "",
            };
            let text = format!("{lead}{}{}", origin.names, origin.page);
            places[at].1.push(text);
        }
        last = press;
    }
    places
}

/// The warning of `by` for the world `world` with no page form.
pub(crate) fn no_page_form(world: &str, by: &str) -> String {
    format!("{world} has no page form in names.reply, so {by} sent nothing")
}

/// The warning of `by` for a page form of `world` that breaks a rule for `reason`.
pub(crate) fn bad_page_form(world: &str, reason: &str, by: &str) -> String {
    format!("the page form of {world} breaks a rule: {reason}, so {by} sent nothing")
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
        world: Option<WorldId>,
        text: &str,
        mode: SendMode,
    ) -> Result<(), String> {
        self.send_typed(world, text, mode, None)
    }

    /// [`Self::send_text`] for a text that a bound editor sent, if `origin` says where.
    ///
    /// # Errors
    ///
    /// As [`Self::send_text`].
    pub(crate) fn send_typed(
        &mut self,
        world: Option<WorldId>,
        text: &str,
        mode: SendMode,
        origin: Option<&Origin>,
    ) -> Result<(), String> {
        let nowhere = "the line goes nowhere";
        let id = world.ok_or_else(|| no_world(nowhere))?;
        let index = self.session.find_shown(id);
        let index = index.ok_or_else(|| format!("{}, so {nowhere}", self.not_shown(id)))?;
        let named = self.session.at(index).named().clone();
        // The page line of a bound editor goes into no history.
        if origin.is_none() {
            self.enter_history(Some(id), None, text);
        }
        let text = match text.strip_prefix('/') {
            Some(rest) if rest.starts_with('/') && !text.contains('\n') => rest,
            _ => text,
        };
        let texts: Vec<String> = match mode {
            SendMode::Whole => vec![text.to_owned()],
            SendMode::EachLine => text.split('\n').map(str::to_owned).collect(),
        };
        let lines = texts.into_iter().map(|text| Line {
            text,
            origin: origin.cloned(),
        });
        self.deliver(&named, lines.collect());
        Ok(())
    }

    /// Gives `texts` to the server for the world `named`, after a paced send of it ends.
    pub(crate) fn deliver(&mut self, named: &NamedWorld, texts: Vec<Line>) {
        let id = named.id();
        if self.paced.runs(id) {
            self.paced.keep(id, texts);
        } else if let Some(send) = self.session.send(named, texts) {
            self.outbox.effect(Effect::Send(send));
        }
    }

    /// The text of a notice for the world `id`, which does not show: it names the world by the
    /// name that the core holds for it. Only an id that the core does not hold has no name. The
    /// text then names no world, because a person reads no id.
    pub(crate) fn not_shown(&self, id: WorldId) -> String {
        match self.session.name_of(id) {
            Some(name) => unknown_world(name),
            None => "the list of the worlds does not hold this world".to_owned(),
        }
    }

    /// The id and the name of the world `id` for a call to the server, or none for a world that
    /// the core does not hold.
    pub(crate) fn named(&self, id: WorldId) -> Option<NamedWorld> {
        let index = self.session.find(id)?;
        Some(self.session.at(index).named().clone())
    }

    /// Starts a paced send of `texts` to `world`, with a wait of `wait_ms` milliseconds between
    /// the answer to a text and the next text. Each text goes as it is, so none runs as a command,
    /// and none goes into the history. False if the paced send does not start: a warning then says
    /// why, and no text goes.
    pub(crate) fn send_paced(&mut self, world: WorldId, texts: Vec<String>, wait_ms: u32) -> bool {
        if let Some(reason) = self.paced_refusal(world, texts.len(), wait_ms) {
            self.hint(Level::Warning, &reason);
            return false;
        }
        let wait = Duration::from_millis(wait_ms.into());
        match self.paced.start(world, texts, wait) {
            Some(first) => {
                self.send_paced_text(world, first);
                true
            }
            None => false,
        }
    }

    /// Starts the quote of `lines` for `world` with `prefix` and `ends`, as a paced send with
    /// the wait of the world. False if the quote does not start: a warning then says why, and no text goes.
    pub(crate) fn quote(
        &mut self,
        world: WorldId,
        lines: &[FoundLine],
        prefix: &str,
        ends: &QuoteEnds,
    ) -> bool {
        let Some(index) = self.session.find_shown(world) else {
            self.hint(Level::Warning, &self.not_shown(world));
            return false;
        };
        let of_world = self.session.at(index);
        let wait_ms = of_world.quote().wait_ms();
        match quote(
            world,
            lines,
            of_world.quote(),
            of_world.line_break(),
            prefix,
            ends,
        ) {
            Ok(quote) => self.send_paced(world, quote.texts, wait_ms),
            Err(refusal) => {
                let text = refusal.text(of_world.name());
                self.hint(Level::Warning, &text);
                false
            }
        }
    }

    /// What [`Self::quote`] sends for the same arguments. A world that does not show has the
    /// quote values of a world with none.
    pub(crate) fn quote_plan(
        &self,
        world: WorldId,
        lines: &[FoundLine],
        prefix: &str,
        ends: &QuoteEnds,
    ) -> QuotePlan {
        let of_world = self
            .session
            .find_shown(world)
            .map(|index| self.session.at(index));
        let defaults = QuoteValues::default();
        let values = of_world.map_or(&defaults, |of_world| of_world.quote());
        let line_break = of_world.and_then(|of_world| of_world.line_break());
        let (lines, texts) = quote(world, lines, values, line_break, prefix, ends)
            .map_or((0, 0), |quote| (quote.lines, quote.texts.len()));
        let count = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        QuotePlan {
            lines: count(lines),
            texts: count(texts),
            wait_ms: values.wait_ms(),
            prefix: values.prefix().to_owned(),
            ends: values.ends().clone(),
        }
    }

    /// Why a paced send of `count` texts to `world` with a wait of `wait_ms` does not start, or
    /// none if it starts.
    fn paced_refusal(&self, world: WorldId, count: usize, wait_ms: u32) -> Option<String> {
        if !(1..=TEXTS_MAX).contains(&count) {
            return Some(format!(
                "a send takes 1 to {TEXTS_MAX} texts, and this one has {count}"
            ));
        }
        if wait_ms > WAIT_MAX_MS {
            return Some(format!(
                "a send waits at most {WAIT_MAX_MS} ms between two texts, and this one waits {wait_ms} ms"
            ));
        }
        let Some(index) = self.session.find_shown(world) else {
            return Some(self.not_shown(world));
        };
        let name = self.session.at(index).name();
        if self.session.at(index).state() != WorldStatus::Connected {
            return Some(format!("{name} is not connected"));
        }
        // A text of a paced send never waits behind another text of its world.
        if self.paced.runs(world) || self.session.sends().released(world).is_some() {
            return Some(format!("a send to {name} still runs"));
        }
        None
    }

    /// Gives `text` of the paced send of `world` to the server. No text of the world is with the
    /// server then. If one is, the paced send ends, so that its text does not wait behind it.
    pub(crate) fn send_paced_text(&mut self, world: WorldId, text: String) {
        if self.session.sends().released(world).is_none()
            && let Some(named) = self.named(world)
            && let Some(send) = self.session.send(&named, [Line::from(text)])
        {
            self.paced.sent(world, send.id());
            self.outbox.effect(Effect::Send(send));
        } else if let Some(ended) = self.paced.end(world) {
            self.end_paced(ended, Some((Level::Warning, None)));
        }
    }

    /// What follows the end of a paced send: its notice of `level` with a reason, if it has one,
    /// and then its kept typed texts go to the server.
    pub(crate) fn end_paced(&mut self, ended: Ended, notice: Option<(Level, Option<&str>)>) {
        if let Some((level, reason)) = notice {
            let owner = Owner::World(ended.world());
            self.show_notice(&owner, level, &ended.text(reason));
        }
        let (world, kept) = ended.into_kept();
        if let Some(named) = self.named(world)
            && let Some(send) = self.session.send(&named, kept)
        {
            self.outbox.effect(Effect::Send(send));
        }
    }

    /// Stops the paced send of `world`, the world that the client showed as the current world.
    pub(crate) fn stop_paced(&mut self, world: Option<WorldId>) {
        let Some(world) = world else {
            self.hint(Level::Warning, &no_world("no send stops"));
            return;
        };
        match self.paced.stop(world) {
            Stop::None => {
                let name = self.session.name_of(world).unwrap_or_default();
                self.hint(Level::Warning, &format!("no send runs for {name}"));
            }
            // The notice comes with the answer, so it counts the text that is with the server.
            Stop::AtAnswer => {}
            Stop::Now(ended) => self.end_paced(ended, Some((Level::Info, None))),
        }
    }

    /// Keeps `returns` until the client takes the texts. Each of their worlds that does not have
    /// the focus gets its unseen mark.
    pub(crate) fn give_back(&mut self, returns: Returns) {
        for world in returns.worlds() {
            if self.session.find(world).is_some() && self.focused() != Some(world) {
                self.sight.give_back(world);
            }
        }
        self.session.give_back(returns);
    }

    /// Takes out the returned texts of the worlds of `held`, the texts of their editors. The first
    /// text of a world goes into its editor. The others and the text that the editor held go into
    /// the history of the world, as `World::take_back` says. The pages of a bound editor go to its
    /// place in the same way, and wait while `held` does not give that place.
    /// During a walk, the held text is the draft of the walk. A notice names the reason, and the
    /// count of the entries that the history kept. Each result names its world by the id that
    /// `held` gave, which can be the id from before a move of the world.
    pub(crate) fn take_returned(&mut self, held: Vec<Held>) -> Vec<Returned> {
        let mut given = BTreeMap::new();
        let mut editors = Editors::default();
        for held in held {
            let world = self.session.moved(held.world);
            given.insert(world, held.world);
            editors.held.insert((world, held.bound), held.text);
        }
        // A returned text stays until the client gave each editor that it goes to.
        let batches = self.session.take_returned(|world, lines| {
            let mut places = lines.iter().map(|line| line.origin.as_ref());
            places.all(|origin| {
                let place = origin.map(|origin| origin.place.clone());
                editors.held.contains_key(&(world, place))
            })
        });
        for batch in batches {
            match batch {
                Returns::Refused {
                    world,
                    texts,
                    reason,
                } => {
                    let kept = self.put_back(world, &texts, &mut editors);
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
                        .map(|(world, texts)| {
                            let name = self.session.name_of(*world).unwrap_or_default();
                            format!("{} of {name}", line_count(texts.len()))
                        })
                        .collect();
                    let kept = texts
                        .iter()
                        .map(|(world, texts)| self.put_back(*world, texts, &mut editors))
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
        editors
            .filled
            .into_iter()
            .filter_map(|key| {
                let text = editors.held.remove(&key)?;
                let (world, bound) = key;
                let world = given.get(&world).copied().unwrap_or(world);
                Some(Returned { world, bound, text })
            })
            .collect()
    }

    /// Puts the returned `lines` of `world` into `editors`: for each editor that they go to, the
    /// first text into the editor, and the others and the text that it held into the history.
    /// Gives the count of entries that the history kept.
    fn put_back(&mut self, world: WorldId, lines: &[Line], editors: &mut Editors) -> usize {
        let Some(index) = self.session.find(world) else {
            return 0;
        };
        let mut kept = 0;
        for (place, texts) in typed_texts(lines) {
            let [first, rest @ ..] = texts.as_slice() else {
                continue;
            };
            let tab = place.as_ref().map(|place| place.tab.clone());
            let tab = tab.as_ref();
            let key = (world, place);
            let typed = editors.held.insert(key.clone(), first.clone());
            let typed = typed.unwrap_or_default();
            if !editors.filled.contains(&key) {
                editors.filled.push(key);
            }
            let world = self.session.at_mut(index);
            // The editor of an open walk shows an entry, and its own text is the draft of the walk.
            let held = world.history_mut().end_walk(tab).unwrap_or(typed);
            kept += world.take_back(tab, &held, rest);
        }
        kept
    }

    /// Puts `text`, which the player sent or ran, into the history of `target` of `world`, and
    /// lets the server record it. No target is an editor with no binding. A text with a missing
    /// target goes into no history.
    pub(crate) fn enter_history(
        &mut self,
        world: Option<WorldId>,
        target: Option<&Target>,
        text: &str,
    ) {
        let to = match target {
            None => None,
            Some(Target::Missing) => return,
            Some(Target::All) => Some(Vec::new()),
            Some(Target::Conversation(conversation)) => Some(conversation.persons.clone()),
        };
        let tab = target.map(Target::tab_key);
        if let Some(index) = world.and_then(|world| self.session.find(world))
            && let Some(text) = self.session.at_mut(index).record(tab.as_ref(), text)
        {
            let named = self.session.at(index).named().clone();
            self.record_typed(&named, Typed { text, to });
        }
    }

    /// The input history of `tab` of `world`, the oldest entry first.
    pub(crate) fn history(&self, world: WorldId, tab: Option<&TabKey>) -> Vec<String> {
        self.session.find(world).map_or_else(Vec::new, |index| {
            let history = self.session.at(index).history();
            history.iter(tab).map(str::to_owned).collect()
        })
    }

    /// The entry before the one of the walk of `tab` of `world`. The first step keeps `draft`.
    pub(crate) fn older(
        &mut self,
        world: WorldId,
        tab: Option<&TabKey>,
        draft: String,
    ) -> Option<String> {
        let history = self.history_mut(world)?;
        history.older(tab, || draft).map(str::to_owned)
    }

    /// The entry after the one of the walk of the part `tab` of `world`, or its draft after the
    /// newest entry.
    pub(crate) fn newer(&mut self, world: WorldId, tab: Option<&TabKey>) -> Option<String> {
        self.history_mut(world)?.newer(tab)
    }

    /// The entry at `place` of the part `tab` of the history of `world`, where the walk then is. An
    /// open walk keeps its draft, and a new one keeps `draft`.
    pub(crate) fn walk_to(
        &mut self,
        world: WorldId,
        tab: Option<&TabKey>,
        place: u32,
        draft: String,
    ) -> Option<String> {
        let place = usize::try_from(place).ok()?;
        let history = self.history_mut(world)?;
        history.walk_to(tab, place, || draft).map(str::to_owned)
    }

    /// Ends the walk through the part `tab` of the history of `world`. The text that the walk kept
    /// goes into the history, unless it is one of `known`.
    pub(crate) fn end_walk(&mut self, world: WorldId, tab: Option<&TabKey>, known: &[String]) {
        if let Some(history) = self.history_mut(world)
            && let Some(draft) = history.end_walk(tab)
            && !known.contains(&draft)
            && history.push(tab, &draft)
        {
            self.outbox.mark(StatePart::History);
        }
    }

    /// The world that shows with the name `name`. For no such world, a warning says so.
    pub(crate) fn world_named(&mut self, name: &str) -> Option<WorldId> {
        let index = self.session.find_named(name);
        if index.is_none() {
            self.hint(Level::Warning, &unknown_world(name));
        }
        index.map(|index| self.session.at(index).id())
    }

    fn history_mut(&mut self, world: WorldId) -> Option<&mut History> {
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
