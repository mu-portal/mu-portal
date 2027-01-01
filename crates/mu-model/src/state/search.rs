//! The search of the journal and the lines around a line: what each one holds, and the one call
//! to the server that they share with the find of the lines around a line.

use std::collections::VecDeque;

use mu_client::{NamedWorld, WorldId};
use mu_config::ansi::plain;
use mu_config::matching::Query;
use mu_proto::{Event, EventKind, SearchLinesResponse};

use crate::convert::convert;
use crate::edge::{
    AroundInfo, FindResult, FoundLine, SearchInfo, SearchKinds, StyledText, TextStyle, Toward,
};
use crate::input::{Effect, SearchFrom};
use crate::text::{clean, parts};

/// The lines that one step of a read asks for.
const STEP: usize = 100;

/// The most lines that the search holds, and the most lines around a line.
const LINES_MAX: usize = 1000;

/// What a call is for: one of the two states, the find of the lines around a line, or a step of
/// the fill of a history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Search,
    Around,
    Find,
    Fill,
}

/// What the answer of the call that ran gives.
#[derive(Debug)]
pub(crate) enum Answered {
    /// The next call, if one goes.
    Next(Option<Box<Effect>>),
    /// The answer of a step of the fill. No call goes until the fill gives its next step.
    Fill(Result<Box<SearchLinesResponse>, String>),
}

/// The call that runs.
#[derive(Clone, Copy, Debug)]
struct Out {
    /// The state that asked.
    target: Target,
    /// Whether that state takes the answer. A new request or the end of the state drops it.
    takes: bool,
    /// The world that the call names, or none for a search of each world.
    world: Option<WorldId>,
}

/// The search, the lines around a line with their find, the steps of the fill of a history, and
/// their call.
///
/// The four have at most one call out together. A request that comes while a call runs waits.
/// Each of them has at most one request that waits, and a newer request of the same one replaces
/// it. A state reads while its call runs or its request waits. A step of the fill goes after
/// each other request that waits.
#[derive(Debug, Default)]
pub(crate) struct Searches {
    search: Option<Search>,
    around: Option<Around>,
    out: Option<Out>,
    /// The states whose requests wait for the end of the call that runs, in the order of the
    /// requests. Each state is there at most one time.
    waits: VecDeque<Target>,
    /// The reason of a failed call that the client did not take.
    failure: Option<String>,
    /// The id of the journal of the lines.
    journal: Option<String>,
    /// The step of the fill that waits.
    fill: Option<Effect>,
}

/// The search of the journal.
#[derive(Debug)]
struct Search {
    /// The world, or none for a search of each world. Its id goes into the request.
    world: Option<NamedWorld>,
    text: String,
    query: Query,
    kinds: SearchKinds,
    /// The lines, oldest first.
    lines: Vec<FoundLine>,
    /// Whether the lines are the ones of the search before. They stay until an answer holds a line
    /// of this search, or says that the read reached the oldest line.
    earlier: bool,
    /// Whether an answer for this search text came.
    answered: bool,
    /// Where the next call starts, or none if the read reached the oldest line.
    next: Option<u64>,
    reached_ms: Option<i64>,
    /// The count of the lines that this step of the read has.
    step: usize,
    answers: u64,
}

/// The lines around a line.
#[derive(Debug)]
struct Around {
    /// The world. Its id goes into the request.
    world: NamedWorld,
    /// The kinds of each call for these lines and of each find.
    kinds: SearchKinds,
    /// The search text, whose matched characters a page gives, and which a find looks for.
    text: String,
    query: Query,
    /// The lines, oldest first.
    lines: Vec<FoundLine>,
    /// Where the next call for older lines starts, or none if the read reached the oldest line.
    older: Option<SearchFrom>,
    /// Where the next call for newer lines starts.
    newer: u64,
    /// The sides that this step still reads, each with the count of the lines that it needs.
    sides: VecDeque<(Toward, usize)>,
    /// The find that waits or runs.
    find: Option<Find>,
    /// The line that a find gave and that these lines did not hold, with the side of the find.
    /// The lines around it are on the way, and the find ends when they came.
    landing: Option<(u64, Toward)>,
    /// What the last find gave.
    found: Option<FindResult>,
    /// The count of the answers that these lines and their finds took, and of the changes of the
    /// search text.
    answers: u64,
}

