//! The window of an output pane: some lines in a row, copied from the core as the pane draws them.
//!
//! A line that the window does not hold comes from the core with the page that holds it. So the
//! window is a copy that can go at any time, and the core keeps the lines.

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;

use jiff::tz::TimeZone;
use mu_config::TimeDividers;
use mu_config::theme::{Part, Theme};
use mu_model::links::{self, links_in};
use mu_model::{Level, Line, LineKind, Page, Sender, clean};
use ratatui::style::{Modifier, Style};

use crate::theme::{patch, spans_of, style};
use crate::time_divider::TimeDivider;

/// The most lines that a window holds.
const WINDOW_MAX: usize = 2000;

/// The lines of one page that a window asks for.
const PAGE: u32 = 200;

/// Where a window gets the lines of its pane: a call with the number of a line and a count gives
/// the page directly before that line.
#[derive(Clone)]
pub struct Source(Arc<dyn Fn(Option<u64>, u32) -> Page + Send + Sync>);

impl Source {
    /// A source that asks `page`.
    pub fn new(page: impl Fn(Option<u64>, u32) -> Page + Send + Sync + 'static) -> Self {
        Self(Arc::new(page))
    }
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source").finish_non_exhaustive()
    }
}

/// What the terminal client adds to a line of its pane.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// The theme, which gives the leader and the style of a line of the client.
    pub theme: Arc<Theme>,
    /// Whether the terminal shows 24-bit colors.
    pub truecolor: bool,
    /// Which kinds of time divider show.
    pub dividers: TimeDividers,
    /// The time zone of the times that a time divider shows.
    pub zone: TimeZone,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Arc::new(Theme::builtin()),
            truecolor: false,
            dividers: TimeDividers::default(),
            zone: TimeZone::UTC,
        }
    }
}

/// A line as its pane draws it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) text: String,
    /// Pairs of a byte offset in `text` and the style that starts there, in order.
    pub(crate) spans: Vec<(usize, Style)>,
    /// The links of `text`, in order.
    pub(crate) urls: Vec<links::Link>,
    /// The picture of an image line.
    pub(crate) link: Option<Link>,
    /// What the status column shows on each row of the line.
    pub(crate) status: Option<Status>,
    /// The time divider above the line.
    pub(crate) divider: Option<TimeDivider>,
}

/// What a status column shows next to a row. No text of a game may reach that column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    /// The game did not send the line.
    Source,
    /// The core left a hidden character out of the line.
    LeftOut,
}

impl Status {
    /// The status of a line that the game did not send, if `added` says so, or else of a line whose
    /// text lost a hidden character, if `left_out` says so.
    pub(crate) const fn of(added: bool, left_out: bool) -> Option<Self> {
        match (added, left_out) {
            (true, _) => Some(Self::Source),
            (false, true) => Some(Self::LeftOut),
            (false, false) => None,
        }
    }

    /// The character of the status on the screen.
    pub(crate) const fn glyph(self) -> char {
        match self {
            Self::Source => '\u{258e}',
            Self::LeftOut => '\u{fffd}',
        }
    }
}

/// The picture that an image line stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    /// The event that names the picture.
    pub(crate) event: u64,
    /// The URL as the event names it.
    pub(crate) url: String,
    /// The byte offset of the URL in the text of the line. The text before it is the owner.
    pub(crate) start: usize,
}

impl Look {
    /// The style of `part` on the screen.
    pub(crate) fn part(&self, part: Part) -> Style {
        style(self.theme.style(part), self.truecolor)
    }

    /// The fields that the part `link` adds under the style of a line.
    pub(crate) fn link(&self) -> Style {
        patch(self.theme.style(Part::Link), self.truecolor)
    }

