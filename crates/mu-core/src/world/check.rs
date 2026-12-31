//! The checks of one layer: its values, then its trust. Each layer passes them before the merge.
//! [`Login::new`](super::Login::new), [`Keepalive::new`](super::Keepalive::new),
//! [`AntiIdle::new`](super::AntiIdle::new),
//! [`LineBreak::new`](super::LineBreak::new), [`MatchKib::new`](super::MatchKib::new),
//! [`QuitPattern::new`](super::QuitPattern::new), [`Names::new`](super::Names::new),
//! [`Quote::new`](super::Quote::new) and [`Ic::new`](super::Ic::new) run the same checks of their values.

use std::collections::{BTreeMap, BTreeSet};

use fancy_regex::Regex;
use mu_config::{QUOTE_END_MAX, QUOTE_PREFIX_MAX, QuoteTextError, check_quote_text};

use crate::framer::{Charset, has_line_break};
use crate::secret::SecretRef;
use crate::tls::Fingerprint;

use super::error::{ConfigError, FieldError};
use super::layer::{Layer, LayerFields, ReconnectFields, Trust, WhoFields};
use super::{Ic, MatchKib, QuitPattern, Quote};

/// The text of a `login.secret` that names a secret of the server itself.
pub(crate) const SERVER_SECRET: &str =
    "names a secret of the server: the Keychain service mu-server is for the server alone";

/// The highest value of `keepalive.seconds` and `anti_idle.seconds`: one day.
pub(crate) const MAX_IDLE_SECONDS: u32 = 86_400;

/// The highest value of `reconnect.initial`: one hour.
const MAX_FIRST_WAIT: u32 = 3_600;

/// The highest value of `reconnect.max`: one day.
const MAX_WAIT: u32 = 86_400;

/// The highest value of `reconnect.secret_factor`.
const MAX_SECRET_FACTOR: u32 = 10;

/// The highest value of `reconnect.attempts`.
const MAX_ATTEMPTS: u32 = 10_000;

/// The highest count of characters of `line_break`.
const MAX_LINE_BREAK_CHARS: usize = 16;

/// The most items of a list of the table `names`, and of `ic.commands`.
const MAX_NAME_ITEMS: usize = 32;

/// The most characters of an item of `names.commands` and of `ic.commands`.
const MAX_COMMAND_CHARS: usize = 32;

/// The highest value of `quote.max_bytes`.
const MAX_QUOTE_BYTES: u32 = 65_536;

/// The highest value of `quote.wait_ms`: one minute.
const MAX_QUOTE_WAIT_MS: u32 = 60_000;

/// The highest value of `ic.answer_ms` and `ic.login_ms`: ten seconds.
const MAX_IC_MS: u32 = 10_000;

/// The most entries of `quote.escape`, and the most texts of `quote.exclude`.
const MAX_QUOTE_ITEMS: usize = 32;

/// The most characters of a value of `quote.escape`.
const MAX_ESCAPE_VALUE_CHARS: usize = 8;

/// Checks the values of `layer`, then its trust.
pub(crate) fn check_layer(layer: &Layer) -> Result<(), ConfigError> {
    check_fields(&layer.fields).map_err(|error| ConfigError::of_field(&layer.origin, &error))?;
    if layer.trust == Trust::SharedPlugin
        && let Some(field) = owner_field(&layer.fields)
    {
        return Err(ConfigError::field(
            &layer.origin,
            field,
            "a shared plugin cannot set the connection, the login, the anti-idle line, \
             the list of players or the mode of the images",
        ));
    }
    Ok(())
}

/// The first field of the connection, the login, the anti-idle line, the list of players or the
/// images that `fields` sets.
fn owner_field(fields: &LayerFields) -> Option<&'static str> {
    let login = fields.login.clone().unwrap_or_default();
    let tls = fields.tls.clone().unwrap_or_default();
    let anti_idle = fields.anti_idle.clone().unwrap_or_default();
    let images = fields.images.clone().unwrap_or_default();
    let who = fields
        .names
        .as_ref()
        .and_then(|names| names.who.clone())
        .unwrap_or_default();
    [
        ("host", fields.host.is_some()),
        ("port", fields.port.is_some()),
        ("tls.enabled", tls.enabled.is_some()),
        ("tls.pin", tls.pin.is_some()),
        ("autoconnect", fields.autoconnect.is_some()),
        ("login.name", login.name.is_some()),
        ("login.secret", login.secret.is_some()),
        ("login.template", login.template.is_some()),
        ("anti_idle.mode", anti_idle.mode.is_some()),
        ("anti_idle.command", anti_idle.command.is_some()),
        ("anti_idle.seconds", anti_idle.seconds.is_some()),
        ("names.who.command", who.command.is_some()),
        ("names.who.first", who.first.is_some()),
        ("names.who.row", who.row.is_some()),
        ("names.who.last", who.last.is_some()),
        ("names.who.auto", who.auto.is_some()),
        ("images.mode", images.mode.is_some()),
    ]
    .into_iter()
    .find_map(|(field, set)| set.then_some(field))
}

