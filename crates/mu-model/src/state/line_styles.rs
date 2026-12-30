//! The styles of the line rules: the rules of a world that the server listed, and the join of their
//! styles with the styles of the game.

use std::ops::Range;

use mu_config::line_style::{LineStyle, Pass, Span, StyleFinder, StyleRule, StyleRules};
use mu_config::pattern::{Guard, MATCH_KIB_MAX, MATCH_KIB_MIN, RuleError, compile};
use mu_config::theme::Style;
use mu_proto::LineStyles;

use crate::WorldId;
use crate::convert::offset;
use crate::edge::{Line, StyleRun, TextStyle};
use crate::state::session::Session;

#[cfg(test)]
mod tests;

/// How long the text of an error says that a rule is off.
const UNTIL: &str = "until the style rules change";

/// The style rules of one world.
#[derive(Debug)]
pub(crate) struct WorldStyles {
    /// The rules as the last list of the worlds gave them, also the ones that do not read.
    listed: LineStyles,
    finder: StyleFinder,
}

impl Default for WorldStyles {
    fn default() -> Self {
        Self {
            listed: LineStyles::default(),
            finder: StyleFinder::new(StyleRules::default(), UNTIL),
        }
    }
}

impl WorldStyles {
    /// Takes `listed`, the rules of a list of the worlds. None if they are the rules of the last
    /// list. Otherwise each rule is on, and the result holds one text for each rule that does not
    /// read or repeats a name, which is off. A `match_kib` out of its range counts as the nearest
    /// value in it.
    pub(crate) fn learn(&mut self, listed: LineStyles) -> Option<Vec<String>> {
        if self.listed == listed {
            return None;
        }
        let mut unread = Vec::new();
        let mut rules: Vec<StyleRule> = Vec::new();
        for rule in &listed.rules {
            // The finder turns a rule off by its name.
            let read = if rules.iter().any(|earlier| earlier.name == rule.name) {
                Err("an earlier rule has the same name".to_owned())
            } else {
                read(rule)
            };
            match read {
                Ok(rule) => rules.push(rule),
                Err(reason) => unread.push(format!(
                    "style rule {}: {reason}, so the style rule is off {UNTIL}",
                    rule.name
                )),
            }
        }
        let rules = StyleRules {
            rules,
            match_kib: listed
                .match_kib
                .clamp(MATCH_KIB_MIN.into(), MATCH_KIB_MAX.into()),
        };
        self.finder = StyleFinder::new(rules, UNTIL);
        self.listed = listed;
        Some(unread)
    }

    fn has_rules(&self) -> bool {
        !self.finder.rules().rules.is_empty()
    }
}

/// The rule of the message `rule`, or why it does not read.
fn read(rule: &mu_proto::StyleRule) -> Result<StyleRule, String> {
    let pattern = compile(&rule.pattern).map_err(|error| format!("bad pattern: {error}"))?;
    let style = if rule.style.is_empty() {
        None
    } else {
        let fields = rule.style.iter();
        let fields = fields.map(|(field, value)| (field.clone(), value.clone()));
        let style = LineStyle::from_reply(&pattern, &fields.collect()).map_err(|error| {
            let field = error.field.map(|field| format!("{field}: "));
            format!("bad style: {}{}", field.unwrap_or_default(), error.reason)
        })?;
        Some(style)
    };
    Ok(StyleRule {
        name: rule.name.clone(),
        pattern,
        stop: rule.stop,
        style,
    })
}

/// The pass of the finders that the lines of one call of [`lay`] count in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    /// The pass of the new lines, which goes on until [`start_passes`].
    NewLines,
    /// A pass of its own.
    Page,
}

/// Starts the pass of the next new lines of each world.
pub(crate) fn start_passes(session: &mut Session) {
    for world in session.worlds_mut() {
        world.styles_mut().finder.start_pass();
    }
}

