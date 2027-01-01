//! The sequences of a notification: the bell, and the desktop notifications OSC 99 and OSC 9.
//!
//! kitty documents OSC 99 and its query at <https://sw.kovidgoyal.net/kitty/desktop-notifications/>.
//! iTerm2 documents OSC 9 at <https://iterm2.com/documentation-escape-codes.html>.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use mu_config::Way;
use mu_model::{Notification, clean};

/// The query for OSC 99. A terminal that knows OSC 99 answers it.
pub(crate) const QUERY: &str = "\x1b]99;i=mu:p=?;\x1b\\";

/// The start of the text of each answer to [`QUERY`], after ESC `]`.
pub(crate) const ANSWER_START: &[u8] = b"99;i=mu:p=?;";

/// Whether `text`, the text of an OSC between ESC `]` and its end, answers [`QUERY`].
pub(crate) fn is_answer(text: &[u8]) -> bool {
    text.starts_with(ANSWER_START)
}

/// Whether `text`, the text of an OSC after ESC `]` with no end yet, can become an answer to
/// [`QUERY`].
pub(crate) fn can_be_answer(text: &[u8]) -> bool {
    is_answer(text) || ANSWER_START.starts_with(text)
}

/// The sequence of a desktop notification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Desktop {
    /// OSC 9, which has one text. The terminal did not answer the query for OSC 99 in time.
    #[default]
    Osc9,
    /// OSC 99, which has a title, a body and an id.
    Osc99,
}

/// The bytes that show `notification` in the ways `bell` and `desktop`. With OSC 99, `number` makes
/// the id. The core shows the way `notice`, so a notification with no other way gives no bytes.
#[must_use]
pub fn bytes(notification: &Notification, desktop: Desktop, number: u64) -> Vec<u8> {
    let bell = if notification.ways.has(Way::Bell) {
        "\x07"
    } else {
        ""
    };
    if !notification.ways.has(Way::Desktop) {
        return bell.into();
    }
    let (name, body) = (safe(&notification.name), safe(&notification.body()));
    let sequence = match desktop {
        // A digit at the start could make the text a command, such as `4;1;50` for a progress bar.
        // The name of a world starts with a letter, but the client does not check a name that the
        // server sends.
        Desktop::Osc9 => {
            let text = format!("{name}: {body}");
            let text = text.trim_start_matches(|c: char| !c.is_ascii_alphabetic());
            format!("{bell}\x1b]9;{text}\x1b\\")
        }
        Desktop::Osc99 => {
            let (title, body) = (STANDARD.encode(name), STANDARD.encode(body));
            format!(
                "{bell}\x1b]99;i=mu{number}:d=0:e=1:p=title;{title}\x1b\\\
                 \x1b]99;i=mu{number}:d=1:e=1:p=body;{body}\x1b\\"
            )
        }
    };
    sequence.into_bytes()
}

/// `text` with no control character, which could end a sequence and start another one, and with no
/// hidden character.
fn safe(text: &str) -> String {
    clean(&text.replace(char::is_control, ""))
}
