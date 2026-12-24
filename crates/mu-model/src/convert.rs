//! The conversion of game text: SGR sequences become runs of a style, and every other escape
//! sequence and each hidden character goes.
//!
//! Each call starts a new walk in its ground state. Only the SGR style carries from one call to
//! the next, through the style that the caller keeps for each world.

use std::borrow::Cow;

use mu_config::ansi::{SCREEN, Sink, walk};
use mu_config::theme::Color;

use crate::edge::{StyleRun, StyledText, TextStyle};
use crate::text::clean_styled;

/// `length` as the offset of a run. A text of 4 GiB cannot come in one message, so the largest
/// offset is never used.
pub(crate) fn offset(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

struct Converter<'a> {
    style: &'a mut TextStyle,
    blink: bool,
    out: StyledText,
}

impl Converter<'_> {
    /// The style of the next character. The carried style keeps its blink, so that a change of the
    /// setting acts on the next line.
    fn shown(&self) -> TextStyle {
        TextStyle {
            slow_blink: self.blink && self.style.slow_blink,
            rapid_blink: self.blink && self.style.rapid_blink,
            ..*self.style
        }
    }
}

impl Sink for Converter<'_> {
    fn char(&mut self, c: char) {
        let start = offset(self.out.text.len());
        self.out.text.push(c);
        let style = self.shown();
        if style == TextStyle::default() {
            return;
        }
        let end = offset(self.out.text.len());
        match self.out.runs.last_mut() {
            Some(last) if last.end == start && last.style == style => last.end = end,
            _ => self.out.runs.push(StyleRun { start, end, style }),
        }
    }

    fn sgr(&mut self, groups: &[&[u16]]) {
        sgr(self.style, groups);
    }
}

/// Converts `input` from the style `style`, and leaves in `style` the style at its end. A run has
/// blink only with `blink`, and `style` follows the blink of the game in both cases.
pub fn convert(input: &str, style: &mut TextStyle, blink: bool) -> StyledText {
    let mut converter = Converter {
        style,
        blink,
        out: StyledText::default(),
    };
    walk(input, &SCREEN, &mut converter);
    // The rule needs the whole text without the escape sequences.
    let out = converter.out;
    let clean = match clean_styled(&out) {
        Cow::Borrowed(_) => None,
        Cow::Owned(clean) => Some(clean),
    };
    clean.unwrap_or(out)
}

/// The color of the SGR code `code`, the `base` code of the first of eight colors.
fn named(code: u16, base: u16) -> Color {
    byte(code - base).map_or(Color::Default, Color::Named)
}

/// The color of the SGR code `code`, the `base` code of the first of eight bright colors.
fn bright(code: u16, base: u16) -> Color {
    byte(code - base + 8).map_or(Color::Default, Color::Named)
}

fn byte(value: u16) -> Option<u8> {
    u8::try_from(value).ok()
}

/// The color of the semicolon form of 38 or 48, from the values after it: `5;n` for an indexed
/// color, or `2;r;g;b` for a 24-bit color.
fn extended(values: &mut impl Iterator<Item = u16>) -> Option<Color> {
    match values.next()? {
        5 => byte(values.next()?).map(Color::Indexed),
        2 => Some(Color::Rgb(
            byte(values.next()?)?,
            byte(values.next()?)?,
            byte(values.next()?)?,
        )),
        _ => None,
    }
}

/// The color of the colon form of 38 or 48: `5:n`, `2:r:g:b`, or `2:<color space>:r:g:b`.
fn colon(values: &[u16]) -> Option<Color> {
    match *values {
        [5, n] => byte(n).map(Color::Indexed),
        [2, r, g, b] | [2, _, r, g, b] => Some(Color::Rgb(byte(r)?, byte(g)?, byte(b)?)),
        _ => None,
    }
}

/// Applies the SGR parameter groups `params` to `style`.
fn sgr(style: &mut TextStyle, params: &[&[u16]]) {
    if params.is_empty() {
        *style = TextStyle::default();
        return;
    }
    let mut groups = params.iter().copied();
    while let Some(group) = groups.next() {
        let code = group.first().copied().unwrap_or(0);
        match code {
            0 => *style = TextStyle::default(),
            1 => style.bold = true,
            2 => style.dim = true,
            3 => style.italic = true,
            4 => style.underline = true,
            5 => style.slow_blink = true,
            6 => style.rapid_blink = true,
            7 => style.reverse = true,
            8 => style.hidden = true,
            9 => style.crossed_out = true,
            22 => (style.bold, style.dim) = (false, false),
            23 => style.italic = false,
            24 => style.underline = false,
            25 => (style.slow_blink, style.rapid_blink) = (false, false),
            27 => style.reverse = false,
            28 => style.hidden = false,
            29 => style.crossed_out = false,
            30..=37 => style.fg = named(code, 30),
            39 => style.fg = Color::Default,
            40..=47 => style.bg = named(code, 40),
            49 => style.bg = Color::Default,
            90..=97 => style.fg = bright(code, 90),
            100..=107 => style.bg = bright(code, 100),
            38 | 48 => {
                // The colon form holds the color in its own group, and the semicolon form in
                // the groups after it.
                let color = match group {
                    [_, values @ ..] if !values.is_empty() => colon(values),
                    _ => extended(
                        &mut groups
                            .by_ref()
                            .map(|next| next.first().copied().unwrap_or(0)),
                    ),
                };
                if let Some(color) = color {
                    if code == 38 {
                        style.fg = color;
                    } else {
                        style.bg = color;
                    }
                }
            }
            _ => {}
        }
    }
}