/// Lays the styles of the rules over `lines`, each a line of the game of the world beside it, with
/// `matches` as the guard of each match. Gives the errors of each world with an error.
pub(crate) fn lay<'a>(
    matches: &mut impl Guard,
    of: Of,
    session: &mut Session,
    lines: impl IntoIterator<Item = (WorldId, &'a mut Line)>,
) -> Vec<(WorldId, Vec<RuleError>)> {
    // The index of each world with rules in the session, and the pass that a page interrupts.
    let mut worlds: Vec<(usize, Option<Pass>)> = Vec::new();
    let mut found: Vec<(usize, &mut Line, Vec<Span>)> = Vec::new();
    for (world, line) in lines {
        let Some(index) = session.find(session.moved(world)) else {
            continue;
        };
        let styles = session.at_mut(index).styles_mut();
        if !styles.has_rules() {
            continue;
        }
        if !worlds.iter().any(|(known, _)| *known == index) {
            let before = (of == Of::Page).then(|| styles.finder.start_pass());
            worlds.push((index, before));
        }
        // Each pane that shows a line of an event has a copy of it.
        let spans = match found.last() {
            Some((last, copy, spans)) if *last == index && copy.text == line.text => spans.clone(),
            _ => styles.finder.line_with(matches, &line.text),
        };
        found.push((index, line, spans));
    }
    // A rule that went off in this pass styles none of its lines.
    for (index, line, spans) in found {
        let styles = session.at(index).styles().finder.styles(&spans);
        if let Some(runs) = joined(&line.runs, styles) {
            line.runs = runs;
        }
    }
    let errors = worlds.into_iter().map(|(index, before)| {
        let world = session.at_mut(index);
        let id = world.id();
        let finder = &mut world.styles_mut().finder;
        if let Some(before) = before {
            finder.resume(before);
        }
        (id, finder.take_errors())
    });
    errors.filter(|(_, errors)| !errors.is_empty()).collect()
}

/// A part of a text in which no style changes.
struct Piece {
    start: usize,
    end: usize,
    game: TextStyle,
    look: Style,
    reset: Option<bool>,
}

/// The runs of a text whose game gave it `runs`, with the styles of `spans` over them, in the order
/// of the check. An earlier span wins each field that it sets. None with no span, where the runs
/// stay as they are.
fn joined<'a>(
    runs: &[StyleRun],
    spans: impl Iterator<Item = (&'a Range<usize>, &'a LineStyle)>,
) -> Option<Vec<StyleRun>> {
    let spans: Vec<_> = spans.collect();
    if spans.is_empty() {
        return None;
    }
    let ends = |run: &StyleRun| [run.start as usize, run.end as usize];
    let mut cuts: Vec<usize> = runs.iter().flat_map(ends).collect();
    cuts.extend(spans.iter().flat_map(|(span, _)| [span.start, span.end]));
    cuts.sort_unstable();
    cuts.dedup();
    let mut pieces = pieces(&cuts, runs);
    for (span, style) in spans {
        let first = pieces.partition_point(|piece| piece.start < span.start);
        let inside = pieces[first..].iter_mut();
        for piece in inside.take_while(|piece| piece.end <= span.end) {
            fill(&mut piece.look, style.look());
            piece.reset = piece.reset.or(style.reset());
        }
    }
    let mut out: Vec<StyleRun> = Vec::new();
    for piece in pieces {
        let style = piece.style();
        if style == TextStyle::default() {
            continue;
        }
        let (start, end) = (offset(piece.start), offset(piece.end));
        match out.last_mut() {
            Some(last) if last.end == start && last.style == style => last.end = end,
            _ => out.push(StyleRun { start, end, style }),
        }
    }
    Some(out)
}

/// The pieces between each two neighbors of `cuts`, with the style of the game from `runs`.
fn pieces(cuts: &[usize], runs: &[StyleRun]) -> Vec<Piece> {
    let mut runs = runs.iter().peekable();
    cuts.windows(2)
        .filter_map(|ends| {
            let &[start, end] = ends else {
                return None;
            };
            while runs.next_if(|run| run.end as usize <= start).is_some() {}
            let run = runs.peek().filter(|run| run.start as usize <= start);
            Some(Piece {
                start,
                end,
                game: run.map_or_else(TextStyle::default, |run| run.style),
                look: Style::default(),
                reset: None,
            })
        })
        .collect()
}

/// Sets each field of `look` that is not set to the one of `later`. The fields are those that a line
/// rule can set.
fn fill(look: &mut Style, later: &Style) {
    look.fg = look.fg.or(later.fg);
    look.bg = look.bg.or(later.bg);
    look.bold = look.bold.or(later.bold);
    look.dim = look.dim.or(later.dim);
    look.italic = look.italic.or(later.italic);
    look.underline = look.underline.or(later.underline);
    look.reverse = look.reverse.or(later.reverse);
}

impl Piece {
    /// The style of the game with the fields of the rules in place of its own.
    fn style(&self) -> TextStyle {
        let game = if self.reset == Some(true) {
            TextStyle::default()
        } else {
            self.game
        };
        let look = &self.look;
        TextStyle {
            fg: look.fg.unwrap_or(game.fg),
            bg: look.bg.unwrap_or(game.bg),
            bold: look.bold.unwrap_or(game.bold),
            dim: look.dim.unwrap_or(game.dim),
            italic: look.italic.unwrap_or(game.italic),
            underline: look.underline.unwrap_or(game.underline),
            reverse: look.reverse.unwrap_or(game.reverse),
            ..game
        }
    }
}
