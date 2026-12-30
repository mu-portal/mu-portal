//! The style that a line rule gives to a line or to the text that it matches: the fields of the
//! style, the rules that decide the styles of a line, and the one finder of the styled texts. The
//! server checks a rule with this module, and each client finds the texts with it.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::time::{Duration, Instant};

use fancy_regex::Regex;

use crate::label::FieldError;
use crate::pattern::{ErrorKind, Guard, MatchGuard, RuleError, SLOW_CALL, Watch, cut};
use crate::theme::{Style, ThemeValue};

/// The fields of a style of a line rule.
pub const FIELDS: [&str; 9] = [
    "fg",
    "bg",
    "bold",
    "dim",
    "italic",
    "underline",
    "reverse",
    RESET,
    ON,
];

const RESET: &str = "reset";
const ON: &str = "on";

/// The value of `on` for the whole line.
const LINE: &str = "line";

/// The most time that the matches of one rule take together in one pass of a [`StyleFinder`].
pub const PASS_BUDGET: Duration = Duration::from_secs(1);

/// The text of a line that a style applies to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum On {
    /// Each match of the pattern.
    #[default]
    Match,
    /// The whole line.
    Line,
    /// The text of this group in each match.
    Group(String),
}

/// What is wrong with a style, and with which field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleError {
    /// The field, or none for the style itself.
    pub field: Option<String>,
    /// What is wrong.
    pub reason: String,
}

/// The style of a line rule, which sets one field or more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineStyle {
    look: Style,
    reset: Option<bool>,
    on: On,
}

impl LineStyle {
    /// The style of `fields` for a rule with `pattern`.
    ///
    /// # Errors
    ///
    /// A [`StyleError`] for the first bad field, or for a style that sets nothing.
    pub fn new<'a>(
        pattern: &Regex,
        fields: impl IntoIterator<Item = (&'a str, ThemeValue)>,
    ) -> Result<Self, StyleError> {
        let mut style = Self {
            look: Style::default(),
            reset: None,
            on: On::Match,
        };
        let mut is_set = false;
        for (field, value) in fields {
            style
                .set(pattern, field, &value)
                .map_err(|error| StyleError {
                    field: Some(field.to_owned()),
                    reason: error.reason,
                })?;
            is_set |= field != ON;
        }
        if is_set {
            Ok(style)
        } else {
            Err(StyleError {
                field: None,
                reason: "must set a color, an attribute or reset".to_owned(),
            })
        }
    }

    fn set(&mut self, pattern: &Regex, field: &str, value: &ThemeValue) -> Result<(), FieldError> {
        let bad = |reason: String| Err(FieldError { reason });
        match (field, value) {
            (RESET, ThemeValue::Bool(on)) => self.reset = Some(*on),
            (RESET, _) => return bad(format!("{RESET} takes true or false")),
            (ON, ThemeValue::Text(text)) if text == LINE => self.on = On::Line,
            (ON, ThemeValue::Text(text)) => {
                if !pattern.capture_names().flatten().any(|name| name == text) {
                    return bad(format!(
                        "{text:?} is neither {LINE:?} nor a named group of the pattern"
                    ));
                }
                self.on = On::Group(text.clone());
            }
            (ON, _) => return bad(format!("{ON} takes {LINE:?} or the name of a group")),
            _ if FIELDS.contains(&field) => self.look.set_look(field, value)?,
            _ => {
                return bad(format!(
                    "{field} is no field of a style: the fields are {}",
                    crate::listed(&FIELDS)
                ));
            }
        }
        Ok(())
    }

    /// The colors and the attributes.
    #[must_use]
    pub const fn look(&self) -> &Style {
        &self.look
    }

    /// Whether the text first loses the style that the game gave it. None leaves the choice to a
    /// later rule.
    #[must_use]
    pub const fn reset(&self) -> Option<bool> {
        self.reset
    }

    /// The text that the style applies to.
    #[must_use]
    pub const fn on(&self) -> &On {
        &self.on
    }

    /// Each field that is set, with its value. [`LineStyle::new`] reads them back.
    #[must_use]
    pub fn values(&self) -> Vec<(&'static str, ThemeValue)> {
        let on = match &self.on {
            On::Match => None,
            On::Line => Some(LINE.to_owned()),
            On::Group(name) => Some(name.clone()),
        };
        self.reset
            .map(|reset| (RESET, ThemeValue::Bool(reset)))
            .into_iter()
            .chain(self.look.values())
            .chain(on.map(|on| (ON, ThemeValue::Text(on))))
            .collect()
    }

