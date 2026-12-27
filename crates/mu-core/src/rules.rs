//! The line rules of a world: a match part, and the actions that apply to a line that matches.
//! [`RuleState::route`] is the one function that gives the streams that the rules decide for a
//! line from the game. A hook that sets streams wins over them (see
//! [`HookAction::Change`](crate::HookAction::Change)).

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::panic::{self, UnwindSafe};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fancy_regex::{Captures, Regex, RegexBuilder};
use mu_config::ansi::plain;
use mu_config::stream::{NOTICES, SENT, STREAMS_MAX, StreamName, Streams};

use crate::event::Event;
use crate::journal::Judged;
use crate::world::{ConfigError, Entry, FieldError, MatchKib, Quote};
use crate::world_name::WorldName;

/// The name in the errors of the streams that a hook set.
const HOOK: &str = "hook";

/// The streams that only the client writes, so no rule and no hook can name them for a line from
/// the game.
const CLIENT_STREAMS: [&str; 2] = [NOTICES, SENT];

/// The count of lines of a capture with no `lines`.
pub const LINES_DEFAULT: u16 = 100;

/// The most lines of one capture.
pub const LINES_MAX: u16 = 1000;

/// The most backtracks of one match before it stops: the default of `fancy-regex`.
const BACKTRACK_LIMIT: usize = 1_000_000;

/// The time of one match above which its rule or its name pattern goes off until the world connects
/// again, and the time of one call of a script above which the script goes off. The time stops no
/// match and no call: it is measured after each one ends.
pub(crate) const SLOW_CALL: Duration = Duration::from_millis(250);

/// The fields of a rule with an action.
const FIELDS: &[&str] = &["pattern", "until", "lines", "stream", "stop"];

/// The fields that are actions.
const ACTIONS: &[&str] = &["stream", "stop"];

/// One entry of `stream`: a fixed name, or a text with `$` that the captures expand.
#[derive(Clone, Debug)]
pub enum Template {
    /// A name with no `$`, in lower case.
    Fixed(StreamName),
    /// A text with `$`, which the captures of a match expand.
    Expand(String),
}

/// The match part of a rule.
#[derive(Clone, Debug)]
struct Match {
    pattern: Regex,
    until: Option<Regex>,
    lines: u16,
}

/// One rule with an action.
#[derive(Clone, Debug)]
pub struct Rule {
    name: String,
    matcher: Match,
    /// The names of the action `stream`.
    streams: Vec<Template>,
    /// The action `stop`: no later rule runs on the line.
    stop: bool,
}

fn regex(name: &str, field: &str, value: &toml::Value) -> Result<Regex, FieldError> {
    let text = value
        .as_str()
        .ok_or_else(|| field_error(name, field, "must be a string"))?;
    compile(text).map_err(|error| field_error(name, field, format!("does not compile: {error}")))
}

/// The regex of `text` with the limits of a pattern.
pub(crate) fn compile(text: &str) -> Result<Regex, fancy_regex::Error> {
    build(text, false)
}

/// The regex of `text` with the limits of a pattern, with no regard to case.
pub(crate) fn compile_folded(text: &str) -> Result<Regex, fancy_regex::Error> {
    build(text, true)
}

fn build(text: &str, folded: bool) -> Result<Regex, fancy_regex::Error> {
    RegexBuilder::new(text)
        .backtrack_limit(BACKTRACK_LIMIT)
        .case_insensitive(folded)
        .build()
}

fn field_error(name: &str, field: &str, message: impl Into<String>) -> FieldError {
    FieldError::new(format!("rules.{name}.{field}"), message)
}

fn lines(name: &str, value: &toml::Value) -> Result<u16, FieldError> {
    value
        .as_integer()
        .and_then(|count| u16::try_from(count).ok())
        .filter(|count| (1..=LINES_MAX).contains(count))
        .ok_or_else(|| {
            field_error(
                name,
                "lines",
                format!("must be an integer from 1 to {LINES_MAX}"),
            )
        })
}

/// Whether `table` has a field that is an action.
fn has_action(table: &toml::Table) -> bool {
    table.keys().any(|key| ACTIONS.contains(&key.as_str()))
}

/// The path of the first table inside `table`, at any depth, that has an action.
fn inner_rule(table: &toml::Table) -> Option<String> {
    table.iter().find_map(|(key, value)| {
        let inner = value.as_table()?;
        if has_action(inner) {
            Some(key.clone())
        } else {
            inner_rule(inner).map(|path| format!("{key}.{path}"))
        }
    })
}

/// `text` in lower case as the name of a stream of a line from the game, or the reason that it is
/// none. The game cannot name a stream of [`CLIENT_STREAMS`].
fn game_stream(text: &str) -> Result<StreamName, &'static str> {
    if CLIENT_STREAMS
        .iter()
        .any(|name| text.eq_ignore_ascii_case(name))
    {
        return Err("only the client writes that stream");
    }
    StreamName::new(text)
}

fn template(name: &str, text: &str) -> Result<Template, FieldError> {
    if text.contains('$') {
        return Ok(Template::Expand(text.to_owned()));
    }
    game_stream(text).map(Template::Fixed).map_err(|reason| {
        field_error(
            name,
            "stream",
            format!("the stream `{text}` is refused: {reason}"),
        )
    })
}

fn templates(name: &str, value: &toml::Value) -> Result<Vec<Template>, FieldError> {
    let texts: Vec<&str> = match value {
        toml::Value::String(text) => vec![text.as_str()],
        toml::Value::Array(items) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .ok_or_else(|| field_error(name, "stream", "each entry must be a string"))
            })
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(field_error(
                name,
                "stream",
                "must be a string or a list of strings",
            ));
        }
    };
    if texts.is_empty() || texts.len() > STREAMS_MAX {
        return Err(field_error(
            name,
            "stream",
            format!("must hold 1 to {STREAMS_MAX} names"),
        ));
    }
    texts.into_iter().map(|text| template(name, text)).collect()
}

