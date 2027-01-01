//! The answers of the terminal that came after the probe stopped reading. Termina gives the rest
//! of a cut CSI answer or of a cut answer about OSC 99, and each kitty graphics answer, as keys.

use termina::Event;
use termina::event::{KeyCode, KeyEvent, Modifiers};

use crate::notify::ANSWER_START;
use crate::probe::{self, PENDING_MAX};

/// The most keys that the client keeps of the text of a graphics answer. The rest of a longer
/// answer does nothing.
const GRAPHICS_KEYS: usize = 256;

/// The most keys that the client drops as the text of a cut answer about OSC 99. A later key is the
/// user's.
const OSC_KEYS: usize = 256;

/// The wait for the late answers of the probe and for the answers to the pictures, and what the
/// answers of the probe gave.
#[derive(Debug, Default)]
pub(crate) struct LateReplies {
    late: Late,
    /// The count of the answers to DA1 that still have to come.
    attributes: usize,
    /// True if a late answer gave mode 2027 as set before the probe.
    keeps_grapheme_mode: bool,
}

/// The wait for the answers that come after the probe stopped reading. Termina gives a
/// kitty graphics answer as keys: Alt+`_`, the keys of its text, then Alt+`\`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Late {
    /// Every answer came.
    #[default]
    None,
    /// The answers end with DA1.
    Waiting,
    /// A graphics answer started with Alt+`_`, and this text came, at most [`GRAPHICS_KEYS`]
    /// characters of it.
    Graphics(String),
    /// A graphics answer with this text, and the key Escape came. A `\` key ends the answer.
    GraphicsEscape(String),
    /// The probe stopped inside a CSI answer, or after the ESC of one. The held bytes start with
    /// ESC, and the keys of the rest of the answer add to them until the final byte. At most
    /// [`PENDING_MAX`] bytes.
    Csi(Vec<u8>),
    /// The probe stopped inside an answer about OSC 99, or after the ESC of one. The answer came
    /// too late, so the client keeps nothing of it. `keys` counts the keys of the text, at most
    /// [`OSC_KEYS`]. Up to the end of [`ANSWER_START`], each key was the next one of that start.
    /// Of a longer text that the probe read, only the start counts.
    Osc { keys: usize },
    /// The answer about OSC 99 that the probe cut goes on, and the key Escape came. A `\` key ends
    /// the answer.
    OscEscape,
}

/// What a key is while late answers can come.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Taken {
    /// The key is a part of an answer, and does nothing.
    Part,
    /// The player pressed these keys, in this order.
    Keys(Vec<KeyEvent>),
    /// The key ended a graphics answer with this text.
    Graphics(String),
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

/// Alt+`_` and `key`, when `key` shows that they are no graphics answer.
fn no_graphics(key: KeyEvent) -> Taken {
    Taken::Keys(vec![KeyEvent::new(KeyCode::Char('_'), Modifiers::ALT), key])
}

/// Alt+`]` and the first `count` keys of [`ANSWER_START`], when they are no answer about OSC 99.
fn no_osc(count: usize) -> Vec<KeyEvent> {
    let text = ANSWER_START.iter().take(count);
    std::iter::once(KeyEvent::new(KeyCode::Char(']'), Modifiers::ALT))
        .chain(text.map(|&byte| KeyCode::Char(char::from(byte)).into()))
        .collect()
}

impl LateReplies {
    /// Waits for the late answers of the probe until [`Self::end`].
    pub(crate) fn wait(&mut self) {
        self.attributes += 1;
        self.late = Late::Waiting;
    }

    /// Waits for the answer to a picture until [`Self::end`]. An answer that started goes on.
    pub(crate) fn sent(&mut self) {
        self.attributes += 1;
        if self.late == Late::None {
            self.late = Late::Waiting;
        }
    }

    /// Takes the answer to one DA1. It ends an answer that did not end, and the wait if no other
    /// answer to DA1 has to come. Gives the held keys back that only looked like the start of an
    /// answer about OSC 99.
    pub(crate) fn end(&mut self) -> Vec<KeyEvent> {
        let held = match self.late {
            Late::Osc { keys } if keys < ANSWER_START.len() => no_osc(keys),
            _ => Vec::new(),
        };
        self.attributes = self.attributes.saturating_sub(1);
        self.late = if self.attributes == 0 {
            Late::None
        } else {
            Late::Waiting
        };
        held
    }

