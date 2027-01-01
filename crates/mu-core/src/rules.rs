//! The line rules of a world: a match part, and the actions that apply to a line that matches.
//! [`RuleState::route`] is the one function that gives the streams that the rules decide for a
//! line from the game, and [`RuleState::take`] is the one that says what an event does to them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use fancy_regex::{Captures, Regex};
use mu_config::ansi::{has_visible_text, plain};
use mu_config::layout::NAME_MAX;
use mu_config::line_style::{LineStyle, StyleRule, StyleRules};
use mu_config::pattern;
pub use mu_config::pattern::{ErrorKind, RuleError};
pub(crate) use mu_config::pattern::{Guard, MatchGuard, SLOW_CALL, Watch, compile, compile_folded};
use mu_config::stream::{NOTICES, SENT, STREAMS_MAX, StreamName, Streams};
use mu_config::theme::ThemeValue;
use mu_config::{Way, Ways};
use sha2::{Digest as _, Sha256};

use crate::event::{Event, EventKind, Seq, Source};
use crate::ic::{Limits, Reader, Window};
use crate::journal::{Fingerprint, Journal, JournalError, Judged};
use crate::world::{ConfigError, Entry, FieldError, Ic, MatchKib, Quote};
use crate::world_name::WorldName;

/// The streams that only the client writes, so no rule can name them for a line from the
/// game.
const CLIENT_STREAMS: [&str; 2] = [NOTICES, SENT];

/// The count of lines of a capture with no `lines`.
pub const LINES_DEFAULT: u16 = 100;

/// The most lines of one capture.
pub const LINES_MAX: u16 = 1000;

/// The version of what the rules make of a line. If the same rules can give a line other streams
/// after a change of the code, raise it, so that each world judges its older lines again.
const JUDGEMENT: u64 = 1;

/// The fields of a rule with an action.
const FIELDS: &[&str] = &[
    "pattern", "until", "lines", "stream", "stop", "style", "ic", "notify",
];

/// The fields that are actions.
const ACTIONS: &[&str] = &["stream", "stop", "style", "ic", "notify"];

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

impl Match {
    /// Whether `other` has the same fields.
    fn is_same(&self, other: &Self) -> bool {
        fn parts(matcher: &Match) -> (&str, Option<&str>, u16) {
            let until = matcher.until.as_ref().map(Regex::as_str);
            (matcher.pattern.as_str(), until, matcher.lines)
        }
        parts(self) == parts(other)
    }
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
    /// The action `style`, which each client applies.
    style: Option<LineStyle>,
    /// The action `ic`: whether a search for the IC lines keeps the line.
    ic: Option<bool>,
    /// The ways of the action `notify`.
    ways: Ways,
}

fn regex(name: &str, field: &str, value: &toml::Value) -> Result<Regex, FieldError> {
    let text = value
        .as_str()
        .ok_or_else(|| field_error(name, field, "must be a string"))?;
    compile(text).map_err(|error| field_error(name, field, format!("does not compile: {error}")))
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

/// The path of the first table inside `table`, at any depth, that has an action. A table in a list
/// has the path of the list.
fn inner_rule(table: &toml::Table) -> Option<String> {
    table
        .iter()
        .find_map(|(key, value)| inner_rule_at(key, value))
}

/// The path of the first table with an action in `value`, which is at `key`.
fn inner_rule_at(key: &str, value: &toml::Value) -> Option<String> {
    match value {
        toml::Value::Table(inner) if has_action(inner) => Some(key.to_owned()),
        toml::Value::Table(inner) => inner_rule(inner).map(|path| format!("{key}.{path}")),
        toml::Value::Array(items) => items.iter().find_map(|item| inner_rule_at(key, item)),
        _ => None,
    }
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

/// The text or the list of texts `value` of the field `field` of the rule `name`.
fn texts<'a>(name: &str, field: &str, value: &'a toml::Value) -> Result<Vec<&'a str>, FieldError> {
    match value {
        toml::Value::String(text) => Ok(vec![text.as_str()]),
        toml::Value::Array(items) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .ok_or_else(|| field_error(name, field, "each entry must be a string"))
            })
            .collect(),
        _ => Err(field_error(
            name,
            field,
            "must be a string or a list of strings",
        )),
    }
}

/// The action `notify` of the rule `name` in `value`.
fn ways(name: &str, value: &toml::Value) -> Result<Ways, FieldError> {
    let words = || Way::ALL.map(Way::as_str).join(", ");
    let texts = texts(name, "notify", value)?;
    if texts.is_empty() {
        let reason = format!("must hold at least one of {}", words());
        return Err(field_error(name, "notify", reason));
    }
    texts
        .into_iter()
        .map(|text| {
            Way::from_word(text).ok_or_else(|| {
                let reason = format!("`{text}` is none of {}", words());
                field_error(name, "notify", reason)
            })
        })
        .collect()
}

