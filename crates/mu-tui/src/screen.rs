//! The terminal of the client: raw mode, the alternate screen, mouse capture, bracketed paste and
//! the reports of the focus, the sequences that undo them, the synchronized update of each frame,
//! and [`finish`], which keeps the first error when a restore also fails.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use tokio::sync::Notify;

use ratatui::Terminal;
use ratatui::backend::{Backend, TerminaBackend, WindowSize};
use ratatui::layout::Size;
use termina::escape::csi::{
    Csi, DecPrivateMode, DecPrivateModeCode, Device, Keyboard, KittyKeyboardFlags, Mode,
};
use termina::{EventReader, PlatformTerminal, Terminal as _};

use mu_config::pattern::in_match;
use mu_model::{Call, Panic};

use crate::kitty;
use crate::links::{self, Links};
use crate::pane::Image;

/// The ratatui terminal on the Termina backend, with links.
pub type Screen = Terminal<Links<TerminaBackend<PlatformTerminal>>>;

fn private_mode(code: DecPrivateModeCode, on: bool) -> Csi {
    let mode = DecPrivateMode::Code(code);
    Csi::Mode(if on {
        Mode::SetDecPrivateMode(mode)
    } else {
        Mode::ResetDecPrivateMode(mode)
    })
}

/// The modes of mouse capture: press and release, drag, each move with no button down, and the
/// SGR format of the reports.
const MOUSE: [DecPrivateModeCode; 4] = [
    DecPrivateModeCode::MouseTracking,
    DecPrivateModeCode::ButtonEventMouse,
    DecPrivateModeCode::AnyEventMouse,
    DecPrivateModeCode::SGRMouse,
];

/// The modes that the client set after the alternate screen and the images that it sent, which the
/// exit must undo, whether a leave already wrote, and the panic that the hook recorded. The loop
/// and the panic hook share one value.
#[derive(Debug, Default)]
pub struct Restore {
    grapheme_mode: AtomicBool,
    keyboard_flag: AtomicBool,
    /// The ids of the images that the terminal holds.
    images: Mutex<BTreeSet<u32>>,
    left: AtomicBool,
    panicked: OnceLock<Panic>,
    hook_ran: AtomicBool,
    woke: Notify,
}

impl Restore {
    /// Sets whether the exit turns off mode 2027.
    pub fn set_grapheme_mode(&self, on: bool) {
        self.grapheme_mode.store(on, Ordering::Relaxed);
    }

    /// Sets whether the exit pops one entry of the kitty keyboard flags.
    pub fn set_keyboard_flag(&self, on: bool) {
        self.keyboard_flag.store(on, Ordering::Relaxed);
    }

    /// The ids of the images that the terminal holds. No lock outlives its statement, so the panic
    /// hook never waits for the thread that it runs on.
    fn images(&self) -> MutexGuard<'_, BTreeSet<u32>> {
        self.images.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records the task that panics now. The panic hook calls it first, so that no frame and
    /// no step begins after it. A later panic keeps the first.
    pub fn note_panic(&self) {
        let _ = self
            .panicked
            .set(Call::current().map_or(Panic::Task, Panic::Call));
    }

    /// Records that the panic hook ended: it restored the terminal and printed the panic. Wakes
    /// [`Restore::woken`] and [`Restore::hook_ended`].
    pub fn end_hook(&self) {
        self.hook_ran.store(true, Ordering::Release);
        self.woke.notify_one();
    }

    /// The panic that the hook recorded, if one did.
    #[must_use]
    pub fn panicked(&self) -> Option<Panic> {
        self.panicked.get().copied()
    }

    /// The error of the panic, if the hook recorded one.
    ///
    /// # Errors
    ///
    /// The error of the [`Panic`] after the hook recorded it.
    pub fn check(&self) -> io::Result<()> {
        self.panicked().map_or(Ok(()), |panic| Err(panic.into()))
    }

    /// Waits until the panic hook ended.
    pub async fn hook_ended(&self) {
        while !self.hook_ran.load(Ordering::Acquire) {
            // A wake before this wait leaves a permit, so the wait ends at once.
            self.woke.notified().await;
        }
    }

    /// The error of the panic, once the panic hook ended.
    pub async fn woken(&self) -> io::Error {
        self.hook_ended().await;
        self.panicked().unwrap_or(Panic::Task).into()
    }
}

