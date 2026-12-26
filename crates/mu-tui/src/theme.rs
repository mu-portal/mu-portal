//! The styles of the screen as ratatui styles: a style of the theme, for a terminal with or
//! without 24-bit colors, and the style of a text.

use mu_config::theme::{Color, Style};
use mu_model::{StyleRun, TextStyle};
use ratatui::style::{self, Modifier};

/// The ratatui color of `color`. With no 24-bit colors, a 24-bit color becomes the closest color
/// of the 256-color table.
#[must_use]
pub fn color(color: Color, truecolor: bool) -> style::Color {
    match color {
        Color::Default => style::Color::Reset,
        Color::Named(index) => NAMED
            .get(usize::from(index))
            .copied()
            .unwrap_or(style::Color::Reset),
        Color::Indexed(index) => style::Color::Indexed(index),
        Color::Rgb(red, green, blue) if truecolor => style::Color::Rgb(red, green, blue),
        Color::Rgb(red, green, blue) => style::Color::Indexed(
            anstyle_lossy::rgb_to_xterm(anstyle::RgbColor(red, green, blue)).index(),
        ),
    }
}

/// The ratatui color of each of the 16 colors, in the order of
/// [`mu_config::theme::COLOR_NAMES`].
const NAMED: [style::Color; 16] = [
    style::Color::Black,
    style::Color::Red,
    style::Color::Green,
    style::Color::Yellow,
    style::Color::Blue,
    style::Color::Magenta,
    style::Color::Cyan,
    style::Color::Gray,
    style::Color::DarkGray,
    style::Color::LightRed,
    style::Color::LightGreen,
    style::Color::LightYellow,
    style::Color::LightBlue,
    style::Color::LightMagenta,
    style::Color::LightCyan,
    style::Color::White,
];

/// The ratatui style of `theme`. A color that the style does not set is the color of the
/// terminal, and an attribute that it does not set is off. An underline color that it does not set
/// is the color of the text.
#[must_use]
pub fn style(theme: &Style, truecolor: bool) -> style::Style {
    let mut out = style::Style::default()
        .fg(theme
            .fg
            .map_or(style::Color::Reset, |each| color(each, truecolor)))
        .bg(theme
            .bg
            .map_or(style::Color::Reset, |each| color(each, truecolor)))
        .underline_color(
            theme
                .underline_color
                .map_or(style::Color::Reset, |each| color(each, truecolor)),
        );
    for (on, modifier) in [
        (theme.bold, Modifier::BOLD),
        (theme.dim, Modifier::DIM),
        (theme.italic, Modifier::ITALIC),
        (theme.underline, Modifier::UNDERLINED),
        (theme.reverse, Modifier::REVERSED),
    ] {
        if on == Some(true) {
            out = out.add_modifier(modifier);
        }
    }
    out
}

/// The ratatui style that adds the fields of `theme` to a cell: each color and each attribute
/// that `theme` sets, and nothing else. So a style with no field changes no cell.
#[must_use]
pub fn patch(theme: &Style, truecolor: bool) -> style::Style {
    let mut out = style::Style::default();
    if let Some(fg) = theme.fg {
        out = out.fg(color(fg, truecolor));
    }
    if let Some(bg) = theme.bg {
        out = out.bg(color(bg, truecolor));
    }
    if let Some(line) = theme.underline_color {
        out = out.underline_color(color(line, truecolor));
    }
    for (set, modifier) in [
        (theme.bold, Modifier::BOLD),
        (theme.dim, Modifier::DIM),
        (theme.italic, Modifier::ITALIC),
        (theme.underline, Modifier::UNDERLINED),
        (theme.reverse, Modifier::REVERSED),
    ] {
        out = match set {
            Some(true) => out.add_modifier(modifier),
            Some(false) => out.remove_modifier(modifier),
            None => out,
        };
    }
    out
}