/// Checks the name and the template of a login.
pub(crate) fn check_login(name: Option<&str>, template: Option<&str>) -> Result<(), FieldError> {
    if name.is_some_and(has_line_break) {
        return Err(FieldError::new("login.name", "must hold no CR and no LF"));
    }
    if let Some(template) = template {
        if has_line_break(template) {
            return Err(FieldError::new(
                "login.template",
                "must hold no CR and no LF",
            ));
        }
        if !template.contains("{password}") {
            return Err(FieldError::new("login.template", "must hold {password}"));
        }
    }
    Ok(())
}

/// Checks the seconds of a keepalive.
pub(crate) fn check_keepalive(seconds: Option<u32>) -> Result<(), FieldError> {
    check_idle_seconds("keepalive.seconds", seconds)
}

/// Checks the command and the seconds of an anti-idle line.
pub(crate) fn check_anti_idle(
    command: Option<&str>,
    seconds: Option<u32>,
) -> Result<(), FieldError> {
    match command {
        Some("") => return Err(FieldError::new("anti_idle.command", "must not be empty")),
        Some(command) if has_line_break(command) => {
            return Err(FieldError::new(
                "anti_idle.command",
                "must hold no CR and no LF",
            ));
        }
        _ => {}
    }
    check_idle_seconds("anti_idle.seconds", seconds)
}

/// Checks the seconds of the idle timer of `field`: from 1 to [`MAX_IDLE_SECONDS`].
fn check_idle_seconds(field: &str, seconds: Option<u32>) -> Result<(), FieldError> {
    if seconds.is_some_and(|seconds| !(1..=MAX_IDLE_SECONDS).contains(&seconds)) {
        return Err(FieldError::new(field, "must be from 1 to 86400"));
    }
    Ok(())
}

/// Checks the text of a line break: 1 to [`MAX_LINE_BREAK_CHARS`] characters, and no control
/// character.
pub(crate) fn check_line_break(line_break: &str) -> Result<(), FieldError> {
    let count = line_break.chars().count();
    if !(1..=MAX_LINE_BREAK_CHARS).contains(&count) {
        return Err(FieldError::new(
            "line_break",
            format!("must hold from 1 to {MAX_LINE_BREAK_CHARS} characters"),
        ));
    }
    if line_break.chars().any(char::is_control) {
        return Err(FieldError::new(
            "line_break",
            "must hold no control character",
        ));
    }
    Ok(())
}

/// Checks `match_kib`: from [`MatchKib::MIN`] to [`MatchKib::MAX`].
pub(crate) fn check_match_kib(kib: u16) -> Result<(), FieldError> {
    if (MatchKib::MIN..=MatchKib::MAX).contains(&kib) {
        return Ok(());
    }
    Err(FieldError::new(
        "match_kib",
        format!("must be from {} to {}", MatchKib::MIN, MatchKib::MAX),
    ))
}

/// Checks the count of the items of the list `field`.
fn check_name_items(field: &str, items: &[String]) -> Result<(), FieldError> {
    if items.len() > MAX_NAME_ITEMS {
        return Err(FieldError::new(
            field,
            format!("must hold at most {MAX_NAME_ITEMS} texts"),
        ));
    }
    Ok(())
}

/// Checks the count of the characters of one command of a list, whose field is `field`.
fn check_command_length(field: &str, command: &str) -> Result<(), FieldError> {
    if (1..=MAX_COMMAND_CHARS).contains(&command.chars().count()) {
        return Ok(());
    }
    Err(FieldError::new(
        field,
        format!("must have from 1 to {MAX_COMMAND_CHARS} characters"),
    ))
}

/// Checks the list `ic.commands` of one layer.
pub(crate) fn check_scene_commands(commands: &[String]) -> Result<(), FieldError> {
    check_name_items("ic.commands", commands)?;
    for (index, command) in commands.iter().enumerate() {
        let field = format!("ic.commands[{index}]");
        check_command_length(&field, command)?;
        if command.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(FieldError::new(
                field,
                "must hold no space and no control character",
            ));
        }
    }
    Ok(())
}