impl Rule {
    /// The rule `name` of `table`, or none for a table with no action, which does nothing. TOML
    /// reads `[rules.a.b]` as the table `b` of the rule `a`, so an action in there is an error.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] that names the name and the field.
    pub fn compile(name: &str, table: &toml::Table) -> Result<Option<Self>, FieldError> {
        if !has_action(table) {
            return match inner_rule(table) {
                Some(path) => Err(field_error(
                    name,
                    &path,
                    "is a rule inside a rule. Put a name with a dot in quotes",
                )),
                None => Ok(None),
            };
        }
        if let Some(key) = table.keys().find(|key| !FIELDS.contains(&key.as_str())) {
            return Err(field_error(name, key, "is not a field of a rule"));
        }
        let pattern = table
            .get("pattern")
            .ok_or_else(|| field_error(name, "pattern", "a rule with an action must have it"))?;
        let matcher = Match {
            pattern: regex(name, "pattern", pattern)?,
            until: table
                .get("until")
                .map(|until| regex(name, "until", until))
                .transpose()?,
            lines: table
                .get("lines")
                .map(|count| lines(name, count))
                .transpose()?
                .unwrap_or(LINES_DEFAULT),
        };
        if table.contains_key("lines") && matcher.until.is_none() {
            return Err(field_error(name, "lines", "takes effect only with until"));
        }
        let streams = table
            .get("stream")
            .map_or_else(|| Ok(Vec::new()), |stream| templates(name, stream))?;
        let stop = table.get("stop").map_or(Ok(false), |stop| {
            stop.as_bool()
                .ok_or_else(|| field_error(name, "stop", "must be true or false"))
        })?;
        // A rule with only `stop = false` has no action.
        Ok((stop || !streams.is_empty()).then(|| Self {
            name: name.to_owned(),
            matcher,
            streams,
            stop,
        }))
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The good names of the action `stream` for a match with `captures`, and the first bad
    /// name with the reason. A name from a capture that is in [`CLIENT_STREAMS`] is bad.
    fn streams(
        &self,
        captures: &Captures<'_, str>,
    ) -> (Vec<StreamName>, Option<(String, &'static str)>) {
        let mut names = Vec::new();
        let mut bad = None;
        for template in &self.streams {
            match template {
                Template::Fixed(name) => names.push(name.clone()),
                Template::Expand(text) => {
                    let mut expanded = String::new();
                    captures.expand(text, &mut expanded);
                    // A layout sentence is split at spaces, so no stream name holds one.
                    let name = expanded.to_ascii_lowercase().replace(' ', "__");
                    match game_stream(&name) {
                        Ok(stream) => names.push(stream),
                        Err(reason) => {
                            bad.get_or_insert((name, reason));
                        }
                    }
                }
            }
        }
        (names, bad)
    }
}

/// The rules of one world in the order of the check: each entry, and the rule of each entry that has
/// an action.
#[derive(Clone, Debug, Default)]
pub struct Rules(Arc<Inner>);

#[derive(Debug, Default)]
struct Inner {
    entries: Vec<Entry>,
    compiled: Vec<Rule>,
}

impl PartialEq for Rules {
    fn eq(&self, other: &Self) -> bool {
        self.0.entries == other.0.entries
    }
}

impl Rules {
    /// The rules of `entries`.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] at the layer of the first entry whose rule does not compile, or whose name
    /// an earlier entry has. The open captures have the name of the rule as the key.
    pub fn new(entries: Vec<Entry>) -> Result<Self, ConfigError> {
        let mut compiled = Vec::new();
        let mut names = BTreeSet::new();
        for entry in &entries {
            if !names.insert(&entry.name) {
                return Err(ConfigError::field(
                    &entry.origin,
                    format!("rules.{}", entry.name),
                    "an earlier rule has this name",
                ));
            }
            let rule = Rule::compile(&entry.name, &entry.table)
                .map_err(|error| ConfigError::of_field(&entry.origin, &error))?;
            compiled.extend(rule);
        }
        Ok(Self(Arc::new(Inner { entries, compiled })))
    }

    /// Each entry, in order.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.0.entries
    }

    /// Whether `other` has the same names and tables in the same order. `==` also compares the
    /// layer of each entry, which has no effect on what a rule does.
    #[must_use]
    pub fn same_tables(&self, other: &Self) -> bool {
        fn tables(entries: &[Entry]) -> impl Iterator<Item = (&str, &toml::Table)> {
            entries
                .iter()
                .map(|entry| (entry.name.as_str(), &entry.table))
        }
        tables(self.entries()).eq(tables(other.entries()))
    }

    /// The rules with an action, in order.
    #[must_use]
    pub fn compiled(&self) -> &[Rule] {
        &self.0.compiled
    }
}

/// The kind of an error of a rule or of a name pattern on one line. Each error turns a name pattern
/// off until the world connects again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ErrorKind {
    /// A name from the captures is not a stream name.
    BadName,
    /// A line has no place for a stream of the rule, because it has [`STREAMS_MAX`] streams.
    TooManyStreams,
    /// A match passed the backtrack limit. A rule stays on.
    SlowMatch,
    /// A match took more than 250 ms, so the rule or the pattern is off until the world connects again.
    SlowRule,
    /// The engine failed for a reason other than the backtrack limit, such as a stack overflow. A
    /// rule stays on.
    EngineError,
    /// The engine panicked, so the rule or the pattern is off until the world connects again.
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

/// The streams of one line, and the errors of the rules on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The streams.
    pub streams: Streams,
    /// The errors, in order.
    pub errors: Vec<RuleError>,
}

/// The open capture of one rule.
#[derive(Clone, Debug)]
struct Capture {
    /// The count of its lines.
    count: u16,
    /// The names that its rule adds to each of its lines.
    names: Vec<StreamName>,
}

/// What one match gave.
pub(crate) enum Ran<T> {
    /// The match ended with this result.
    Done(T),
    /// The engine returned an error.
    Failed(fancy_regex::Error),
    /// The engine panicked, with the text of the panic.
    Panicked(String),
}

/// What one match gave, and how long it took.
pub(crate) struct Timed<T> {
    pub(crate) ran: Ran<T>,
    pub(crate) took: Duration,
}

/// Runs each match of a pattern. [`Watch`] is the guard outside the tests. The tests give their
/// own guard, which reads `subject` to choose what each match gives.
///
/// `f` is `UnwindSafe`: it reads only a `fancy_regex::Regex`, which is `RefUnwindSafe`, and the
/// text. So a regex whose match panicked is still sound for its next match.
pub(crate) trait Guard {
    fn run<T>(
        &mut self,
        subject: &str,
        f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
    ) -> Timed<T>;
}

/// The guard that times each match and catches a panic of the engine.
pub(crate) struct Watch;