    fn line(&self, line: Line) -> Shown {
        let of_part = |part: Part| vec![(0, self.part(part))];
        let added = match line.kind {
            LineKind::System | LineKind::Notice(_) | LineKind::Echo(_) => true,
            LineKind::Game | LineKind::Image { .. } => false,
        };
        let status = Status::of(added, line.left_out);
        let owner = line.owner.as_deref();
        let divider = line
            .divider
            .and_then(|divider| TimeDivider::new(&divider, owner, self.dividers, &self.zone));
        let mut image = None;
        let (text, spans) = match line.kind {
            LineKind::Game | LineKind::Echo(Sender::Player) => (line.text, spans_of(&line.runs)),
            LineKind::Image { event } => {
                let text = clean(&line.text);
                image = Some(Link {
                    event,
                    url: line.text,
                    start: 0,
                });
                (text, Vec::new())
            }
            LineKind::Echo(Sender::System) => (line.text, of_part(Part::System)),
            LineKind::System => (
                led(&self.theme, Part::System, line.text),
                of_part(Part::System),
            ),
            LineKind::Notice(level) => {
                let part = part_of(level);
                (led(&self.theme, part, line.text), of_part(part))
            }
        };
        let shown = Shown {
            urls: links_in(&text),
            text,
            spans,
            link: image,
            status,
            divider,
        };
        // The core gives an owner to each line of a shared pane, and to no other line.
        match line.owner.as_deref() {
            Some(owner) => prefixed(owner, shown),
            None => shown,
        }
    }
}

/// The part of the theme that styles a notice of `level`.
pub(crate) const fn part_of(level: Level) -> Part {
    match level {
        Level::Info => Part::NoticeInfo,
        Level::Warning => Part::NoticeWarning,
        Level::Error => Part::NoticeError,
    }
}

/// `text` after the leader of `part` and one space, or `text` alone with no leader or an empty
/// one.
pub(crate) fn led(theme: &Theme, part: Part, text: String) -> String {
    match theme.style(part).leader.as_deref() {
        Some(leader) if !leader.is_empty() => format!("{} {text}", clean(leader)),
        _ => text,
    }
}

/// The line `shown` with the dim prefix `<owner>: ` in front, and each of its offsets moved past it.
fn prefixed(owner: &str, shown: Shown) -> Shown {
    let Shown {
        text,
        spans,
        mut urls,
        link,
        status,
        divider,
    } = shown;
    let prefix = format!("{}: ", clean(owner));
    let start = prefix.len();
    let mut moved = vec![(0, Style::default().add_modifier(Modifier::DIM))];
    if spans.first().is_none_or(|(offset, _)| *offset != 0) {
        moved.push((start, Style::default()));
    }
    moved.extend(spans.iter().map(|(offset, style)| (offset + start, *style)));
    for url in &mut urls {
        url.range = url.range.start + start..url.range.end + start;
    }
    Shown {
        text: prefix + &text,
        spans: moved,
        urls,
        link: link.map(|link| Link {
            start: link.start + start,
            ..link
        }),
        status,
        divider,
    }
}

/// Some lines in a row of one pane, and the numbers of the lines that the core holds.
#[derive(Debug, Default)]
pub(crate) struct Window {
    /// None for a pane that holds its lines alone. Its window keeps each line.
    source: Option<Source>,
    look: Look,
    /// The number of the oldest line of the pane.
    first: u64,
    /// One past the number of the newest line of the pane.
    end: u64,
    /// The number of the first line of `lines`.
    start: u64,
    lines: VecDeque<Shown>,
    /// The number of the styles that the lines have, from [`mu_model::PaneInfo::styles`].
    styles: u64,
}

impl Window {
    pub(crate) fn new(source: Source, look: Look) -> Self {
        Self {
            source: Some(source),
            look,
            ..Self::default()
        }
    }

    /// The number of the oldest line of the pane. In an empty pane, it is the number of the next
    /// line.
    pub(crate) const fn first(&self) -> u64 {
        self.first
    }

    /// One past the number of the newest line of the pane.
    pub(crate) const fn end(&self) -> u64 {
        self.end
    }