    /// The style as the reply of the server carries it: each field that is set and the TOML text
    /// of its value.
    #[must_use]
    pub fn to_reply(&self) -> BTreeMap<String, String> {
        self.values()
            .into_iter()
            .map(|(field, value)| (field.to_owned(), value.to_reply()))
            .collect()
    }

    /// The style of the map of a reply, which [`LineStyle::to_reply`] writes, for a rule with
    /// `pattern`.
    ///
    /// # Errors
    ///
    /// A [`StyleError`] for the first bad field, or for a style that sets nothing.
    pub fn from_reply(
        pattern: &Regex,
        reply: &BTreeMap<String, String>,
    ) -> Result<Self, StyleError> {
        let fields = reply
            .iter()
            .map(|(field, text)| {
                ThemeValue::from_reply(text)
                    .map(|value| (field.as_str(), value))
                    .map_err(|error| StyleError {
                        field: Some(field.clone()),
                        reason: error.reason,
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(pattern, fields)
    }
}

/// The fields that the style sets, without `on`: `fg=red`, `bold`, `bold=false` or `reset`, with a
/// space between two of them.
impl fmt::Display for LineStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = self.values().into_iter().filter(|(field, _)| *field != ON);
        for (index, (field, value)) in fields.enumerate() {
            if index > 0 {
                f.write_str(" ")?;
            }
            match value {
                ThemeValue::Bool(true) => f.write_str(field)?,
                ThemeValue::Bool(false) => write!(f, "{field}=false")?,
                ThemeValue::Int(value) => write!(f, "{field}={value}")?,
                ThemeValue::Text(value) => write!(f, "{field}={value}")?,
                ThemeValue::Other(kind) => write!(f, "{field}={kind}")?,
            }
        }
        Ok(())
    }
}

/// A line rule as the check for the styles reads it.
#[derive(Clone, Debug)]
pub struct StyleRule {
    /// The name of the rule.
    pub name: String,
    /// The pattern of the rule.
    pub pattern: Regex,
    /// Whether a match ends the check for the styles of the line.
    pub stop: bool,
    /// The style, or none for a rule that only stops.
    pub style: Option<LineStyle>,
}

impl PartialEq for StyleRule {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.pattern.as_str() == other.pattern.as_str()
            && self.stop == other.stop
            && self.style == other.style
    }
}

/// The rules that decide the styles of the lines of one world, in the order of the check.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleRules {
    /// The rules.
    pub rules: Vec<StyleRule>,
    /// The count of KiB of a line that a pattern sees.
    pub match_kib: u32,
}

impl StyleRules {
    /// The count of bytes of a line that a pattern sees.
    fn match_bytes(&self) -> usize {
        usize::try_from(self.match_kib).map_or(usize::MAX, |kib| kib.saturating_mul(1024))
    }
}

/// A text of a line that a rule styles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// The index of the rule in [`StyleRules::rules`].
    pub rule: usize,
    /// The bytes of the text, which are never empty.
    pub bytes: Range<usize>,
}

/// Finds the texts of the lines of one world that its rules style. A rule whose match ends in an
/// error, takes too long or panics is off as long as the finder lives, and gives one error.
#[derive(Clone, Debug)]
pub struct StyleFinder {
    rules: StyleRules,
    guard: MatchGuard,
    /// The time of the matches of each rule in this pass.
    spent: Vec<Duration>,
    errors: Vec<RuleError>,
    until: &'static str,
}

/// The time that the matches of each rule took in one pass of a [`StyleFinder`].
#[derive(Debug)]
pub struct Pass(Vec<Duration>);

/// What the text of an error calls a rule.
const NOUN: &str = "style rule";

impl StyleFinder {
    /// A finder with each of `rules` on. The text of an error says that a rule is off `until`.
    #[must_use]
    pub fn new(rules: StyleRules, until: &'static str) -> Self {
        Self {
            guard: MatchGuard::new(NOUN, until),
            spent: vec![Duration::ZERO; rules.rules.len()],
            errors: Vec::new(),
            rules,
            until,
        }
    }

