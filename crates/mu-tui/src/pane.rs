//! The output pane: a widget, and its state that the model keeps by pane id.
//!
//! The state holds a window of the lines, the scroll anchor and the selection. The scroll position is
//! an anchor, a line and a byte: the top row is the row that holds the anchor byte, or the time
//! divider above the line. A pane with no anchor is at the bottom and follows new lines. Each
//! render stores the map from the screen rows to the lines, so a mouse position turns into a line
//! and a byte.

use std::borrow::Cow;
use std::hash::{BuildHasher as _, RandomState};
use std::num::NonZeroU16;
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use mu_config::ansi::PLACEHOLDER;
use mu_config::theme::Part;
use mu_model::links::{Link, Target, links_in};
use mu_model::{Line, NewLines, StyledText, clean_styled};
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::diacritics::DIACRITICS;
use crate::links::{Targets, marked};
use crate::pictures::Pictures;
use crate::probe::Outcome;
use crate::theme::spans_of;
use crate::width::{Class, Profile};
use crate::window::{Look, Shown, Source, Status, Window};
use crate::wrap::{Row, wrap};

/// The number of a line in its pane. The first line of a pane has the number 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineId(pub u64);

/// The most rows and the most columns of an image: the number of kitty diacritics.
pub const IMAGE_CELLS: u16 = 297;

const _: () = assert!(IMAGE_CELLS as usize == DIACRITICS.len());

/// The fewest cells that the reason of a failed picture keeps before its URL.
const REASON_MIN: usize = 40;

/// The ids of an image: the foreground color of a placeholder holds the id in 24 bits, and 0
/// means no image.
pub const IMAGE_IDS: std::ops::RangeInclusive<u32> = 1..=0x00FF_FFFF;

/// The kitty image of an image line: its id and its size in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    id: u32,
    rows: u16,
    columns: u16,
}

impl Image {
    /// An image with the id `id` of `rows` and `columns` cells, or none for an id outside
    /// [`IMAGE_IDS`]. A size of 0 becomes 1, and a size above [`IMAGE_CELLS`] becomes
    /// [`IMAGE_CELLS`].
    #[must_use]
    pub fn new(id: u32, rows: u16, columns: u16) -> Option<Self> {
        IMAGE_IDS.contains(&id).then(|| Self {
            id,
            rows: rows.clamp(1, IMAGE_CELLS),
            columns: columns.clamp(1, IMAGE_CELLS),
        })
    }

    /// The id, in [`IMAGE_IDS`].
    #[must_use]
    pub const fn id(self) -> u32 {
        self.id
    }

    /// The rows that the image takes.
    #[must_use]
    pub const fn rows(self) -> u16 {
        self.rows
    }

    /// The columns that the image takes.
    #[must_use]
    pub const fn columns(self) -> u16 {
        self.columns
    }
}

/// A place in the text of a pane: a line and a byte in that line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    /// The line.
    pub line: LineId,
    /// The byte offset in the text of the line. The anchor on an image line that the pane draws
    /// as an image holds the index of the image row instead.
    pub byte: usize,
}

/// The place of the top row of a pane.
#[derive(Clone, Copy, Debug)]
struct Anchor {
    /// The top row holds this position.
    at: Position,
    /// Whether the time divider above the line of the position is the top row in its place. If that
    /// line has no time divider any more, this changes nothing.
    on_divider: bool,
}

impl From<Position> for Anchor {
    fn from(at: Position) -> Self {
        Self {
            at,
            on_divider: false,
        }
    }
}

/// One row of a line of a pane.
#[derive(Clone, Copy, Debug)]
enum LineRow {
    /// The time divider above the line, which holds no text of it.
    Divider,
    /// A row of the text or of the picture.
    Text(Row),
}

/// What one row of the screen showed at the last render.
#[derive(Clone, Copy, Debug)]
enum Drawn {
    /// A time divider.
    Divider,
    /// The row `row` of `line`.
    Text { line: LineId, row: Row },
    /// The unfinished line.
    Unfinished,
}

#[derive(Clone, Copy, Debug)]
struct DrawnRow {
    y: u16,
    drawn: Drawn,
}

/// The text area of a pane: its left column, its width and its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Geometry {
    x: u16,
    width: u16,
    height: u16,
}

/// What the terminal can draw, as the startup probe learned it. Every pane shares it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caps {
    /// The widths of the graphemes.
    pub profile: Profile,
    /// True if the terminal draws kitty images.
    pub graphics: bool,
    /// True if `COLORTERM` says that the terminal draws 24-bit colors.
    pub truecolor: bool,
}

impl From<&Outcome> for Caps {
    fn from(outcome: &Outcome) -> Self {
        Self {
            profile: outcome.profile.clone(),
            graphics: outcome.graphics,
            truecolor: outcome.truecolor,
        }
    }
}

/// The state of one output pane.
#[derive(Debug, Default)]
pub struct PaneState {
    window: Window,
    /// What each image line shows in place of its URL.
    pictures: Arc<Pictures>,
    /// The top row. None at the bottom.
    anchor: Option<Anchor>,
    /// One past the number of the newest line when the pane last left its bottom.
    left_at: u64,
    /// The two ends of the selection, in the order of the drag.
    selection: Option<(Position, Position)>,
    /// The cell of the press of a drag that has not ended.
    pressed: Option<Position>,
    unfinished: Option<Shown>,
    caps: Arc<Caps>,
    drawn: Vec<DrawnRow>,
    /// The links of the last render.
    links: Targets,
    /// The text area at the last render, with no scroll bar column and no unfinished row.
    geometry: Option<Geometry>,
}