    /// Holds `bytes`, the start of an answer that the probe cut. It rebuilds a CSI answer from the
    /// keys after it, and drops the keys of the rest of an OSC answer. `bytes` start with ESC, and
    /// have `[` or `]` second if they hold more than one byte. They hold at most [`PENDING_MAX`]
    /// bytes. With no wait, or with no bytes, it does nothing.
    pub(crate) fn hold(&mut self, bytes: Vec<u8>) {
        if self.late != Late::Waiting || bytes.is_empty() {
            return;
        }
        debug_assert!(
            bytes.first() == Some(&0x1b)
                && bytes.len() <= PENDING_MAX
                && matches!(bytes.get(1), None | Some(b'[' | b']')),
            "a cut answer starts with ESC, and a longer one with ESC [ or ESC ]: {bytes:?}"
        );
        self.late = match bytes.as_slice() {
            [_, b']', .., 0x1b] => Late::OscEscape,
            [_, b']', text @ ..] => Late::Osc {
                keys: text.len().min(ANSWER_START.len()),
            },
            _ => Late::Csi(bytes),
        };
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
        let escape = key.code == KeyCode::Escape && key.modifiers.is_empty();
        let bell = key.code == KeyCode::Char('g') && key.modifiers == Modifiers::CONTROL;
        let (late, taken) = match std::mem::take(&mut self.late) {
            Late::Waiting if alt('_') => (Late::Graphics(String::new()), Taken::Part),
            late @ (Late::None | Late::Waiting) => (late, Taken::Keys(vec![key])),
            Late::Graphics(body) if alt('\\') => (Late::Waiting, Taken::Graphics(body)),
            Late::Graphics(body) if escape => (Late::GraphicsEscape(body), Taken::Part),
            Late::GraphicsEscape(body) if text(key) == Some('\\') => {
                (Late::Waiting, Taken::Graphics(body))
            }
            Late::Graphics(mut body) => match text(key) {
                // A graphics answer starts with `G`. Any other key after Alt+`_` is the user's.
                Some(c) if !body.is_empty() || c == 'G' => {
                    if body.chars().count() < GRAPHICS_KEYS {
                        body.push(c);
                    }
                    (Late::Graphics(body), Taken::Part)
                }
                _ => (Late::Waiting, no_graphics(key)),
            },
            Late::GraphicsEscape(_) => (Late::Waiting, no_graphics(key)),
            Late::Osc { keys } if keys < ANSWER_START.len() => {
                if text(key) == Some(char::from(ANSWER_START[keys])) {
                    (Late::Osc { keys: keys + 1 }, Taken::Part)
                } else {
                    // The player pressed Alt+`]` at the end of the probe, and then the held keys.
                    // `key` can still start a graphics answer.
                    self.late = Late::Waiting;
                    let mut given = no_osc(keys);
                    if let Taken::Keys(next) = self.take(key) {
                        given.extend(next);
                    }
                    return Taken::Keys(given);
                }
            }
            Late::Osc { .. } if alt('\\') || bell => (Late::Waiting, Taken::Part),
            Late::Osc { .. } if escape => (Late::OscEscape, Taken::Part),
            Late::Osc { keys } => match text(key) {
                Some(_) if keys < OSC_KEYS => (Late::Osc { keys: keys + 1 }, Taken::Part),
                _ => {
                    self.late = Late::Waiting;
                    return self.take(key);
                }
            },
            Late::OscEscape => {
                self.late = Late::Waiting;
                if text(key) == Some('\\') {
                    return Taken::Part;
                }
                return self.take(key);
            }
            Late::Csi(bytes) => return self.take_cut(bytes, key),
        };
        self.late = late;
        taken
    }

    /// Takes `key` while `bytes` of an answer that the probe cut wait for their rest. A key that is
    /// a CSI byte as text adds its byte. At the final byte, the bytes go to the decoder of the
    /// probe. After a lone ESC, `[` continues the CSI, `_` starts a graphics answer, and `]`
    /// starts an answer about OSC 99. Any other key, or a byte past [`PENDING_MAX`], drops the held
    /// bytes, and the key acts as it does while the client waits for late answers.
    fn take_cut(&mut self, mut bytes: Vec<u8>, key: KeyEvent) -> Taken {
        let byte = text(key)
            .and_then(|c| u8::try_from(c).ok())
            .filter(|&b| probe::is_csi_body(b) || probe::is_csi_final(b));
        self.late = Late::Waiting;
        match byte {
            Some(b'_') if bytes.len() == 1 => {
                self.late = Late::Graphics(String::new());
                Taken::Part
            }
            Some(b']') if bytes.len() == 1 => {
                self.late = Late::Osc { keys: 0 };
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
            Late::None
            | Late::Waiting
            | Late::Graphics(_)
            | Late::GraphicsEscape(_)
            | Late::Osc { .. }
            | Late::OscEscape => 0,
        }
    }
}
