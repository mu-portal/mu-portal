//! The limit of the warnings about refusals.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

/// How long a window is.
const WINDOW: Duration = Duration::from_mins(1);

/// The most lines of one window.
const LINES_MAX: u32 = 10;

/// The windows of one kind of refusals. A window starts at a refusal with no open window.
#[derive(Default)]
pub(crate) struct Warnings {
    window: Mutex<Option<Window>>,
}

struct Window {
    start: Instant,
    lines: u32,
    /// The number of the refusals that wrote no line.
    silent: u64,
}

impl Warnings {
    /// Counts one refusal, and writes its line with `warn` if the window has room. `warn` gets the
    /// end of the line: on the first line of a window, it tells how many refusals of the window
    /// before wrote no line.
    pub(crate) fn refusal(&self, warn: impl FnOnce(&str)) {
        if let Some(silent) = self.count() {
            let end = match silent {
                0 => String::new(),
                silent => format!(". Refusals before it with no line: {silent}"),
            };
            warn(&end);
        }
    }

    /// The number of the silent refusals for the line of one more refusal, or none for no line.
    fn count(&self) -> Option<u64> {
        let now = Instant::now();
        let mut window = self.window.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = window
            .as_mut()
            .filter(|open| now.duration_since(open.start) < WINDOW)
        {
            if open.lines == LINES_MAX {
                open.silent += 1;
                return None;
            }
            open.lines += 1;
            return Some(0);
        }
        let last = window.replace(Window {
            start: now,
            lines: 1,
            silent: 0,
        });
        Some(last.map_or(0, |last| last.silent))
    }
}