/// Wraps the panic hook of the process, so that each panic first records its task in `restore`,
/// then runs the hook before, and then records the end of the hook. The hook of termina runs
/// only if it opens the terminal, so the record does not depend on it. The hook does nothing for a
/// panic in a guarded match, which the guard catches.
pub fn chain_panic_hook(restore: &Arc<Restore>) {
    let before = std::panic::take_hook();
    let restore = Arc::clone(restore);
    std::panic::set_hook(Box::new(move |info| {
        if in_match() {
            return;
        }
        restore.note_panic();
        before(info);
        restore.end_hook();
    }));
}

/// Pushes the kitty keyboard flag that disambiguates escape codes, and records it in `restore`
/// so the exit pops it. With the flag, the terminal reports a key such as Shift+Enter with its
/// modifiers.
///
/// # Errors
///
/// The error of the panic after the hook recorded one, and nothing is written. Else an I/O
/// error of the terminal.
pub fn push_keyboard_flag(out: &mut impl Write, restore: &Restore) -> io::Result<()> {
    restore.check()?;
    // The record comes first, so a failed write still gets its pop.
    restore.set_keyboard_flag(true);
    let flags = KittyKeyboardFlags::DISAMBIGUATE_ESCAPE_CODES;
    write!(out, "{}", Csi::Keyboard(Keyboard::PushFlags(flags)))?;
    out.flush()
}

/// Turns on the reports of the focus of the window (mode 1004), which [`leave`] turns off. A terminal
/// can report its state at once, so this comes after the probe read its answers.
///
/// # Errors
///
/// The error of the panic after the hook recorded one, and nothing is written. Else an I/O
/// error of the terminal.
pub fn report_focus(out: &mut impl Write, restore: &Restore) -> io::Result<()> {
    restore.check()?;
    write!(
        out,
        "{}",
        private_mode(DecPrivateModeCode::FocusTracking, true)
    )?;
    out.flush()
}

/// Sends the PNG `png` to the terminal as `image`, and records it in `restore` so the exit deletes
/// it. The query of the device attributes follows. Each terminal answers it in order, so an error
/// for `image` can come only before that answer.
///
/// # Errors
///
/// An I/O error of the terminal.
pub fn send_image(
    out: &mut impl Write,
    restore: &Restore,
    image: Image,
    png: &[u8],
) -> io::Result<()> {
    // The record comes first, so a write that failed in the middle still gets its delete.
    restore.images().insert(image.id());
    out.write_all(&kitty::transmit(image, png))?;
    write!(
        out,
        "{}",
        Csi::Device(Device::RequestPrimaryDeviceAttributes)
    )?;
    out.flush()
}

/// Deletes the image `id` from the terminal, and removes it from `restore`.
///
/// # Errors
///
/// An I/O error of the terminal.
pub fn delete_image(out: &mut impl Write, restore: &Restore, id: u32) -> io::Result<()> {
    out.write_all(&kitty::delete(id))?;
    out.flush()?;
    restore.images().remove(&id);
    Ok(())
}

/// Begins a synchronized update (mode 2026) if `on`, else ends it, and flushes. While the update
/// lasts, the terminal keeps the last screen that it painted. A terminal that does not know the
/// mode ignores it.
///
/// # Errors
///
/// An I/O error of the terminal.
pub fn synchronize(out: &mut impl Write, on: bool) -> io::Result<()> {
    write!(
        out,
        "{}",
        private_mode(DecPrivateModeCode::SynchronizedOutput, on)
    )?;
    out.flush()
}

/// Ends any synchronized update and any link, and deletes each image of `restore`, then turns off mouse
/// capture, the reports of the focus and bracketed paste, and each mode of `restore`, then leaves the alternate screen and shows the
/// cursor. After one leave wrote each sequence, a later leave with `restore` writes nothing: after
/// the panic hook left the screen, the leave of the loop writes nothing to the main screen. A leave
/// that failed counts as no leave.
///
/// # Errors
///
/// An I/O error of the terminal.
pub fn leave(out: &mut impl Write, restore: &Restore) -> io::Result<()> {
    if restore.left.load(Ordering::Acquire) {
        return Ok(());
    }
    // A frame can end in a panic before its update or its link ends. The ends come first, so a
    // failed write later in the leave does not keep them.
    write!(
        out,
        "{}{}",
        private_mode(DecPrivateModeCode::SynchronizedOutput, false),
        links::CLOSE,
    )?;
    let images: Vec<u32> = restore.images().iter().copied().collect();
    for id in images {
        out.write_all(&kitty::delete(id))?;
    }
    for mode in MOUSE.into_iter().rev() {
        write!(out, "{}", private_mode(mode, false))?;
    }
    for mode in [
        DecPrivateModeCode::FocusTracking,
        DecPrivateModeCode::BracketedPaste,
    ] {
        write!(out, "{}", private_mode(mode, false))?;
    }
    if restore.grapheme_mode.load(Ordering::Relaxed) {
        write!(
            out,
            "{}",
            private_mode(DecPrivateModeCode::GraphemeClustering, false)
        )?;
    }
    // The terminal keeps the flags of the alternate screen apart, so the pop comes before the
    // client leaves that screen.
    // The pop is not idempotent, so one push gets one pop, also after a leave that failed.
    if restore.keyboard_flag.swap(false, Ordering::Relaxed) {
        write!(out, "{}", Csi::Keyboard(Keyboard::PopFlags(1)))?;
    }
    write!(
        out,
        "{}{}",
        private_mode(DecPrivateModeCode::ClearAndEnableAlternateScreen, false),
        private_mode(DecPrivateModeCode::ShowCursor, true),
    )?;
    out.flush()?;
    restore.left.store(true, Ordering::Release);
    Ok(())
}

