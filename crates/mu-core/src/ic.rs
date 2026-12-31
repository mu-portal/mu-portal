//! The events around a line, which decide with the patterns whether the line is an IC line: the
//! text of a login, the answer to a command, and the neighbors of an empty line.

use std::collections::VecDeque;
use std::time::{Duration, SystemTime};

use mu_config::ansi::has_visible_text;
use mu_config::matching::Query;

use crate::event::{Event, EventKind, Seq};
use crate::journal::{Journal, JournalError, LineKinds, SearchRequest, SearchStart, only_in_main};
use crate::world::Ic;
use crate::world_name::WorldName;

/// The limits of the reads around the lines of one call. Each one counts events of the world of the
/// line, but `call` counts each row that the journal examined.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    /// How far after a line the event that ends a login screen can be.
    pub(crate) ahead: usize,
    /// How far on each side of a line a question reads.
    pub(crate) most: usize,
    /// The events of one read.
    pub(crate) block: usize,
    /// The rows of all reads of one call. A call that passes it stops after its line.
    pub(crate) call: usize,
}

impl Limits {
    /// The limits of a search.
    pub(crate) const SEARCH: Self = Self {
        ahead: 500,
        most: 20_000,
        block: 1024,
        call: 100_000,
    };
}

/// What an event is for the lines around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Connect,
    Disconnect,
    Login,
    /// A line of the player that is a scene command.
    Scene,
    /// Another line of the player.
    Command,
    /// A line of the game with visible text, whose one stream is `main`.
    Text,
    Other,
}

/// One event of a window, with no text.
#[derive(Clone, Copy, Debug)]
struct Row {
    seq: Seq,
    time: SystemTime,
    mark: Mark,
}

impl Row {
    fn of(event: &Event, ic: &Ic) -> Self {
        let mark = match event.kind {
            EventKind::Connected => Mark::Connect,
            EventKind::Disconnected => Mark::Disconnect,
            EventKind::Login => Mark::Login,
            _ if LineKinds::SENT.holds(event) => {
                if ic.is_scene(&event.text) {
                    Mark::Scene
                } else {
                    Mark::Command
                }
            }
            _ if LineKinds::GAME.holds(event)
                && only_in_main(event)
                && has_visible_text(&event.text) =>
            {
                Mark::Text
            }
            _ => Mark::Other,
        };
        Self {
            seq: event.seq,
            time: event.time,
            mark,
        }
    }
}

/// The reads of one call around its lines. No read holds the lock of the journal longer than one
/// block.
pub(crate) struct Reader<'a> {
    journal: &'a dyn Journal,
    limits: Limits,
    /// The rows that the journal examined so far.
    examined: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(journal: &'a dyn Journal, limits: Limits) -> Self {
        Self {
            journal,
            limits,
            examined: 0,
        }
    }

    /// Whether the reads passed the limit of a call.
    pub(crate) fn is_spent(&self) -> bool {
        self.examined > self.limits.call
    }

    /// The next `count` events of `world` from `start`, each through `map`, and whether the journal
    /// has no more of them.
    fn events<T>(
        &mut self,
        world: &WorldName,
        start: SearchStart,
        count: usize,
        map: impl Fn(Event) -> T,
    ) -> Result<(Vec<T>, bool), JournalError> {
        let mut request = SearchRequest {
            world: Some(world.clone()),
            query: Query::new(""),
            kinds: LineKinds::EVERY,
            start,
            limit: count,
            step: self.limits.block,
            only_main: false,
        };
        let mut found = Vec::new();
        loop {
            request.limit = count - found.len();
            let page = self.journal.search(&request)?;
            self.examined += page.examined;
            found.extend(page.events.into_iter().map(&map));
            let Some(next) = page.next else {
                return Ok((found, true));
            };
            if found.len() >= count {
                return Ok((found, false));
            }
            request.start = request.start_after(next);
        }
    }

    /// The event `seq` of `world`, or none if the journal no longer holds it.
    pub(crate) fn event(
        &mut self,
        world: &WorldName,
        seq: Seq,
    ) -> Result<Option<Event>, JournalError> {
        let start = SearchStart::Before(seq.next());
        let (events, _) = self.events(world, start, 1, |event| event)?;
        Ok(events.into_iter().find(|event| event.seq == seq))
    }
}