impl PaneState {
    /// A pane that draws the lines of `source` with `look`, for a terminal with `caps`.
    #[must_use]
    pub fn of(source: Source, look: Look, caps: Arc<Caps>) -> Self {
        Self {
            window: Window::new(source, look),
            ..Self::with_caps(caps)
        }
    }

    /// An empty pane with no source, which holds its lines alone, for a terminal with `caps`.
    #[must_use]
    pub fn with_caps(caps: Arc<Caps>) -> Self {
        Self {
            caps,
            ..Self::default()
        }
    }

    /// The oldest line of the pane. In an empty pane, it is the next line.
    #[must_use]
    pub const fn first(&self) -> LineId {
        LineId(self.window.first())
    }

    /// One past the newest line of the pane.
    pub(crate) const fn end(&self) -> LineId {
        LineId(self.window.end())
    }

    /// The text of `line` as the pane draws it, if the pane has the line.
    pub fn text_of(&mut self, line: LineId) -> Option<&str> {
        self.window.line(line.0).map(|shown| shown.text.as_str())
    }

    /// Takes the new lines `new` of the pane. The unfinished line goes if one of them ends it.
    pub(crate) fn append(&mut self, new: NewLines) {
        if new.ends_unfinished {
            self.unfinished = None;
        }
        self.window.append(new.oldest, new.lines);
        self.keep_live();
    }

    /// Removes the unfinished line, then adds a line with no style at the bottom of a pane with
    /// no source.
    pub fn push(&mut self, text: &str) {
        self.push_styled(&text.into());
    }

    /// Removes the unfinished line, then adds the line `text` at the bottom of a pane with no
    /// source.
    pub fn push_styled(&mut self, text: &StyledText) {
        self.unfinished = None;
        self.window.push(shown(text));
    }

    /// Adds `line` with the look of the pane at the bottom of a pane with no source. The unfinished
    /// line goes if the kind of `line` ends it. The line gets the next number of the pane.
    pub fn push_line(&mut self, line: Line) {
        if line.kind.ends_unfinished() {
            self.unfinished = None;
        }
        self.window.push_line(line);
    }

    /// Drops the `count` oldest lines, or every line if the pane holds fewer.
    pub fn trim(&mut self, count: usize) {
        let first = self.first().0.saturating_add(count as u64);
        self.set_bounds(first.min(self.end().0), self.end().0);
    }

    /// Takes the numbers of the pane: its oldest line, and one past its newest line. If the pane
    /// lost its oldest line, an anchor, a press or a selection end on that line moves to the start
    /// of the oldest live line, and a selection with both ends on dropped lines goes.
    pub(crate) fn set_bounds(&mut self, first: u64, end: u64) {
        self.window.set_bounds(first, end);
        self.keep_live();
    }

    /// Takes the number of the styles of the pane. With another number, the pane reads the styles of
    /// its lines again. Each position stays, because a style changes no text.
    pub(crate) fn set_styles(&mut self, styles: u64) {
        self.window.set_styles(styles);
    }

    /// Moves each position on a line that the pane lost to the oldest live line.
    fn keep_live(&mut self) {
        let first = self.first();
        let keep = |position: Position| {
            if position.line < first {
                Position {
                    line: first,
                    byte: 0,
                }
            } else {
                position
            }
        };
        let anchor = self.anchor.map(|anchor| {
            if anchor.at.line < first {
                keep(anchor.at).into()
            } else {
                anchor
            }
        });
        self.set_anchor(anchor);
        self.pressed = self.pressed.map(keep);
        self.selection = match self.selection {
            Some((from, to)) if from.line < first && to.line < first => None,
            Some((from, to)) => Some((keep(from), keep(to))),
            None => None,
        };
    }

    /// Removes every line, the unfinished line, the selection and the scroll position. The numbers
    /// of the lines go on from `end`.
    pub(crate) fn clear(&mut self, end: u64) {
        self.window.set_bounds(end, end);
        self.unfinished = None;
        self.set_anchor(None);
        self.drawn.clear();
        self.geometry = None;
        self.clear_selection();
    }

    /// Draws each line with `look` from now on. A position stays on its line. If the line is now
    /// shorter, the position moves to its end.
    pub(crate) fn set_look(&mut self, look: Look) {
        if !self.window.set_look(look) {
            return;
        }
        let anchor = self.anchor.and_then(|anchor| {
            let at = self.live(anchor.at)?;
            Some(Anchor {
                at,
                on_divider: anchor.on_divider && at.line == anchor.at.line,
            })
        });
        self.set_anchor(anchor);
        self.pressed = self.pressed.and_then(|position| self.live(position));
        self.selection = self
            .selection
            .and_then(|(from, to)| self.live(from).zip(self.live(to)));
    }

    /// Wraps and draws for a terminal with `caps`.
    pub fn set_caps(&mut self, caps: Arc<Caps>) {
        self.caps = caps;
    }