/// Checks the list `names.commands`.
pub(crate) fn check_name_commands(commands: &[String]) -> Result<(), FieldError> {
    check_name_items("names.commands", commands)?;
    for (index, command) in commands.iter().enumerate() {
        let field = format!("names.commands[{index}]");
        check_command_length(&field, command)?;
        let fail = |message: &str| Err(FieldError::new(&field, message));
        if command
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ',' | '=' | '"'))
        {
            return fail(
                "must hold no space, no control character, no comma, no equals sign and no double quote",
            );
        }
        if command.starts_with('/') {
            return fail("must not start with /");
        }
    }
    Ok(())
}

/// The regex of the field `field`, which must have a group 1 when `named` says so.
pub(crate) fn name_pattern(field: &str, text: &str, named: bool) -> Result<Regex, FieldError> {
    let fail = |message: String| FieldError::new(field, message);
    let regex =
        crate::rules::compile(text).map_err(|error| fail(format!("does not compile: {error}")))?;
    // The whole match is a capture too.
    if named && regex.captures_len() < 2 {
        return Err(fail("must have a group 1, which is the name".to_owned()));
    }
    Ok(regex)
}

/// Checks the line `names.who.command`.
pub(crate) fn check_who_command(command: &str) -> Result<(), FieldError> {
    let fail = |message: &str| Err(FieldError::new("names.who.command", message));
    if command.is_empty() {
        return fail("must not be empty");
    }
    if command.chars().any(char::is_control) {
        return fail("must be one line with no control character");
    }
    Ok(())
}

/// Checks each field that a layer sets in `names.who`.
fn check_who(who: &WhoFields) -> Result<(), FieldError> {
    if let Some(command) = &who.command {
        check_who_command(command)?;
    }
    for (field, text, named) in [
        ("names.who.first", &who.first, false),
        ("names.who.row", &who.row, true),
        ("names.who.last", &who.last, false),
    ] {
        if let Some(text) = text {
            name_pattern(field, text, named)?;
        }
    }
    Ok(())
}

/// The regexes of the list `names.pages`. Each one must have a group 1.
pub(crate) fn page_patterns(patterns: &[String]) -> Result<Vec<Regex>, FieldError> {
    check_name_items("names.pages", patterns)?;
    patterns
        .iter()
        .enumerate()
        .map(|(index, text)| name_pattern(&format!("names.pages[{index}]"), text, true))
        .collect()
}

/// The regexes of the list `names.patterns`. Each one must have a group 1.
pub(crate) fn name_patterns(patterns: &[String]) -> Result<Vec<Regex>, FieldError> {
    check_name_items("names.patterns", patterns)?;
    patterns
        .iter()
        .enumerate()
        .map(|(index, text)| name_pattern(&format!("names.patterns[{index}]"), text, true))
        .collect()
}

/// Checks the prefix, the header and the footer of the table `quote`.
pub(crate) fn check_quote_texts(
    prefix: &str,
    header: &str,
    footer: &str,
) -> Result<(), FieldError> {
    for (field, text, most) in [
        ("quote.prefix", prefix, QUOTE_PREFIX_MAX),
        ("quote.header", header, QUOTE_END_MAX),
        ("quote.footer", footer, QUOTE_END_MAX),
    ] {
        check_quote_text(text, most).map_err(|error| {
            let message = match error {
                QuoteTextError::Long(_) => format!("must hold at most {most} characters"),
                QuoteTextError::Control => "must hold no control character".to_owned(),
            };
            FieldError::new(field, message)
        })?;
    }
    Ok(())
}

/// Checks the ranges of `quote.max_bytes` and `quote.wait_ms`.
pub(crate) fn check_quote_numbers(
    max_bytes: Option<u32>,
    wait_ms: Option<u32>,
) -> Result<(), FieldError> {
    check_most(&[
        ("quote.max_bytes", max_bytes, MAX_QUOTE_BYTES),
        ("quote.wait_ms", wait_ms, MAX_QUOTE_WAIT_MS),
    ])
}

/// Checks the ranges of `ic.answer_ms` and `ic.login_ms`.
pub(crate) fn check_ic_numbers(
    answer_ms: Option<u32>,
    login_ms: Option<u32>,
) -> Result<(), FieldError> {
    check_most(&[
        ("ic.answer_ms", answer_ms, MAX_IC_MS),
        ("ic.login_ms", login_ms, MAX_IC_MS),
    ])
}

/// Checks that each value of `numbers`, a field with its value and its highest value, is not
/// above the highest one.
fn check_most(numbers: &[(&str, Option<u32>, u32)]) -> Result<(), FieldError> {
    for &(field, value, max) in numbers {
        if value.is_some_and(|value| value > max) {
            return Err(FieldError::new(field, format!("must be from 0 to {max}")));
        }
    }
    Ok(())
}

