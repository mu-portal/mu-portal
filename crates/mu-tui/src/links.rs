//! The links that the client shows: a mark in each cell of a link, and the backend that turns the
//! marks into the sequences of OSC 8.
//!
//! The mark is a part of the symbol of its cell. So the comparison of two frames sees a cell whose
//! link changed and whose character did not. A mark holds the id of its link and no URL, and a
//! terminal that gets one only ends a link.

use std::collections::HashMap;
use std::io::{self, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mu_model::links::Target;
use ratatui::backend::{Backend, ClearType, WindowSize};
use ratatui::buffer::Cell;
use ratatui::layout::{Position, Size};

use crate::screen::finish;

/// The sequence that ends a link.
pub const CLOSE: &str = "\x1b]8;;\x1b\\";

const MARK_START: &str = "\x1b]8;id=";
const MARK_END: &str = ";\x1b\\";

/// The id of the link in the mark of the cell symbol `symbol`, if it has a mark, and the grapheme
/// that the cell shows.
#[must_use]
pub fn split(symbol: &str) -> (Option<&str>, &str) {
    symbol
        .strip_prefix(MARK_START)
        .and_then(|rest| rest.split_once(MARK_END))
        .map_or((None, symbol), |(id, grapheme)| (Some(id), grapheme))
}

/// The symbol of a cell that shows `grapheme` in the link `id`.
#[must_use]
pub fn marked(id: &str, grapheme: &str) -> String {
    format!("{MARK_START}{id}{MARK_END}{grapheme}")
}

/// The target of each link of one frame, by the id of the link.
pub type Targets = HashMap<String, Target>;

/// A shared handle to the [`Targets`] of the frame that a [`Links`] draws.
#[derive(Clone, Debug, Default)]
pub struct Table(Arc<Mutex<Targets>>);

impl Table {
    /// Takes the links of the next frame in the place of the ones before.
    pub fn set(&self, targets: Targets) {
        *self.targets() = targets;
    }

    fn targets(&self) -> MutexGuard<'_, Targets> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A backend that draws on `B` and writes the sequences of the links around their cells. Each
/// sequence with a URL comes from its [`Table`]. A mark whose id the table does not hold gives no
/// link. A cell with any other escape sequence or control character shows U+FFFD.
#[derive(Debug)]
pub struct Links<B> {
    inner: B,
    table: Table,
}

impl<B> Links<B> {
    /// A backend around `inner`, with no link.
    pub fn new(inner: B) -> Self {
        Self {
            inner,
            table: Table::default(),
        }
    }

    /// The table of the links of the next draw.
    #[must_use]
    pub fn table(&self) -> Table {
        self.table.clone()
    }

    /// The backend under the links.
    pub const fn inner(&self) -> &B {
        &self.inner
    }

    /// The backend under the links.
    pub const fn inner_mut(&mut self) -> &mut B {
        &mut self.inner
    }
}

impl<B: Write> Write for Links<B> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Write::flush(&mut self.inner)
    }
}

impl<B: Backend<Error = io::Error> + Write> Links<B> {
    /// Draws `cells`, which all belong to the link `id` or to none. The link closes also if the draw
    /// fails.
    fn draw_run(&mut self, id: Option<&str>, cells: &[(u16, u16, &Cell)]) -> io::Result<()> {
        let plain: Vec<(u16, u16, Cell)> = cells
            .iter()
            .map(|&(x, y, cell)| {
                let mut plain = cell.clone();
                let grapheme = split(cell.symbol()).1;
                plain.set_symbol(if grapheme.contains(char::is_control) {
                    "\u{fffd}"
                } else {
                    grapheme
                });
                (x, y, plain)
            })
            .collect();
        let plain = plain.iter().map(|(x, y, cell)| (*x, *y, cell));
        let open = id.and_then(|id| {
            let targets = self.table.targets();
            let url = targets.get(id)?.as_str();
            Some(format!("\x1b]8;id={id};{url}\x1b\\"))
        });
        let Some(open) = open else {
            return self.inner.draw(plain);
        };
        let drawn = self
            .inner
            .write_all(open.as_bytes())
            .and_then(|()| self.inner.draw(plain));
        let closed = self.inner.write_all(CLOSE.as_bytes());
        finish(drawn, closed)
    }
}

impl<B: Backend<Error = io::Error> + Write> Backend for Links<B> {
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        let cells: Vec<(u16, u16, &Cell)> = content.collect();
        // A mark holds a control character too.
        let has_control = |cell: &(u16, u16, &Cell)| cell.2.symbol().contains(char::is_control);
        if !cells.iter().any(has_control) {
            return self.inner.draw(cells.into_iter());
        }
        let id = |cell: &(u16, u16, &'a Cell)| split(cell.2.symbol()).0;
        cells
            .chunk_by(|a, b| id(a) == id(b))
            .try_for_each(|run| self.draw_run(run.first().and_then(id), run))
    }

    fn append_lines(&mut self, n: u16) -> io::Result<()> {
        self.inner.append_lines(n)
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        self.inner.hide_cursor()
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        self.inner.show_cursor()
    }

    fn get_cursor_position(&mut self) -> io::Result<Position> {
        self.inner.get_cursor_position()
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        self.inner.set_cursor_position(position)
    }

    fn clear(&mut self) -> io::Result<()> {
        self.inner.clear()
    }

    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        self.inner.clear_region(clear_type)
    }

    fn size(&self) -> io::Result<Size> {
        self.inner.size()
    }

    fn window_size(&mut self) -> io::Result<WindowSize> {
        self.inner.window_size()
    }

    fn flush(&mut self) -> io::Result<()> {
        Backend::flush(&mut self.inner)
    }
}
