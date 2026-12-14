//! Game text to a line for the app: the printable text, the style runs and the cell width of
//! each grapheme that is not ASCII. Offsets count UTF-16 units, as `NSAttributedString` does.

use mu_config::ansi::{SCREEN, Sink, walk};
use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr as _;

/// One color of SGR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Enum)]
pub enum Color {
    /// The color of the theme for this place.
    #[default]
    Default,
    /// One of the 16 named colors: 0 to 7, and 8 to 15 for the bright ones.
    Named { index: u8 },
    /// A color of the 256-color table.
    Indexed { index: u8 },
    /// A 24-bit color.
    Rgb { r: u8, g: u8, b: u8 },
}

/// The bits of [`Style::flags`].
pub mod flag {
    pub const BOLD: u16 = 1;
    pub const DIM: u16 = 2;
    pub const ITALIC: u16 = 4;
    pub const UNDERLINE: u16 = 8;
    pub const BLINK: u16 = 16;
    pub const INVERSE: u16 = 32;
    pub const HIDDEN: u16 = 64;
    pub const STRIKE: u16 = 128;
}

/// The style of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct Style {
    pub fg: Color,
    pub bg: Color,
    pub flags: u16,
}

/// A run of one style, in UTF-16 units.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Run {
    pub start: u32,
    pub length: u32,
    pub style: Style,
}

/// A grapheme that is not ASCII, with its width in cells by `unicode-width`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Cluster {
    pub start: u32,
    pub length: u32,
    pub cells: u8,
}

/// One line of a pane.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Line {
    /// The number of the event in the journal. It orders the lines and names a page.
    pub number: u64,
    pub text: String,
    /// The runs whose style is not the default one. Text between runs has the default style.
    pub runs: Vec<Run>,
    /// Each grapheme that is not ASCII. An empty list means one cell for each UTF-16 unit.
    pub clusters: Vec<Cluster>,
}

struct Converter {
    style: Style,
    text: String,
    utf16: u32,
    runs: Vec<Run>,
}

impl Converter {
    fn close_run(&mut self) {
        if let Some(run) = self.runs.last_mut()
            && run.length == 0
        {
            run.length = self.utf16 - run.start;
        }
    }
}

impl Sink for Converter {
    fn char(&mut self, c: char) {
        self.text.push(c);
        self.utf16 += u32::try_from(c.len_utf16()).unwrap_or(2);
    }

    fn sgr(&mut self, groups: &[&[u16]]) {
        let before = self.style;
        apply(&mut self.style, groups);
        if self.style == before {
            return;
        }
        self.close_run();
        // A run of zero length that a later SGR ends at the same offset goes.
        self.runs
            .retain(|run| run.length != 0 || run.start != self.utf16);
        if self.style != Style::default() {
            self.runs.push(Run {
                start: self.utf16,
                length: 0,
                style: self.style,
            });
        }
    }
}

/// Converts `input` from the style `start`, and gives the line and the style at its end.
pub fn convert(number: u64, input: &str, start: Style) -> (Line, Style) {
    let mut converter = Converter {
        style: start,
        text: String::with_capacity(input.len()),
        utf16: 0,
        runs: Vec::new(),
    };
    if start != Style::default() {
        converter.runs.push(Run {
            start: 0,
            length: 0,
            style: start,
        });
    }
    walk(input, &SCREEN, &mut converter);
    converter.close_run();
    converter.runs.retain(|run| run.length != 0);
    let end = converter.style;
    let clusters = clusters(&converter.text);
    (
        Line {
            number,
            text: converter.text,
            runs: converter.runs,
            clusters,
        },
        end,
    )
}

/// The style at the end of `input`, from the style `start`, with no line built.
pub fn end_style(input: &str, start: Style) -> Style {
    struct Only(Style);
    impl Sink for Only {
        fn char(&mut self, _: char) {}
        fn sgr(&mut self, groups: &[&[u16]]) {
            apply(&mut self.0, groups);
        }
    }
    if !input.contains('\x1b') {
        return start;
    }
    let mut only = Only(start);
    walk(input, &SCREEN, &mut only);
    only.0
}