/// A find: the read for the next line that matches the search text.
#[derive(Clone, Copy, Debug)]
struct Find {
    /// Where the next call starts.
    from: SearchFrom,
    /// The side of the lines that the find reads.
    toward: Toward,
}

/// What follows the answer of a find.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AfterFind {
    /// The find ended.
    Done,
    /// The find reads on from the place that the answer named.
    Again,
    /// The find gave a line that the lines do not hold, so the lines around it open.
    Open,
}

impl Searches {
    /// Starts a search, which replaces the search before it. The lines of that search stay until
    /// the first line of this one comes.
    #[must_use]
    pub(crate) fn search(
        &mut self,
        world: Option<NamedWorld>,
        text: String,
        kinds: SearchKinds,
    ) -> Option<Effect> {
        let before = self.search.take();
        self.search = Some(Search {
            world,
            query: Query::new(&text),
            text,
            kinds,
            earlier: true,
            answered: false,
            step: 0,
            ..before.unwrap_or_else(Search::empty)
        });
        self.drop_answer(Target::Search);
        self.ask(Target::Search)
    }

    /// Reads the next step of the search, if it does not read and can hold more lines.
    #[must_use]
    pub(crate) fn search_more(&mut self) -> Option<Effect> {
        if self.reads(Target::Search) || !self.search.as_mut()?.start_step() {
            return None;
        }
        self.ask(Target::Search)
    }

    /// Closes the search.
    pub(crate) fn search_close(&mut self) {
        self.search = None;
        self.end(Target::Search);
    }

    /// At most `count` lines of the search directly before the event `before`, or its newest
    /// lines for none.
    pub(crate) fn search_page(&self, before: Option<u64>, count: u32) -> Vec<FoundLine> {
        let lines = self.search.as_ref().map(|search| &search.lines);
        lines.map_or_else(Vec::new, |lines| page(lines, before, count))
    }

    /// Opens the lines of `kinds` around the event `event` of `world`, in place of the ones
    /// before. For no event, it opens the newest lines. The search text of the lines before stays,
    /// and their find ends.
    #[must_use]
    pub(crate) fn around(
        &mut self,
        world: NamedWorld,
        event: Option<u64>,
        kinds: SearchKinds,
    ) -> Option<Effect> {
        let before = self.around.take();
        let (text, answers) = before.map_or_else(
            || (String::new(), 0),
            |before| (before.text, before.answers),
        );
        let mut around = Around {
            world,
            kinds,
            query: Query::new(&text),
            text,
            lines: Vec::new(),
            older: None,
            newer: 0,
            sides: VecDeque::new(),
            find: None,
            landing: None,
            found: None,
            answers,
        };
        around.open(event);
        self.around = Some(around);
        self.end_find();
        self.drop_answer(Target::Around);
        self.ask(Target::Around)
    }

    /// Gives the lines around a line the search text `text`. A page then gives the characters of
    /// each line that match it. A find for the text before ends.
    pub(crate) fn around_text(&mut self, text: String) {
        let Some(around) = &mut self.around else {
            return;
        };
        if around.text == text {
            return;
        }
        around.query = Query::new(&text);
        around.text = text;
        around.answers += 1;
        around.find = None;
        around.landing = None;
        self.end_find();
    }

    /// Starts a find for the next line that matches the search text: from the event `from` to the
    /// side `toward`, or from the newest line to older lines for no event. It replaces the find
    /// before it, whose answer changes nothing. With an empty search text, it does nothing.
    #[must_use]
    pub(crate) fn around_find(&mut self, from: Option<u64>, toward: Toward) -> Option<Effect> {
        let around = self.around.as_mut()?;
        if around.text.is_empty() {
            return None;
        }
        let (from, toward) = match (from, toward) {
            (None, _) => (SearchFrom::Newest, Toward::Older),
            (Some(event), Toward::Older) => (SearchFrom::Before(event), Toward::Older),
            (Some(event), Toward::Newer) => (SearchFrom::After(event), Toward::Newer),
        };
        around.find = Some(Find { from, toward });
        around.landing = None;
        around.found = None;
        self.drop_answer(Target::Find);
        self.ask(Target::Find)
    }

