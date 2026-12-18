//! The search of the journal and the lines around a line: what each one holds, and the one call
//! to the server that both share.

use std::collections::VecDeque;

use mu_config::ansi::plain;
use mu_config::matching::Query;
use mu_proto::{Event, EventKind, SearchLinesResponse};

use crate::convert::convert;
use crate::edge::{AroundInfo, FoundLine, SearchInfo, SearchKinds, TextStyle, Toward};
use crate::input::{Effect, SearchFrom};

/// The lines that one step of a read asks for.
const STEP: usize = 100;

/// The most lines that the search holds, and the most lines around a line.
const LINES_MAX: usize = 1000;

/// One of the two states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Search,
    Around,
}

/// The call that runs.
#[derive(Clone, Copy, Debug)]
struct Out {
    /// The state that asked.
    target: Target,
    /// Whether that state takes the answer. A new request or the end of the state drops it.
    takes: bool,
}

/// The search, the lines around a line, and their call.
///
/// The two states have at most one call out together. A request that comes while a call runs waits. Each state
/// has at most one request that waits, and a newer request of that state replaces it. A state
/// reads while its call runs or its request waits.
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
}

/// The search of the journal.
#[derive(Debug)]
struct Search {
    world: Option<String>,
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
    world: String,
    /// The lines, oldest first.
    lines: Vec<FoundLine>,
    /// Where the next call for older lines starts, or none if the read reached the oldest line.
    older: Option<u64>,
    /// Where the next call for newer lines starts.
    newer: u64,
    /// The sides that this step still reads, each with the count of the lines that it needs.
    sides: VecDeque<(Toward, usize)>,
    answers: u64,
}