/// The table `quote.escape` by its characters. A key is one character, and a value has from 1
/// to [`MAX_ESCAPE_VALUE_CHARS`] characters. Neither holds a control character.
pub(crate) fn quote_escape(
    entries: &BTreeMap<String, String>,
) -> Result<BTreeMap<char, String>, FieldError> {
    let fail = |message: String| Err(FieldError::new("quote.escape", message));
    if entries.len() > MAX_QUOTE_ITEMS {
        return fail(format!("must hold at most {MAX_QUOTE_ITEMS} entries"));
    }
    let mut escape = BTreeMap::new();
    for (key, value) in entries {
        let mut chars = key.chars();
        let (Some(character), None) = (chars.next(), chars.next()) else {
            return fail(format!("the key {key:?} must be one character"));
        };
        if character.is_control() {
            return fail(format!("the key {key:?} must be no control character"));
        }
        if !(1..=MAX_ESCAPE_VALUE_CHARS).contains(&value.chars().count()) {
            return fail(format!(
                "the value of {key:?} must hold from 1 to {MAX_ESCAPE_VALUE_CHARS} characters"
            ));
        }
        if value.chars().any(char::is_control) {
            return fail(format!(
                "the value of {key:?} must hold no control character"
            ));
        }
        escape.insert(character, value.clone());
    }
    Ok(escape)
}

/// The regexes of the list `quote.exclude`, in the syntax of a line rule.
pub(crate) fn quote_exclude(patterns: &[String]) -> Result<Vec<Regex>, FieldError> {
    if patterns.len() > MAX_QUOTE_ITEMS {
        return Err(FieldError::new(
            "quote.exclude",
            format!("must hold at most {MAX_QUOTE_ITEMS} texts"),
        ));
    }
    patterns
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let field = format!("quote.exclude[{index}]");
            if text.is_empty() {
                return Err(FieldError::new(field, "must not be empty"));
            }
            crate::rules::compile(text)
                .map_err(|error| FieldError::new(field, format!("does not compile: {error}")))
        })
        .collect()
}

/// Checks the ranges of the fields of a reconnect.
pub(crate) fn check_reconnect(fields: &ReconnectFields) -> Result<(), FieldError> {
    for (field, value, range, message) in [
        (
            "reconnect.initial",
            fields.initial,
            1..=MAX_FIRST_WAIT,
            "must be from 1 to 3600",
        ),
        (
            "reconnect.max",
            fields.max,
            1..=MAX_WAIT,
            "must be from 1 to 86400",
        ),
        (
            "reconnect.attempts",
            fields.attempts,
            0..=MAX_ATTEMPTS,
            "must be from 0 to 10000",
        ),
        (
            "reconnect.secret_factor",
            fields.secret_factor,
            1..=MAX_SECRET_FACTOR,
            "must be from 1 to 10",
        ),
        (
            "reconnect.secret_max",
            fields.secret_max,
            1..=MAX_WAIT,
            "must be from 1 to 86400",
        ),
    ] {
        if value.is_some_and(|value| !range.contains(&value)) {
            return Err(FieldError::new(field, message));
        }
    }
    Ok(())
}

/// Checks that the first wait of a reconnect is not greater than its cap.
pub(crate) fn check_first_wait(initial: u32, max: u32) -> Result<(), FieldError> {
    if initial > max {
        return Err(FieldError::new(
            "reconnect.initial",
            format!("is {initial}, which is greater than reconnect.max, {max}"),
        ));
    }
    Ok(())
}