    /// Reads one more step of the lines on the side `toward`. While a read runs, the step waits
    /// behind it, unless the read already holds that side. Until the read of the newest lines
    /// gives its first line, the newer lines are the newest ones, so the step goes on with
    /// that read.
    #[must_use]
    pub(crate) fn around_more(&mut self, toward: Toward) -> Option<Effect> {
        let reads = self.reads(Target::Around);
        let around = self.around.as_mut()?;
        let toward = if around.newer == 0 && around.older.is_some() {
            Toward::Older
        } else {
            toward
        };
        if toward == Toward::Older && around.older.is_none() {
            return None;
        }
        if !reads {
            around.sides.clear();
        }
        if around.sides.iter().any(|&(side, _)| side == toward) {
            return None;
        }
        around.sides.push_back((toward, STEP));
        if reads {
            None
        } else {
            self.ask(Target::Around)
        }
    }

    /// Closes the lines around a line, and ends their find.
    pub(crate) fn around_close(&mut self) {
        self.around = None;
        self.end_find();
        self.end(Target::Around);
    }

    /// At most `count` of the lines around a line directly before the event `before`, or the
    /// newest ones for none. Each line has the characters that match the search text.
    pub(crate) fn around_page(&self, before: Option<u64>, count: u32) -> Vec<FoundLine> {
        let Some(around) = &self.around else {
            return Vec::new();
        };
        let mut lines = page(&around.lines, before, count);
        for line in &mut lines {
            line.matched = around.matched(&line.text);
        }
        lines
    }

    /// Lets `step`, a step of the fill, wait behind the other requests, and gives the next call if
    /// none runs. With no step, it only gives that call.
    #[must_use]
    pub(crate) fn fill(&mut self, step: Option<Effect>) -> Option<Effect> {
        if step.is_some() {
            self.fill = step;
            self.wait(Target::Fill);
        }
        if self.out.is_some() {
            return None;
        }
        self.send_next()
    }

    /// Ends the step of the fill that waits or runs, so that its answer changes nothing.
    pub(crate) fn drop_fill(&mut self) {
        self.fill = None;
        self.end(Target::Fill);
    }

    /// Takes the answer of the call that runs, and gives the next call. The lines of the answer
    /// follow `rules`. The answer of a step of the fill goes to the fill, and a failed
    /// call of another state keeps the step of the fill that waits.
    #[must_use]
    pub(crate) fn answered(
        &mut self,
        result: Result<Box<SearchLinesResponse>, String>,
        rules: LineRules<'_>,
    ) -> Answered {
        let Some(out) = self.out.take() else {
            return Answered::Next(None);
        };
        if out.target == Target::Fill {
            if out.takes {
                return Answered::Fill(result);
            }
            return Answered::Next(self.send_next().map(Box::new));
        }
        let answer = match result {
            Ok(answer) => answer,
            Err(reason) => {
                self.waits.retain(|waits| *waits == Target::Fill);
                if let Some(around) = &mut self.around {
                    around.find = None;
                    around.landing = None;
                }
                if self.search.is_some() || self.around.is_some() {
                    self.failure = Some(reason);
                }
                return Answered::Next(self.send_next().map(Box::new));
            }
        };
        let mut goes_on = false;
        if out.takes {
            // The call started after the last new journal of the stream, so its journal is the
            // newer one.
            let held = self.journal.replace(answer.journal_id.clone());
            if held.is_some_and(|held| held != answer.journal_id) {
                self.close();
                return Answered::Next(self.send_next().map(Box::new));
            }
            goes_on = match out.target {
                Target::Search => {
                    let search = self.search.as_mut();
                    search.map(|search| search.take(&answer, rules))
                }
                Target::Around => {
                    let around = self.around.as_mut();
                    around.map(|around| around.take(&answer, rules))
                }
                Target::Find => {
                    let around = self.around.as_mut();
                    let after = around.map(|around| around.take_find(&answer));
                    if after == Some(AfterFind::Open) {
                        // No call of the lines is out, because this call was the one call.
                        self.wait(Target::Around);
                    }
                    Some(after == Some(AfterFind::Again))
                }
                Target::Fill => None,
            }
            .unwrap_or(false);
        }
        if goes_on {
            // The step goes on behind the requests that wait.
            self.wait(out.target);
        }
        Answered::Next(self.send_next().map(Box::new))
    }