/// The ratatui style of `text`. A 24-bit color of a game stays as it is, and the color of the
/// terminal sets nothing.
#[must_use]
pub fn text_style(text: &TextStyle) -> style::Style {
    let of = |each: Color| (each != Color::Default).then(|| color(each, true));
    let mut out = style::Style {
        fg: of(text.fg),
        bg: of(text.bg),
        ..style::Style::default()
    };
    for (on, modifier) in [
        (text.bold, Modifier::BOLD),
        (text.dim, Modifier::DIM),
        (text.italic, Modifier::ITALIC),
        (text.underline, Modifier::UNDERLINED),
        (text.reverse, Modifier::REVERSED),
        (text.slow_blink, Modifier::SLOW_BLINK),
        (text.rapid_blink, Modifier::RAPID_BLINK),
        (text.hidden, Modifier::HIDDEN),
        (text.crossed_out, Modifier::CROSSED_OUT),
    ] {
        if on {
            out = out.add_modifier(modifier);
        }
    }
    out
}

/// The spans of `runs`: pairs of a byte offset and the style that starts there. After a run that
/// no other run follows at once, the default style starts.
pub(crate) fn spans_of(runs: &[StyleRun]) -> Vec<(usize, style::Style)> {
    let place = |byte: u32| usize::try_from(byte).unwrap_or(usize::MAX);
    let mut spans = Vec::with_capacity(runs.len() + 1);
    for (index, run) in runs.iter().enumerate() {
        spans.push((place(run.start), text_style(&run.style)));
        if runs.get(index + 1).is_none_or(|next| next.start != run.end) {
            spans.push((place(run.end), style::Style::default()));
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The underline color of [`style()`] and of [`patch`] for the value `line` of the field.
    fn lines(line: Option<Color>, truecolor: bool) -> [Option<style::Color>; 2] {
        let theme = Style {
            underline_color: line,
            ..Style::default()
        };
        [style(&theme, truecolor), patch(&theme, truecolor)].map(|each| each.underline_color)
    }

    #[test]
    fn an_underline_color_of_24_bits() {
        let orange = Color::Rgb(255, 135, 0);
        assert_eq!(
            [lines(Some(orange), true), lines(Some(orange), false)],
            [
                [Some(style::Color::Rgb(255, 135, 0)); 2],
                [Some(style::Color::Indexed(208)); 2]
            ]
        );
    }

    #[test]
    fn a_patch_leaves_out_an_underline_color_that_is_not_set() {
        assert_eq!(
            [lines(Some(Color::Default), true), lines(None, true)],
            [
                [Some(style::Color::Reset); 2],
                [Some(style::Color::Reset), None]
            ]
        );
    }

    #[test]
    fn each_attribute_has_its_style() {
        let plain = TextStyle::default();
        let shown = [
            TextStyle {
                fg: Color::Named(1),
                ..plain
            },
            TextStyle {
                bg: Color::Named(12),
                ..plain
            },
            TextStyle {
                fg: Color::Indexed(200),
                ..plain
            },
            TextStyle {
                fg: Color::Rgb(1, 2, 3),
                ..plain
            },
            TextStyle {
                bold: true,
                ..plain
            },
            TextStyle { dim: true, ..plain },
            TextStyle {
                italic: true,
                ..plain
            },
            TextStyle {
                underline: true,
                ..plain
            },
            TextStyle {
                reverse: true,
                ..plain
            },
            TextStyle {
                slow_blink: true,
                ..plain
            },
            TextStyle {
                rapid_blink: true,
                ..plain
            },
            TextStyle {
                hidden: true,
                ..plain
            },
            TextStyle {
                crossed_out: true,
                ..plain
            },
            plain,
        ]
        .map(|style| text_style(&style));
        let none = style::Style::default();
        assert_eq!(
            shown,
            [
                none.fg(style::Color::Red),
                none.bg(style::Color::LightBlue),
                none.fg(style::Color::Indexed(200)),
                none.fg(style::Color::Rgb(1, 2, 3)),
                none.add_modifier(Modifier::BOLD),
                none.add_modifier(Modifier::DIM),
                none.add_modifier(Modifier::ITALIC),
                none.add_modifier(Modifier::UNDERLINED),
                none.add_modifier(Modifier::REVERSED),
                none.add_modifier(Modifier::SLOW_BLINK),
                none.add_modifier(Modifier::RAPID_BLINK),
                none.add_modifier(Modifier::HIDDEN),
                none.add_modifier(Modifier::CROSSED_OUT),
                none,
            ]
        );
    }
}