/// A run of events of one world with no gap, which grows in blocks while a question is open.
pub(crate) struct Window {
    world: WorldName,
    ic: Ic,
    rows: VecDeque<Row>,
    /// The number of each row of [`Mark::Text`].
    texts: VecDeque<Seq>,
    /// The journal has no older event of the world.
    at_start: bool,
    /// The journal had no newer event of the world at the last read.
    at_end: bool,
}

impl Window {
    /// An empty window for the events of `world`, whose values are `ic`.
    pub(crate) fn new(world: WorldName, ic: Ic) -> Self {
        Self {
            world,
            ic,
            rows: VecDeque::new(),
            texts: VecDeque::new(),
            at_start: false,
            at_end: false,
        }
    }

    /// Whether the line `event` is text of a login or the answer to a command.
    pub(crate) fn is_login_or_answer(
        &mut self,
        reader: &mut Reader<'_>,
        event: &Event,
    ) -> Result<bool, JournalError> {
        let mut at = self.place(reader, event)?;
        Ok(self.is_login_screen(reader, &mut at)? || self.is_reply(reader, &mut at)?)
    }

    /// The nearest lines with text before and after the line `event`, if each side has one within
    /// the limit.
    pub(crate) fn neighbors(
        &mut self,
        reader: &mut Reader<'_>,
        event: &Event,
    ) -> Result<Option<[Seq; 2]>, JournalError> {
        let most = reader.limits.most;
        let mut at = self.place(reader, event)?;
        let before = loop {
            let older = self.texts.partition_point(|seq| *seq < event.seq);
            if let Some(seq) = older.checked_sub(1).and_then(|place| self.texts.get(place)) {
                break *seq;
            }
            if self.at_start || at >= most {
                return Ok(None);
            }
            at += self.grow_back(reader)?;
        };
        let after = loop {
            let newer = self.texts.partition_point(|seq| *seq <= event.seq);
            if let Some(seq) = self.texts.get(newer) {
                break *seq;
            }
            if self.at_end || self.rows.len() - at > most {
                return Ok(None);
            }
            self.grow_ahead(reader)?;
        };
        let near = |seq| self.find(seq).is_ok_and(|place| place.abs_diff(at) <= most);
        Ok((near(before) && near(after)).then_some([before, after]))
    }

    /// The place of the row `seq`, or the place where it would be.
    fn find(&self, seq: Seq) -> Result<usize, usize> {
        self.rows.binary_search_by_key(&seq, |row| row.seq)
    }

    /// The place of the line `event` in the window. A window that is not next to the line starts
    /// again at the line.
    fn place(&mut self, reader: &mut Reader<'_>, event: &Event) -> Result<usize, JournalError> {
        // One block holds each event of the world whose number is at most this far away.
        let near = |a: Seq, b: Seq| a.0.abs_diff(b.0) <= reader.limits.block as u64;
        match (self.rows.front(), self.rows.back()) {
            (Some(first), _) if event.seq < first.seq && near(first.seq, event.seq) => {
                self.grow_back(reader)?;
            }
            (_, Some(last)) if event.seq > last.seq && near(last.seq, event.seq) => {
                self.grow_ahead(reader)?;
            }
            _ => {}
        }
        if let Ok(place) = self.find(event.seq) {
            return Ok(place);
        }
        *self = Self::new(self.world.clone(), self.ic.clone());
        self.push_back(Row::of(event, &self.ic));
        Ok(0)
    }

    fn push_back(&mut self, row: Row) {
        if row.mark == Mark::Text {
            self.texts.push_back(row.seq);
        }
        self.rows.push_back(row);
    }

