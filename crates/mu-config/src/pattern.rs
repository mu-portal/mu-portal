//! The engine of the patterns that a person writes: the build of a regex with its limits, the guard
//! that times each match and catches a panic, and the errors of a pattern. The line rules, the name
//! patterns and the styles of a client share it.

use std::any::Any;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::fmt;
use std::panic::{self, UnwindSafe};
use std::time::{Duration, Instant};

/// The error of the engine that a [`Guard`] passes on.
pub use fancy_regex::Error as EngineError;
use fancy_regex::{Regex, RegexBuilder};

/// The most backtracks of one match before it stops: the default of `fancy-regex`.
const BACKTRACK_LIMIT: usize = 1_000_000;

/// The most instructions of one compiled pattern. The compiler of `fancy-regex` writes out each call
/// of a group, so a short pattern whose group calls itself can take seconds and all the memory.
const PROGRAM_LIMIT: usize = 100_000;

/// The lowest count of KiB of a line that a pattern sees.
pub const MATCH_KIB_MIN: u16 = 8;
/// The highest count of KiB of a line that a pattern sees.
pub const MATCH_KIB_MAX: u16 = 32;

/// The time above which a pattern on one line, or one call of a script, is too slow. The time stops
/// no match and no call: it is measured after each one ends.
pub const SLOW_CALL: Duration = Duration::from_millis(250);

/// The regex of `text` with the limits of a pattern.
///
/// # Errors
///
/// The reason that the text is no pattern.
pub fn compile(text: &str) -> Result<Regex, fancy_regex::Error> {
    build(text, false)
}

/// The regex of `text` with the limits of a pattern, with no regard to case.
///
/// # Errors
///
/// The reason that the text is no pattern.
pub fn compile_folded(text: &str) -> Result<Regex, fancy_regex::Error> {
    build(text, true)
}

fn build(text: &str, folded: bool) -> Result<Regex, fancy_regex::Error> {
    RegexBuilder::new(text)
        .backtrack_limit(BACKTRACK_LIMIT)
        .max_prog_size(PROGRAM_LIMIT)
        .case_insensitive(folded)
        .build()
}

/// The kind of an error of a rule or of a name pattern on one line. The owner of the pattern decides
/// whether the error turns the pattern off, and for how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ErrorKind {
    /// A name from the captures is not a stream name.
    BadName,
    /// A line has no place for a stream of the rule, because it has [`STREAMS_MAX`](crate::stream::STREAMS_MAX) streams.
    TooManyStreams,
    /// A match passed the backtrack limit.
    SlowMatch,
    /// The matches took too long.
    SlowRule,
    /// The engine failed for a reason other than the backtrack limit, such as a stack overflow.
    EngineError,
    /// The engine panicked.
    Panicked,
    /// A hidden list of players ended by a limit, with no last line.
    ListCut,
}

impl ErrorKind {
    /// The value of the kind in the attribute `mu.script.error.kind` of the telemetry.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BadName => "bad-name",
            Self::TooManyStreams => "too-many-streams",
            Self::SlowMatch => "slow-match",
            Self::SlowRule => "slow-rule",
            Self::EngineError => "engine-error",
            Self::Panicked => "panicked",
            Self::ListCut => "list-cut",
        }
    }
}

/// An error of a rule or of a name pattern on one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleError {
    /// The name of the rule, or the name of the pattern, such as `names.patterns[0]`.
    pub rule: String,
    /// The kind of the error.
    pub kind: ErrorKind,
    /// The text of the error, which names the rule or the pattern.
    pub text: String,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// What one match gave.
pub enum Ran<T> {
    /// The match ended with this result.
    Done(T),
    /// The engine returned an error.
    Failed(fancy_regex::Error),
    /// The engine panicked, with the text of the panic.
    Panicked(String),
}

/// What one match gave, and how long it took.
pub struct Timed<T> {
    /// The outcome.
    pub ran: Ran<T>,
    /// The time of the match.
    pub took: Duration,
}

/// Runs each match of a pattern. [`Watch`] is the guard outside the tests. The tests give their
/// own guard, which reads `subject` to choose what each match gives.
///
/// `f` is `UnwindSafe`. A regex is `RefUnwindSafe`, so a regex whose match panicked is still sound
/// for its next match.
pub trait Guard {
    /// The outcome and the time of `f`, a match of `subject`.
    fn run<T>(
        &mut self,
        subject: &str,
        f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
    ) -> Timed<T>;
}

/// The guard that times each match and catches a panic of the engine.
pub struct Watch;

impl Guard for Watch {
    fn run<T>(
        &mut self,
        _subject: &str,
        f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
    ) -> Timed<T> {
        let _mark = Mark::set();
        let start = Instant::now();
        let ran = match panic::catch_unwind(f) {
            Ok(Ok(value)) => Ran::Done(value),
            Ok(Err(error)) => Ran::Failed(error),
            Err(payload) => Ran::Panicked(panic_text(payload.as_ref())),
        };
        Timed {
            ran,
            took: start.elapsed(),
        }
    }
}