    /// The number of the lines of the pane.
    pub(crate) fn len(&self) -> usize {
        usize::try_from(self.end - self.first).unwrap_or(usize::MAX)
    }

    pub(crate) const fn is_empty(&self) -> bool {
        self.end == self.first
    }

    /// One past the number of the last line of the window.
    fn stop(&self) -> u64 {
        self.start + self.lines.len() as u64
    }

    /// Takes the numbers of the pane: its oldest line, and one past its newest line. A copy of a
    /// line that the core dropped goes.
    pub(crate) fn set_bounds(&mut self, first: u64, end: u64) {
        self.first = first;
        self.end = end;
        while self.start < first && self.lines.pop_front().is_some() {
            self.start += 1;
        }
        if self.lines.is_empty() {
            self.start = end;
        }
    }

    /// Takes the new lines `lines` of a pane whose oldest line is `oldest`. Lines that follow the
    /// last line of the window join its end. After a hole, the window starts again at the new
    /// lines, and a read of an older line loads the page that holds it.
    pub(crate) fn append(&mut self, oldest: u64, mut lines: Vec<Line>) {
        lines.retain(|line| line.number >= self.end);
        let (Some(from), Some(last)) = (lines.first(), lines.last()) else {
            return;
        };
        let (from, end) = (from.number, last.number + 1);
        // A window that does not reach the newest line shows older lines, so it stays there.
        if self.stop() == self.end {
            if self.stop() != from {
                self.lines.clear();
                self.start = from;
            }
            let look = &self.look;
            self.lines
                .extend(lines.into_iter().map(|line| look.line(line)));
            self.cut_front();
        }
        self.set_bounds(oldest, end);
    }

    /// Adds the line `shown` at the end of a pane that holds its lines alone.
    pub(crate) fn push(&mut self, shown: Shown) {
        self.lines.push_back(shown);
        self.end += 1;
    }

    /// Adds `line` as [`Self::push`] does, with the look of the window.
    pub(crate) fn push_line(&mut self, line: Line) {
        self.push(self.look.line(line));
    }

    /// Drops the oldest lines over the most lines of a window.
    fn cut_front(&mut self) {
        let over = self.lines.len().saturating_sub(WINDOW_MAX);
        if self.source.is_some() && over > 0 {
            self.lines.drain(..over);
            self.start += over as u64;
        }
    }

    /// The line `number`, from the window or from the page of the core that holds it.
    pub(crate) fn line(&mut self, number: u64) -> Option<&Shown> {
        if number < self.first || number >= self.end {
            return None;
        }
        if number < self.start || number >= self.stop() {
            self.load(number)?;
        }
        self.lines
            .get(usize::try_from(number.checked_sub(self.start)?).ok()?)
    }

    /// Loads the page that holds the line `number`, which the window does not hold. A page beside
    /// the window joins it. Another page takes its place.
    fn load(&mut self, number: u64) -> Option<()> {
        let page = u64::from(PAGE);
        let stop = self.stop();
        if number < self.start && self.start - number <= page {
            let lines = self.page(self.start)?;
            self.start -= lines.len() as u64;
            for line in lines.into_iter().rev() {
                self.lines.push_front(line);
            }
            self.lines.truncate(WINDOW_MAX);
        } else {
            let after = number >= stop && number - stop < page;
            let before = if after {
                stop + page
            } else {
                number + page / 2
            };
            let before = before.min(self.end);
            let lines = self.page(before)?;
            let from = before - lines.len() as u64;
            let held = if after && from <= stop {
                usize::try_from(stop - from).ok()?
            } else {
                self.lines.clear();
                self.start = from;
                0
            };
            self.lines.extend(lines.into_iter().skip(held));
            self.cut_front();
        }
        Some(())
    }

    /// The page directly before the line `before`, or none if the core dropped it.
    fn page(&self, before: u64) -> Option<Vec<Shown>> {
        let page = (self.source.as_ref()?.0)(Some(before), PAGE).lines;
        if page.last()?.number + 1 != before {
            return None;
        }
        Some(page.into_iter().map(|line| self.look.line(line)).collect())
    }