    /// Adds a block of older rows, and gives their count.
    fn grow_back(&mut self, reader: &mut Reader<'_>) -> Result<usize, JournalError> {
        let start = self
            .rows
            .front()
            .map_or(SearchStart::Newest, |row| SearchStart::Before(row.seq));
        let ic = &self.ic;
        let (rows, ended) = reader.events(&self.world, start, reader.limits.block, |event| {
            Row::of(&event, ic)
        })?;
        self.at_start = ended;
        for row in &rows {
            if row.mark == Mark::Text {
                self.texts.push_front(row.seq);
            }
            self.rows.push_front(*row);
        }
        Ok(rows.len())
    }

    /// Adds newer rows: the ones that the end of a login screen needs for a new window, and a block
    /// for any other window.
    fn grow_ahead(&mut self, reader: &mut Reader<'_>) -> Result<(), JournalError> {
        let Some(last) = self.rows.back() else {
            return Ok(());
        };
        let count = if self.rows.len() == 1 {
            reader.limits.ahead
        } else {
            reader.limits.block
        };
        let start = SearchStart::After(last.seq);
        let ic = &self.ic;
        let (rows, ended) =
            reader.events(&self.world, start, count, |event| Row::of(&event, ic))?;
        self.at_end = ended;
        for row in rows {
            self.push_back(row);
        }
        Ok(())
    }

    /// The row `back` places before the row `at`, or none before the oldest event of the world.
    /// `at` moves with the rows that the call adds.
    fn before(
        &mut self,
        reader: &mut Reader<'_>,
        at: &mut usize,
        back: usize,
    ) -> Result<Option<Row>, JournalError> {
        while back > *at && !self.at_start {
            *at += self.grow_back(reader)?;
        }
        Ok(at
            .checked_sub(back)
            .and_then(|place| self.rows.get(place))
            .copied())
    }

    /// Whether the line at `at` is a part of a login screen: it is after a disconnect with no
    /// connect between them, or no such event is before it and a connect comes after it.
    ///
    /// The screen ends at a connect, at a disconnect or at the end of the journal. A line that is
    /// too far before that event is no part of it, so only a line near such an event reads back to
    /// the last connect.
    fn is_login_screen(
        &mut self,
        reader: &mut Reader<'_>,
        at: &mut usize,
    ) -> Result<bool, JournalError> {
        let mut ends = false;
        let mut connects = false;
        for place in *at + 1..=*at + reader.limits.ahead {
            if place >= self.rows.len() && !self.at_end {
                self.grow_ahead(reader)?;
            }
            match self.rows.get(place).map(|row| row.mark) {
                None => {
                    ends = true;
                    break;
                }
                Some(Mark::Connect) => {
                    ends = true;
                    connects = true;
                    break;
                }
                Some(Mark::Disconnect) => ends = true,
                Some(_) => {}
            }
        }
        if !ends {
            return Ok(false);
        }
        for back in 1..=reader.limits.most {
            match self.before(reader, at, back)?.map(|row| row.mark) {
                None => return Ok(connects),
                Some(Mark::Connect) => return Ok(false),
                Some(Mark::Disconnect) => return Ok(true),
                Some(_) => {}
            }
        }
        Ok(false)
    }