fn clusters(text: &str) -> Vec<Cluster> {
    if text.is_ascii() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut utf16 = 0u32;
    for grapheme in text.graphemes(true) {
        let length = u32::try_from(grapheme.encode_utf16().count()).unwrap_or(u32::MAX);
        if !grapheme.is_ascii() {
            out.push(Cluster {
                start: utf16,
                length,
                cells: u8::try_from(grapheme.width()).unwrap_or(u8::MAX),
            });
        }
        utf16 += length;
    }
    out
}

fn byte(value: u16) -> Option<u8> {
    u8::try_from(value).ok()
}

fn extended(values: &mut impl Iterator<Item = u16>) -> Option<Color> {
    match values.next()? {
        5 => byte(values.next()?).map(|index| Color::Indexed { index }),
        2 => Some(Color::Rgb {
            r: byte(values.next()?)?,
            g: byte(values.next()?)?,
            b: byte(values.next()?)?,
        }),
        _ => None,
    }
}

fn colon(values: &[u16]) -> Option<Color> {
    match *values {
        [5, n] => byte(n).map(|index| Color::Indexed { index }),
        [2, r, g, b] | [2, _, r, g, b] => Some(Color::Rgb {
            r: byte(r)?,
            g: byte(g)?,
            b: byte(b)?,
        }),
        _ => None,
    }
}

fn apply(style: &mut Style, params: &[&[u16]]) {
    use flag::*;
    if params.is_empty() {
        *style = Style::default();
        return;
    }
    let mut groups = params.iter().copied();
    while let Some(group) = groups.next() {
        let code = group.first().copied().unwrap_or(0);
        match code {
            0 => *style = Style::default(),
            1 => style.flags |= BOLD,
            2 => style.flags |= DIM,
            3 => style.flags |= ITALIC,
            4 => style.flags |= UNDERLINE,
            5 | 6 => style.flags |= BLINK,
            7 => style.flags |= INVERSE,
            8 => style.flags |= HIDDEN,
            9 => style.flags |= STRIKE,
            22 => style.flags &= !(BOLD | DIM),
            23 => style.flags &= !ITALIC,
            24 => style.flags &= !UNDERLINE,
            25 => style.flags &= !BLINK,
            27 => style.flags &= !INVERSE,
            28 => style.flags &= !HIDDEN,
            29 => style.flags &= !STRIKE,
            30..=37 => style.fg = named(code - 30, false),
            39 => style.fg = Color::Default,
            40..=47 => style.bg = named(code - 40, false),
            49 => style.bg = Color::Default,
            90..=97 => style.fg = named(code - 90, true),
            100..=107 => style.bg = named(code - 100, true),
            38 | 48 => {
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

fn named(index: u16, bright: bool) -> Color {
    let index = u8::try_from(index).unwrap_or(7) + if bright { 8 } else { 0 };
    Color::Named { index }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_count_utf16_units_and_skip_the_default_style() {
        let (line, end) = convert(1, "a\x1b[31m😀b\x1b[0mc\x1b[1m", Style::default());
        assert_eq!(line.text, "a😀bc");
        assert_eq!(
            line.runs,
            vec![Run {
                start: 1,
                length: 3,
                style: Style {
                    fg: Color::Named { index: 1 },
                    ..Style::default()
                }
            }]
        );
        assert_eq!(
            line.clusters,
            vec![Cluster {
                start: 1,
                length: 2,
                cells: 2
            }]
        );
        assert_eq!(end.flags, flag::BOLD);
    }

    #[test]
    fn a_style_carries_into_the_next_line() {
        let start = end_style("\x1b[38;2;1;2;3m", Style::default());
        let (line, _) = convert(2, "x", start);
        assert_eq!(line.runs.len(), 1);
        assert_eq!(line.runs[0].style.fg, Color::Rgb { r: 1, g: 2, b: 3 });
    }
}