    /// The look of each line.
    pub(crate) const fn look(&self) -> &Look {
        &self.look
    }

    /// Draws each line with `look` from now on. The window loads its lines again. Gives false if
    /// nothing changes.
    pub(crate) fn set_look(&mut self, look: Look) -> bool {
        if self.look == look {
            return false;
        }
        self.look = look;
        self.reload();
        true
    }

    /// Takes the number of the styles of the pane. With another number, the window loads its lines
    /// again.
    pub(crate) fn set_styles(&mut self, styles: u64) {
        if self.styles != styles {
            self.styles = styles;
            self.reload();
        }
    }

    /// Drops the copy of each line, so that the next read of a line loads its page.
    fn reload(&mut self) {
        if self.source.is_some() {
            self.lines.clear();
            self.start = self.end;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use mu_client::ClientEvent;
    use mu_config::Kind;
    use mu_model::{Changed, Input, NamedWorld, PaneId, PaneKey, Port, Setup, WorldId};
    use mu_proto::{Event, EventKind, Source as EventSource};

    use super::*;
    use crate::pane::{LineId, PaneState, Position};

    /// A core with one pane that takes lines, and the pages that a window asked for.
    #[derive(Clone)]
    struct Fed {
        core: mu_model::Core,
        port: Arc<Port>,
        world: WorldId,
        pane: PaneId,
        next: Arc<Mutex<u64>>,
        asked: Arc<Mutex<Vec<Option<u64>>>>,
    }

    impl Fed {
        fn new() -> Self {
            let world = WorldId::parse("01ARZ3NDEKTSV4RRFFQ69G5FAV").expect("an id");
            let (core, port) = mu_model::core(Setup {
                worlds: Some(vec![NamedWorld::new(world, "alpha/aria")]),
                ..Setup::new(Kind::Tui, String::new())
            });
            let pane = core.snapshot().pane(&PaneKey::main(Some(world)));
            Self {
                core,
                port: Arc::new(port),
                world,
                pane: pane.expect("the pane of the world"),
                next: Arc::default(),
                asked: Arc::default(),
            }
        }

        /// The next `count` lines, whose texts are their numbers.
        fn lines(&self, count: u64) -> Vec<Line> {
            let mut next = self.next.lock().unwrap();
            for number in *next..*next + count {
                self.port.feed(Input::Event(ClientEvent::Event(Event {
                    world: "alpha/aria".to_owned(),
                    world_id: self.world.to_string(),
                    kind: EventKind::EVENT_KIND_LINE.into(),
                    source: EventSource::SOURCE_GAME.into(),
                    text: number.to_string(),
                    ..Default::default()
                })));
            }
            *next += count;
            let changes = std::iter::from_fn(|| self.port.take().change);
            changes
                .filter_map(|change| match change.what {
                    Changed::Lines(new) => Some(new.lines),
                    Changed::Parts(_) => None,
                })
                .flatten()
                .collect()
        }

        fn oldest(&self) -> u64 {
            let snapshot = self.core.snapshot();
            let pane = snapshot.panes.iter().find(|info| info.id == self.pane);
            pane.expect("the pane").bounds.oldest
        }

        fn window(&self) -> Window {
            let core = self.clone();
            let source = Source::new(move |before, count| {
                core.asked.lock().unwrap().push(before);
                core.core.lines(core.pane, before, count)
            });
            Window::new(source, Look::default())
        }

        /// The pages that the window asked for since the last call.
        fn asked(&self) -> Vec<Option<u64>> {
            std::mem::take(&mut self.asked.lock().unwrap())
        }
    }

    fn text(window: &mut Window, number: u64) -> Option<String> {
        window.line(number).map(|shown| shown.text.clone())
    }

    fn held(window: &Window) -> std::ops::Range<u64> {
        window.start..window.stop()
    }

    #[test]
    fn an_owner_gives_no_control_character() {
        let owner = "a\u{1b}]0;x\u{7}";
        let line = Shown {
            text: "hi".to_owned(),
            ..Shown::default()
        };
        let Shown { text, spans, .. } = prefixed(owner, line);
        assert!(!text.contains(char::is_control), "{text:?}");
        assert_eq!(&text[spans[1].0..], "hi");
    }

    #[test]
    fn a_line_outside_the_window_loads_its_page() {
        let core = Fed::new();
        let mut window = core.window();
        core.lines(5000);
        window.set_bounds(0, 5000);
        let far = text(&mut window, 1000);
        let near = text(&mut window, 899);
        assert_eq!(
            (far, near, core.asked(), held(&window)),
            (
                Some("1000".to_owned()),
                Some("899".to_owned()),
                vec![Some(1100), Some(900)],
                700..1100
            )
        );
    }

    #[test]
    fn the_same_styles_load_no_page() {
        let core = Fed::new();
        let mut window = core.window();
        window.append(0, core.lines(3));
        window.set_styles(0);
        text(&mut window, 2);
        let same = core.asked();
        window.set_styles(1);
        text(&mut window, 2);
        assert_eq!((same, core.asked()), (vec![], vec![Some(3)]));
    }

    #[test]
    fn new_lines_join_the_end() {
        let core = Fed::new();
        let mut window = core.window();
        window.append(0, core.lines(3));
        window.append(0, core.lines(2));
        assert_eq!(
            (text(&mut window, 4), held(&window), core.asked()),
            (Some("4".to_owned()), 0..5, vec![])
        );
    }

    #[test]
    fn a_window_at_the_bottom_keeps_2000_lines() {
        let core = Fed::new();
        let mut window = core.window();
        for _ in 0..5 {
            window.append(0, core.lines(500));
        }
        assert_eq!((held(&window), window.len()), (500..2500, 2500));
    }

    #[test]
    fn new_lines_leave_a_window_of_older_lines() {
        let core = Fed::new();
        let mut window = core.window();
        core.lines(5000);
        window.set_bounds(0, 5000);
        window.line(1000);
        window.append(0, core.lines(1));
        assert_eq!((held(&window), window.end()), (900..1100, 5001));
    }

    #[test]
    fn a_line_that_the_core_dropped_is_gone() {
        let core = Fed::new();
        let mut window = core.window();
        window.append(0, core.lines(10));
        let before = text(&mut window, 0);
        let new = core.lines(mu_model::CAPACITY as u64 - 9);
        window.append(core.oldest(), new);
        assert_eq!(
            (before, text(&mut window, 0), text(&mut window, 1)),
            (Some("0".to_owned()), None, Some("1".to_owned()))
        );
    }

    #[test]
    fn lines_after_a_hole_load_the_hole() {
        let core = Fed::new();
        let mut window = core.window();
        window.append(0, core.lines(10));
        core.lines(5);
        window.append(0, core.lines(5));
        let texts: Vec<Option<String>> = (8..20).map(|n| text(&mut window, n)).collect();
        let want: Vec<Option<String>> = (8..20).map(|n| Some(n.to_string())).collect();
        assert_eq!(texts, want);
    }

    #[test]
    fn a_copy_crosses_two_pages() {
        let core = Fed::new();
        let asked = core.window();
        core.lines(5000);
        let mut pane = PaneState::of(asked.source.unwrap(), Look::default(), Arc::default());
        pane.set_bounds(0, 5000);
        let at = |line, byte| Position {
            line: LineId(line),
            byte,
        };
        pane.select(at(1000, 1), at(1300, 2));
        let want: Vec<String> = std::iter::once("000".to_owned())
            .chain((1001..1300).map(|n| n.to_string()))
            .chain(["13".to_owned()])
            .collect();
        assert_eq!(pane.copy_text(), Some(want.join("\n")));
    }
}