fn templates(name: &str, value: &toml::Value) -> Result<Vec<Template>, FieldError> {
    let texts = texts(name, "stream", value)?;
    if texts.is_empty() || texts.len() > STREAMS_MAX {
        return Err(field_error(
            name,
            "stream",
            format!("must hold 1 to {STREAMS_MAX} names"),
        ));
    }
    texts.into_iter().map(|text| template(name, text)).collect()
}

/// The action `style` of the rule `name` in `value`. A line of a capture has no match, so the style
/// has no text there.
fn style(name: &str, matcher: &Match, value: &toml::Value) -> Result<LineStyle, FieldError> {
    if matcher.until.is_some() {
        return Err(field_error(name, "style", "does not go with until"));
    }
    let table = value
        .as_table()
        .ok_or_else(|| field_error(name, "style", "must be a table"))?;
    let fields = table
        .iter()
        .map(|(field, value)| (field.as_str(), ThemeValue::from(value.clone())));
    LineStyle::new(&matcher.pattern, fields).map_err(|error| {
        let field = error
            .field
            .map_or_else(|| "style".to_owned(), |field| format!("style.{field}"));
        field_error(name, &field, error.reason)
    })
}

/// The field `field` of the rule `name` in `table`, or none if the rule does not have it.
fn truth(name: &str, field: &str, table: &toml::Table) -> Result<Option<bool>, FieldError> {
    table
        .get(field)
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| field_error(name, field, "must be true or false"))
        })
        .transpose()
}