impl Searches {
    /// Starts a search, which replaces the search before it. The lines of that search stay until
    /// the first line of this one comes.
    #[must_use]
    pub(crate) fn search(
        &mut self,
        world: Option<String>,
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

    /// Opens the lines around the event `event` of `world`, in place of the ones before.
    #[must_use]
    pub(crate) fn around(&mut self, world: String, event: u64) -> Option<Effect> {
        let answers = self.around.as_ref().map_or(0, |around| around.answers);
        self.around = Some(Around {
            world,
            lines: Vec::new(),
            older: Some(event.saturating_add(1)),
            newer: event,
            sides: [(Toward::Older, STEP), (Toward::Newer, STEP)].into(),
            answers,
        });
        self.drop_answer(Target::Around);
        self.ask(Target::Around)
    }

    /// Reads one more step of the lines on the side `toward`. While a read runs, the step waits
    /// behind it, unless the read already holds that side.
    #[must_use]
    pub(crate) fn around_more(&mut self, toward: Toward) -> Option<Effect> {
        let reads = self.reads(Target::Around);
        let around = self.around.as_mut()?;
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

    /// Closes the lines around a line.
    pub(crate) fn around_close(&mut self) {
        self.around = None;
        self.end(Target::Around);
    }

    /// At most `count` of the lines around a line directly before the event `before`, or the
    /// newest ones for none.
    pub(crate) fn around_page(&self, before: Option<u64>, count: u32) -> Vec<FoundLine> {
        let lines = self.around.as_ref().map(|around| &around.lines);
        lines.map_or_else(Vec::new, |lines| page(lines, before, count))
    }

    /// Takes the answer of the call that runs, and gives the next call. `line_breaks` gives the
    /// line break of a world.
    #[must_use]
    pub(crate) fn answered(
        &mut self,
        result: Result<Box<SearchLinesResponse>, String>,
        line_breaks: LineBreaks<'_>,
    ) -> Option<Effect> {
        let out = self.out.take()?;
        let answer = match result {
            Ok(answer) => answer,
            Err(reason) => {
                self.waits.clear();
                if self.search.is_some() || self.around.is_some() {
                    self.failure = Some(reason);
                }
                return None;
            }
        };
        let mut goes_on = false;
        if out.takes {
            // The call started after the last new journal of the stream, so its journal is the
            // newer one.
            let held = self.journal.replace(answer.journal_id.clone());
            if held.is_some_and(|held| held != answer.journal_id) {
                self.close();
                return None;
            }
            goes_on = match out.target {
                Target::Search => {
                    let search = self.search.as_mut();
                    search.map(|search| search.take(&answer, line_breaks))
                }
                Target::Around => {
                    let around = self.around.as_mut();
                    around.map(|around| around.take(&answer, line_breaks))
                }
            }
            .unwrap_or(false);
        }
        if goes_on {
            // The step goes on behind the requests that wait.
            self.wait(out.target);
        }
        self.send_next()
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
    pub(crate) fn keep_worlds(&mut self, shown: impl Fn(&str) -> bool) {
        let gone = |world: Option<&String>| world.is_some_and(|world| !shown(world));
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

    /// Sends the first request that waits and still needs a call.
    fn send_next(&mut self) -> Option<Effect> {
        while let Some(target) = self.waits.pop_front() {
            let effect = self.send(target);
            if effect.is_some() {
                return effect;
            }
        }
        None
    }

    fn send(&mut self, target: Target) -> Option<Effect> {
        let effect = match target {
            Target::Search => self.search.as_ref().and_then(Search::call),
            Target::Around => self.around.as_ref().and_then(Around::call),
        }?;
        self.out = Some(Out {
            target,
            takes: true,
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

    /// Ends the requests of `target`, whose state closed. With no open state, a reason that waits
    /// goes too.
    fn end(&mut self, target: Target) {
        self.drop_answer(target);
        self.waits.retain(|waits| *waits != target);
        if self.search.is_none() && self.around.is_none() {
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
    fn take(&mut self, answer: &SearchLinesResponse, line_breaks: LineBreaks<'_>) -> bool {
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
            found.map(|event| line(event, Some(&self.query), line_breaks)),
        );
        self.call().is_some()
    }
}

impl Around {
    /// The next call, or none if the step needs no line.
    fn call(&self) -> Option<Effect> {
        let &(toward, need) = self.sides.front()?;
        let from = match toward {
            Toward::Older => SearchFrom::Before(self.older?),
            Toward::Newer => SearchFrom::After(self.newer),
        };
        Some(Effect::SearchLines {
            world: Some(self.world.clone()),
            query: String::new(),
            kinds: SearchKinds::All,
            from,
            limit: count(need),
        })
    }

    /// Takes `answer` for the first side of the step. Its lines are the newest first for the older
    /// side, and the oldest first for the newer side. `true` if the step goes on.
    fn take(&mut self, answer: &SearchLinesResponse, line_breaks: LineBreaks<'_>) -> bool {
        self.answers += 1;
        let Some((toward, need)) = self.sides.pop_front() else {
            return false;
        };
        let next = (answer.next != 0).then_some(answer.next);
        let found = answer
            .events
            .iter()
            .map(|event| line(event, None, line_breaks));
        match toward {
            Toward::Older => {
                self.lines.splice(0..0, found.rev());
                self.older = next;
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
                    self.older = self.lines.first().map(|first| first.seq);
                }
            }
        }
        let left = need.saturating_sub(answer.events.len());
        if next.is_some() && left > 0 {
            self.sides.push_front((toward, left));
        }
        self.call().is_some()
    }
}

/// The line break of a world by its id, if the core knows one.
type LineBreaks<'a> = &'a dyn Fn(&str) -> Option<&'a str>;

/// The line of `event`, with the characters that `query` matches. The text is the one that
/// [`plain`] gives, which the server matches on. A sent line gets a line feed for each line break
/// of its world, and no run. Its match runs on the text with the line feeds, so a word of the
/// search text that holds the line break of the world marks no character of a sent line.
fn line(event: &Event, query: Option<&Query>, line_breaks: LineBreaks<'_>) -> FoundLine {
    let sent = event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT);
    let text = plain(&event.text);
    let (text, runs) = if sent {
        let line_break = line_breaks(&event.world).filter(|text| !text.is_empty());
        let text = line_break.map_or_else(|| text.to_string(), |it| text.replace(it, "\n"));
        (text, Vec::new())
    } else {
        let runs = convert(&event.text, &mut TextStyle::default()).runs;
        (text.into_owned(), runs)
    };
    let places = query.and_then(|query| query.find(&text));
    FoundLine {
        seq: event.seq,
        world: event.world.clone(),
        time_ms: event.time_ms,
        sent,
        text,
        runs,
        matched: places.map_or_default(|places| places.marked),
    }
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