    /// Notes the journal `id` of the event stream. Another journal than the one before closes the
    /// search and the lines around a line.
    pub(crate) fn journal(&mut self, id: &str) {
        let held = self.journal.replace(id.to_owned());
        if held.is_some_and(|held| held != id) {
            self.close();
        }
    }

    /// Closes the search of a world that `shown` does not take, and the lines around a line of
    /// such a world.
    pub(crate) fn keep_worlds(&mut self, shown: impl Fn(WorldId) -> bool) {
        let gone = |world: Option<&NamedWorld>| world.is_some_and(|world| !shown(world.id()));
        if gone(
            self.search
                .as_ref()
                .and_then(|search| search.world.as_ref()),
        ) {
            self.search_close();
        }
        if gone(self.around.as_ref().map(|around| &around.world)) {
            self.around_close();
        }
    }

    /// Gives the search and the lines around a line of the world `from` the id and the name
    /// `to`: the world has another name, or it moved to another id. A call that runs keeps its
    /// request.
    pub(crate) fn rename(&mut self, from: WorldId, to: &NamedWorld) {
        let search = self
            .search
            .as_mut()
            .and_then(|search| search.world.as_mut());
        let around = self.around.as_mut().map(|around| &mut around.world);
        for world in search.into_iter().chain(around) {
            if world.id() == from {
                world.clone_from(to);
            }
        }
        if let Some(out) = &mut self.out
            && out.world == Some(from)
        {
            out.world = Some(to.id());
        }
    }

    /// The world that the call that runs names, or none for a search of each world and for no
    /// call.
    pub(crate) fn asked(&self) -> Option<WorldId> {
        self.out.and_then(|out| out.world)
    }

    /// Takes the reason of a failed call.
    pub(crate) const fn take_failure(&mut self) -> Option<String> {
        self.failure.take()
    }

    /// Whether the reason of a failed call waits for the client.
    pub(crate) const fn failed(&self) -> bool {
        self.failure.is_some()
    }

    pub(crate) fn search_info(&self) -> Option<SearchInfo> {
        let search = self.search.as_ref()?;
        Some(SearchInfo {
            lines: count(search.lines.len()),
            reading: self.reads(Target::Search),
            more: search.next.is_some(),
            reached_ms: search.reached_ms,
            earlier: search.earlier,
            answers: search.answers,
        })
    }

    pub(crate) fn around_info(&self) -> Option<AroundInfo> {
        let around = self.around.as_ref()?;
        Some(AroundInfo {
            lines: count(around.lines.len()),
            reading: self.reads(Target::Around),
            older: around.older.is_some(),
            answers: around.answers,
            finding: around.find.is_some() || around.landing.is_some(),
            found: around.found,
        })
    }

    /// Whether the call of `target` runs and its state takes the answer, or its request waits.
    fn reads(&self, target: Target) -> bool {
        let runs = self
            .out
            .is_some_and(|out| out.target == target && out.takes);
        runs || self.waits.contains(&target)
    }

    /// Sends the request of `target`, or lets it wait for the end of the call that runs.
    fn ask(&mut self, target: Target) -> Option<Effect> {
        if self.out.is_some() {
            self.wait(target);
            return None;
        }
        self.send(target)
    }