impl Guard for Watch {
    fn run<T>(
        &mut self,
        _subject: &str,
        f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
    ) -> Timed<T> {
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

/// How long a line rule or a name pattern stays off, in the text of an error.
pub(crate) const UNTIL_CONNECT: &str = "until the world connects again";

/// The patterns of one world that are off, and the errors already reported. The subject is the
/// name of a pattern, such as the name of its rule.
#[derive(Clone, Debug)]
pub(crate) struct MatchGuard {
    /// What the texts of the errors call a subject, such as `rule`.
    noun: &'static str,
    /// How long the texts of the errors say that a subject stays off, such as
    /// [`UNTIL_CONNECT`].
    until: &'static str,
    off: BTreeSet<String>,
    reported: BTreeSet<(String, ErrorKind)>,
}

impl MatchGuard {
    /// A guard with each pattern on, whose errors call a subject `noun` and say that a subject
    /// is off `until`.
    pub(crate) fn new(noun: &'static str, until: &'static str) -> Self {
        Self {
            noun,
            until,
            off: BTreeSet::new(),
            reported: BTreeSet::new(),
        }
    }

    /// Whether `subject` is off until [`Self::reset`].
    pub(crate) fn is_off(&self, subject: &str) -> bool {
        self.off.contains(subject)
    }

    /// Turns `subject` off until [`Self::reset`].
    pub(crate) fn turn_off(&mut self, subject: &str) {
        self.off.insert(subject.to_owned());
    }

    /// The result of one match of `subject`, or none for a match that counts as no match. Reports
    /// each error once until [`Self::reset`]. Turns the subject off after a panic, or after a
    /// match of more than [`SLOW_CALL`].
    pub(crate) fn judge<T>(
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

    /// Adds an error of `subject`, if it is the first one of its `kind`.
    pub(crate) fn report(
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
    pub(crate) fn reset(&mut self) {
        self.off.clear();
        self.reported.clear();
    }
}

/// The state of the rules of one world: the captures that run, the errors already reported, and
/// the rules that are off.
#[derive(Clone, Debug)]
pub struct RuleState {
    /// The open capture of each rule, by the name of the rule.
    captures: BTreeMap<String, Capture>,
    hook_reported: bool,
    /// The rule of a capture is never off.
    matches: MatchGuard,
}

impl Default for RuleState {
    fn default() -> Self {
        Self {
            captures: BTreeMap::new(),
            hook_reported: false,
            matches: MatchGuard::new("rule", UNTIL_CONNECT),
        }
    }
}

impl RuleState {
    /// The streams of the line `text` from the game, by `rules`. The rules see the first
    /// `match_kib` KiB of the text of the line without its colors.
    ///
    /// Give the same `rules` at each call. Before other rules, call [`Self::reset`].
    pub fn route(&mut self, rules: &Rules, text: &str, match_kib: MatchKib) -> Route {
        self.route_with(&mut Watch, rules, text, match_kib)
    }

    fn route_with(
        &mut self,
        guard: &mut impl Guard,
        rules: &Rules,
        text: &str,
        match_kib: MatchKib,
    ) -> Route {
        let plain = plain(text);
        let plain = cut(&plain, match_kib);
        let mut errors = Vec::new();
        let mut streams = Vec::new();
        for rule in rules.compiled() {
            if self.matches.is_off(&rule.name) {
                continue;
            }
            let Some(names) = self.apply(guard, &mut errors, rule, plain) else {
                continue;
            };
            self.add(&mut errors, &mut streams, rule, names);
            if rule.stop {
                break;
            }
        }
        Route {
            // The walk adds at most 8 names, so only an empty list is refused.
            streams: Streams::new(streams).unwrap_or_else(|_| Streams::main()),
            errors,
        }
    }

    /// The names that `rule`, which is on, adds to the line `plain`, or none when the rule does
    /// not apply to the line. Opens and ends the capture of the rule.
    fn apply(
        &mut self,
        guard: &mut impl Guard,
        errors: &mut Vec<RuleError>,
        rule: &Rule,
        plain: &str,
    ) -> Option<Vec<StreamName>> {
        let Match {
            pattern,
            until,
            lines,
        } = &rule.matcher;
        if let (Some(capture), Some(until)) = (self.captures.get_mut(&rule.name), until) {
            capture.count += 1;
            let names = capture.names.clone();
            let full = capture.count >= *lines;
            let timed = guard.run(&rule.name, || until.is_match(plain));
            let ended = self
                .matches
                .judge(errors, &rule.name, timed)
                .unwrap_or(false);
            if ended || full || self.matches.is_off(&rule.name) {
                self.captures.remove(&rule.name);
            }
            return Some(names);
        }
        let timed = guard.run(&rule.name, || pattern.captures(plain));
        let captures = self.matches.judge(errors, &rule.name, timed)??;
        let (names, bad) = rule.streams(&captures);
        let all_bad = names.is_empty() && bad.is_some();
        if let Some((name, reason)) = bad {
            let text = format!(
                "rule {}: the stream `{name}` is refused: {reason}",
                rule.name
            );
            self.matches
                .report(errors, &rule.name, ErrorKind::BadName, text);
        }
        // A rule that went off on this line starts no capture.
        if until.is_some() && *lines > 1 && !all_bad && !self.matches.is_off(&rule.name) {
            let capture = Capture {
                count: 1,
                names: names.clone(),
            };
            self.captures.insert(rule.name.clone(), capture);
        }
        Some(names)
    }

    /// Adds each new name of `names` to `streams`, which holds at most [`STREAMS_MAX`] names.
    /// Reports the first name of `rule` that has no place.
    fn add(
        &mut self,
        errors: &mut Vec<RuleError>,
        streams: &mut Vec<StreamName>,
        rule: &Rule,
        names: Vec<StreamName>,
    ) {
        for name in names {
            if streams.contains(&name) {
                continue;
            }
            if streams.len() == STREAMS_MAX {
                let text = format!(
                    "rule {}: the line has {STREAMS_MAX} streams, so it does not go to `{}`",
                    rule.name,
                    name.as_str()
                );
                self.matches
                    .report(errors, &rule.name, ErrorKind::TooManyStreams, text);
                return;
            }
            streams.push(name);
        }
    }

    /// The streams that a hook set for a line from the game. Streams that hold
    /// [`NOTICES`], [`SENT`] or an internal stream give [`Streams::main`] and an error. One such
    /// error is reported
    /// until [`Self::reset`], whatever the name.
    pub fn hooked(&mut self, streams: Streams) -> Route {
        let mut errors = Vec::new();
        let Some(name) = streams
            .names()
            .iter()
            .find(|name| name.is_internal() || CLIENT_STREAMS.contains(&name.as_str()))
        else {
            return Route { streams, errors };
        };
        if !self.hook_reported {
            self.hook_reported = true;
            errors.push(RuleError {
                rule: HOOK.to_owned(),
                kind: ErrorKind::BadName,
                text: format!(
                    "a hook named the stream {}, which only {} writes, so the line goes to main",
                    name.as_str(),
                    if name.is_internal() {
                        "mu"
                    } else {
                        "the client"
                    }
                ),
            });
        }
        Route {
            streams: Streams::main(),
            errors,
        }
    }

    /// Ends each capture, forgets the errors already reported, and turns each rule on again.
    pub fn reset(&mut self) {
        self.captures.clear();
        self.hook_reported = false;
        self.matches.reset();
    }
}

/// The longest prefix of `text` that holds at most [`MatchKib::bytes`] bytes and ends at a
/// character boundary.
pub(crate) fn cut(text: &str, match_kib: MatchKib) -> &str {
    &text[..text.floor_char_boundary(match_kib.bytes())]
}

/// The most time that the matches of the exclude patterns take together in one call of a search.
/// A call that passes it stops after its line.
pub const EXCLUDE_BUDGET: Duration = Duration::from_millis(1000);

/// The exclude patterns of one world, as a drop test reads them.
#[derive(Clone, Debug)]
pub struct Exclude {
    /// The quote values of the world, which hold the patterns.
    pub quote: Quote,
    /// The count of KiB of a line that a pattern sees.
    pub match_kib: MatchKib,
}

/// The function that gives a drop test the exclude patterns of a world.
type PatternsOf<'a> = Box<dyn FnMut(&WorldName) -> Option<Exclude> + 'a>;

/// The patterns of one world in a drop test, and the guard of their matches.
struct Excluded {
    exclude: Exclude,
    matches: MatchGuard,
}

/// The drop test of one search for IC lines. It drops a line that an exclude pattern of the
/// world of the line matches. It lives for one call of the search, so a pattern that it turns
/// off is on again in the next call.
pub struct DropTest<'a> {
    patterns: PatternsOf<'a>,
    /// The patterns of each world that the test asked for. A world with no pattern has none.
    worlds: BTreeMap<WorldName, Option<Excluded>>,
    /// The time of each match so far.
    spent: Duration,
    errors: Vec<(WorldName, RuleError)>,
}

/// A drop test that asks `patterns` one time for the exclude patterns of each world. A world
/// for which `patterns` gives none has no pattern, so the test keeps each of its lines.
#[must_use]
pub fn drop_test<'a>(patterns: impl FnMut(&WorldName) -> Option<Exclude> + 'a) -> DropTest<'a> {
    DropTest {
        patterns: Box::new(patterns),
        worlds: BTreeMap::new(),
        spent: Duration::ZERO,
        errors: Vec::new(),
    }
}

impl DropTest<'_> {
    /// Whether an exclude pattern of the world of `event` drops it, and whether the search
    /// stops after it. A pattern sees the first `match_kib` KiB of the text of the line without
    /// its colors.
    ///
    /// A match that fails counts as no match. A pattern whose match takes more than 250 ms, or
    /// panics, is off for the rest of the test, and the result of a slow match stands for its
    /// line. The search stops when the matches of the test took more than
    /// [`EXCLUDE_BUDGET`] together.
    pub fn judge(&mut self, event: &Event) -> Judged {
        self.judge_with(&mut Watch, event)
    }

    pub(crate) fn judge_with<G: Guard>(&mut self, guard: &mut G, event: &Event) -> Judged {
        let Self {
            patterns,
            worlds,
            spent,
            errors,
        } = self;
        if !worlds.contains_key(&event.world) {
            let excluded = patterns(&event.world).map(|exclude| Excluded {
                exclude,
                matches: MatchGuard::new("exclude pattern", "for the rest of this call"),
            });
            worlds.insert(event.world.clone(), excluded);
        }
        let Some(Some(Excluded { exclude, matches })) = worlds.get_mut(&event.world) else {
            return Judged::default();
        };
        let patterns = exclude.quote.exclude();
        if patterns.is_empty() {
            return Judged::default();
        }
        let plain = plain(&event.text);
        let text = cut(&plain, exclude.match_kib);
        let mut found = Vec::new();
        let mut dropped = false;
        for (index, pattern) in patterns.iter().enumerate() {
            let subject = format!("quote.exclude[{index}]");
            if matches.is_off(&subject) {
                continue;
            }
            let timed = guard.run(&subject, || pattern.is_match(text));
            *spent = spent.saturating_add(timed.took);
            if matches.judge(&mut found, &subject, timed) == Some(true) {
                dropped = true;
                break;
            }
        }
        errors.extend(found.into_iter().map(|error| (event.world.clone(), error)));
        Judged {
            dropped,
            stop: *spent > EXCLUDE_BUDGET,
        }
    }

    /// The errors of the patterns since the last call of this function, each with its world. An
    /// error names its pattern by its place in `quote.exclude`, and holds no text of a line.
    pub fn take_errors(&mut self) -> Vec<(WorldName, RuleError)> {
        std::mem::take(&mut self.errors)
    }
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
    use crate::event::{EventKind, NewEvent, Seq, Source};
    use crate::journal::{
        DEFAULT_CAPACITY, Journal as _, LineKinds, MemoryJournal, SearchPage, SearchRequest,
        SearchStart, search_dropping,
    };
    use crate::world::{LayerOrigin, QuoteFields};
    use mu_config::matching::Query;
    use proptest::prelude::*;
    use std::fmt::Write as _;