impl Rule {
    /// The rule `name` of `table`, or none for a table with no action, which does nothing. TOML
    /// reads `[rules.a.b]` as the table `b` of the rule `a`, so an action in there is an error.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] that gives `name` and the field.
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
        let stop = truth(name, "stop", table)?.unwrap_or(false);
        let style = table
            .get("style")
            .map(|value| style(name, &matcher, value))
            .transpose()?;
        let ic = truth(name, "ic", table)?;
        if ic.is_some() && matcher.until.is_some() {
            return Err(field_error(name, "ic", "does not go with until"));
        }
        let ways = table
            .get("notify")
            .map_or(Ok(Ways::NONE), |value| ways(name, value))?;
        // A rule with only `stop = false` has no action.
        let acts =
            stop || !streams.is_empty() || style.is_some() || ic.is_some() || !ways.is_empty();
        Ok(acts.then(|| Self {
            name: name.to_owned(),
            matcher,
            streams,
            stop,
            style,
            ic,
            ways,
        }))
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the rule has no effect on the route of a line.
    fn keeps_route(&self) -> bool {
        self.streams.is_empty() && !self.stop && self.ways.is_empty()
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

    /// The rules that decide the style of a line, for a world with `match_kib`: each rule with a
    /// style, and each rule with `stop` before one of them. With no style, the value is the same
    /// for each `match_kib`.
    #[must_use]
    pub fn styles(&self, match_kib: MatchKib) -> StyleRules {
        let rules = self.deciding(|rule| rule.style.is_some());
        if rules.is_empty() {
            return StyleRules::default();
        }
        StyleRules {
            rules: rules
                .into_iter()
                .map(|rule| StyleRule {
                    name: rule.name.clone(),
                    pattern: rule.matcher.pattern.clone(),
                    stop: rule.stop,
                    style: rule.style.clone(),
                })
                .collect(),
            match_kib: match_kib.kib().into(),
        }
    }

    /// The rules that decide the action that `acts` finds, in order: each rule with the action, and
    /// each rule with `stop` before the last one of them.
    fn deciding(&self, acts: impl Fn(&Rule) -> bool) -> Vec<&Rule> {
        let compiled = self.compiled();
        let Some(last) = compiled.iter().rposition(&acts) else {
            return Vec::new();
        };
        compiled[..=last]
            .iter()
            .filter(|rule| rule.stop || acts(rule))
            .collect()
    }

    /// The rules that decide the streams of a line: each rule with a stream, and each rule with
    /// `stop` before the last one of them.
    fn routing(&self) -> Vec<&Rule> {
        self.deciding(|rule| !rule.streams.is_empty())
    }

    /// The fingerprint of what decides the streams of a line, for a world with `match_kib`. It
    /// has no name of a rule, and nothing of a rule that cannot change a stream. With no stream in
    /// a rule, the value is the same for each `match_kib`.
    #[must_use]
    pub fn fingerprint(&self, match_kib: MatchKib) -> Fingerprint {
        fn text(hash: &mut Sha256, text: &str) {
            hash.update((text.len() as u64).to_be_bytes());
            hash.update(text);
        }
        let rules = self.routing();
        let mut hash = Sha256::new();
        hash.update(JUDGEMENT.to_be_bytes());
        if !rules.is_empty() {
            hash.update((match_kib.bytes() as u64).to_be_bytes());
        }
        for rule in rules {
            text(&mut hash, rule.matcher.pattern.as_str());
            hash.update([u8::from(rule.matcher.until.is_some())]);
            if let Some(until) = &rule.matcher.until {
                text(&mut hash, until.as_str());
                hash.update(rule.matcher.lines.to_be_bytes());
            }
            hash.update((rule.streams.len() as u64).to_be_bytes());
            for template in &rule.streams {
                // Only a text with `$` is a template, so the two kinds are never the same text.
                text(
                    &mut hash,
                    match template {
                        Template::Fixed(name) => name.as_str(),
                        Template::Expand(template) => template,
                    },
                );
            }
            hash.update([u8::from(rule.stop)]);
        }
        Fingerprint::new(hash.finalize().into())
    }

    /// The rules that decide whether a line is an IC line: each rule with `ic`, and each rule with
    /// `stop` before the last one of them.
    #[must_use]
    pub(crate) fn ic(&self) -> IcRules {
        IcRules(
            self.deciding(|rule| rule.ic.is_some())
                .into_iter()
                .map(|rule| IcRule {
                    subject: format!("rules.{}", rule.name),
                    pattern: rule.matcher.pattern.clone(),
                    ic: rule.ic,
                })
                .collect(),
        )
    }
}

/// The rules of a world that decide whether a line is an IC line, in order. A clone is cheap.
#[derive(Clone, Debug, Default)]
pub struct IcRules(Arc<[IcRule]>);

impl PartialEq for IcRules {
    fn eq(&self, other: &Self) -> bool {
        fn parts(rules: &IcRules) -> impl Iterator<Item = (&str, &str, Option<bool>)> {
            rules
                .0
                .iter()
                .map(|rule| (rule.subject.as_str(), rule.pattern.as_str(), rule.ic))
        }
        parts(self).eq(parts(other))
    }
}

/// One rule of [`IcRules`].
#[derive(Clone, Debug)]
struct IcRule {
    /// What an error calls the pattern: `rules.` and the name of the rule.
    subject: String,
    pattern: Regex,
    /// The action `ic`, or none for a rule that only stops the check.
    ic: Option<bool>,
}

/// The streams and the ways of one line, and the errors of the rules on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The streams.
    pub streams: Streams,
    /// The ways of the action `notify` of each rule that applies. A later line of a capture has
    /// none from the rule of the capture.
    pub ways: Ways,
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

/// What a rule that applies to a line gives.
struct Applied {
    /// The names that it adds to the line.
    names: Vec<StreamName>,
    /// The ways that it adds to the line.
    ways: Ways,
}

/// How long a line rule or a name pattern stays off, in the text of an error.
pub(crate) const UNTIL_CONNECT: &str = "until the world connects again";

/// What an event is for the line rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleInput<'a> {
    /// A line from the game that the rules judge, with its text.
    Line(&'a str),
    /// The world connected.
    Connected,
    /// The world disconnected.
    Disconnected,
    /// An event that changes nothing, such as a line that answers a command of mu.
    Other,
}

impl<'a> From<&'a Event> for RuleInput<'a> {
    fn from(event: &'a Event) -> Self {
        match event.kind {
            EventKind::Line if event.source == Source::Game && !event.metadata.is_reply() => {
                Self::Line(&event.text)
            }
            EventKind::Connected => Self::Connected,
            EventKind::Disconnected => Self::Disconnected,
            _ => Self::Other,
        }
    }
}

/// The state of the rules of one world: the captures that run, the errors already reported, and
/// the rules that are off.
#[derive(Clone, Debug)]
pub struct RuleState {
    /// The open capture of each rule, by the name of the rule.
    captures: BTreeMap<String, Capture>,
    /// Whether the world connected and did not disconnect since then.
    connected: bool,
    /// The rule of a capture is never off.
    matches: MatchGuard,
}

impl Default for RuleState {
    fn default() -> Self {
        Self {
            captures: BTreeMap::new(),
            connected: false,
            matches: MatchGuard::new("rule", UNTIL_CONNECT),
        }
    }
}

impl RuleState {
    /// Takes the next event of the world, and gives the route of a line that the rules judge, as
    /// [`Self::route`] does. A disconnect ends each capture. A connect does so only if no
    /// disconnect came since the last connect, which means that a kill ended the server. No event
    /// turns a rule on.
    pub fn take(
        &mut self,
        rules: &Rules,
        input: RuleInput<'_>,
        match_kib: MatchKib,
    ) -> Option<Route> {
        self.take_with(&mut Watch, rules, input, match_kib)
    }

