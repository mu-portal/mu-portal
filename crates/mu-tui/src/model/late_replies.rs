//! The answers of the terminal that came after the probe stopped reading. Termina gives the rest
//! of a cut CSI answer, and each kitty graphics answer, as keys.

use termina::Event;
use termina::event::{KeyCode, KeyEvent, Modifiers};

use crate::probe::{self, PENDING_MAX};

/// The most keys of a late graphics reply. A reply that is longer ends here.
const GRAPHICS_KEYS: usize = 256;

/// The wait for the late answers of the probe, and what they gave.
#[derive(Debug, Default)]
pub(crate) struct LateReplies {
    late: Late,
    /// True if a late answer gave mode 2027 as set before the probe.
    keeps_grapheme_mode: bool,
}

/// The wait for the probe answers that came after the probe stopped reading. Termina gives the
/// kitty graphics answer as keys: Alt+`_`, the keys of its text, then Alt+`\`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Late {
    /// Every answer came, or the probe did not stop early.
    #[default]
    None,
    /// The answers after the probe end with DA1.
    Waiting,
    /// A graphics answer started with Alt+`_`, and `keys` of its text came.
    Graphics { keys: usize },
    /// A graphics answer started with Alt+`_`, and the key Escape came. A `\` key ends the answer.
    GraphicsEscape,
    /// The probe stopped inside a CSI answer, or after the ESC of one. The held bytes start with
    /// ESC, and the keys of the rest of the answer add to them until the final byte. At most
    /// [`PENDING_MAX`] bytes.
    Csi(Vec<u8>),
}

/// What a key is while late answers can come.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Taken {
    /// The key is a part of an answer, and does nothing.
    Part,
    /// The player pressed these keys, in this order.
    Keys(Vec<KeyEvent>),
    /// The key ended a cut answer, which holds these events.
    Events(Vec<Event>),
}

/// The character of a key that is text: no modifier but Shift.
fn text(key: KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Char(c) if (key.modifiers - Modifiers::SHIFT).is_empty() => Some(c),
        _ => None,
    }
}

impl LateReplies {
    /// Waits for the late answers until [`Self::end`].
    pub(crate) fn wait(&mut self) {
        self.late = Late::Waiting;
    }

    /// Ends the wait: DA1 came, which is the last answer.
    pub(crate) fn end(&mut self) {
        self.late = Late::None;
    }

    /// Holds `bytes`, the start of a CSI answer that the probe cut, and rebuilds the answer from
    /// the keys after it. `bytes` start with ESC, and have `[` second if they hold more than one
    /// byte. They hold at most [`PENDING_MAX`] bytes. With no wait, or with no bytes, it does
    /// nothing.
    pub(crate) fn hold(&mut self, bytes: Vec<u8>) {
        if self.late != Late::Waiting || bytes.is_empty() {
            return;
        }
        debug_assert!(
            bytes.first() == Some(&0x1b)
                && bytes.len() <= PENDING_MAX
                && (bytes.len() == 1 || bytes[1] == b'['),
            "a cut answer starts with ESC, and a longer one with ESC [: {bytes:?}"
        );
        self.late = Late::Csi(bytes);
    }

    /// Takes the answer for mode 2027, which was `set` before the probe or not. Only the probe
    /// asks for the mode, and its answer comes before DA1, so with no wait it does nothing.
    pub(crate) fn grapheme_mode(&mut self, set: bool) {
        if self.late != Late::None {
            self.keeps_grapheme_mode = set;
        }
    }

    /// True if a late answer gave mode 2027 as set before the probe.
    pub(crate) const fn keeps_grapheme_mode(&self) -> bool {
        self.keeps_grapheme_mode
    }

    /// Takes `key`, and says whether it is a part of a late answer or a key of the player.
    pub(crate) fn take(&mut self, key: KeyEvent) -> Taken {
        let alt = |c: char| key.code == KeyCode::Char(c) && key.modifiers == Modifiers::ALT;
        let next = match &mut self.late {
            Late::Waiting if alt('_') => Late::Graphics { keys: 0 },
            Late::None | Late::Waiting => return Taken::Keys(vec![key]),
            Late::Graphics { .. } if alt('\\') => Late::Waiting,
            Late::Graphics { .. } if key.code == KeyCode::Escape && key.modifiers.is_empty() => {
                Late::GraphicsEscape
            }
            // A graphics reply starts with `G`. Any other key after Alt+`_` is the user's.
            Late::Graphics { keys }
                if text(key).is_some()
                    && (*keys > 0 || key.code == KeyCode::Char('G'))
                    && *keys < GRAPHICS_KEYS =>
            {
                Late::Graphics { keys: *keys + 1 }
            }
            Late::GraphicsEscape if text(key) == Some('\\') => Late::Waiting,
            Late::Graphics { .. } | Late::GraphicsEscape => {
                // The answer did not go on, so the Alt+`_` that started it is the user's too.
                self.late = Late::Waiting;
                let start = KeyEvent::new(KeyCode::Char('_'), Modifiers::ALT);
                return Taken::Keys(vec![start, key]);
            }
            Late::Csi(bytes) => {
                let bytes = std::mem::take(bytes);
                return self.take_cut(bytes, key);
            }
        };
        self.late = next;
        Taken::Part
    }

    /// Takes `key` while `bytes` of an answer that the probe cut wait for their rest. A key that is
    /// a CSI byte as text adds its byte. At the final byte, the bytes go to the decoder of the
    /// probe. After a lone ESC, `[` continues the CSI, and `_` starts a graphics answer. Any other
    /// key, or a byte past [`PENDING_MAX`], drops the held bytes, and the key acts as it does while
    /// the client waits for late answers.
    fn take_cut(&mut self, mut bytes: Vec<u8>, key: KeyEvent) -> Taken {
        let byte = text(key)
            .and_then(|c| u8::try_from(c).ok())
            .filter(|&b| probe::is_csi_body(b) || probe::is_csi_final(b));
        self.late = Late::Waiting;
        match byte {
            Some(b'_') if bytes.len() == 1 => {
                self.late = Late::Graphics { keys: 0 };
                Taken::Part
            }
            Some(byte) if bytes.len() < PENDING_MAX && (bytes.len() > 1 || byte == b'[') => {
                bytes.push(byte);
                if bytes.len() > 2 && probe::is_csi_final(byte) {
                    return Taken::Events(probe::decode_csi(&bytes));
                }
                self.late = Late::Csi(bytes);
                Taken::Part
            }
            _ => self.take(key),
        }
    }

    /// The count of the held bytes of a cut answer.
    #[cfg(test)]
    pub(crate) const fn held(&self) -> usize {
        match &self.late {
            Late::Csi(bytes) => bytes.len(),
            Late::None | Late::Waiting | Late::Graphics { .. } | Late::GraphicsEscape => 0,
        }
    }
}