    /// Whether the line at `at` came in the time after a connect or a login line, or in the time
    /// after a command of the player that is no scene command. The first older event that is
    /// outside both times ends the read.
    fn is_reply(&mut self, reader: &mut Reader<'_>, at: &mut usize) -> Result<bool, JournalError> {
        let millis = |count: u32| Duration::from_millis(count.into());
        let mut connect = millis(self.ic.login_ms());
        let mut login = connect;
        // With no scene command, mu cannot tell a pose from another command.
        let mut answer = if self.ic.commands().is_empty() {
            Duration::ZERO
        } else {
            millis(self.ic.answer_ms())
        };
        let longest = login.max(answer);
        let Some(time) = self.rows.get(*at).map(|row| row.time) else {
            return Ok(false);
        };
        if longest.is_zero() {
            return Ok(false);
        }
        for back in 1..=reader.limits.most {
            let Some(row) = self.before(reader, at, back)? else {
                break;
            };
            // A clock that went back counts as no time.
            let since = time.duration_since(row.time).unwrap_or_default();
            if since >= longest {
                break;
            }
            let limit = match row.mark {
                Mark::Connect => &mut connect,
                Mark::Login => &mut login,
                Mark::Command | Mark::Scene => &mut answer,
                Mark::Disconnect | Mark::Text | Mark::Other => continue,
            };
            if row.mark != Mark::Scene && since < *limit {
                return Ok(true);
            }
            // Only the last connect, the last login line and the last line of the player decide.
            *limit = Duration::ZERO;
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use mu_config::stream::{StreamName, Streams};
    use proptest::prelude::*;

    use super::*;
    use crate::event::{NewEvent, Source};
    use crate::journal::contract::{new_event, sent};
    use crate::journal::{DEFAULT_CAPACITY, MemoryJournal, search_dropping};
    use crate::rules::{IcSettings, Rules, drop_test_within};
    use crate::world::{Entry, IcFields, LayerOrigin, QuoteFields};
    use crate::{MatchKib, Quote};

    const ARIA: &str = "alpha/aria";
    const BRYN: &str = "beta/bryn";

    fn event(kind: EventKind, source: Source) -> NewEvent {
        NewEvent {
            kind,
            source,
            ..new_event(ARIA, "")
        }
    }

    fn connect() -> NewEvent {
        event(EventKind::Connected, Source::System)
    }

    fn disconnect() -> NewEvent {
        event(EventKind::Disconnected, Source::System)
    }

    fn login() -> NewEvent {
        event(EventKind::Login, Source::Credential)
    }

    fn game(text: &str) -> NewEvent {
        new_event(ARIA, text)
    }

    fn player(text: &str) -> NewEvent {
        sent(ARIA, text)
    }

    /// A line of the kind `input` from `source`, which is not the player.
    fn sent_by(source: Source, text: &str) -> NewEvent {
        NewEvent {
            source,
            ..player(text)
        }
    }

    /// A journal of `events`, each with its time in milliseconds after one start.
    fn journal(events: &[(i64, NewEvent)]) -> MemoryJournal {
        let journal = MemoryJournal::new(DEFAULT_CAPACITY).unwrap();
        for (ms, event) in events {
            journal.append_at(event, time(*ms));
        }
        journal
    }

    fn time(ms: i64) -> SystemTime {
        let start = 1_000_000_000_000_i64;
        SystemTime::UNIX_EPOCH + Duration::from_millis(u64::try_from(start + ms).unwrap())
    }

    /// The settings with the scene commands `commands` and the two times.
    fn settings(commands: &[&str], answer_ms: u32, login_ms: u32) -> IcSettings {
        let fields = IcFields {
            commands: Some(commands.iter().map(|text| (*text).to_owned()).collect()),
            answer_ms: Some(answer_ms),
            login_ms: Some(login_ms),
        };
        IcSettings {
            ic: Ic::new(&fields).unwrap(),
            ..IcSettings::default()
        }
    }

    /// `settings` with the rule `rule` of the table `text`.
    fn with_rule(settings: IcSettings, text: &str) -> IcSettings {
        let entry = Entry {
            name: "rule".to_owned(),
            table: text.parse().unwrap(),
            origin: LayerOrigin::Default,
        };
        IcSettings {
            rules: Rules::new(vec![entry]).unwrap().ic(),
            ..settings
        }
    }

    /// The texts and the numbers of the IC lines of `world`, or of each world, from `start`, over
    /// each page of a search with `limit` lines and `step` rows.
    fn pages(
        journal: &dyn Journal,
        settings: &IcSettings,
        limits: Limits,
        world: Option<&str>,
        (start, limit, step): (SearchStart, usize, usize),
    ) -> Vec<(u64, String)> {
        let mut request = SearchRequest {
            world: world.map(|world| world.parse().unwrap()),
            query: Query::new(""),
            kinds: LineKinds::GAME,
            start,
            limit,
            step,
            only_main: true,
        };
        let mut found = Vec::new();
        loop {
            let mut test = drop_test_within(journal, limits, |_| Some(settings.clone()));
            let page = search_dropping(journal, &request, &mut |event| test.judge(event)).unwrap();
            found.extend(
                page.events
                    .into_iter()
                    .map(|event| (event.seq.0, event.text)),
            );
            let Some(next) = page.next else {
                return found;
            };
            request.start = request.start_after(next);
        }
    }

    /// The texts of the IC lines of `alpha/aria`, the oldest first. A search from the newest line
    /// must give the same lines.
    #[track_caller]
    fn ic_lines(events: &[(i64, NewEvent)], settings: &IcSettings) -> Vec<String> {
        let journal = journal(events);
        let lines = |start| {
            pages(
                &journal,
                settings,
                Limits::SEARCH,
                Some(ARIA),
                (start, 100, 20_000),
            )
        };
        let old_first = lines(SearchStart::After(Seq(0)));
        let mut new_first = lines(SearchStart::Newest);
        new_first.reverse();
        assert_eq!(old_first, new_first, "the two directions");
        old_first.into_iter().map(|(_, text)| text).collect()
    }

    // A login.

    #[test]
    fn a_login_screen() {
        let events = [
            (0, game("Welcome to Alpha.")),
            (1, connect()),
            (2, game("Bob waves.")),
            (3, disconnect()),
            (4, game("Welcome back.")),
            (5, connect()),
        ];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);
    }

    #[test]
    fn an_attempt_that_ends_before_the_login() {
        let events = [
            (0, connect()),
            (1, game("Bob waves.")),
            (2, disconnect()),
            (3, game("Welcome back.")),
            (4, disconnect()),
            (5, game("Welcome again.")),
        ];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);
    }