    /// The rules.
    #[must_use]
    pub const fn rules(&self) -> &StyleRules {
        &self.rules
    }

    /// Starts a pass, such as one page of lines, and gives the pass before it. A rule whose matches
    /// take more than [`PASS_BUDGET`] in one pass goes off after its line.
    pub fn start_pass(&mut self) -> Pass {
        let fresh = vec![Duration::ZERO; self.spent.len()];
        Pass(std::mem::replace(&mut self.spent, fresh))
    }

    /// Goes on with `pass`, which [`Self::start_pass`] of this finder gave.
    pub fn resume(&mut self, pass: Pass) {
        self.spent = pass.0;
    }

    /// The styled texts of the line `plain`, which has no color codes: in the order of the check,
    /// and those of one rule in the order of the line.
    pub fn line(&mut self, plain: &str) -> Vec<Span> {
        self.line_with(&mut Watch, plain)
    }

    /// [`Self::line`] with `matches`, the guard that runs each match.
    pub fn line_with(&mut self, matches: &mut impl Guard, plain: &str) -> Vec<Span> {
        let text = cut(plain, self.rules.match_bytes());
        let mut spans = Vec::new();
        for (index, rule) in self.rules.rules.iter().enumerate() {
            if self.guard.is_off(&rule.name) {
                continue;
            }
            let timed = matches.run(&rule.name, || {
                let start = Instant::now();
                find(rule, text, plain.len(), || start.elapsed() > SLOW_CALL)
            });
            let spent = &mut self.spent[index];
            *spent = spent.saturating_add(timed.took);
            let found = self
                .guard
                .judge_strictly(&mut self.errors, &rule.name, timed);
            if *spent > PASS_BUDGET && !self.guard.is_off(&rule.name) {
                self.guard.turn_off(&rule.name);
                let text = format!(
                    "{NOUN} {}: its matches took more than {} ms together, so the {NOUN} is off {}",
                    rule.name,
                    PASS_BUDGET.as_millis(),
                    self.until
                );
                self.guard
                    .report(&mut self.errors, &rule.name, ErrorKind::SlowRule, text);
                continue;
            }
            let Some(Some(found)) = found else {
                continue;
            };
            spans.extend(found.into_iter().map(|bytes| Span { rule: index, bytes }));
            if rule.stop {
                break;
            }
        }
        spans
    }

    /// The text and the style of each of `spans`, without those of a rule that went off since.
    pub fn styles<'a>(
        &'a self,
        spans: &'a [Span],
    ) -> impl Iterator<Item = (&'a Range<usize>, &'a LineStyle)> {
        spans.iter().filter_map(|span| {
            let rule = self.rules.rules.get(span.rule)?;
            let style = rule.style.as_ref()?;
            (!self.guard.is_off(&rule.name)).then_some((&span.bytes, style))
        })
    }

    /// The errors since the last call of this function. An error holds no text of a line.
    pub fn take_errors(&mut self) -> Vec<RuleError> {
        std::mem::take(&mut self.errors)
    }
}

/// The texts that `rule` styles in a line of `len` bytes, of which it sees `text`, or none when its
/// pattern does not match. They are in order, and no two of them share a byte. The loop ends at the
/// first error of the engine, and when `is_late` says so after a match.
fn find(
    rule: &StyleRule,
    text: &str,
    len: usize,
    is_late: impl Fn() -> bool,
) -> Result<Option<Vec<Range<usize>>>, fancy_regex::Error> {
    let on = rule.style.as_ref().map(LineStyle::on);
    let mut found = Vec::new();
    match on {
        None | Some(On::Line) => {
            if !rule.pattern.is_match(text)? {
                return Ok(None);
            }
            if on.is_some() {
                found.push(0..len);
            }
        }
        Some(On::Match) => {
            let mut matched = false;
            for each in rule.pattern.find_iter(text) {
                matched = true;
                found.push(each?.range());
                if is_late() {
                    break;
                }
            }
            if !matched {
                return Ok(None);
            }
        }
        Some(On::Group(name)) => {
            let mut matched = false;
            for each in rule.pattern.captures_iter(text) {
                matched = true;
                found.extend(each?.name(name).map(|group| group.range()));
                if is_late() {
                    break;
                }
            }
            if !matched {
                return Ok(None);
            }
        }
    }
    found.retain(|bytes| !bytes.is_empty());
    // A group in a lookaround can lie before the group of an earlier match, or over it.
    found.sort_by_key(|bytes| bytes.start);
    found.dedup_by(|next, last| {
        let joins = next.start < last.end;
        if joins {
            last.end = last.end.max(next.end);
        }
        joins
    });
    Ok(Some(found))
}