    fn table(text: &str) -> toml::Table {
        text.parse().expect("a table")
    }

    fn compile(text: &str) -> Result<Option<Rule>, FieldError> {
        Rule::compile("r", &table(text))
    }

    fn rules(texts: &[(&str, &str)]) -> Rules {
        let entries = texts
            .iter()
            .map(|(name, text)| Entry {
                name: (*name).to_owned(),
                table: table(text),
                origin: LayerOrigin::File("global.toml".to_owned()),
            })
            .collect();
        Rules::new(entries).expect("good rules")
    }

    fn names(route: &Route) -> String {
        route.streams.to_string()
    }

    /// The streams of each of `lines`, through one state.
    fn walk_lines(rules: &Rules, lines: &[&str]) -> Vec<String> {
        let mut state = RuleState::default();
        lines
            .iter()
            .map(|line| names(&state.route(rules, line, MatchKib::DEFAULT)))
            .collect()
    }

    // The fields.

    #[test]
    fn lines_below_zero_is_refused() {
        let error = compile("pattern = 'x'\nuntil = 'y'\nstream = 'who'\nlines = -1")
            .expect_err("below zero");
        assert_eq!(error.field(), "rules.r.lines");
        assert!(error.to_string().contains("from 1 to 1000"), "{error}");
    }

    #[test]
    fn lines_as_a_string_is_refused() {
        let error = compile("pattern = 'x'\nuntil = 'y'\nstream = 'who'\nlines = '3'")
            .expect_err("a string");
        assert_eq!(error.field(), "rules.r.lines");
        assert!(error.to_string().contains("from 1 to 1000"), "{error}");
    }

    #[test]
    fn lines_without_until_is_refused() {
        let error = compile("pattern = 'x'\nstream = 'who'\nlines = 5").expect_err("no until");
        assert_eq!(error.field(), "rules.r.lines");
    }

    #[test]
    fn lines_of_1000_loads() {
        assert!(matches!(
            compile("pattern = 'x'\nstream = 'who'\nuntil = 'y'\nlines = 1000"),
            Ok(Some(_))
        ));
    }

    #[test]
    fn a_list_of_eight_streams_loads() {
        let list = (1..=8)
            .map(|n| format!("'s{n}'"))
            .collect::<Vec<_>>()
            .join(", ");
        assert!(matches!(
            compile(&format!("pattern = 'x'\nstream = [{list}]")),
            Ok(Some(_))
        ));
    }

    // The order of the rules.

    #[test]
    fn a_repeated_name_is_refused() {
        let entry = Entry {
            name: "who".to_owned(),
            table: toml::Table::new(),
            origin: LayerOrigin::File("global.toml".to_owned()),
        };
        let error = Rules::new(vec![entry.clone(), entry])
            .unwrap_err()
            .to_string();
        assert!(error.contains("rules.who"), "{error}");
    }

    #[test]
    fn two_rules_match() {
        let rules = rules(&[
            ("pub", "pattern = '^\\[Public\\]'\nstream = 'public'"),
            ("chan", "pattern = '^\\['\nstream = 'chat'"),
        ]);
        assert_eq!(
            walk_lines(&rules, &["[Public] hi", "[Help] yo"]),
            ["public,chat", "chat"]
        );
    }

    #[test]
    fn no_rule_matches() {
        let rules = rules(&[("chan", "pattern = '^\\['\nstream = 'chat'")]);
        assert_eq!(walk_lines(&rules, &["Bob says, \"hi\""]), ["main"]);
    }

    #[test]
    fn a_rule_with_no_action_does_nothing() {
        let rules = rules(&[("hl", "pattern = 'pages'\ncolour = 'red'")]);
        assert_eq!(
            (
                rules.compiled().len(),
                walk_lines(&rules, &["Bob pages: hi"])
            ),
            (0, vec!["main".to_owned()])
        );
    }

    // The templates.

    fn one(stream: &str, pattern: &str, line: &str) -> Route {
        let rules = rules(&[(
            "chan",
            &format!("pattern = '{pattern}'\nstream = '{stream}'"),
        )]);
        RuleState::default().route(&rules, line, MatchKib::DEFAULT)
    }

    #[test]
    fn a_template_with_a_number() {
        assert_eq!(
            names(&one("chan-$1", "^\\[(\\w+)\\] ", "[Ooc] hi")),
            "chan-ooc"
        );
    }

    #[test]
    fn a_template_with_a_name() {
        assert_eq!(
            names(&one("chan-$chan", "^\\[(?<chan>\\w+)\\] ", "[Ooc] hi")),
            "chan-ooc"
        );
    }

    #[test]
    fn a_template_with_braces() {
        assert_eq!(names(&one("${1}a", "^\\[(\\w+)\\] ", "[Ooc] hi")), "ooca");
    }

    #[test]
    fn a_template_with_a_dollar() {
        let route = one("a$$", "^x", "x");
        assert_eq!(
            (
                names(&route),
                route
                    .errors
                    .first()
                    .map(|error| error.text.contains("`a$`"))
            ),
            ("main".to_owned(), Some(true))
        );
    }

    #[test]
    fn a_group_that_did_not_match_is_empty() {
        assert_eq!(names(&one("chan$2", "^(x)(y)?", "x")), "chan");
    }

    #[test]
    fn a_name_is_lower_case() {
        assert_eq!(
            names(&one("chan-$1", "^\\[([\\w-]+)\\] ", "[RP-Help] yo")),
            "chan-rp-help"
        );
    }

    #[test]
    fn a_fixed_name_is_lower_case() {
        assert_eq!(names(&one("Chat", "^\\[", "[Public] hi")), "chat");
    }

    #[test]
    fn a_list_of_streams() {
        let rules = rules(&[(
            "page",
            "pattern = 'pages: '\nstream = ['pages', 'main', 'pages']",
        )]);
        assert_eq!(walk_lines(&rules, &["Bob pages: hi"]), ["pages,main"]);
    }

    // The bad names.

    fn bad_name_rules() -> Rules {
        rules(&[(
            "chan",
            "pattern = '^\\[([^\\]]+)\\] '\nstream = ['chat', 'chan-$1']",
        )])
    }

    #[test]
    fn a_bad_name_drops_only_itself() {
        let route =
            RuleState::default().route(&bad_name_rules(), "[Role.Play] hi", MatchKib::DEFAULT);
        assert_eq!((names(&route), route.errors.len()), ("chat".to_owned(), 1));
    }

    #[test]
    fn a_bad_name_is_reported_once() {
        let rules = bad_name_rules();
        let mut state = RuleState::default();
        let first = state.route(&rules, "[Role.Play] one", MatchKib::DEFAULT);
        let second = state.route(&rules, "[Role.Play] two", MatchKib::DEFAULT);
        assert_eq!(
            (
                first.errors.len(),
                second.errors.len(),
                first.errors[0].kind
            ),
            (1, 0, ErrorKind::BadName)
        );
        assert!(
            first.errors[0].text.contains("chan")
                && first.errors[0].text.contains("chan-role.play"),
            "{}",
            first.errors[0].text
        );
    }

    #[test]
    fn a_capture_cannot_name_the_notices() {
        let rules = rules(&[("chan", "pattern = '^\\[(\\w+)\\] '\nstream = '$1'")]);
        let route = RuleState::default().route(&rules, "[notices] hi", MatchKib::DEFAULT);
        assert_eq!((names(&route), route.errors.len()), ("main".to_owned(), 1));
    }

    #[test]
    fn reset_reports_a_bad_name_again() {
        let rules = bad_name_rules();
        let mut state = RuleState::default();
        state.route(&rules, "[Role.Play] one", MatchKib::DEFAULT);
        state.reset();
        assert_eq!(
            state
                .route(&rules, "[Role.Play] two", MatchKib::DEFAULT)
                .errors
                .len(),
            1
        );
    }

    #[test]
    fn reset_reports_a_hook_of_the_notices_again() {
        let notices = || Streams::new(vec![StreamName::notices()]).unwrap();
        let mut state = RuleState::default();
        let first = state.hooked(notices()).errors.len();
        let again = state.hooked(notices()).errors.len();
        state.reset();
        let after = state.hooked(notices()).errors.len();
        assert_eq!((first, again, after), (1, 0, 1));
    }