    /// Lets the request of `target` wait, behind the requests that wait already.
    fn wait(&mut self, target: Target) {
        if !self.waits.contains(&target) {
            self.waits.push_back(target);
        }
    }

    /// Sends the first request that waits and still needs a call. A step of the fill goes after
    /// the requests of the other states.
    fn send_next(&mut self) -> Option<Effect> {
        loop {
            let first = self.waits.iter().position(|waits| *waits != Target::Fill);
            let at =
                first.or_else(|| self.waits.iter().position(|waits| *waits == Target::Fill))?;
            let target = self.waits.remove(at)?;
            let effect = self.send(target);
            if effect.is_some() {
                return effect;
            }
        }
    }

    fn send(&mut self, target: Target) -> Option<Effect> {
        let effect = match target {
            Target::Search => self.search.as_ref().and_then(Search::call),
            Target::Around => self.around.as_ref().and_then(Around::call),
            Target::Find => self.around.as_ref().and_then(Around::find_call),
            Target::Fill => self.fill.take(),
        }?;
        let world = match &effect {
            Effect::SearchLines { world, .. } => world.as_ref().map(NamedWorld::id),
            Effect::FillStep { world, .. } => Some(world.id()),
            _ => None,
        };
        self.out = Some(Out {
            target,
            takes: true,
            world,
        });
        Some(effect)
    }

    /// Drops the answer of the call that runs, if `target` asked.
    fn drop_answer(&mut self, target: Target) {
        if let Some(out) = &mut self.out
            && out.target == target
        {
            out.takes = false;
        }
    }

    /// Ends the call and the request of a find, so that its answer changes nothing.
    fn end_find(&mut self) {
        self.drop_answer(Target::Find);
        self.waits.retain(|waits| *waits != Target::Find);
    }

    /// Ends the requests of `target`, whose state closed. With no open state, a reason that waits
    /// goes too.
    fn end(&mut self, target: Target) {
        self.drop_answer(target);
        self.waits.retain(|waits| *waits != target);
        if target != Target::Fill && self.search.is_none() && self.around.is_none() {
            self.failure = None;
        }
    }

    /// Closes both states.
    fn close(&mut self) {
        self.search_close();
        self.around_close();
    }
}

impl Search {
    /// A search with no line.
    fn empty() -> Self {
        Self {
            world: None,
            text: String::new(),
            query: Query::new(""),
            kinds: SearchKinds::All,
            lines: Vec::new(),
            earlier: true,
            answered: false,
            next: None,
            reached_ms: None,
            step: 0,
            answers: 0,
        }
    }

    /// Starts a new step, if the search can get more lines: no answer came yet, or older lines can
    /// match and the search holds fewer lines than it can.
    fn start_step(&mut self) -> bool {
        let more = !self.answered || (self.next.is_some() && self.held() < LINES_MAX);
        if more {
            self.step = 0;
        }
        more
    }

    /// The count of the lines of this search.
    const fn held(&self) -> usize {
        if self.earlier { 0 } else { self.lines.len() }
    }

    /// The next call, or none if the search needs no line.
    fn call(&self) -> Option<Effect> {
        let (from, held) = match (self.answered, self.next) {
            (false, _) => (SearchFrom::Newest, 0),
            (true, Some(next)) => (SearchFrom::Before(next), self.held()),
            (true, None) => return None,
        };
        let limit = (STEP - self.step.min(STEP)).min(LINES_MAX - held.min(LINES_MAX));
        (limit > 0).then(|| Effect::SearchLines {
            world: self.world.clone(),
            query: self.text.clone(),
            kinds: self.kinds,
            from,
            limit: count(limit),
        })
    }