#[cfg(test)]
mod tests {
    use std::panic::UnwindSafe;

    use fancy_regex::RuntimeError;
    use proptest::prelude::*;

    use super::*;
    use crate::pattern::{Ran, Timed, compile};
    use crate::theme::{COLOR_NAMES, Color};

    const NANO: Duration = Duration::from_nanos(1);

    /// How each match of the test guard ends.
    #[derive(Clone, Copy)]
    enum End {
        Took(Duration),
        Panic,
        Overflow,
    }

    /// A guard in which each match ends as `end`. It counts the matches.
    struct Fake {
        end: End,
        calls: usize,
    }

    impl Fake {
        fn new(end: End) -> Self {
            Self { end, calls: 0 }
        }
    }

    impl Guard for Fake {
        fn run<T>(
            &mut self,
            _subject: &str,
            f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
        ) -> Timed<T> {
            self.calls += 1;
            let (ran, took) = match self.end {
                End::Took(took) => (f().map_or_else(Ran::Failed, Ran::Done), took),
                End::Panic => (Ran::Panicked("a line".to_owned()), Duration::ZERO),
                End::Overflow => (
                    Ran::Failed(fancy_regex::Error::RuntimeError(
                        RuntimeError::StackOverflow,
                    )),
                    Duration::ZERO,
                ),
            };
            Timed { ran, took }
        }
    }

    /// A finder with the rule `me`, which makes each `a` bold.
    fn me() -> StyleFinder {
        let pattern = compile("a").unwrap();
        let style = LineStyle::new(&pattern, [("bold", ThemeValue::Bool(true))]).unwrap();
        let rules = StyleRules {
            rules: vec![StyleRule {
                name: "me".to_owned(),
                pattern,
                stop: false,
                style: Some(style),
            }],
            match_kib: 8,
        };
        StyleFinder::new(rules, "for now")
    }

    /// Whether each of the lines `a1`, `a2` and so on, of one pass, has a style.
    fn pass(finder: &mut StyleFinder, guard: &mut Fake, lines: usize) -> Vec<bool> {
        finder.start_pass();
        (1..=lines)
            .map(|n| !finder.line_with(guard, &format!("a{n}")).is_empty())
            .collect()
    }

    /// The kind and the text of each error.
    fn errors(finder: &mut StyleFinder) -> Vec<(ErrorKind, String)> {
        finder
            .take_errors()
            .into_iter()
            .map(|error| (error.kind, error.text))
            .collect()
    }