    /// Draws each image line with `pictures` from now on. If the top line is an image line that now
    /// shows something else, its first row is the top row.
    pub fn set_pictures(&mut self, pictures: Arc<Pictures>) {
        if let Some(anchor) = self.anchor.as_mut()
            && let Some(shown) = self.window.line(anchor.at.line.0)
            && let Some(link) = &shown.link
            && self.pictures.image(&link.url) != pictures.image(&link.url)
        {
            anchor.at.byte = 0;
        }
        self.pictures = pictures;
    }

    /// The image lines on the screen of the last render, each one time: the event that names the
    /// picture, and the URL.
    pub(crate) fn images_on_screen(&mut self) -> Vec<(u64, String)> {
        let mut lines: Vec<LineId> = self
            .drawn
            .iter()
            .filter_map(|row| match row.drawn {
                Drawn::Text { line, .. } => Some(line),
                Drawn::Divider | Drawn::Unfinished => None,
            })
            .collect();
        lines.dedup();
        lines
            .into_iter()
            .filter_map(|line| {
                let link = self.window.line(line.0)?.link.as_ref()?;
                Some((link.event, link.url.clone()))
            })
            .collect()
    }

    /// Takes the links of the last render. Each cell of a link has a mark with the id of the link.
    pub fn take_links(&mut self) -> Targets {
        std::mem::take(&mut self.links)
    }

    /// The rows of the last render with a status, from top to bottom: each row of a line that has
    /// one, and each row of a time divider.
    pub(crate) fn statuses(&mut self) -> Vec<(u16, Status)> {
        let window = &mut self.window;
        let unfinished = self.unfinished.as_ref().and_then(|shown| shown.status);
        self.drawn
            .iter()
            .filter_map(|row| {
                let status = match row.drawn {
                    Drawn::Text { line, .. } => window.line(line.0)?.status,
                    Drawn::Divider => Some(Status::Source),
                    Drawn::Unfinished => unfinished,
                };
                Some((row.y, status?))
            })
            .collect()
    }

    /// Shows `text` with its styles as the unfinished line after the newest line, or no
    /// unfinished line. Each control character of the text shows as U+FFFD, and each hidden
    /// character goes.
    pub fn set_unfinished(&mut self, text: Option<&StyledText>) {
        self.unfinished = text.map(shown);
    }

    /// The scroll anchor: the position that the top row holds. None at the bottom. For a time
    /// divider on the top row, it is the start of the line under it.
    #[must_use]
    pub fn anchor(&self) -> Option<Position> {
        self.anchor.map(|anchor| anchor.at)
    }

    /// Moves the top row to `anchor`, or to the bottom with `None`. Each change of the anchor to
    /// another line goes through here, so that `left_at` holds the end of the pane at the moment
    /// when it left its bottom.
    const fn set_anchor(&mut self, anchor: Option<Anchor>) {
        if self.anchor.is_none() && anchor.is_some() {
            self.left_at = self.end().0;
        }
        self.anchor = anchor;
    }

    /// Whether a finished line came after the pane left its bottom.
    const fn has_unseen(&self) -> bool {
        self.anchor.is_some() && self.end().0 > self.left_at
    }

    /// The two ends of the selection, in the order of the drag.
    #[must_use]
    pub const fn selection(&self) -> Option<(Position, Position)> {
        self.selection
    }

    /// The live position nearest to `position`: a position on a dropped line moves to the start
    /// of the oldest live line, a position past the newest line moves to the end of that line,
    /// and a byte past the end of a text line or inside a char moves to the end of the line or
    /// the start of the char. A byte on an image line stays as it is. None if the pane holds no
    /// line.
    fn live(&mut self, position: Position) -> Option<Position> {
        let first = self.first();
        if self.window.is_empty() {
            return None;
        }
        if position.line < first {
            return Some(Position {
                line: first,
                byte: 0,
            });
        }
        let line = LineId(position.line.0.min(self.end().0 - 1));
        let shown = self.window.line(line.0)?;
        let byte = if line != position.line {
            shown.text.len()
        } else if shown.link.is_some() {
            position.byte
        } else {
            shown.text.floor_char_boundary(position.byte)
        };
        Some(Position { line, byte })
    }

    /// Selects from `from` to `to`, each moved to the live position nearest to it. A selection
    /// with both ends on dropped lines, or in a pane with no line, is no selection.
    pub fn select(&mut self, from: Position, to: Position) {
        let first = self.first();
        self.selection = if from.line < first && to.line < first {
            None
        } else {
            self.live(from).zip(self.live(to))
        };
    }

    /// Starts a drag at the live position nearest to `position`, the cell under the press, with
    /// an empty selection there. In a pane with no line, it starts no drag and clears the
    /// selection.
    pub fn press(&mut self, position: Position) {
        self.pressed = self.live(position);
        self.selection = self.pressed.map(|position| (position, position));
    }

    /// Moves the end of the drag to `position`, the cell under the pointer. The selection holds
    /// the graphemes of both cells and every grapheme between them. The end moves to the live
    /// position nearest to `position`. A drag with no press, or in a pane with no line, does
    /// nothing.
    pub fn drag(&mut self, position: Position) {
        let Some(pressed) = self.pressed else {
            return;
        };
        let Some(position) = self.live(position) else {
            return;
        };
        self.selection = Some(if position >= pressed {
            (pressed, self.after(position))
        } else {
            (self.after(pressed), position)
        });
    }