    /// Takes `answer`, whose lines are the newest first. `true` if the step goes on.
    fn take(&mut self, answer: &SearchLinesResponse, rules: LineRules<'_>) -> bool {
        if !self.answered {
            self.reached_ms = None;
            self.answered = true;
        }
        self.answers += 1;
        self.next = (answer.next != 0).then_some(answer.next);
        if answer.reached_time_ms != 0 {
            self.reached_ms = Some(answer.reached_time_ms);
        }
        if self.earlier {
            if answer.events.is_empty() && self.next.is_some() {
                return self.call().is_some();
            }
            self.lines.clear();
            self.earlier = false;
        }
        self.step += answer.events.len();
        let found = answer.events.iter().rev();
        self.lines.splice(
            0..0,
            found.filter_map(|event| line(event, Some(&self.query), rules)),
        );
        self.call().is_some()
    }
}

impl Around {
    /// Drops the lines, and starts the read of the lines around `event`: the lines that end with
    /// it, and then the lines after it. For no event, the read of the newest lines.
    fn open(&mut self, event: Option<u64>) {
        self.lines.clear();
        if let Some(event) = event {
            self.older = Some(SearchFrom::Before(event.saturating_add(1)));
            self.newer = event;
            self.sides = [(Toward::Older, STEP), (Toward::Newer, STEP)].into();
        } else {
            self.older = Some(SearchFrom::Newest);
            self.newer = 0;
            self.sides = [(Toward::Older, STEP)].into();
        }
    }

    /// The next call, or none if the step needs no line.
    fn call(&self) -> Option<Effect> {
        let &(toward, need) = self.sides.front()?;
        let from = match toward {
            Toward::Older => self.older?,
            Toward::Newer => SearchFrom::After(self.newer),
        };
        Some(Effect::SearchLines {
            world: Some(self.world.clone()),
            query: String::new(),
            kinds: self.kinds,
            from,
            limit: count(need),
        })
    }

    /// The next call of the find, or none with no find.
    fn find_call(&self) -> Option<Effect> {
        let find = self.find?;
        Some(Effect::SearchLines {
            world: Some(self.world.clone()),
            query: self.text.clone(),
            kinds: self.kinds,
            from: find.from,
            limit: 1,
        })
    }

    /// Takes `answer` for the find. A line that these lines hold ends the find. Another line opens
    /// the lines around it, and the find ends when they came. With no line, the find reads on from
    /// the place that the answer names, or ends at the end of the journal.
    fn take_find(&mut self, answer: &SearchLinesResponse) -> AfterFind {
        let Some(find) = self.find.take() else {
            return AfterFind::Done;
        };
        self.answers += 1;
        let Some(event) = answer.events.first() else {
            if answer.next == 0 {
                self.found = Some(FindResult::NoLine(find.toward));
                return AfterFind::Done;
            }
            let from = match find.toward {
                Toward::Older => SearchFrom::Before(answer.next),
                Toward::Newer => SearchFrom::After(answer.next),
            };
            self.find = Some(Find { from, ..find });
            return AfterFind::Again;
        };
        if self.holds(event.seq) {
            self.found = Some(FindResult::Line(event.seq));
            return AfterFind::Done;
        }
        self.open(Some(event.seq));
        self.landing = Some((event.seq, find.toward));
        AfterFind::Open
    }

    /// Whether the lines hold the line of the event `seq`.
    fn holds(&self, seq: u64) -> bool {
        self.lines
            .binary_search_by_key(&seq, |line| line.seq)
            .is_ok()
    }

    /// The places of the characters of `text` that match the search text.
    fn matched(&self, text: &str) -> Vec<u32> {
        if self.query.text().trim().is_empty() {
            return Vec::new();
        }
        let places = self.query.find(text);
        places.map_or_default(|places| places.marked)
    }