/// The result of a step and the restore after it.
///
/// # Errors
///
/// The error of the step, with the error of the restore in its message if both failed. If only
/// the restore failed, its error.
pub fn finish<T>(result: io::Result<T>, restore: io::Result<()>) -> io::Result<T> {
    match (result, restore) {
        (Err(error), Err(restore)) => Err(io::Error::new(
            error.kind(),
            format!("{error} (the restore also failed: {restore})"),
        )),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(restore)) => Err(restore),
        (Ok(value), Ok(())) => Ok(value),
    }
}

/// Enters raw mode and the alternate screen and turns on mouse capture and bracketed paste. Sets
/// a panic hook that undoes each, and each mode of `restore`. On an error, the terminal leaves
/// each mode that this turned on.
///
/// # Errors
///
/// An I/O error of the terminal, or a terminal that gives no size.
pub fn open(restore: &Arc<Restore>) -> io::Result<(Screen, EventReader)> {
    let mut platform = PlatformTerminal::new()?;
    platform.enter_raw_mode()?;
    let hook_restore = Arc::clone(restore);
    platform.set_panic_hook(move |out| {
        // The panic hook has no caller to report a failed write to. The leave of the loop then
        // writes again.
        let _ = leave(out, &hook_restore);
    });
    chain_panic_hook(restore);
    let reader = platform.event_reader();
    // The ratatui terminal reads the size, so it comes before the first mode.
    let mut screen = Terminal::new(Links::new(TerminaBackend::new(platform)))?;
    let out = screen.backend_mut();
    let entered = enter(out, restore);
    // A refusal after a panic wrote nothing, so it has nothing to leave.
    let left = if entered.is_ok() || restore.panicked().is_some() {
        Ok(())
    } else {
        leave(out, &Restore::default())
    };
    finish(entered, left)?;
    Ok((screen, reader))
}

/// Enters the alternate screen and turns on mouse capture and bracketed paste, unless the panic
/// hook recorded a panic.
///
/// # Errors
///
/// The error of the panic after the hook recorded one, and nothing is written. Else an I/O
/// error of the terminal.
pub fn enter(out: &mut impl Write, restore: &Restore) -> io::Result<()> {
    restore.check()?;
    write!(
        out,
        "{}",
        private_mode(DecPrivateModeCode::ClearAndEnableAlternateScreen, true)
    )?;
    for mode in MOUSE {
        write!(out, "{}", private_mode(mode, true))?;
    }
    write!(
        out,
        "{}",
        private_mode(DecPrivateModeCode::BracketedPaste, true)
    )?;
    out.flush()
}

/// The size of one cell in pixels, from the size of the window. None if the terminal gives no
/// pixel size.
#[must_use]
pub fn cell_pixels(size: &WindowSize) -> Option<Size> {
    let (cells, pixels) = (size.columns_rows, size.pixels);
    if cells.width == 0 || cells.height == 0 {
        return None;
    }
    let cell = Size::new(pixels.width / cells.width, pixels.height / cells.height);
    (cell.width > 0 && cell.height > 0).then_some(cell)
}

/// The size of one cell of `screen` in pixels. None if the terminal gives no pixel size.
///
/// # Errors
///
/// An I/O error of the window size query.
pub fn cell(screen: &mut Screen) -> io::Result<Option<Size>> {
    Backend::window_size(screen.backend_mut()).map(|size| cell_pixels(&size))
}