    pub(crate) fn take_with(
        &mut self,
        guard: &mut impl Guard,
        rules: &Rules,
        input: RuleInput<'_>,
        match_kib: MatchKib,
    ) -> Option<Route> {
        match input {
            RuleInput::Line(text) => return Some(self.route_with(guard, rules, text, match_kib)),
            RuleInput::Connected => {
                if self.connected {
                    self.captures.clear();
                }
                self.connected = true;
            }
            RuleInput::Disconnected => {
                self.captures.clear();
                self.connected = false;
            }
            RuleInput::Other => {}
        }
        None
    }

    /// The streams and the ways of the line `text` from the game, by `rules`. The rules see the first
    /// `match_kib` KiB of the text of the line without its colors.
    ///
    /// Give the same `rules` at each call.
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
        let mut ways = Ways::NONE;
        for rule in rules.compiled() {
            if rule.keeps_route() || self.matches.is_off(&rule.name) {
                continue;
            }
            let Some(applied) = self.apply(guard, &mut errors, rule, plain) else {
                continue;
            };
            self.add(&mut errors, &mut streams, rule, applied.names);
            ways = ways.or(applied.ways);
            if rule.stop {
                break;
            }
        }
        Route {
            // The walk adds at most 8 names, so only an empty list is refused.
            streams: Streams::new(streams).unwrap_or_else(|_| Streams::main()),
            ways,
            errors,
        }
    }

    /// What `rule`, which is on, gives the line `plain`, or none when the rule does not apply to
    /// the line. Opens and ends the capture of the rule.
    fn apply(
        &mut self,
        guard: &mut impl Guard,
        errors: &mut Vec<RuleError>,
        rule: &Rule,
        plain: &str,
    ) -> Option<Applied> {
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
            return Some(Applied {
                names,
                ways: Ways::NONE,
            });
        }
        let timed = guard.run(&rule.name, || pattern.captures(plain));
        let captures = self.matches.judge(errors, &rule.name, timed)??;
        let (names, bad) = rule.streams(&captures);
        let all_bad = names.is_empty() && bad.is_some();
        if let Some((name, reason)) = bad {
            // The game controls the length of the name.
            let shown = pattern::cut(&name, NAME_MAX);
            let more = if shown.len() < name.len() { "…" } else { "" };
            let text = format!(
                "rule {}: the stream `{shown}{more}` is refused: {reason}",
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
        Some(Applied {
            names,
            ways: rule.ways,
        })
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

    /// Forgets the errors already reported, and turns each rule on again. Each capture goes on.
    pub fn turn_on(&mut self) {
        self.matches.reset();
    }

    /// Goes from the rules `old` to the rules `new`, which have the same fingerprint, and turns
    /// each rule on again. The capture of a rule that decides the streams goes on with the rule at
    /// the same place, which can have another name. Each other capture goes on with the rule of
    /// the same name, if its match part is the same.
    pub(crate) fn follow(&mut self, old: &Rules, new: &Rules) {
        let mut captures = std::mem::take(&mut self.captures);
        self.captures = old
            .routing()
            .into_iter()
            .zip(new.routing())
            .filter_map(|(old, new)| Some((new.name.clone(), captures.remove(&old.name)?)))
            .collect();
        for rule in new.compiled() {
            let is_same = |old: &Rule| old.name == rule.name && old.matcher.is_same(&rule.matcher);
            if !self.captures.contains_key(&rule.name)
                && old.compiled().iter().any(is_same)
                && let Some(capture) = captures.remove(&rule.name)
            {
                self.captures.insert(rule.name.clone(), capture);
            }
        }
        self.turn_on();
    }
}

/// The text that a pattern sees: the longest prefix of `text` that holds at most
/// [`MatchKib::bytes`] bytes and ends at a character boundary.
pub(crate) fn cut(text: &str, match_kib: MatchKib) -> &str {
    pattern::cut(text, match_kib.bytes())
}

/// The most time that the matches of the exclude patterns and of the rules with `ic` take together
/// in one call of a search. A call that passes it stops after its line.
pub const EXCLUDE_BUDGET: Duration = Duration::from_millis(1000);

/// What says in a world which lines are IC lines. The default is the one of a world that the
/// configuration does not have.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IcSettings {
    /// The quote values of the world, which hold the exclude patterns.
    pub quote: Quote,
    /// The line rules that decide whether a line is an IC line, as `Rules::ic` gives them.
    pub rules: IcRules,
    /// The table `ic`.
    pub ic: Ic,
    /// The count of KiB of a line that a pattern sees.
    pub match_kib: MatchKib,
}

/// The function that gives a drop test the settings of a world.
type SettingsOf<'a> = Box<dyn FnMut(&WorldName) -> Option<IcSettings> + 'a>;

/// What a drop test shares between the worlds of one call.
struct Call<'a> {
    reader: Reader<'a>,
    /// The time of each match so far.
    spent: Duration,
    errors: Vec<(WorldName, RuleError)>,
}