    /// Ends the drag. Gives the copy text of a selection that is not empty. A press with no drag
    /// clears the selection.
    pub fn release(&mut self) -> Option<String> {
        self.pressed = None;
        match self.selection {
            Some((from, to)) if from != to => self.copy_text(),
            _ => {
                self.selection = None;
                None
            }
        }
    }

    /// The position after the grapheme at `position`, or `position` at the end of its line. An image
    /// line is one unit, so the position after it is its end.
    fn after(&mut self, position: Position) -> Position {
        let byte = self.window.line(position.line.0).map_or(0, |shown| {
            if shown.link.is_some() {
                return shown.text.len();
            }
            let rest = shown.text.get(position.byte..).unwrap_or_default();
            position.byte + rest.graphemes(true).next().map_or(0, str::len)
        });
        Position { byte, ..position }
    }

    /// The selected text of each line, with one LF between lines and no style. The text of an
    /// image line is its whole URL.
    pub fn copy_text(&mut self) -> Option<String> {
        let (a, b) = self.selection?;
        let (from, to) = if a <= b { (a, b) } else { (b, a) };
        let mut copy = String::new();
        for id in from.line.0..=to.line.0 {
            let Shown { text, link, .. } = self.window.line(id)?;
            let (start, end) = if let Some(link) = link {
                (link.start, text.len())
            } else {
                let start = if id == from.line.0 { from.byte } else { 0 };
                let end = if id == to.line.0 { to.byte } else { text.len() };
                (start.min(end), end)
            };
            if id > from.line.0 {
                copy.push('\n');
            }
            copy.push_str(text.get(start..end)?);
        }
        Some(copy)
    }

    /// Removes the selection and ends a drag.
    pub fn clear_selection(&mut self) {
        self.selection = None;
        self.pressed = None;
    }

    /// Returns to the bottom, so the pane follows new lines again.
    pub fn to_bottom(&mut self) {
        self.set_anchor(None);
    }

    /// Scrolls to the oldest line, at the size of the last render. If every line fits on the
    /// screen, the pane stays at the bottom.
    pub fn to_top(&mut self) {
        if self.window.is_empty() {
            return;
        }
        let top = Position {
            line: self.first(),
            byte: 0,
        };
        let fits = self
            .geometry
            .is_some_and(|geometry| self.bottom_shows((top.line, 0), geometry));
        let on_divider = self
            .window
            .line(top.line.0)
            .is_some_and(|shown| shown.divider.is_some());
        self.set_anchor((!fits).then_some(Anchor {
            at: top,
            on_divider,
        }));
    }

    /// The rows of `line` at `width`, its time divider first. The rows of a line that shows its
    /// picture are its row indexes, `n..n + 1` for the row `n`. Any other image line is one row.
    fn rows_of(&mut self, line: LineId, width: u16) -> Vec<LineRow> {
        let mut rows = Vec::new();
        let Some(shown) = self.window.line(line.0).filter(|_| width > 0) else {
            return Vec::new();
        };
        let divider = shown.divider.is_some().then_some(LineRow::Divider);
        if let Some(image) = image_of(shown, &self.pictures, &self.caps) {
            rows.extend((0..usize::from(image.rows())).map(|n| Row {
                start: n,
                end: n + 1,
            }));
        } else if shown.link.is_some() {
            rows.push(Row {
                start: 0,
                end: shown.text.len(),
            });
        } else {
            wrap(&shown.text, width, &self.caps.profile, &mut rows);
        }
        let rows = rows.into_iter().map(LineRow::Text);
        divider.into_iter().chain(rows).collect()
    }

    /// The top row as a line and the index of a row in that line, at `geometry`.
    fn top_row(&mut self, geometry: Geometry) -> Option<(LineId, usize)> {
        if self.window.is_empty() || geometry.width == 0 {
            return None;
        }
        if let Some(anchor) = self.anchor {
            let rows = self.rows_of(anchor.at.line, geometry.width);
            return Some((anchor.at.line, row_index(&rows, anchor)));
        }
        let mut need = usize::from(geometry.height).max(1);
        let mut line = self.end().0;
        while line > self.first().0 {
            line -= 1;
            let count = self.rows_of(LineId(line), geometry.width).len();
            if count >= need {
                return Some((LineId(line), count - need));
            }
            need -= count;
        }
        Some((self.first(), 0))
    }

    /// True if, with `top` as the top row, the last row of the newest line is on the screen.
    fn bottom_shows(&mut self, top: (LineId, usize), geometry: Geometry) -> bool {
        let mut left = usize::from(geometry.height);
        let (mut line, mut index) = top;
        while line < self.end() {
            let count = self.rows_of(line, geometry.width).len();
            let take = count.saturating_sub(index);
            if take > left {
                return false;
            }
            left -= take;
            line = LineId(line.0 + 1);
            index = 0;
        }
        true
    }