thread_local! {
    /// Whether this thread runs a match of [`Watch`].
    static IN_MATCH: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread runs a match of [`Watch`], which catches a panic of the match. A panic hook
/// that ends the program asks this first.
#[must_use]
pub fn in_match() -> bool {
    IN_MATCH.get()
}

/// Marks this thread as in a match while it lives.
struct Mark(bool);

impl Mark {
    fn set() -> Self {
        Self(IN_MATCH.replace(true))
    }
}

impl Drop for Mark {
    fn drop(&mut self) {
        IN_MATCH.set(self.0);
    }
}

/// The text of a panic whose payload is a `&str` or a `String`, and [`NO_PANIC_TEXT`] otherwise.
fn panic_text(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| NO_PANIC_TEXT.to_owned())
}

/// The text of a panic whose payload is not text.
const NO_PANIC_TEXT: &str = "a panic with no text";

/// The patterns of one world that are off, and the errors already reported. The subject is the
/// name of a pattern, such as the name of its rule.
#[derive(Clone, Debug)]
pub struct MatchGuard {
    /// What the texts of the errors call a subject, such as `rule`.
    noun: &'static str,
    /// How long the texts of the errors say that a subject stays off, such as `until the world
    /// connects again`.
    until: &'static str,
    off: BTreeSet<String>,
    reported: BTreeSet<(String, ErrorKind)>,
}

impl MatchGuard {
    /// A guard with each pattern on, whose errors call a subject `noun` and say that a subject
    /// is off `until`.
    #[must_use]
    pub fn new(noun: &'static str, until: &'static str) -> Self {
        Self {
            noun,
            until,
            off: BTreeSet::new(),
            reported: BTreeSet::new(),
        }
    }

    /// Whether `subject` is off until [`Self::reset`].
    #[must_use]
    pub fn is_off(&self, subject: &str) -> bool {
        self.off.contains(subject)
    }

    /// Turns `subject` off until [`Self::reset`].
    pub fn turn_off(&mut self, subject: &str) {
        self.off.insert(subject.to_owned());
    }

    /// The result of one match of `subject`, or none for a match that counts as no match. Reports
    /// each error once until [`Self::reset`]. Turns the subject off after a panic, or after a
    /// match of more than [`SLOW_CALL`].
    pub fn judge<T>(
        &mut self,
        errors: &mut Vec<RuleError>,
        subject: &str,
        timed: Timed<T>,
    ) -> Option<T> {
        let (noun, until) = (self.noun, self.until);
        let value = match timed.ran {
            Ran::Done(value) => Some(value),
            Ran::Failed(error) => {
                let (kind, text) = engine_error(noun, subject, &error);
                self.report(errors, subject, kind, text);
                None
            }
            Ran::Panicked(payload) => {
                self.turn_off(subject);
                let text = format!(
                    "{noun} {subject}: the match panicked, so the {noun} is off {until}: {payload}"
                );
                self.report(errors, subject, ErrorKind::Panicked, text);
                return None;
            }
        };
        if timed.took > SLOW_CALL {
            self.turn_off(subject);
            let text = format!(
                "{noun} {subject}: one match took more than {} ms, so the {noun} is off {until}",
                SLOW_CALL.as_millis()
            );
            self.report(errors, subject, ErrorKind::SlowRule, text);
        }
        value
    }

    /// The result of one match of `subject`, by the policy that each error turns the subject off
    /// until [`Self::reset`]. A match with an error gives no result, also when it only took too
    /// long. Here `timed` can hold all matches of the subject on one line. The text of an error
    /// holds no text of the line.
    pub fn judge_strictly<T>(
        &mut self,
        errors: &mut Vec<RuleError>,
        subject: &str,
        timed: Timed<T>,
    ) -> Option<T> {
        let is_bad = !matches!(timed.ran, Ran::Done(_)) || timed.took > SLOW_CALL;
        let mut failed = Vec::new();
        let value = self.judge(&mut failed, subject, timed);
        if !is_bad {
            return value;
        }
        self.turn_off(subject);
        // None for a kind that the guard reported before.
        let mut error = failed.into_iter().next()?;
        let (noun, until) = (self.noun, self.until);
        match error.kind {
            // The text of a panic can quote the line.
            ErrorKind::Panicked => {
                error.text =
                    format!("{noun} {subject}: the match panicked, so the {noun} is off {until}");
            }
            ErrorKind::SlowMatch | ErrorKind::EngineError => {
                error.text = format!("{}, and the {noun} is off {until}", error.text);
            }
            ErrorKind::SlowRule => {
                error.text = format!(
                    "{noun} {subject}: it took more than {} ms on one line, so the {noun} is off \
                     {until}",
                    SLOW_CALL.as_millis()
                );
            }
            ErrorKind::BadName | ErrorKind::TooManyStreams | ErrorKind::ListCut => {}
        }
        errors.push(error);
        None
    }