/// Checks each value of `fields`, and returns the error of the first one that fails.
fn check_fields(fields: &LayerFields) -> Result<(), FieldError> {
    let fail = |field: &str, message: &str| Err(FieldError::new(field, message));
    for (field, value) in [
        ("port", fields.port),
        ("columns", fields.columns),
        ("rows", fields.rows),
    ] {
        if value == Some(0) {
            return fail(field, "must be from 1 to 65535");
        }
    }
    if let Some(name) = &fields.charset
        && Charset::from_name(name).is_none()
    {
        return fail("charset", "must be UTF-8 or ISO-8859-1");
    }
    if let Some(line_break) = &fields.line_break {
        check_line_break(line_break)?;
    }
    if let Some(pattern) = &fields.quit_pattern {
        QuitPattern::new(pattern)?;
    }
    if let Some(kib) = fields.match_kib {
        check_match_kib(kib)?;
    }
    if let Some(pin) = fields.tls.as_ref().and_then(|tls| tls.pin.as_deref())
        && let Err(error) = pin.parse::<Fingerprint>()
    {
        return fail("tls.pin", &error.to_string());
    }
    if let Some(login) = &fields.login {
        check_login(login.name.as_deref(), login.template.as_deref())?;
        if let Some(secret) = &login.secret {
            match secret.parse::<SecretRef>() {
                Err(error) => return fail("login.secret", &error.to_string()),
                Ok(reference) if reference.is_of_the_server() => {
                    return fail("login.secret", SERVER_SECRET);
                }
                Ok(_) => {}
            }
        }
    }
    if let Some(keepalive) = &fields.keepalive {
        check_keepalive(keepalive.seconds)?;
    }
    if let Some(anti_idle) = &fields.anti_idle {
        check_anti_idle(anti_idle.command.as_deref(), anti_idle.seconds)?;
    }
    if let Some(reconnect) = &fields.reconnect {
        check_reconnect(reconnect)?;
    }
    if let Some(names) = &fields.names {
        check_name_commands(names.commands.as_deref().unwrap_or_default())?;
        name_patterns(names.patterns.as_deref().unwrap_or_default())?;
        page_patterns(names.pages.as_deref().unwrap_or_default())?;
        mu_config::ReplyForm::new(names.reply.as_deref().unwrap_or_default())
            .map_err(|reason| FieldError::new("names.reply", reason))?;
        if let Some(who) = &names.who {
            check_who(who)?;
        }
    }
    if let Some(quote) = &fields.quote {
        Quote::new(quote)?;
    }
    if let Some(ic) = &fields.ic {
        Ic::new(ic)?;
    }
    check_names(fields)?;
    check_rules(fields)
}

/// Checks that each rule is a table and compiles it, so a bad rule fails at the load even if a
/// later layer overrides it.
fn check_rules(fields: &LayerFields) -> Result<(), FieldError> {
    for (name, rule) in &fields.rules {
        let table = rule
            .as_table()
            .ok_or_else(|| FieldError::new(format!("rules.{name}"), "must be a table"))?;
        crate::rules::Rule::compile(name, table)?;
    }
    Ok(())
}

/// Checks that no name repeats among the scripts of the layer. The scripts of a built-in type
/// come from a list in the code, and nothing else checks their names.
fn check_names(fields: &LayerFields) -> Result<(), FieldError> {
    let mut seen = BTreeSet::new();
    for script in &fields.scripts {
        if !seen.insert(&script.name) {
            return Err(FieldError::new(
                "scripts",
                format!("the name {} repeats in this layer", script.name),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::layer::{KeepaliveFields, LayerKey, LayerOrigin, LoginFields, ScriptFile};

    fn layer(fields: LayerFields) -> Layer {
        Layer {
            key: LayerKey::Global,
            origin: LayerOrigin::File("global.toml".to_owned()),
            trust: Trust::Owner,
            extends: None,
            fields,
        }
    }

    #[test]
    fn a_script_name_twice_in_one_layer_is_refused() {
        let script = ScriptFile {
            name: "page".to_owned(),
            path: String::new(),
            text: Vec::new(),
        };
        let fields = LayerFields {
            scripts: vec![script.clone(), script],
            ..LayerFields::default()
        };
        let error = check_layer(&layer(fields)).unwrap_err().to_string();
        assert!(error.contains("page"), "{error}");
    }

    #[test]
    fn keepalive_of_one_day_passes() {
        let fields = LayerFields {
            keepalive: Some(KeepaliveFields {
                seconds: Some(MAX_IDLE_SECONDS),
                ..KeepaliveFields::default()
            }),
            ..LayerFields::default()
        };
        assert_eq!(check_layer(&layer(fields)), Ok(()));
    }

    #[test]
    fn secret_error_does_not_hold_the_value() {
        let fields = LayerFields {
            login: Some(LoginFields {
                secret: Some("hunter2".to_owned()),
                ..LoginFields::default()
            }),
            ..LayerFields::default()
        };
        let error = check_layer(&layer(fields)).unwrap_err().to_string();
        assert!(!error.contains("hunter2"), "{error}");
    }

    #[test]
    fn match_kib_out_of_range_is_refused() {
        let refused = [7, 33].map(|kib| {
            let fields = LayerFields {
                match_kib: Some(kib),
                ..LayerFields::default()
            };
            check_layer(&layer(fields))
                .unwrap_err()
                .to_string()
                .contains("match_kib")
        });
        assert_eq!(refused, [true, true]);
    }
}