/// One world in a drop test.
struct WorldTest {
    world: WorldName,
    settings: IcSettings,
    matches: MatchGuard,
    window: Window,
    /// What [`Self::keeps`] gave for each line that the test met. For an empty line, this is the
    /// answer before the look at its neighbors. An empty line asks for its neighbors, so the test
    /// can meet a line more than one time.
    judged: BTreeMap<Seq, bool>,
}

/// The drop test of one search for IC lines. It drops each line that is no IC line of its world.
/// It lives for one call of the search, so a pattern that it turns off is on again in the next
/// call.
pub struct DropTest<'a> {
    settings: SettingsOf<'a>,
    worlds: BTreeMap<WorldName, WorldTest>,
    call: Call<'a>,
}

/// A drop test that reads the events around a line from `journal`, and asks `settings` one time
/// for the settings of each world. A world for which `settings` gives none has the default ones.
#[must_use]
pub fn drop_test<'a>(
    journal: &'a dyn Journal,
    settings: impl FnMut(&WorldName) -> Option<IcSettings> + 'a,
) -> DropTest<'a> {
    drop_test_within(journal, Limits::SEARCH, settings)
}

/// The test of [`drop_test`] with the limits `limits` for its reads.
pub(crate) fn drop_test_within<'a>(
    journal: &'a dyn Journal,
    limits: Limits,
    settings: impl FnMut(&WorldName) -> Option<IcSettings> + 'a,
) -> DropTest<'a> {
    DropTest {
        settings: Box::new(settings),
        worlds: BTreeMap::new(),
        call: Call {
            reader: Reader::new(journal, limits),
            spent: Duration::ZERO,
            errors: Vec::new(),
        },
    }
}

impl DropTest<'_> {
    /// Whether the search drops `event`, a line of the game whose one stream is `main`, and whether
    /// it stops after it.
    ///
    /// The patterns run first: the exclude patterns of the world, and then its rules with `ic`. A
    /// pattern sees the first `match_kib` KiB of the text of the line without its colors. Only a
    /// line that they keep reads the events around it.
    ///
    /// A match that fails counts as no match. A pattern whose match takes more than 250 ms, or
    /// panics, is off for the rest of the test, and the result of a slow match stands for its
    /// line. The search stops when the matches of the test took more than
    /// [`EXCLUDE_BUDGET`] together, or when the test read too many rows.
    ///
    /// # Errors
    ///
    /// The errors of [`Journal::search`].
    pub fn judge(&mut self, event: &Event) -> Result<Judged, JournalError> {
        self.judge_with(&mut Watch, event)
    }

    pub(crate) fn judge_with<G: Guard>(
        &mut self,
        guard: &mut G,
        event: &Event,
    ) -> Result<Judged, JournalError> {
        let Self {
            settings,
            worlds,
            call,
        } = self;
        let test = worlds.entry(event.world.clone()).or_insert_with(|| {
            let world = event.world.clone();
            let settings = settings(&world).unwrap_or_default();
            WorldTest {
                window: Window::new(world.clone(), settings.ic.clone()),
                world,
                settings,
                matches: MatchGuard::new("pattern", "for the rest of this call"),
                judged: BTreeMap::new(),
            }
        });
        let is_ic = test.is_ic(guard, call, event)?;
        Ok(Judged {
            dropped: !is_ic,
            stop: call.spent > EXCLUDE_BUDGET || call.reader.is_spent(),
        })
    }

    /// The errors of the patterns since the last call of this function, each with its world. An
    /// error names its pattern by its place in `quote.exclude` or by the name of its rule, and holds
    /// no text of a line.
    pub fn take_errors(&mut self) -> Vec<(WorldName, RuleError)> {
        std::mem::take(&mut self.call.errors)
    }
}