    /// Scrolls by `delta` rows at the size of the last render: back for a negative `delta`,
    /// forward for a positive one. A scroll that brings the last row of the newest line onto the
    /// screen returns the pane to the bottom.
    pub fn scroll_rows(&mut self, delta: i32) {
        let Some(geometry) = self.geometry.filter(|g| g.height > 0) else {
            return;
        };
        let Some((mut line, mut index)) = self.top_row(geometry) else {
            return;
        };
        let mut rows = self.rows_of(line, geometry.width);
        for _ in 0..delta.unsigned_abs() {
            if delta < 0 {
                if index > 0 {
                    index -= 1;
                } else if line > self.first() {
                    line = LineId(line.0 - 1);
                    rows = self.rows_of(line, geometry.width);
                    index = rows.len().saturating_sub(1);
                } else {
                    break;
                }
            } else if index + 1 < rows.len() {
                index += 1;
            } else if line.0 + 1 < self.end().0 {
                line = LineId(line.0 + 1);
                rows = self.rows_of(line, geometry.width);
                index = 0;
            } else {
                break;
            }
        }
        let anchor = if self.bottom_shows((line, index), geometry) {
            None
        } else {
            let (byte, on_divider) = match rows.get(index) {
                Some(LineRow::Text(row)) => (row.start, false),
                Some(LineRow::Divider) => (0, true),
                None => (0, false),
            };
            Some(Anchor {
                at: Position { line, byte },
                on_divider,
            })
        };
        self.set_anchor(anchor);
    }

    /// Scrolls by `pages` pages at the size of the last render, as [`Self::scroll_rows`] does. A
    /// page is the height of the text area less one row, and at least one row.
    pub fn scroll_pages(&mut self, pages: i32) {
        let Some(geometry) = self.geometry else {
            return;
        };
        let step = page_step(usize::from(geometry.height));
        self.scroll_rows(pages.saturating_mul(i32::try_from(step).unwrap_or(i32::MAX)));
    }

    /// The position of the screen cell `x`, `y` at the last render. A cell of a wide grapheme
    /// gives the start of that grapheme, and a cell past the end of the text gives the end of
    /// the row. The column directly left of the text area is the status column, and its cell gives
    /// the start of the row. Each cell of an image line gives its start. A cell of the scroll bar,
    /// of a time divider or of the unfinished line gives none. A row of a line that the pane
    /// dropped after the render gives the start of the oldest live line.
    pub fn position(&mut self, x: u16, y: u16) -> Option<Position> {
        let geometry = self.geometry?;
        let x = if x.checked_add(1) == Some(geometry.x) {
            geometry.x
        } else {
            x
        };
        if x < geometry.x || x - geometry.x >= geometry.width {
            return None;
        }
        let drawn = self.drawn.iter().find(|row| row.y == y)?;
        let Drawn::Text { line, row } = drawn.drawn else {
            return None;
        };
        if line < self.first() {
            return Some(Position {
                line: self.first(),
                byte: 0,
            });
        }
        let Shown { text, link, .. } = self.window.line(line.0)?;
        if link.is_some() {
            return Some(Position { line, byte: 0 });
        }
        let column = usize::from(x - geometry.x);
        let mut cells = 0;
        for (at, grapheme) in text.get(row.start..row.end)?.grapheme_indices(true) {
            let width = cell_width(&self.caps.profile, grapheme, geometry.width);
            if column < cells + width {
                return Some(Position {
                    line,
                    byte: row.start + at,
                });
            }
            cells += width;
        }
        Some(Position {
            line,
            byte: row.end,
        })
    }
}

/// The image that the pane draws in place of the text of `shown`.
fn image_of(shown: &Shown, pictures: &Pictures, caps: &Caps) -> Option<Image> {
    let link = shown.link.as_ref().filter(|_| caps.graphics)?;
    pictures.image(&link.url)
}

/// The text of `shown` as the pane draws it in a row of `width` cells. After a failure, the
/// reason comes before the URL. A long reason loses its end, so that the URL fits, but it keeps at
/// least [`REASON_MIN`] cells.
fn text_of<'a>(
    shown: &'a Shown,
    pictures: &Pictures,
    width: usize,
    profile: &Profile,
) -> Cow<'a, str> {
    let text = &shown.text;
    let failed = shown.link.as_ref().and_then(|link| {
        let reason = pictures.reason(&link.url)?;
        let (owner, url) = text.split_at_checked(link.start)?;
        let row = |reason: &str| format!("{owner}no picture, {reason}: {url}");
        let room = width.saturating_sub(profile.width_of(&row("")));
        let (reason, _) = profile.cut(reason, room.max(REASON_MIN), false);
        Some(row(reason))
    });
    failed.map_or(Cow::Borrowed(text), Cow::Owned)
}

/// The index of the row of `rows` that `anchor` puts at the top, or the last row.
fn row_index(rows: &[LineRow], anchor: Anchor) -> usize {
    let byte = anchor.at.byte;
    rows.iter()
        .position(|row| match row {
            LineRow::Divider => anchor.on_divider,
            LineRow::Text(row) => byte >= row.start && byte < row.end,
        })
        .unwrap_or_else(|| rows.len().saturating_sub(1))
}

/// The cells that `grapheme` takes in a row `width` cells wide: one for a grapheme wider than
/// the row, which shows as U+FFFD.
fn cell_width(profile: &Profile, grapheme: &str, width: u16) -> usize {
    match profile.width(grapheme) {
        cells if cells > usize::from(width) => 1,
        cells => cells,
    }
}