    #[test]
    fn a_rule_named_hook_reports_apart_from_a_hook() {
        let rules = rules(&[("hook", "pattern = '^\\[([^\\]]+)\\] '\nstream = 'chan-$1'")]);
        let mut state = RuleState::default();
        let hooked = state.hooked(Streams::new(vec![StreamName::notices()]).unwrap());
        let routed = state.route(&rules, "[Role.Play] one", MatchKib::DEFAULT);
        assert_eq!((hooked.errors.len(), routed.errors.len()), (1, 1));
    }

    /// A pattern that passes the backtrack limit on a line of 40 `a` characters.
    const SLOW: &str = "^(a|aa)+\\\\1b";

    /// The route of `text` with the real engine, through a guard that reports each match as taking
    /// no time. A real match at the backtrack limit takes long enough on a busy machine to turn its
    /// rule off, so the tests of that limit do not read the clock.
    fn untimed(state: &mut RuleState, rules: &Rules, text: &str) -> Route {
        state.route_with(&mut Fake::default(), rules, text, MatchKib::DEFAULT)
    }

    #[test]
    fn a_rule_reports_each_kind_once() {
        let rules = rules(&[(
            "both",
            &format!("pattern = \"{SLOW}|^\\\\[([^\\\\]]+)\\\\] \"\nstream = 'chan-$2'"),
        )]);
        let mut state = RuleState::default();
        let slow = untimed(&mut state, &rules, &"a".repeat(40));
        let bad = untimed(&mut state, &rules, "[Role.Play] hi");
        let again = untimed(&mut state, &rules, &"a".repeat(40));
        let mut guard = Fake::plan(&[(
            "both",
            &[
                Act::Overflow(Duration::ZERO),
                Act::Overflow(Duration::ZERO),
                Act::Took(SLOWER),
            ],
        )]);
        let engine = kinds(&state.route_with(&mut guard, &rules, "x", MatchKib::DEFAULT));
        let engine_again = kinds(&state.route_with(&mut guard, &rules, "x", MatchKib::DEFAULT));
        let slow_rule = kinds(&state.route_with(&mut guard, &rules, "x", MatchKib::DEFAULT));
        assert_eq!(
            (
                kinds(&slow),
                kinds(&bad),
                again.errors.len(),
                engine,
                engine_again,
                slow_rule
            ),
            (
                vec![ErrorKind::SlowMatch],
                vec![ErrorKind::BadName],
                0,
                vec![ErrorKind::EngineError],
                vec![],
                vec![ErrorKind::SlowRule]
            )
        );
    }

    #[test]
    fn two_errors_on_one_line() {
        let rules = rules(&[
            ("slow", &format!("pattern = \"{SLOW}\"\nstream = 'slow'")),
            ("chan", "pattern = '^(a+)'\nstream = 'chan-$1.x'"),
        ]);
        let route = untimed(&mut RuleState::default(), &rules, &"a".repeat(40));
        assert_eq!(
            route
                .errors
                .iter()
                .map(|error| (error.rule.as_str(), error.kind))
                .collect::<Vec<_>>(),
            [("slow", ErrorKind::SlowMatch), ("chan", ErrorKind::BadName)]
        );
    }

    #[test]
    fn a_slow_match_counts_as_no_match() {
        let rules = rules(&[
            ("slow", &format!("pattern = \"{SLOW}\"\nstream = 'slow'")),
            ("all", "pattern = '^a'\nstream = 'rest'"),
        ]);
        let route = untimed(&mut RuleState::default(), &rules, &"a".repeat(40));
        assert_eq!((names(&route), route.errors.len()), ("rest".to_owned(), 1));
    }

    // The limit of a line.

    /// The rule `full` with 8 streams on each line that starts with `W` or `A`, and then the rule
    /// `who` with a capture.
    fn full_then_who() -> Rules {
        rules(&[
            (
                "full",
                "pattern = '^[WA]'\nstream = ['s1', 's2', 's3', 's4', 's5', 's6', 's7', 's8']",
            ),
            ("who", "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'"),
        ])
    }

    const FULL: &str = "s1,s2,s3,s4,s5,s6,s7,s8";

    #[test]
    fn too_many_streams_are_reported_once() {
        let mut state = RuleState::default();
        let mut guard = Fake::default();
        let rules = full_then_who();
        let first = walk_with(&mut state, &mut guard, &rules, &["WHO", "Aria"]);
        state.reset();
        let again = walk_with(&mut state, &mut guard, &rules, &["WHO"]);
        assert_eq!(
            (first, again),
            (
                vec![line(FULL, &[ErrorKind::TooManyStreams]), line(FULL, &[])],
                vec![line(FULL, &[ErrorKind::TooManyStreams])]
            )
        );
    }

    #[test]
    fn the_limit_keeps_a_capture_open() {
        assert_eq!(
            walk_lines(&full_then_who(), &["WHO", "Bob", "End", "Bob"]),
            [FULL, "who", "who", "main"]
        );
    }

    // The captures.

    fn who(extra: &str) -> Rules {
        rules(&[
            (
                "who",
                &format!("pattern = '^WHO'\nuntil = '^End'\nstream = 'who'\n{extra}"),
            ),
            ("chan", "pattern = '^\\['\nstream = 'chat'"),
        ])
    }

    /// The rules `who` and `log`, each with a capture of its own.
    fn who_and_log() -> Rules {
        rules(&[
            ("who", "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'"),
            ("log", "pattern = '^LOG'\nuntil = '^Done'\nstream = 'log'"),
        ])
    }

    #[test]
    fn an_end_of_one_capture_keeps_the_other() {
        assert_eq!(
            walk_lines(&who_and_log(), &["WHO", "LOG", "Done", "Aria", "End", "x"]),
            ["who", "who,log", "who,log", "who", "who", "main"]
        );
    }

    #[test]
    fn a_slow_until_ends_only_its_capture() {
        let mut guard = Fake::plan(&[(
            "who",
            &[
                Act::Took(Duration::ZERO),
                Act::Took(Duration::ZERO),
                Act::Took(SLOWER),
            ],
        )]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &who_and_log(),
            &["WHO", "LOG", "Aria", "Bob"],
        );
        assert_eq!(
            out,
            [
                line("who", &[]),
                line("who,log", &[]),
                line("who,log", &[ErrorKind::SlowRule]),
                line("log", &[])
            ]
        );
    }

    #[test]
    fn a_capture_ends_at_until() {
        assert_eq!(
            walk_lines(&who(""), &["WHO", "[Public] hi", "End", "[Public] yo"]),
            ["who", "who,chat", "who", "chat"]
        );
    }

    #[test]
    fn the_first_line_does_not_end_a_capture() {
        let rules = rules(&[("who", "pattern = '^WHO'\nuntil = 'WHO'\nstream = 'who'")]);
        assert_eq!(
            walk_lines(&rules, &["WHO list", "Aria", "end of WHO", "x"]),
            ["who", "who", "who", "main"]
        );
    }

    #[test]
    fn a_capture_ends_at_its_limit() {
        assert_eq!(
            walk_lines(&who("lines = 2"), &["WHO", "Aria", "Bob", "WHO"]),
            ["who", "who", "main", "who"]
        );
    }

    #[test]
    fn a_capture_of_one_line() {
        assert_eq!(
            walk_lines(&who("lines = 1"), &["WHO", "Aria"]),
            ["who", "main"]
        );
    }

    #[test]
    fn a_bad_name_starts_no_capture() {
        let rules = rules(&[(
            "who",
            "pattern = '^WHO (.+)$'\nuntil = '^End'\nstream = 'who-$1'",
        )]);
        assert_eq!(
            walk_lines(&rules, &["WHO a.b", "Aria", "WHO Bob"]),
            ["main", "main", "who-bob"]
        );
    }

    #[test]
    fn an_until_at_the_backtrack_limit_keeps_the_capture() {
        let rules = rules(&[(
            "who",
            &format!("pattern = '^WHO'\nuntil = \"{SLOW}\"\nstream = 'who'"),
        )]);
        let mut state = RuleState::default();
        untimed(&mut state, &rules, "WHO");
        let slow = untimed(&mut state, &rules, &"a".repeat(40));
        let next = untimed(&mut state, &rules, "Aria");
        assert_eq!(
            (names(&slow), slow.errors.len(), names(&next)),
            ("who".to_owned(), 1, "who".to_owned())
        );
    }