    #[test]
    fn a_line_with_no_connect_in_the_journal() {
        let events = [(0, game("Bob waves."))];
        assert_eq!(ic_lines(&events, &IcSettings::default()), ["Bob waves."]);
    }

    #[test]
    fn the_first_attempts_of_a_world() {
        let events = [
            (0, game("Welcome.")),
            (1, disconnect()),
            (2, game("Welcome again.")),
            (3, connect()),
            (4, game("Bob waves.")),
        ];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);
    }

    #[test]
    fn the_lines_after_the_login() {
        let events = [
            (0, connect()),
            (1999, game("You have no mail.")),
            (2000, game("Bob waves.")),
        ];
        assert_eq!(ic_lines(&events, &IcSettings::default()), ["Bob waves."]);
    }

    #[test]
    fn a_second_login_line() {
        let events = [
            (0, connect()),
            (60_000, login()),
            (60_500, game("Welcome back.")),
        ];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 2000)), [""; 0]);
    }

    #[test]
    fn a_login_time_of_zero() {
        let events = [(0, connect()), (0, game("Bob waves."))];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);
    }

    #[test]
    fn a_clock_that_goes_back_after_the_connect() {
        let events = [(0, connect()), (-5000, game("You have no mail."))];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 2000)), [""; 0]);
    }

    /// Only the last connect counts, also when an older one is later by the clock.
    #[test]
    fn a_clock_that_goes_back_between_two_connects() {
        let events = [
            (5000, connect()),
            (5001, disconnect()),
            (0, connect()),
            (700, game("Bob waves.")),
        ];
        assert_eq!(
            ic_lines(&events, &settings(&[":"], 1000, 500)),
            ["Bob waves."]
        );
    }

    #[test]
    fn a_true_value_and_the_text_after_a_login() {
        let events = [(0, connect()), (100, game("You have no mail."))];
        let settings = with_rule(
            settings(&[], 1000, 2000),
            "pattern = '^You have'\nic = true",
        );
        assert_eq!(ic_lines(&events, &settings), [""; 0]);
    }

    /// The connect that ends a login screen can be the 500th event after a line of the screen, and
    /// not the 501st.
    #[test]
    fn the_edge_of_a_long_login_screen() {
        let mut events = vec![(0, disconnect())];
        events.extend((1..=501).map(|number| (number, game(&number.to_string()))));
        events.push((502, connect()));
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["1"]);
    }

    // The answer to a command.

    #[test]
    fn the_answer_to_who() {
        let events = [
            (0, player("who")),
            (999, game("Bob  3m  0s")),
            (1000, game("Bob waves.")),
        ];
        let settings = settings(&[":", "say"], Ic::DEFAULT_ANSWER_MS, 0);
        assert_eq!(ic_lines(&events, &settings), ["Bob waves."]);
    }

    #[test]
    fn the_answer_to_a_pose() {
        let events = [(0, player(":nods.")), (100, game("Aria nods."))];
        let settings = settings(&[":", "say"], 1000, 0);
        assert_eq!(ic_lines(&events, &settings), ["Aria nods."]);
    }

    #[test]
    fn a_pose_after_a_command() {
        let events = [
            (0, player("who")),
            (100, player(":nods.")),
            (200, game("Aria nods.")),
        ];
        let settings = settings(&[":", "say"], 1000, 0);
        assert_eq!(ic_lines(&events, &settings), ["Aria nods."]);
    }

    #[test]
    fn a_line_that_mu_sends_by_itself() {
        let events = [
            (0, sent_by(Source::System, "@@")),
            (100, game("Bob waves.")),
        ];
        assert_eq!(
            ic_lines(&events, &settings(&[":"], 1000, 0)),
            ["Bob waves."]
        );
    }

    #[test]
    fn lines_of_mu_and_of_a_script_after_a_command() {
        let events = [
            (0, player("who")),
            (50, sent_by(Source::System, "@@")),
            (100, sent_by(Source::Script, ":nods.")),
            (200, game("Bob  3m  0s")),
        ];
        assert_eq!(ic_lines(&events, &settings(&[":"], 1000, 0)), [""; 0]);
    }

    #[test]
    fn an_answer_time_of_zero() {
        let events = [(0, player("who")), (0, game("Bob  3m  0s"))];
        assert_eq!(ic_lines(&events, &settings(&[":"], 0, 0)), ["Bob  3m  0s"]);
    }

    #[test]
    fn a_command_to_another_world() {
        let events = [(0, sent(BRYN, "who")), (100, game("Bob waves."))];
        let settings = settings(&[":"], 1000, 0);
        assert_eq!(ic_lines(&events, &settings), ["Bob waves."]);
        let each = pages(
            &journal(&events),
            &settings,
            Limits::SEARCH,
            None,
            (SearchStart::Newest, 100, 20_000),
        );
        assert_eq!(each, [(2, "Bob waves.".to_owned())]);
    }

    #[test]
    fn a_world_with_no_scene_command() {
        let events = [(0, player("who")), (100, game("Bob  3m  0s"))];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob  3m  0s"]);
    }

    #[test]
    fn a_clock_that_goes_back() {
        let events = [(0, player("who")), (-5000, game("Bob  3m  0s"))];
        assert_eq!(ic_lines(&events, &settings(&[":"], 1000, 0)), [""; 0]);
    }

    #[test]
    fn a_true_value_and_the_answer_to_a_command() {
        let events = [(0, player("who")), (100, game("Bob  3m  0s"))];
        let settings = with_rule(settings(&[":"], 1000, 0), "pattern = '^Bob'\nic = true");
        assert_eq!(ic_lines(&events, &settings), [""; 0]);
    }

    #[test]
    fn marks_and_words_of_sent_lines() {
        let sent = [
            ":nods.",
            "  :nods.",
            "SAY hi",
            "@emit/room Rain falls.",
            "say",
            "sayings",
            "@emitter x",
            "look :",
            "\"hi",
        ];
        let mut events = Vec::new();
        for (at, line) in (0..).step_by(5000).zip(sent) {
            events.push((at, player(line)));
            events.push((at + 100, game(line)));
        }
        let settings = settings(&[":", "say", "@emit"], 1000, 0);
        // `game` keeps the text, so each line names the sent line before it.
        assert_eq!(ic_lines(&events, &settings), sent[..5]);
    }

    // An empty line.

    #[test]
    fn an_empty_line_in_a_pose() {
        let events = [
            (0, game("Bob waves.")),
            (1, game("")),
            (2, game("Bob sits.")),
            (3, game("")),
            (4, game("<OOC> brb")),
        ];
        let settings = with_rule(settings(&[], 1000, 0), "pattern = '^<OOC>'\nic = false");
        assert_eq!(
            ic_lines(&events, &settings),
            ["Bob waves.", "", "Bob sits."]
        );
    }

    #[test]
    fn a_page_between_two_paragraphs() {
        let page = NewEvent {
            streams: Streams::new([StreamName::new("pages").unwrap()]).unwrap(),
            ..game("Cat pages: hi")
        };
        let events = [
            (0, game("Bob waves.")),
            (1, page),
            (2, game("")),
            (3, game("Bob sits.")),
        ];
        assert_eq!(
            ic_lines(&events, &settings(&[], 1000, 0)),
            ["Bob waves.", "", "Bob sits."]
        );
    }

    #[test]
    fn an_empty_line_at_the_end() {
        let events = [(0, game("Bob waves.")), (1, game("\u{1b}[31m  "))];
        assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);
    }

    // The limits.

    #[test]
    fn a_call_has_a_limit_of_rows() {
        let journal = journal(&[(0, game("1")), (1, game("2")), (2, game("3"))]);
        let limits = Limits {
            call: 1,
            ..Limits::SEARCH
        };
        let settings = settings(&[], 1000, 0);
        let request = SearchRequest {
            world: Some(ARIA.parse().unwrap()),
            query: Query::new(""),
            kinds: LineKinds::GAME,
            start: SearchStart::After(Seq(0)),
            limit: 100,
            step: 20_000,
            only_main: true,
        };
        let mut test = drop_test_within(&journal, limits, |_| Some(settings.clone()));
        let page = search_dropping(&journal, &request, &mut |event| test.judge(event)).unwrap();
        assert_eq!((page.events.len(), page.next), (1, Some(Seq(1))));
    }

    /// The IC lines of `events` by the text of the requirements, with a look at every event for each
    /// line.
    fn model(events: &[Event], settings: &IcSettings, limits: Limits) -> Vec<u64> {
        let mut found = Vec::new();
        for world in [ARIA, BRYN] {
            let own: Vec<&Event> = events
                .iter()
                .filter(|event| event.world.to_string() == world)
                .collect();
            let is_line = |place: usize| {
                LineKinds::GAME.holds(own[place]) && own[place].streams == Streams::main()
            };
            let has_text = |place: usize| is_line(place) && !own[place].text.trim().is_empty();
            let keeps = |place: usize| {
                !own[place].text.starts_with('x')
                    && !in_screen(&own, place, limits)
                    && !in_time(&own, place, settings, limits)
            };
            for place in (0..own.len()).filter(|place| is_line(*place)) {
                let first = place.saturating_sub(limits.most);
                let last = (place + limits.most).min(own.len() - 1);
                let is_ic = has_text(place)
                    || ((first..place).rev().find(|near| has_text(*near)))
                        .zip((place + 1..=last).find(|near| has_text(*near)))
                        .is_some_and(|(before, after)| keeps(before) && keeps(after));
                if is_ic && keeps(place) {
                    found.push(own[place].seq.0);
                }
            }
        }
        found.sort_unstable();
        found
    }

    fn in_screen(own: &[&Event], place: usize, limits: Limits) -> bool {
        let is = |event: &&&Event, kind| event.kind == kind;
        let after = &own[place + 1..own.len().min(place + 1 + limits.ahead)];
        let connect = after.iter().any(|event| is(&event, EventKind::Connected));
        let ends = connect
            || after.len() < limits.ahead
            || after
                .iter()
                .any(|event| is(&event, EventKind::Disconnected));
        let last = own[place.saturating_sub(limits.most)..place]
            .iter()
            .rev()
            .find(|event| matches!(event.kind, EventKind::Connected | EventKind::Disconnected));
        ends && match last {
            Some(event) => event.kind == EventKind::Disconnected,
            None => place < limits.most && connect,
        }
    }

    fn in_time(own: &[&Event], place: usize, settings: &IcSettings, limits: Limits) -> bool {
        let ic = &settings.ic;
        let since = |event: &Event| {
            let time = own[place].time.duration_since(event.time);
            time.map_or(0, |time| u32::try_from(time.as_millis()).unwrap())
        };
        let answer_ms = if ic.commands().is_empty() {
            0
        } else {
            ic.answer_ms()
        };
        let near: Vec<&Event> = own[place.saturating_sub(limits.most)..place]
            .iter()
            .rev()
            .copied()
            .take_while(|event| since(event) < ic.login_ms().max(answer_ms))
            .collect();
        let login = [EventKind::Connected, EventKind::Login]
            .into_iter()
            .any(|kind| {
                let last = near.iter().find(|event| event.kind == kind);
                last.is_some_and(|event| since(event) < ic.login_ms())
            });
        let command = near
            .iter()
            .find(|event| LineKinds::SENT.holds(event))
            .is_some_and(|event| !ic.is_scene(&event.text) && since(event) < answer_ms);
        login || command
    }

    fn any_event() -> impl Strategy<Value = NewEvent> {
        let other = NewEvent {
            streams: Streams::new([StreamName::new("pages").unwrap()]).unwrap(),
            ..game("page")
        };
        let kind = prop_oneof![
            4 => Just(game("text")),
            2 => Just(game("x")),
            4 => Just(game(" ")),
            1 => Just(connect()),
            1 => Just(disconnect()),
            1 => Just(login()),
            1 => Just(player("who")),
            1 => Just(player(":nods.")),
            1 => Just(sent_by(Source::Script, "who")),
            1 => Just(other),
        ];
        (kind, any::<bool>()).prop_map(|(event, bryn)| NewEvent {
            world: if bryn { BRYN } else { ARIA }.parse().unwrap(),
            ..event
        })
    }

    proptest! {
        #[test]
        fn each_way_to_search_gives_the_same_lines(
            events in prop::collection::vec((-300_i64..1500, any_event()), 0..40),
            (ahead, most, block, call) in (1_usize..6, 1_usize..12, 1_usize..5, 0_usize..40),
            (answer_ms, login_ms) in (0_u32..2000, 0_u32..2000),
            commands in prop::sample::select(vec![&[][..], &[":"][..]]),
            (limit, step) in (1_usize..6, 1_usize..8),
        ) {
            let mut at = 100_000;
            let events: Vec<_> = events
                .into_iter()
                .map(|(wait, event)| {
                    at += wait;
                    (at, event)
                })
                .collect();
            let journal = journal(&events);
            let fields = QuoteFields {
                exclude: Some(vec!["^x".to_owned()]),
                ..QuoteFields::default()
            };
            let settings = IcSettings {
                quote: Quote::new(&fields).unwrap(),
                match_kib: MatchKib::DEFAULT,
                ..settings(commands, answer_ms, login_ms)
            };
            let limits = Limits { ahead, most, block, call };
            let stored = journal.read(Seq(1), usize::MAX).unwrap().events;
            let expected = model(&stored, &settings, limits);
            for start in [SearchStart::Newest, SearchStart::After(Seq(0))] {
                let mut found: Vec<u64> =
                    pages(&journal, &settings, limits, None, (start, limit, step))
                        .into_iter()
                        .map(|(seq, _)| seq)
                        .collect();
                found.sort_unstable();
                prop_assert_eq!(&found, &expected, "{:?}", start);
            }
        }
    }
}