/// The style at `byte`: the one of the last span that starts at or before it. `spans` are in the
/// order of their start.
pub(crate) fn style_of(spans: &[(usize, Style)], byte: usize) -> Style {
    spans[..spans.partition_point(|(start, _)| *start <= byte)]
        .last()
        .map_or_else(Style::default, |(_, style)| *style)
}

/// `text` as a pane draws it.
fn shown(text: &StyledText) -> Shown {
    let text = clean_styled(text);
    Shown {
        urls: links_in(&text.text),
        text: text.text.clone(),
        spans: spans_of(&text.runs),
        link: None,
        status: Status::of(false, text.left_out),
        divider: None,
    }
}

/// True if `position` is inside `selection`, from its first end up to its last end.
fn selected(selection: Option<(Position, Position)>, position: Position) -> bool {
    selection.is_some_and(|(a, b)| {
        let (from, to) = if a <= b { (a, b) } else { (b, a) };
        position >= from && position < to
    })
}

/// True if `selection` holds a part of the line `line`.
fn touches(selection: Option<(Position, Position)>, line: LineId) -> bool {
    selection.is_some_and(|(a, b)| a != b && (a.min(b).line..=a.max(b).line).contains(&line))
}

/// The mark at the end of the scroll bar of a scrolled pane, after a line came that the pane did not
/// show at its bottom.
const UNSEEN: &str = "↓";

/// The start of the id of each link of one line in one pane. The pane is the one whose text area
/// starts at `at`, and the line is its number, or `u` for the unfinished line.
fn link_prefix(at: (u16, u16), line: Option<LineId>) -> String {
    let (x, y) = at;
    match line {
        Some(LineId(number)) => format!("{x}-{y}-{number}"),
        None => format!("{x}-{y}-u"),
    }
}

/// The links of one row: the bytes of each one in the text of the row, and its id.
#[derive(Debug, Default)]
struct RowLinks(Vec<(Range<usize>, String)>);

impl RowLinks {
    /// The links of `urls` that the bytes `row` of the line hold, with ids that start with
    /// `prefix`. Each one goes into `links`.
    fn new(urls: &[Link], row: Range<usize>, prefix: &str, links: &mut Targets) -> Self {
        let urls = urls
            .iter()
            .filter(|url| url.range.start < row.end && row.start < url.range.end);
        Self(
            urls.map(|url| {
                let id = link_id(prefix, url.range.start, &url.target);
                links.insert(id.clone(), url.target.clone());
                let bytes = url.range.start.saturating_sub(row.start)
                    ..url.range.end.min(row.end) - row.start;
                (bytes, id)
            })
            .collect(),
        )
    }

    /// The id of the link at the byte `offset` of the row.
    fn at(&self, offset: usize) -> Option<&str> {
        self.0
            .iter()
            .find(|(bytes, _)| bytes.contains(&offset))
            .map(|(_, id)| id.as_str())
    }
}

/// The style `own` of a cell of a line on top of the style `link` of a link. A color of the terminal
/// in `own` is no color of the line.
fn over(link: Style, own: Style) -> Style {
    let set = |color: Option<Color>| color.filter(|color| *color != Color::Reset);
    link.patch(Style {
        fg: set(own.fg),
        bg: set(own.bg),
        underline_color: set(own.underline_color),
        ..own
    })
}

/// The id of the link to `target` that starts at the byte `start` of the line of `prefix`.
///
/// The hash gives another id to another URL at the same place, such as in an unfinished line that
/// grows. So each cell of that URL gets another mark, and the frame draws all of them. The key of
/// the hash is random, so a game cannot choose two URLs with the same hash.
fn link_id(prefix: &str, start: usize, target: &Target) -> String {
    static KEY: LazyLock<RandomState> = LazyLock::new(RandomState::new);
    format!("{prefix}-{start}-{:x}", KEY.hash_one(target))
}

/// Draws a [`PaneState`]: its rows from the anchor, or the newest rows at the bottom, a scroll
/// bar in the last column when the rows do not fit, and the unfinished line on the last row. The
/// bar ends in `↓` if a line came after the pane left its bottom, and the bar has two rows or more.
#[derive(Debug, Default, Clone, Copy)]
pub struct OutputPane;

impl OutputPane {
    /// The rows to show from the top row, at most `geometry.height`.
    fn rows(state: &mut PaneState, geometry: Geometry) -> Vec<(LineId, LineRow)> {
        let mut shown = Vec::new();
        let Some((mut line, mut index)) = state.top_row(geometry) else {
            return shown;
        };
        let height = usize::from(geometry.height);
        while shown.len() < height && line < state.end() {
            let rows = state.rows_of(line, geometry.width);
            shown.extend(rows.iter().skip(index).map(|row| (line, *row)));
            line = LineId(line.0 + 1);
            index = 0;
        }
        shown.truncate(height);
        shown
    }

    /// True if every row fits at `geometry` with no anchor.
    fn fits(state: &mut PaneState, geometry: Geometry) -> bool {
        state.anchor.is_none() && Self::all_fit(state, geometry)
    }