    #[test]
    fn reset_ends_each_capture() {
        let rules = who_and_log();
        let mut state = RuleState::default();
        state.route(&rules, "WHO", MatchKib::DEFAULT);
        state.route(&rules, "LOG", MatchKib::DEFAULT);
        state.reset();
        assert_eq!(
            names(&state.route(&rules, "Aria", MatchKib::DEFAULT)),
            "main"
        );
    }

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

    // The guard of each match.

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
            Err(overflow())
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

    fn overflow() -> fancy_regex::Error {
        fancy_regex::Error::RuntimeError(fancy_regex::RuntimeError::StackOverflow)
    }

    /// More than [`SLOW_CALL`].
    const SLOWER: Duration = SLOW_CALL.saturating_add(Duration::from_nanos(1));

    /// What the test guard makes of one match of a rule.
    #[derive(Clone, Copy, Debug)]
    enum Act {
        /// Runs the match, and reports this time.
        Took(Duration),
        /// Fails with the backtrack limit, and reports this time.
        Backtrack(Duration),
        /// Fails with a stack overflow, and reports this time.
        Overflow(Duration),
        /// Panics with the text [`PANIC`], and reports this time.
        Panic(Duration),
    }

    /// The text of each panic of the test guard.
    const PANIC: &str = "engine-bug";

    /// Whether `act` turns an on rule off.
    fn turns_off(act: Act) -> bool {
        match act {
            Act::Took(took) | Act::Backtrack(took) | Act::Overflow(took) => took > SLOW_CALL,
            Act::Panic(_) => true,
        }
    }

    /// A guard that gives each rule the acts of its plan, in order, and then runs each match in
    /// no time. It counts the calls of each rule.
    #[derive(Default)]
    struct Fake {
        plan: BTreeMap<String, Vec<Act>>,
        calls: BTreeMap<String, usize>,
    }

    impl Fake {
        fn plan(plan: &[(&str, &[Act])]) -> Self {
            Self {
                plan: plan
                    .iter()
                    .map(|(rule, acts)| ((*rule).to_owned(), acts.to_vec()))
                    .collect(),
                calls: BTreeMap::new(),
            }
        }

        fn calls(&self, rule: &str) -> usize {
            self.calls.get(rule).copied().unwrap_or_default()
        }
    }

    /// The outcome of a match that the test guard runs.
    fn done<T>(f: impl FnOnce() -> Result<T, fancy_regex::Error>) -> Ran<T> {
        match f() {
            Ok(value) => Ran::Done(value),
            Err(error) => Ran::Failed(error),
        }
    }

    impl Guard for Fake {
        fn run<T>(
            &mut self,
            rule: &str,
            f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
        ) -> Timed<T> {
            *self.calls.entry(rule.to_owned()).or_default() += 1;
            let act = self
                .plan
                .get_mut(rule)
                .filter(|acts| !acts.is_empty())
                .map(|acts| acts.remove(0));
            let (ran, took) = match act {
                None => (done(f), Duration::ZERO),
                Some(Act::Took(took)) => (done(f), took),
                Some(Act::Backtrack(took)) => (
                    Ran::Failed(fancy_regex::Error::RuntimeError(
                        fancy_regex::RuntimeError::BacktrackLimitExceeded,
                    )),
                    took,
                ),
                Some(Act::Overflow(took)) => (Ran::Failed(overflow()), took),
                Some(Act::Panic(took)) => (Ran::Panicked(PANIC.to_owned()), took),
            };
            Timed { ran, took }
        }
    }

    fn kinds(route: &Route) -> Vec<ErrorKind> {
        route.errors.iter().map(|error| error.kind).collect()
    }

    /// The streams and the error kinds of each of `lines`, through `state` and `guard`.
    fn walk_with(
        state: &mut RuleState,
        guard: &mut Fake,
        rules: &Rules,
        lines: &[&str],
    ) -> Vec<(String, Vec<ErrorKind>)> {
        lines
            .iter()
            .map(|line| {
                let route = state.route_with(guard, rules, line, MatchKib::DEFAULT);
                (names(&route), kinds(&route))
            })
            .collect()
    }

    fn line(streams: &str, kinds: &[ErrorKind]) -> (String, Vec<ErrorKind>) {
        (streams.to_owned(), kinds.to_vec())
    }

    /// The rule `slow` with `pattern`, and then the rule `all` that matches each line that starts
    /// with `a`.
    fn slow_then_all(pattern: &str) -> Rules {
        rules(&[
            ("slow", &format!("pattern = '{pattern}'\nstream = 'slow'")),
            ("all", "pattern = '^a'\nstream = 'rest'"),
        ])
    }

    /// A journal with one line of the game of `alpha/aria` for each text.
    fn journal_of(lines: &[&str]) -> MemoryJournal {
        let journal = MemoryJournal::new(DEFAULT_CAPACITY).expect("a journal");
        for text in lines {
            let event = NewEvent {
                world: "alpha/aria".parse().expect("a name"),
                kind: EventKind::Line,
                source: Source::Game,
                text: (*text).to_owned(),
                depth: 0,
                streams: Streams::main(),
            };
            journal.append(&event).expect("an append");
        }
        journal
    }

    /// The exclude patterns `patterns` of a world.
    fn exclude(patterns: &[&str]) -> Exclude {
        let fields = QuoteFields {
            exclude: Some(patterns.iter().map(|text| (*text).to_owned()).collect()),
            ..QuoteFields::default()
        };
        Exclude {
            quote: Quote::new(&fields).expect("good patterns"),
            match_kib: MatchKib::DEFAULT,
        }
    }

    /// One call of a search for the IC lines of `alpha/aria` on `journal`, toward newer lines
    /// from the line after `after`, with the exclude patterns `patterns` and the guard `guard`.
    /// Gives the page and the text of each error of a pattern.
    fn ic_page(
        journal: &MemoryJournal,
        guard: &mut Fake,
        patterns: &[&str],
        after: Seq,
    ) -> (SearchPage, Vec<String>) {
        let request = SearchRequest {
            world: Some("alpha/aria".parse().expect("a name")),
            query: Query::new(""),
            kinds: LineKinds {
                game: true,
                sent: false,
                typed: false,
            },
            start: SearchStart::After(after),
            limit: 100,
            step: 20_000,
            only_main: true,
        };
        let mut test = drop_test(|_| Some(exclude(patterns)));
        let page = search_dropping(journal, &request, &mut |event| {
            test.judge_with(guard, event)
        })
        .expect("a search");
        let errors = test.take_errors();
        (
            page,
            errors.into_iter().map(|(_, error)| error.text).collect(),
        )
    }

    fn page_texts(page: &SearchPage) -> Vec<&str> {
        page.events
            .iter()
            .map(|event| event.text.as_str())
            .collect()
    }

    #[test]
    fn a_call_that_passes_the_limit() {
        let lines = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"];
        let journal = journal_of(&lines);
        let took = [Act::Took(Duration::from_millis(200)); 9];
        let mut guard = Fake::plan(&[("quote.exclude[0]", &took)]);
        let (first, _) = ic_page(&journal, &mut guard, &["^x"], Seq(0));
        let next = first.next.expect("the place of the next call");
        let (second, _) = ic_page(&journal, &mut guard, &["^x"], next);
        assert_eq!((page_texts(&first), next), (lines[..6].to_vec(), Seq(6)));
        assert_eq!(
            (page_texts(&second), second.next),
            (lines[6..].to_vec(), None)
        );
    }

    #[test]
    fn a_slow_pattern_is_off_for_the_rest_of_the_call() {
        let journal = journal_of(&["a1", "a2", "b1"]);
        let mut guard = Fake::plan(&[("quote.exclude[0]", &[Act::Took(SLOWER)])]);
        let (page, errors) = ic_page(&journal, &mut guard, &["^a", "^b"], Seq(0));
        assert_eq!(page_texts(&page), ["a2"]);
        assert_eq!(guard.calls("quote.exclude[0]"), 1);
        assert_eq!(
            errors,
            [
                "exclude pattern quote.exclude[0]: one match took more than 250 ms, so the \
              exclude pattern is off for the rest of this call"
            ]
        );
    }