    #[test]
    fn a_slow_match() {
        let mut finder = me();
        let mut guard = Fake::new(End::Took(SLOW_CALL + NANO));
        assert_eq!(pass(&mut finder, &mut guard, 2), [false, false]);
        let errors = errors(&mut finder);
        assert!(
            matches!(errors.as_slice(), [(ErrorKind::SlowRule, text)]
                if text.contains("me") && text.contains("250 ms")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_match_at_the_limit() {
        let mut finder = me();
        let mut guard = Fake::new(End::Took(SLOW_CALL));
        assert_eq!(pass(&mut finder, &mut guard, 2), [true, true]);
        assert_eq!(errors(&mut finder), []);
    }

    #[test]
    fn a_panic_of_the_engine() {
        let mut finder = me();
        let mut guard = Fake::new(End::Panic);
        assert_eq!(pass(&mut finder, &mut guard, 2), [false, false]);
        let errors = errors(&mut finder);
        assert!(
            matches!(errors.as_slice(), [(ErrorKind::Panicked, text)]
                if text.contains("me") && !text.contains("a line")),
            "{errors:?}"
        );
        assert_eq!(guard.calls, 1);
    }

    #[test]
    fn an_engine_error() {
        let mut finder = me();
        let mut guard = Fake::new(End::Overflow);
        assert_eq!(pass(&mut finder, &mut guard, 2), [false, false]);
        let errors = errors(&mut finder);
        assert!(
            matches!(errors.as_slice(), [(ErrorKind::EngineError, text)]
                if text.ends_with("off for now")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_page_that_takes_too_long() {
        let mut finder = me();
        let mut guard = Fake::new(End::Took(Duration::from_millis(200)));
        pass(&mut finder, &mut guard, 7);
        assert_eq!(guard.calls, 6);
        let errors = errors(&mut finder);
        assert!(
            matches!(errors.as_slice(), [(ErrorKind::SlowRule, text)]
                if text.contains("me") && text.contains("1000 ms")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_page_at_the_limit() {
        let mut finder = me();
        let mut guard = Fake::new(End::Took(Duration::from_millis(200)));
        assert_eq!(pass(&mut finder, &mut guard, 5), [true; 5]);
        assert_eq!(pass(&mut finder, &mut guard, 5), [true; 5]);
        assert_eq!(errors(&mut finder), []);
    }

    #[test]
    fn a_page_past_the_limit() {
        let mut finder = me();
        let mut guard = Fake::new(End::Took(Duration::from_millis(200) + NANO));
        assert_eq!(
            pass(&mut finder, &mut guard, 5),
            [true, true, true, true, false]
        );
        assert_eq!(errors(&mut finder).len(), 1);
    }

    #[test]
    fn a_failed_rule_runs_no_more() {
        for end in [End::Took(SLOW_CALL + NANO), End::Panic, End::Overflow] {
            let mut finder = me();
            let mut guard = Fake::new(end);
            pass(&mut finder, &mut guard, 2);
            pass(&mut finder, &mut guard, 2);
            assert_eq!((guard.calls, errors(&mut finder).len()), (1, 1));
        }
    }

    /// The rule with `pattern` and the bold style on `on`.
    fn bold_on(pattern: &str, on: &str) -> StyleRule {
        let pattern = compile(pattern).unwrap();
        let fields = [
            ("bold", ThemeValue::Bool(true)),
            ("on", ThemeValue::Text(on.to_owned())),
        ];
        StyleRule {
            name: "x".to_owned(),
            style: Some(LineStyle::new(&pattern, fields).unwrap()),
            pattern,
            stop: false,
        }
    }

    #[test]
    fn a_line_with_many_matches_stops_when_it_is_late() {
        let mut each_match = me().rules.rules.remove(0);
        each_match.pattern = compile("(?<g>a)").unwrap();
        for rule in [each_match, bold_on("(?<g>a)", "g")] {
            let found = find(&rule, "aaaa", 4, || true).unwrap();
            assert_eq!(found.map(|found| found.len()), Some(1));
        }
    }

    #[test]
    fn groups_that_share_a_text_are_one_text() {
        let rule = bold_on(r"(?=(?<g>\w\w))", "g");
        assert_eq!(
            find(&rule, "abc de", 6, || false).unwrap(),
            Some(vec![0..3, 4..6])
        );
    }

    fn color() -> impl Strategy<Value = Option<Color>> {
        proptest::option::of(prop_oneof![
            Just(Color::Default),
            (0..COLOR_NAMES.len())
                .prop_map(|index| { Color::Named(u8::try_from(index).expect("one of 16 colors")) }),
            any::<u8>().prop_map(Color::Indexed),
            any::<(u8, u8, u8)>().prop_map(|(red, green, blue)| Color::Rgb(red, green, blue)),
        ])
    }

    proptest! {
        #[test]
        fn a_style_reads_back(
            (fg, bg) in (color(), color()),
            attributes in any::<[Option<bool>; 5]>(),
            reset in any::<Option<bool>>(),
            on in prop_oneof![
                Just(On::Match),
                Just(On::Line),
                Just(On::Group("who".to_owned())),
            ],
        ) {
            let [bold, dim, italic, underline, reverse] = attributes;
            let look = Style { fg, bg, bold, dim, italic, underline, reverse, ..Style::default() };
            prop_assume!(reset.is_some() || look != Style::default());
            let style = LineStyle { look, reset, on };
            let pattern = compile("(?<who>a)").unwrap();
            prop_assert_eq!(LineStyle::from_reply(&pattern, &style.to_reply()), Ok(style));
        }
    }
}