    /// True if the rows of every line fit at `geometry`.
    fn all_fit(state: &mut PaneState, geometry: Geometry) -> bool {
        // Each line takes a row, so more lines than rows do not fit. This spares the window a load of
        // the newest lines while the pane shows older ones.
        if geometry.width > 0 && state.window.len() > usize::from(geometry.height) {
            return false;
        }
        let mut left = usize::from(geometry.height);
        for line in (state.first().0..state.end().0).rev() {
            let count = state.rows_of(LineId(line), geometry.width).len();
            if count > left {
                return false;
            }
            left -= count;
        }
        true
    }

    /// Draws the time divider of `line` from `at` over the whole `width`.
    fn draw_divider(
        state: &mut PaneState,
        line: LineId,
        at: (u16, u16),
        width: u16,
        buf: &mut Buffer,
    ) {
        let style = state.window.look().part(Part::TimeDivider);
        let shown = state.window.line(line.0);
        if let Some(divider) = shown.and_then(|shown| shown.divider.as_ref()) {
            let profile = &state.caps.profile;
            let text = divider.row(width, profile);
            draw_text(&text, |_| style, at, width, profile, buf);
        }
    }

    fn draw_row(
        state: &mut PaneState,
        line: LineId,
        row: Row,
        at: (u16, u16),
        prefix: &str,
        width: u16,
        buf: &mut Buffer,
    ) {
        let link_style = state.window.look().link();
        let Some(shown) = state.window.line(line.0) else {
            return;
        };
        if let Some(image) = image_of(shown, &state.pictures, &state.caps) {
            let links = RowLinks::new(&shown.urls, 0..shown.text.len(), prefix, &mut state.links);
            let id = links.0.first().map(|(_, id)| id.as_str());
            draw_placeholders(image, row.start, id, at, width, buf);
            return;
        }
        let profile = &state.caps.profile;
        if shown.link.is_some() {
            // The copy of an image line is its whole URL, so the whole row shows as selected.
            let reversed = touches(state.selection, line);
            let text = text_of(shown, &state.pictures, usize::from(width), profile);
            let links = RowLinks::new(&shown.urls, 0..shown.text.len(), prefix, &mut state.links);
            // The reason of a failure comes before the URL, which ends the text.
            let moved = text.len() - shown.text.len();
            let link_at = |offset: usize| links.at(offset.checked_sub(moved)?);
            let style_at = |offset: usize| {
                let own = style_of(&shown.spans, offset);
                let style = link_at(offset).map_or(own, |_| over(link_style, own));
                if reversed {
                    style.add_modifier(Modifier::REVERSED)
                } else {
                    style
                }
            };
            draw_linked(&text, style_at, link_at, at, width, profile, buf);
            return;
        }
        let Some(row_text) = shown.text.get(row.start..row.end) else {
            return;
        };
        let links = RowLinks::new(&shown.urls, row.start..row.end, prefix, &mut state.links);
        let link_at = |offset| links.at(offset);
        let style_at = |offset: usize| {
            let byte = row.start + offset;
            let own = style_of(&shown.spans, byte);
            let style = link_at(offset).map_or(own, |_| over(link_style, own));
            if selected(state.selection, Position { line, byte }) {
                style.add_modifier(Modifier::REVERSED)
            } else {
                style
            }
        };
        draw_linked(row_text, style_at, link_at, at, width, profile, buf);
    }
}

/// Draws the row `row` of `image` from `at` as kitty placeholders, in at most `width` cells.
/// Each cell holds the diacritic of its row and of its column, and its foreground color is the
/// image id. Each one is in the link `link`, if there is one.
fn draw_placeholders(
    image: Image,
    row: usize,
    link: Option<&str>,
    at: (u16, u16),
    width: u16,
    buf: &mut Buffer,
) {
    let (x, y) = at;
    let [_, red, green, blue] = image.id().to_be_bytes();
    let row_mark = DIACRITICS[row.min(DIACRITICS.len() - 1)];
    let mut symbol = String::new();
    for (column, column_mark) in DIACRITICS
        .iter()
        .take(usize::from(image.columns().min(width)))
        .enumerate()
    {
        symbol.clear();
        symbol.extend([PLACEHOLDER, row_mark, *column_mark]);
        let cell_x = x + u16::try_from(column).unwrap_or(u16::MAX);
        let cell = &mut buf[(cell_x, y)];
        cell.set_style(Style::default().fg(Color::Rgb(red, green, blue)));
        match link {
            Some(id) => cell
                .set_symbol(&marked(id, &symbol))
                .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::MIN)),
            None => cell.set_symbol(&symbol),
        };
    }
}

/// Draws the graphemes of `text` from `at`, in at most `width` cells, with the widths of
/// `profile`. `style_at` gives the style of the grapheme at a byte offset of `text`. A grapheme
/// wider than `width` or with a control character shows as U+FFFD, so no text can give the
/// terminal an escape code. A grapheme of a risky class, or one whose learned width differs from its
/// `unicode-width` value, gets its width as a forced width. The cells after the first cell of a
/// wide grapheme are reset. A grapheme of no cell is not drawn.
pub(crate) fn draw_text(
    text: &str,
    style_at: impl Fn(usize) -> Style,
    at: (u16, u16),
    width: u16,
    profile: &Profile,
    buf: &mut Buffer,
) {
    draw_linked(text, style_at, |_| None, at, width, profile, buf);
}