    #[test]
    fn a_slow_pattern() {
        let mut guard = Fake::plan(&[("slow", &[Act::Took(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &slow_then_all("^a"),
            &["a1", "a2"],
        );
        assert_eq!(
            out,
            [line("slow,rest", &[ErrorKind::SlowRule]), line("rest", &[])]
        );
    }

    #[test]
    fn a_slow_rule_with_stop() {
        let rules = rules(&[
            ("slow", "pattern = '^a'\nstream = 'slow'\nstop = true"),
            ("all", "pattern = '^a'\nstream = 'rest'"),
        ]);
        let mut guard = Fake::plan(&[("slow", &[Act::Took(SLOWER)])]);
        let out = walk_with(&mut RuleState::default(), &mut guard, &rules, &["a1", "a2"]);
        assert_eq!(
            out,
            [line("slow", &[ErrorKind::SlowRule]), line("rest", &[])]
        );
    }

    #[test]
    fn a_slow_until_with_stop() {
        let rules = rules(&[
            (
                "who",
                "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'\nstop = true",
            ),
            ("all", "pattern = '^a'\nstream = 'rest'"),
        ]);
        let mut guard = Fake::plan(&[("who", &[Act::Took(Duration::ZERO), Act::Took(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &rules,
            &["WHO", "a1", "a2"],
        );
        assert_eq!(
            out,
            [
                line("who", &[]),
                line("who", &[ErrorKind::SlowRule]),
                line("rest", &[])
            ]
        );
    }

    #[test]
    fn the_text_of_a_slow_rule() {
        let mut guard = Fake::plan(&[("slow", &[Act::Took(SLOWER)])]);
        let route = RuleState::default().route_with(
            &mut guard,
            &slow_then_all("^a"),
            "a1",
            MatchKib::DEFAULT,
        );
        let text = &route.errors[0].text;
        assert!(text.contains("slow") && text.contains("250 ms"), "{text}");
    }

    #[test]
    fn a_slow_pattern_with_no_match_tries_the_next_rule() {
        let mut guard = Fake::plan(&[("slow", &[Act::Took(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &slow_then_all("^b"),
            &["a1"],
        );
        assert_eq!(out, [line("rest", &[ErrorKind::SlowRule])]);
    }

    #[test]
    fn a_slow_backtrack_limit_turns_the_rule_off() {
        let mut guard = Fake::plan(&[("slow", &[Act::Backtrack(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &slow_then_all("^a"),
            &["a1", "a2"],
        );
        assert_eq!(
            (out, guard.calls("slow")),
            (
                vec![
                    line("rest", &[ErrorKind::SlowMatch, ErrorKind::SlowRule]),
                    line("rest", &[])
                ],
                1
            )
        );
    }

    #[test]
    fn a_slow_pattern_with_a_bad_name() {
        let rules = rules(&[("chan", "pattern = '^\\[([^\\]]+)\\] '\nstream = 'chan-$1'")]);
        let mut guard = Fake::plan(&[("chan", &[Act::Took(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &rules,
            &["[Role.Play] hi"],
        );
        assert_eq!(
            out,
            [line("main", &[ErrorKind::SlowRule, ErrorKind::BadName])]
        );
    }

    #[test]
    fn the_slow_limit_is_above_250_ms() {
        let rules = rules(&[
            ("exact", "pattern = '^a'\nstream = 'exact'"),
            ("past", "pattern = '^b'\nstream = 'past'"),
        ]);
        let mut guard = Fake::plan(&[
            ("exact", &[Act::Took(SLOW_CALL)]),
            (
                "past",
                &[
                    Act::Took(Duration::ZERO),
                    Act::Took(Duration::ZERO),
                    Act::Took(SLOWER),
                ],
            ),
        ]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &rules,
            &["a1", "a2", "b1", "b2"],
        );
        assert_eq!(
            out,
            [
                line("exact", &[]),
                line("exact", &[]),
                line("past", &[ErrorKind::SlowRule]),
                line("main", &[])
            ]
        );
    }

    #[test]
    fn a_connect_turns_the_rule_on_again() {
        let rules = slow_then_all("^a");
        let mut guard = Fake::plan(&[("slow", &[Act::Took(SLOWER)])]);
        let mut state = RuleState::default();
        walk_with(&mut state, &mut guard, &rules, &["a1"]);
        state.reset();
        let out = walk_with(&mut state, &mut guard, &rules, &["a3"]);
        assert_eq!(out, [line("slow,rest", &[])]);
    }

    fn who_alone() -> Rules {
        rules(&[("who", "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'")])
    }

    #[test]
    fn a_slow_pattern_starts_no_capture() {
        let mut guard = Fake::plan(&[("who", &[Act::Took(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &who_alone(),
            &["WHO", "Aria"],
        );
        assert_eq!(
            out,
            [line("who", &[ErrorKind::SlowRule]), line("main", &[])]
        );
    }

    #[test]
    fn a_slow_until_ends_the_capture() {
        let mut guard = Fake::plan(&[("who", &[Act::Took(Duration::ZERO), Act::Took(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &who_alone(),
            &["WHO", "Aria", "Bob"],
        );
        assert_eq!(
            out,
            [
                line("who", &[]),
                line("who", &[ErrorKind::SlowRule]),
                line("main", &[])
            ]
        );
    }

    #[test]
    fn a_rule_that_is_off_runs_no_match() {
        let mut guard = Fake::plan(&[("slow", &[Act::Took(SLOWER)])]);
        walk_with(
            &mut RuleState::default(),
            &mut guard,
            &slow_then_all("^a"),
            &["a1", "a2", "a3"],
        );
        assert_eq!(guard.calls("slow"), 1);
    }

    #[test]
    fn a_slow_panic_gets_no_slow_rule() {
        let mut guard = Fake::plan(&[("slow", &[Act::Panic(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &slow_then_all("^a"),
            &["a1"],
        );
        assert_eq!(out, [line("rest", &[ErrorKind::Panicked])]);
    }

    #[test]
    fn a_slow_engine_error_turns_the_rule_off() {
        let mut guard = Fake::plan(&[("slow", &[Act::Overflow(SLOWER)])]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &slow_then_all("^a"),
            &["a1", "a2"],
        );
        assert_eq!(
            (out, guard.calls("slow")),
            (
                vec![
                    line("rest", &[ErrorKind::EngineError, ErrorKind::SlowRule]),
                    line("rest", &[])
                ],
                1
            )
        );
    }

    #[test]
    fn an_engine_error_in_until_keeps_the_capture() {
        let mut guard = Fake::plan(&[(
            "who",
            &[Act::Took(Duration::ZERO), Act::Overflow(Duration::ZERO)],
        )]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &who_alone(),
            &["WHO", "Aria", "Bob"],
        );
        assert_eq!(
            out,
            [
                line("who", &[]),
                line("who", &[ErrorKind::EngineError]),
                line("who", &[])
            ]
        );
    }

    #[test]
    fn a_stack_overflow_of_the_engine() {
        let mut guard = Fake::plan(&[(
            "deep",
            &[Act::Overflow(Duration::ZERO), Act::Overflow(Duration::ZERO)],
        )]);
        let rules = rules(&[
            ("deep", "pattern = '^a'\nstream = 'deep'"),
            ("all", "pattern = '^a'\nstream = 'rest'"),
        ]);
        let mut state = RuleState::default();
        let first = state.route_with(&mut guard, &rules, "a1", MatchKib::DEFAULT);
        let second = state.route_with(&mut guard, &rules, "a2", MatchKib::DEFAULT);
        let text = first
            .errors
            .first()
            .map_or_else(String::new, |error| error.text.clone());
        assert_eq!(
            (
                names(&first),
                names(&second),
                kinds(&first),
                second.errors.len(),
                text.contains("deep")
                    && text.contains("stack")
                    && !text.contains("backtrack limit")
            ),
            (
                "rest".to_owned(),
                "rest".to_owned(),
                vec![ErrorKind::EngineError],
                0,
                true
            ),
            "{text}"
        );
    }

    #[test]
    fn a_pattern_that_panics() {
        let mut guard = Fake::plan(&[(
            "boom",
            &[Act::Panic(Duration::ZERO), Act::Panic(Duration::ZERO)],
        )]);
        let rules = rules(&[
            ("boom", "pattern = '^a'\nstream = 'boom'"),
            ("all", "pattern = '^a'\nstream = 'rest'"),
        ]);
        let mut state = RuleState::default();
        let first = state.route_with(&mut guard, &rules, "a1", MatchKib::DEFAULT);
        let second = state.route_with(&mut guard, &rules, "a2", MatchKib::DEFAULT);
        let text = first
            .errors
            .first()
            .map_or_else(String::new, |error| error.text.clone());
        assert_eq!(
            (
                names(&first),
                names(&second),
                kinds(&first),
                second.errors.len(),
                text.contains("boom") && text.contains("panicked") && text.contains(PANIC)
            ),
            (
                "rest".to_owned(),
                "rest".to_owned(),
                vec![ErrorKind::Panicked],
                0,
                true
            ),
            "{text}"
        );
    }

    #[test]
    fn an_until_that_panics() {
        let mut guard = Fake::plan(&[(
            "who",
            &[Act::Took(Duration::ZERO), Act::Panic(Duration::ZERO)],
        )]);
        let out = walk_with(
            &mut RuleState::default(),
            &mut guard,
            &who_alone(),
            &["WHO", "Aria", "WHO"],
        );
        assert_eq!(
            out,
            [
                line("who", &[]),
                line("who", &[ErrorKind::Panicked]),
                line("main", &[])
            ]
        );
    }

    /// One rule of the model. Its `pattern` and its `until` match a line that holds the letter.
    #[derive(Clone, Debug)]
    struct Modeled {
        pattern: char,
        until: Option<(char, u16)>,
        streams: Vec<String>,
        stop: bool,
    }

    impl Modeled {
        fn table(&self) -> String {
            let mut text = format!("pattern = '{}'\nstop = {}\n", self.pattern, self.stop);
            if let Some((until, lines)) = self.until {
                let _ = writeln!(text, "until = '{until}'\nlines = {lines}");
            }
            if !self.streams.is_empty() {
                let _ = writeln!(text, "stream = {:?}", self.streams);
            }
            text
        }
    }

    fn modeled() -> impl Strategy<Value = Modeled> {
        let names: Vec<String> = (1..=12).map(|number| format!("s{number}")).collect();
        (
            prop::sample::select(vec!['a', 'b', 'c']),
            prop::option::of((prop::sample::select(vec!['x', 'y']), 1_u16..5)),
            prop::sample::subsequence(names, 0..=STREAMS_MAX).prop_shuffle(),
            prop::bool::weighted(0.2),
        )
            .prop_map(|(pattern, until, streams, stop)| Modeled {
                pattern,
                until,
                streams,
                stop,
            })
    }

    proptest! {
        #[test]
        fn each_line_holds_the_model(
            modeled in proptest::collection::vec(modeled(), 1..=5),
            lines in proptest::collection::vec("[abcxyz]{0,4}", 1..12),
        ) {
            let tables: Vec<(String, String)> = modeled
                .iter()
                .enumerate()
                .map(|(index, rule)| (format!("r{index}"), rule.table()))
                .collect();
            let tables: Vec<(&str, &str)> =
                tables.iter().map(|(rule_name, text)| (rule_name.as_str(), text.as_str())).collect();
            let rules = rules(&tables);
            let mut state = RuleState::default();
            // The count of lines that the capture of each rule still takes.
            let mut open = vec![0_u16; modeled.len()];
            let mut reported = BTreeSet::new();
            for text in &lines {
                let mut want: Vec<&String> = Vec::new();
                let mut errors = Vec::new();
                for (index, rule) in modeled.iter().enumerate() {
                    if open[index] > 0 {
                        let ends = rule.until.is_some_and(|(until, _)| text.contains(until));
                        open[index] = if ends { 0 } else { open[index] - 1 };
                    } else if text.contains(rule.pattern) {
                        open[index] = rule.until.map_or(0, |(_, lines)| lines - 1);
                    } else {
                        continue;
                    }
                    let mut new = rule.streams.clone();
                    new.retain(|name| !want.contains(&name));
                    let dropped = want.len() + new.len() > 8;
                    want.extend(rule.streams.iter().filter(|name| new.contains(name)));
                    want.truncate(8);
                    if dropped && reported.insert(index) {
                        errors.push(format!("r{index}"));
                    }
                    if rule.stop {
                        break;
                    }
                }
                let main = "main".to_owned();
                if want.is_empty() {
                    want.push(&main);
                }
                let route = untimed(&mut state, &rules, text);
                let got: Vec<&str> = route.streams.names().iter().map(StreamName::as_str).collect();
                prop_assert_eq!(got, want);
                let got: Vec<String> = route
                    .errors
                    .into_iter()
                    .filter(|error| error.kind == ErrorKind::TooManyStreams)
                    .map(|error| error.rule)
                    .collect();
                prop_assert_eq!(got, errors);
            }
        }

        #[test]
        fn the_cut_is_a_prefix_on_a_boundary(
            lead in 8180_usize..8200,
            tail in proptest::collection::vec(prop_oneof![Just('a'), Just('é'), Just('€'), Just('😀')], 0..12),
        ) {
            let text: String = "a".repeat(lead).chars().chain(tail).collect();
            let limit = MatchKib::DEFAULT.bytes();
            let seen = cut(&text, MatchKib::DEFAULT);
            prop_assert!(text.starts_with(seen));
            prop_assert!(seen.len() <= limit);
            prop_assert!(text.is_char_boundary(seen.len()));
            if let Some(next) = text[seen.len()..].chars().next() {
                prop_assert!(seen.len() + next.len_utf8() > limit);
            }
        }

        #[test]
        fn off_and_once_hold_for_any_sequence(
            steps in proptest::collection::vec(
                prop_oneof![
                    Just(None),
                    Just(Some(Act::Took(Duration::ZERO))),
                    Just(Some(Act::Took(SLOWER))),
                    Just(Some(Act::Backtrack(Duration::ZERO))),
                    Just(Some(Act::Backtrack(SLOWER))),
                    Just(Some(Act::Overflow(Duration::ZERO))),
                    Just(Some(Act::Overflow(SLOWER))),
                    Just(Some(Act::Panic(Duration::ZERO))),
                    Just(Some(Act::Panic(SLOWER))),
                ],
                0..40,
            ),
        ) {
            // A `None` is a connect. Each act is a line on which the rule `r` does that act.
            let rules = rules(&[
                ("r", "pattern = '^a'\nstream = 'r'"),
                ("all", "pattern = '^a'\nstream = 'rest'"),
            ]);
            let mut state = RuleState::default();
            let mut seen = BTreeSet::new();
            let mut off = false;
            for step in steps {
                let Some(act) = step else {
                    state.reset();
                    seen.clear();
                    off = false;
                    continue;
                };
                let mut guard = Fake::plan(&[("r", &[act])]);
                let route = state.route_with(&mut guard, &rules, "a", MatchKib::DEFAULT);
                prop_assert_eq!(guard.calls("r"), usize::from(!off));
                for error in &route.errors {
                    prop_assert!(seen.insert((error.rule.clone(), error.kind)), "{:?}", error);
                }
                if !off && turns_off(act) {
                    let kinds = kinds(&route);
                    prop_assert!(
                        kinds.contains(&ErrorKind::SlowRule) || kinds.contains(&ErrorKind::Panicked),
                        "{:?} gave {:?}",
                        act,
                        kinds
                    );
                    off = true;
                }
            }
        }

        #[test]
        fn a_capture_never_holds_more_than_its_lines(lines in 1_u16..=1000, more in 0_usize..1100) {
            let rules = rules(&[(
                "who",
                &format!("pattern = '^start$'\nuntil = '^end$'\nstream = 'who'\nlines = {lines}"),
            )]);
            let mut state = RuleState::default();
            let caught = std::iter::once("start")
                .chain(std::iter::repeat_n("x", more))
                .filter(|line| names(&state.route(&rules, line, MatchKib::DEFAULT)) == "who")
                .count();
            prop_assert_eq!(caught, usize::from(lines).min(more + 1));
        }
    }
}
