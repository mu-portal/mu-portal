//! Shows an output pane with text lines and one image from a PNG file, for the visual check of
//! the kitty placeholders in a real terminal.
//!
//! `cargo run -p mu-tui --example image-pane -- <file.png>`
//!
//! The up and down arrows scroll one row, the page keys one page, and q, Esc or Ctrl+C leave. A
//! terminal with no kitty graphics shows the path of the file in place of the image.

use std::io::{self, Write};
use std::sync::Arc;
use std::{env, fs};

use mu_model::{Line, LineKind};
use mu_tui::pictures::{CELL, Pictures, size_in_cells};
use mu_tui::screen::{self, Restore, Screen};
use mu_tui::{Caps, Image, OutputPane, PaneState, kitty, probe};
use termina::event::{KeyCode, KeyEventKind, Modifiers};
use termina::{Event, EventReader};

/// The id of the one image.
const ID: u32 = 1;

/// The width and the height in pixels from the IHDR chunk of a PNG file.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let header = png.get(..24)?;
    if !header.starts_with(b"\x89PNG\r\n\x1a\n") || &header[12..16] != b"IHDR" {
        return None;
    }
    let number = |at: usize| Some(u32::from_be_bytes(header.get(at..at + 4)?.try_into().ok()?));
    Some((number(16)?, number(20)?))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("usage: image-pane <file.png>")?;
    let png = fs::read(&path)?;
    let size = png_size(&png).ok_or("not a PNG file")?;
    let restore = Arc::new(Restore::default());
    restore.set_grapheme_mode(true);
    let (mut terminal, reader) = screen::open(&restore)?;
    let result = session(&mut terminal, &reader, &restore, &path, &png, size);
    let left = screen::leave(terminal.backend_mut(), &restore);
    Ok(screen::finish(result, left)?)
}

/// Probes the terminal, shows the pane with the image until the user leaves, and deletes the
/// image. After the pane shows, the error is the one of `show`, the one of the delete, or both.
/// The caller restores the terminal after it, also after an error.
fn session(
    terminal: &mut Screen,
    reader: &EventReader,
    restore: &Restore,
    path: &str,
    png: &[u8],
    (width, height): (u32, u32),
) -> io::Result<()> {
    let cell = screen::cell(terminal)?;
    let (outcome, _early) = probe::run(terminal.backend_mut(), probe::WAIT)?;
    restore.set_grapheme_mode(outcome.resets_grapheme_mode());
    let graphics = outcome.graphics;
    let size = size_in_cells(width, height, cell.unwrap_or(CELL));
    let image = Image::new(ID, size.height, size.width)
        .ok_or_else(|| io::Error::other("the image id is out of range"))?;

    let mut pane = PaneState::with_caps(Caps::from(&outcome).into());
    for n in 1..=200 {
        pane.push(&format!("line {n} before the image"));
    }
    pane.push_line(Line {
        number: 0,
        owner: None,
        kind: LineKind::Image { event: 0 },
        text: path.to_owned(),
        runs: Vec::new(),
        left_out: false,
        divider: None,
    });
    let mut pictures = Pictures::default();
    pictures.show(path, image);
    pane.set_pictures(pictures.into());
    for n in 1..=5 {
        pane.push(&format!("line {n} after the image"));
    }
    let out = terminal.backend_mut();
    if graphics {
        out.write_all(&kitty::transmit(image, png))?;
        out.flush()?;
    }
    let shown = show(terminal, reader, &mut pane);
    let deleted = if graphics { delete(terminal) } else { Ok(()) };
    screen::finish(shown, deleted)
}

fn delete(terminal: &mut Screen) -> io::Result<()> {
    let out = terminal.backend_mut();
    write!(out, "\x1b_Ga=d,d=I,i={ID},q=2\x1b\\")?;
    out.flush()
}

fn show(terminal: &mut Screen, reader: &EventReader, pane: &mut PaneState) -> io::Result<()> {
    loop {
        terminal.draw(|frame| frame.render_stateful_widget(OutputPane, frame.area(), pane))?;
        match reader.read(|_| true)? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Char('q') | KeyCode::Escape => return Ok(()),
                KeyCode::Char('c') if key.modifiers.contains(Modifiers::CONTROL) => return Ok(()),
                KeyCode::Up => pane.scroll_rows(-1),
                KeyCode::Down => pane.scroll_rows(1),
                KeyCode::PageUp => pane.scroll_pages(-1),
                KeyCode::PageDown => pane.scroll_pages(1),
                _ => {}
            },
            _ => {}
        }
    }
}