/// Draws `text` as [`draw_text`] does. `link_at` gives the id of the link at a byte offset of
/// `text`. A cell of a link holds the mark of that id, and it always has a forced width, because
/// the mark is not a part of the width of the symbol.
fn draw_linked<'a>(
    text: &str,
    style_at: impl Fn(usize) -> Style,
    link_at: impl Fn(usize) -> Option<&'a str>,
    at: (u16, u16),
    width: u16,
    profile: &Profile,
    buf: &mut Buffer,
) {
    let (x, y) = at;
    let mut cells = 0;
    for (offset, grapheme) in text.grapheme_indices(true) {
        let grapheme_cells = cell_width(profile, grapheme, width);
        if grapheme_cells == 0 {
            continue;
        }
        if cells + grapheme_cells > usize::from(width) {
            break;
        }
        let control = grapheme.contains(char::is_control);
        let (symbol, own_width) = if control || profile.width(grapheme) > usize::from(width) {
            ("\u{fffd}", false)
        } else {
            let differs = Class::of(grapheme).risky() || grapheme_cells != grapheme.width();
            (grapheme, differs)
        };
        let cell_x = x + u16::try_from(cells).unwrap_or(u16::MAX);
        let cell = &mut buf[(cell_x, y)];
        let link = link_at(offset);
        match link {
            Some(id) => cell.set_symbol(&marked(id, symbol)),
            None => cell.set_symbol(symbol),
        };
        cell.set_style(style_at(offset));
        let forced = u16::try_from(grapheme_cells).ok().and_then(NonZeroU16::new);
        if let Some(forced) = forced.filter(|_| own_width || link.is_some()) {
            cell.set_diff_option(CellDiffOption::ForcedWidth(forced));
        }
        for extra in 1..grapheme_cells {
            buf[(cell_x + u16::try_from(extra).unwrap_or(u16::MAX), y)].reset();
        }
        cells += grapheme_cells;
    }
}

impl StatefulWidget for OutputPane {
    type State = PaneState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut PaneState) {
        state.drawn.clear();
        state.links.clear();
        let unfinished_row = u16::from(state.unfinished.is_some() && area.height > 0);
        let full = Geometry {
            x: area.x,
            width: area.width,
            height: area.height - unfinished_row,
        };
        // With an anchor, the pane returns to the bottom when the last row of the newest line
        // shows beside the scroll bar, or when every line fits. An area with no column keeps
        // the anchor.
        if state.anchor.is_some() && full.width > 0 {
            let beside_bar = Geometry {
                width: full.width.saturating_sub(1),
                ..full
            };
            let bottom = state
                .top_row(beside_bar)
                .is_some_and(|top| state.bottom_shows(top, beside_bar));
            if bottom || Self::all_fit(state, full) {
                state.set_anchor(None);
            }
        }
        let bar = area.width > 0 && !Self::fits(state, full);
        let geometry = Geometry {
            width: full.width - u16::from(bar),
            ..full
        };
        state.geometry = Some(geometry);
        for (offset, (line, row)) in Self::rows(state, geometry).into_iter().enumerate() {
            let y = area.y + u16::try_from(offset).unwrap_or(u16::MAX);
            let at = (area.x, y);
            let drawn = match row {
                LineRow::Divider => {
                    Self::draw_divider(state, line, at, geometry.width, buf);
                    Drawn::Divider
                }
                LineRow::Text(row) => {
                    let prefix = link_prefix((area.x, area.y), Some(line));
                    Self::draw_row(state, line, row, at, &prefix, geometry.width, buf);
                    Drawn::Text { line, row }
                }
            };
            state.drawn.push(DrawnRow { y, drawn });
        }
        if let Some(unfinished) = state.unfinished.as_ref().filter(|_| unfinished_row == 1) {
            let y = area.y + full.height;
            let text = &unfinished.text;
            let prefix = link_prefix((area.x, area.y), None);
            let links = RowLinks::new(&unfinished.urls, 0..text.len(), &prefix, &mut state.links);
            let link_at = |offset| links.at(offset);
            let link_style = state.window.look().link();
            let style_at = |offset| {
                let own = style_of(&unfinished.spans, offset);
                link_at(offset).map_or(own, |_| over(link_style, own))
            };
            draw_linked(
                text,
                style_at,
                link_at,
                (area.x, y),
                area.width,
                &state.caps.profile,
                buf,
            );
            state.drawn.push(DrawnRow {
                y,
                drawn: Drawn::Unfinished,
            });
        }
        if bar {
            let top = state.top_row(geometry).map_or(0, |(line, _)| {
                usize::try_from(line.0 - state.first().0).unwrap_or(usize::MAX)
            });
            let mut bar_state = ScrollbarState::new(state.window.len()).position(top);
            let bar_area = Rect {
                height: full.height,
                ..area
            };
            // The bar draws nothing if its symbols leave no row for the track.
            let unseen = state.has_unseen() && full.height > 1;
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(None)
                .end_symbol(unseen.then_some(UNSEEN))
                .end_style(state.window.look().part(Part::ScrollUnseen))
                .render(bar_area, buf, &mut bar_state);
        }
    }
}

/// The rows of one page of a view of `rows` rows: the rows less one, and at least 1. So the last
/// row of a page shows again on the first row of the next.
#[must_use]
pub(crate) const fn page_step(rows: usize) -> usize {
    if rows > 1 { rows - 1 } else { 1 }
}