    /// Takes `answer` for the first side of the step. Its lines are the newest first for the older
    /// side, and the oldest first for the newer side. `true` if the step goes on.
    fn take(&mut self, answer: &SearchLinesResponse, rules: LineRules<'_>) -> bool {
        self.answers += 1;
        let Some((toward, need)) = self.sides.pop_front() else {
            return false;
        };
        let next = (answer.next != 0).then_some(answer.next);
        let found = answer.events.iter();
        let found = found.filter_map(|event| line(event, None, rules));
        match toward {
            Toward::Older => {
                self.lines.splice(0..0, found.rev());
                self.older = next.map(SearchFrom::Before);
                if self.newer == 0 {
                    // The read of the newest lines has no place for newer lines until its
                    // first line comes, and an answer can hold no line.
                    self.newer = self.lines.last().map_or(0, |last| last.seq);
                }
                if self.lines.len() > LINES_MAX {
                    self.lines.truncate(LINES_MAX);
                    self.newer = self.lines.last().map_or(self.newer, |last| last.seq);
                }
            }
            Toward::Newer => {
                self.lines.extend(found);
                let newest = self.lines.last().map(|last| last.seq);
                self.newer = next.or(newest).map_or(self.newer, |at| at.max(self.newer));
                let over = self.lines.len().saturating_sub(LINES_MAX);
                if over > 0 {
                    self.lines.drain(..over);
                    let oldest = self.lines.first().map(|first| first.seq);
                    self.older = oldest.map(SearchFrom::Before);
                }
            }
        }
        let left = need.saturating_sub(answer.events.len());
        if next.is_some() && left > 0 {
            self.sides.push_front((toward, left));
        }
        let goes_on = self.call().is_some();
        if !goes_on && let Some((event, toward)) = self.landing.take() {
            // The lines around the line of a find came, so the find ends.
            self.found = Some(if self.holds(event) {
                FindResult::Line(event)
            } else {
                FindResult::NoLine(toward)
            });
        }
        goes_on
    }
}

/// The line break of a world, if the core knows one.
pub(super) type LineBreaks<'a> = &'a dyn Fn(WorldId) -> Option<&'a str>;

/// What the state says about the lines of an answer.
#[derive(Clone, Copy)]
pub(crate) struct LineRules<'a> {
    line_breaks: LineBreaks<'a>,
    /// Whether text of a game can blink.
    blink: bool,
}

impl<'a> LineRules<'a> {
    pub(super) const fn new(line_breaks: LineBreaks<'a>, blink: bool) -> Self {
        Self { line_breaks, blink }
    }
}

/// The text of the sent line `event` for the input history, with a line feed for each line break of
/// its world. It is the text as the player gave it, so it keeps a hidden character.
pub(super) fn sent_text(event: &Event, line_breaks: LineBreaks<'_>) -> String {
    let line_break = WorldId::parse(&event.world_id).and_then(line_breaks);
    let parts = parts(&event.text, line_break);
    let texts: Vec<_> = parts.into_iter().map(plain).collect();
    texts.join("\n")
}

/// The line of `event`, with the characters that `query` matches. The text is the one that the
/// screen shows. The server matches on the text of [`plain`], which also holds the hidden
/// characters. A sent line gets a line feed for each line break of its world, and no run. Its match
/// runs on the text with the line feeds, so a word of the search text that holds the line break of
/// the world marks no character of a sent line. None for an event with no id of a world.
fn line(event: &Event, query: Option<&Query>, rules: LineRules<'_>) -> Option<FoundLine> {
    let world = WorldId::parse(&event.world_id)?;
    let sent = event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT);
    let StyledText {
        text,
        runs,
        left_out,
    } = if sent {
        let parts = parts(&event.text, (rules.line_breaks)(world));
        let shown: Vec<String> = parts.into_iter().map(|part| clean(&plain(part))).collect();
        shown.join("\n").as_str().into()
    } else {
        convert(&event.text, &mut TextStyle::default(), rules.blink)
    };
    let places = query.and_then(|query| query.find(&text));
    Some(FoundLine {
        seq: event.seq,
        world,
        world_name: event.world.clone(),
        time_ms: event.time_ms,
        sent,
        text,
        runs,
        left_out,
        matched: places.map_or_default(|places| places.marked),
    })
}

/// At most `count` of `lines` directly before the event `before`, or the newest ones for none.
fn page(lines: &[FoundLine], before: Option<u64>, count: u32) -> Vec<FoundLine> {
    let end = before.map_or(lines.len(), |before| {
        lines.partition_point(|line| line.seq < before)
    });
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    lines[end.saturating_sub(count)..end].to_vec()
}

fn count(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}