impl WorldTest {
    /// Whether `event` is an IC line. An empty line is one only between two of them.
    fn is_ic(
        &mut self,
        guard: &mut impl Guard,
        call: &mut Call<'_>,
        event: &Event,
    ) -> Result<bool, JournalError> {
        if has_visible_text(&event.text) {
            return self.keeps(guard, call, event);
        }
        if !self.keeps(guard, call, event)? {
            return Ok(false);
        }
        let Some(neighbors) = self.window.neighbors(&mut call.reader, event)? else {
            return Ok(false);
        };
        for seq in neighbors {
            let is_ic = match self.judged.get(&seq) {
                Some(is_ic) => *is_ic,
                None => match call.reader.event(&self.world, seq)? {
                    Some(line) => self.keeps(guard, call, &line)?,
                    None => false,
                },
            };
            if !is_ic {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether the patterns and the events around `event` let it be an IC line.
    fn keeps(
        &mut self,
        guard: &mut impl Guard,
        call: &mut Call<'_>,
        event: &Event,
    ) -> Result<bool, JournalError> {
        if let Some(keeps) = self.judged.get(&event.seq) {
            return Ok(*keeps);
        }
        let keeps = !self.drops(guard, call, &event.text)
            && !self.window.is_login_or_answer(&mut call.reader, event)?;
        self.judged.insert(event.seq, keeps);
        Ok(keeps)
    }

    /// Whether an exclude pattern, or the first rule with `ic` that matches, drops the line `text`.
    /// A rule with `stop` that matches before that rule keeps the line.
    fn drops(&mut self, guard: &mut impl Guard, call: &mut Call<'_>, text: &str) -> bool {
        let Self {
            world,
            settings,
            matches,
            ..
        } = self;
        let patterns = settings.quote.exclude();
        let rules = &settings.rules.0;
        if patterns.is_empty() && rules.is_empty() {
            return false;
        }
        let plain = plain(text);
        let text = cut(&plain, settings.match_kib);
        let mut found = Vec::new();
        let mut hit = |subject: &str, pattern: &Regex| {
            if matches.is_off(subject) {
                return false;
            }
            let timed = guard.run(subject, || pattern.is_match(text));
            call.spent = call.spent.saturating_add(timed.took);
            matches.judge_quietly(&mut found, subject, timed) == Some(true)
        };
        let dropped = patterns
            .iter()
            .enumerate()
            .any(|(index, pattern)| hit(&format!("quote.exclude[{index}]"), pattern))
            || rules
                .iter()
                .find(|rule| hit(&rule.subject, &rule.pattern))
                .is_some_and(|rule| rule.ic == Some(false));
        call.errors
            .extend(found.into_iter().map(|error| (world.clone(), error)));
        dropped
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::panic::UnwindSafe;

    use mu_config::pattern::{Ran, Timed};

    use super::*;
    use crate::event::{EventKind, NewEvent, Source};
    use crate::journal::{
        DEFAULT_CAPACITY, LineKinds, MemoryJournal, SearchPage, SearchRequest, SearchStart,
        search_dropping,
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

    pub(crate) fn rules(texts: &[(&str, &str)]) -> Rules {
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
                && first.errors[0].text.contains("`chan-role.play`"),
            "{}",
            first.errors[0].text
        );
    }

    #[test]
    fn the_error_of_a_long_bad_name_holds_its_start() {
        // Each `é` has two bytes, so the limit is inside a character.
        let line = format!("[{}] hi", "é".repeat(500));
        let route = RuleState::default().route(&bad_name_rules(), &line, MatchKib::DEFAULT);
        let shown = format!("chan-{}…", "é".repeat(29));
        assert_eq!(
            route.errors[0].text,
            format!(
                "rule chan: the stream `{shown}` is refused: {}",
                game_stream("chan-é").unwrap_err()
            )
        );
    }

    #[test]
    fn a_bad_name_at_the_limit_stays_whole() {
        // The name is `chan-`, a dot and the letters. The dot makes it bad, and the error shows at
        // most 64 bytes of it.
        let shown = |letters: usize| {
            let name = format!(".{}", "a".repeat(letters));
            let line = format!("[{name}] hi");
            let route = RuleState::default().route(&bad_name_rules(), &line, MatchKib::DEFAULT);
            let text = &route.errors[0].text;
            text.split('`').nth(1).unwrap().to_owned()
        };
        let whole = format!("chan-.{}", "a".repeat(58));
        assert_eq!(whole.len(), 64);
        assert_eq!((shown(58), shown(59)), (whole.clone(), format!("{whole}…")));
    }

    #[test]
    fn a_capture_cannot_name_the_notices() {
        let rules = rules(&[("chan", "pattern = '^\\[(\\w+)\\] '\nstream = '$1'")]);
        let route = RuleState::default().route(&rules, "[notices] hi", MatchKib::DEFAULT);
        assert_eq!((names(&route), route.errors.len()), ("main".to_owned(), 1));
    }

    #[test]
    fn a_connect_reports_a_bad_name_again() {
        let rules = bad_name_rules();
        let mut state = RuleState::default();
        state.route(&rules, "[Role.Play] one", MatchKib::DEFAULT);
        state.turn_on();
        assert_eq!(
            state
                .route(&rules, "[Role.Play] two", MatchKib::DEFAULT)
                .errors
                .len(),
            1
        );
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
        state.turn_on();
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
    fn a_disconnect_ends_each_capture() {
        let rules = who_and_log();
        let mut state = RuleState::default();
        state.route(&rules, "WHO", MatchKib::DEFAULT);
        state.route(&rules, "LOG", MatchKib::DEFAULT);
        state.take(&rules, RuleInput::Disconnected, MatchKib::DEFAULT);
        assert_eq!(
            names(&state.route(&rules, "Aria", MatchKib::DEFAULT)),
            "main"
        );
    }

    // The fingerprint.

    /// The fingerprint of `who` with `text`, and then the rule `chan` with a stream.
    fn print_of(text: &str) -> Fingerprint {
        rules(&[
            ("who", text),
            ("chan", "pattern = '^#'\nstream = 'chat'\nstop = true"),
        ])
        .fingerprint(MatchKib::DEFAULT)
    }

    #[test]
    fn each_field_of_a_deciding_rule_changes_the_fingerprint() {
        let texts = [
            "pattern = '^W'\nstream = 'who'",
            "pattern = '^V'\nstream = 'who'",
            "pattern = '^W'\nstream = 'list'",
            "pattern = '^W'\nstream = ['who', 'list']",
            "pattern = '^W'\nstream = 'who'\nstop = true",
            "pattern = '^W'\nstream = 'who'\nuntil = '^E'",
            "pattern = '^W'\nstream = 'who'\nuntil = '^F'",
            "pattern = '^W'\nstream = 'who'\nuntil = '^E'\nlines = 5",
            "pattern = '^W'\nstop = true",
        ];
        let mut seen = Vec::new();
        for text in texts {
            let print = print_of(text);
            assert!(!seen.contains(&print), "{text}");
            seen.push(print);
        }
    }

    #[test]
    fn the_order_of_two_rules_changes_the_fingerprint() {
        let who = ("who", "pattern = '^W'\nstream = 'who'");
        let chan = ("chan", "pattern = '^#'\nstream = 'chat'");
        assert_ne!(
            rules(&[who, chan]).fingerprint(MatchKib::DEFAULT),
            rules(&[chan, who]).fingerprint(MatchKib::DEFAULT)
        );
    }

    /// The fingerprints of `rules` for the smallest and the largest `match_kib`.
    fn prints_by_kib(rules: &Rules) -> [Fingerprint; 2] {
        [MatchKib::MIN, MatchKib::MAX]
            .map(|kib| rules.fingerprint(MatchKib::new(kib).expect("a good count")))
    }

    #[test]
    fn another_match_kib_changes_the_fingerprint() {
        let [small, large] = prints_by_kib(&rules(&[("a", "pattern = 'x'\nstream = 'a'")]));
        assert_ne!(small, large);
    }

    #[test]
    fn match_kib_with_no_stream_rule_keeps_the_fingerprint() {
        let [small, large] = prints_by_kib(&rules(&[("a", "pattern = 'x'\nstop = true")]));
        assert_eq!(small, large);
    }

    #[test]
    fn a_color_and_a_name_keep_the_fingerprint() {
        let before = rules(&[("who", "pattern = '^W'\nstream = 'who'")]);
        let after = rules(&[
            ("tint", "pattern = 'x'\nic = false"),
            (
                "list",
                "pattern = '^W'\nstream = 'WHO'\nstyle = { fg = 'red' }",
            ),
            ("last", "pattern = 'x'\nstop = true"),
        ]);
        assert_eq!(
            before.fingerprint(MatchKib::DEFAULT),
            after.fingerprint(MatchKib::DEFAULT)
        );
    }

    #[test]
    fn notify_is_no_part_of_the_fingerprint() {
        let who = "pattern = '^W'\nstream = 'who'";
        let before = rules(&[("who", who)]);
        let after = rules(&[
            ("me", "pattern = 'x'\nnotify = 'bell'"),
            ("who", &format!("{who}\nnotify = ['notice', 'desktop']")),
        ]);
        assert_eq!(
            before.fingerprint(MatchKib::DEFAULT),
            after.fingerprint(MatchKib::DEFAULT)
        );
    }

    #[test]
    fn a_capture_of_notify_goes_on_over_a_reload() {
        let with = |way: &str| {
            rules(&[
                ("me", &format!("pattern = 'Aria'\nnotify = '{way}'")),
                (
                    "who",
                    "pattern = '^WHO'\nuntil = '^End'\nnotify = 'desktop'",
                ),
            ])
        };
        let (old, new) = (with("bell"), with("notice"));
        let mut state = RuleState::default();
        let first = state.route(&old, "WHO", MatchKib::DEFAULT);
        state.follow(&old, &new);
        let later = state.route(&new, "WHO", MatchKib::DEFAULT);
        assert_eq!(first.ways.to_string(), "desktop");
        assert_eq!(later.ways, Ways::NONE);
    }

    // The guard of each match.

    fn overflow() -> fancy_regex::Error {
        fancy_regex::Error::RuntimeError(fancy_regex::RuntimeError::StackOverflow)
    }

    /// More than [`SLOW_CALL`].
    pub(crate) const SLOWER: Duration = SLOW_CALL.saturating_add(Duration::from_nanos(1));

    /// What the test guard makes of one match of a rule.
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Act {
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
    pub(crate) struct Fake {
        plan: BTreeMap<String, Vec<Act>>,
        calls: BTreeMap<String, usize>,
    }

    impl Fake {
        pub(crate) fn plan(plan: &[(&str, &[Act])]) -> Self {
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
                metadata: crate::metadata::Metadata::default(),
                streams: Streams::main(),
                ways: mu_config::Ways::NONE,
            };
            journal.append(&event).expect("an append");
        }
        journal
    }

    /// The settings of a world with the exclude patterns `patterns` and the rules `rules`.
    fn settings(patterns: &[&str], rules: &Rules) -> IcSettings {
        let fields = QuoteFields {
            exclude: Some(patterns.iter().map(|text| (*text).to_owned()).collect()),
            ..QuoteFields::default()
        };
        IcSettings {
            quote: Quote::new(&fields).expect("good patterns"),
            rules: rules.ic(),
            ..IcSettings::default()
        }
    }

    /// One call of a search for the IC lines of `alpha/aria` on `journal`, toward newer lines
    /// from the line after `after`, with the settings `settings` and the guard `guard`.
    /// Gives the page and the text of each error of a pattern.
    fn ic_page(
        journal: &MemoryJournal,
        guard: &mut Fake,
        settings: &IcSettings,
        after: Seq,
    ) -> (SearchPage, Vec<String>) {
        let request = SearchRequest {
            world: Some("alpha/aria".parse().expect("a name")),
            query: Query::new(""),
            kinds: LineKinds::GAME,
            start: SearchStart::After(after),
            limit: 100,
            step: 20_000,
            only_main: true,
        };
        let mut test = drop_test(journal, |_| Some(settings.clone()));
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
        let settings = settings(&["^x"], &Rules::default());
        let (first, _) = ic_page(&journal, &mut guard, &settings, Seq(0));
        let next = first.next.expect("the place of the next call");
        let (second, _) = ic_page(&journal, &mut guard, &settings, next);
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
        let settings = settings(&["^a", "^b"], &Rules::default());
        let (page, errors) = ic_page(&journal, &mut guard, &settings, Seq(0));
        assert_eq!(page_texts(&page), ["a2"]);
        assert_eq!(guard.calls("quote.exclude[0]"), 1);
        assert_eq!(
            errors,
            [
                "pattern quote.exclude[0]: one match took more than 250 ms, so the pattern is off \
                 for the rest of this call"
            ]
        );
    }

    #[test]
    fn the_patterns_after_one_that_fails_judge_the_same_line() {
        let failed = Act::Backtrack(Duration::ZERO);
        let rules = rules(&[
            ("fails", "pattern = '^a'\nic = false"),
            ("drops", "pattern = '^a'\nic = false"),
        ]);
        let journal = journal_of(&["a1"]);
        let mut guard = Fake::plan(&[("quote.exclude[0]", &[failed]), ("rules.fails", &[failed])]);
        let (page, errors) = ic_page(&journal, &mut guard, &settings(&["^a"], &rules), Seq(0));
        assert_eq!(page_texts(&page), [""; 0]);
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    /// The text of a panic can quote the line, and the server writes the error to its log.
    #[test]
    fn a_pattern_that_panics_gives_an_error_with_no_text_of_the_panic() {
        let journal = journal_of(&["a1"]);
        let mut guard = Fake::plan(&[("quote.exclude[0]", &[Act::Panic(Duration::ZERO)])]);
        let settings = settings(&["^a"], &Rules::default());
        let (page, errors) = ic_page(&journal, &mut guard, &settings, Seq(0));
        assert_eq!(page_texts(&page), ["a1"]);
        assert_eq!(
            errors,
            [
                "pattern quote.exclude[0]: the match panicked, so the pattern is off for the rest \
                 of this call"
            ]
        );
    }

    #[test]
    fn a_pattern_of_a_rule_counts_too() {
        let journal = journal_of(&["a1", "a2", "a3", "a4"]);
        let took = [Act::Took(Duration::from_millis(200)); 4];
        let mut guard = Fake::plan(&[("quote.exclude[0]", &took), ("rules.sep", &took)]);
        let rules = rules(&[("sep", "pattern = '^y'\nic = false")]);
        let (page, _) = ic_page(&journal, &mut guard, &settings(&["^x"], &rules), Seq(0));
        assert_eq!(
            (page_texts(&page), page.next),
            (vec!["a1", "a2", "a3"], Some(Seq(3)))
        );
    }

    #[test]
    fn a_slow_rule_with_ic_is_off_for_the_rest_of_the_call() {
        let journal = journal_of(&["a1", "a2"]);
        let mut guard = Fake::plan(&[("rules.sep", &[Act::Took(SLOWER)])]);
        let rules = rules(&[("sep", "pattern = '^a'\nic = false")]);
        let (page, errors) = ic_page(&journal, &mut guard, &settings(&[], &rules), Seq(0));
        assert_eq!(page_texts(&page), ["a2"]);
        assert_eq!(guard.calls("rules.sep"), 1);
        assert!(errors[0].starts_with("pattern rules.sep: "), "{errors:?}");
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
        state.turn_on();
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
                    state.turn_on();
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