    /// Adds an error of `subject`, if it is the first one of its `kind`.
    pub fn report(
        &mut self,
        errors: &mut Vec<RuleError>,
        subject: &str,
        kind: ErrorKind,
        text: String,
    ) {
        if self.reported.insert((subject.to_owned(), kind)) {
            errors.push(RuleError {
                rule: subject.to_owned(),
                kind,
                text,
            });
        }
    }

    /// Forgets the errors already reported, and turns each subject on again.
    pub fn reset(&mut self) {
        self.off.clear();
        self.reported.clear();
    }
}

/// The longest prefix of `text` that holds at most `bytes` bytes and ends at a character boundary.
#[must_use]
pub fn cut(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes)]
}

/// The kind and the text of an error of the engine in a match of the `noun` `subject`.
fn engine_error(noun: &str, subject: &str, error: &fancy_regex::Error) -> (ErrorKind, String) {
    match error {
        fancy_regex::Error::RuntimeError(fancy_regex::RuntimeError::BacktrackLimitExceeded) => (
            ErrorKind::SlowMatch,
            format!(
                "{noun} {subject}: the match passed the backtrack limit, so it counts as no match"
            ),
        ),
        _ => (
            ErrorKind::EngineError,
            format!(
                "{noun} {subject}: the engine failed, so the match counts as no match: {error}"
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_name() {
        let names = [
            ErrorKind::BadName,
            ErrorKind::TooManyStreams,
            ErrorKind::SlowMatch,
            ErrorKind::SlowRule,
            ErrorKind::EngineError,
            ErrorKind::Panicked,
        ]
        .map(ErrorKind::name);
        assert_eq!(
            names,
            [
                "bad-name",
                "too-many-streams",
                "slow-match",
                "slow-rule",
                "engine-error",
                "panicked"
            ]
        );
    }

    #[test]
    fn a_group_that_calls_itself_has_a_limit() {
        assert!(compile(r"(a|b\g<1>c\g<1>)").is_err());
        assert!(compile(&("(a)".to_owned() + &r"(?=\1)b".repeat(3000))).is_ok());
    }

    /// A guard that reported an error of a subject turns that subject off again.
    #[test]
    fn a_second_error_of_one_kind_is_strict_too() {
        let mut guard = MatchGuard::new("rule", "for now");
        let mut errors = Vec::new();
        let failed = Timed::<()> {
            ran: Ran::Failed(fancy_regex::Error::RuntimeError(
                fancy_regex::RuntimeError::StackOverflow,
            )),
            took: Duration::ZERO,
        };
        guard.report(&mut errors, "me", ErrorKind::EngineError, String::new());
        assert_eq!(guard.judge_strictly(&mut errors, "me", failed), None);
        assert!(guard.is_off("me"));
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn watch_catches_a_panic() {
        let timed = Watch.run("r", || -> Result<(), fancy_regex::Error> { panic!("boom") });
        assert!(matches!(timed.ran, Ran::Panicked(text) if text == "boom"));
    }

    #[test]
    fn watch_keeps_the_text_of_a_formatted_panic() {
        let timed = Watch.run("r", || -> Result<(), fancy_regex::Error> {
            panic!("boom {}", 7)
        });
        assert!(matches!(timed.ran, Ran::Panicked(text) if text == "boom 7"));
    }

    #[test]
    fn watch_names_a_panic_with_no_text() {
        let timed = Watch.run("r", || -> Result<(), fancy_regex::Error> {
            panic::panic_any(7_u8)
        });
        assert!(matches!(timed.ran, Ran::Panicked(text) if text == NO_PANIC_TEXT));
    }

    #[test]
    fn watch_returns_an_error() {
        let timed = Watch.run("r", || -> Result<(), fancy_regex::Error> {
            Err(fancy_regex::Error::RuntimeError(
                fancy_regex::RuntimeError::StackOverflow,
            ))
        });
        assert!(matches!(
            timed.ran,
            Ran::Failed(fancy_regex::Error::RuntimeError(
                fancy_regex::RuntimeError::StackOverflow
            ))
        ));
    }

    #[test]
    fn watch_measures_a_match() {
        let outer = Instant::now();
        let timed = Watch.run("r", || {
            let inner = Instant::now();
            while inner.elapsed().is_zero() {}
            Ok(inner.elapsed())
        });
        let bound = outer.elapsed();
        assert!(matches!(
            timed.ran,
            Ran::Done(inner) if !inner.is_zero() && inner <= timed.took && timed.took <= bound
        ));
    }
}
