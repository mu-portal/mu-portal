//! The forms of the output that several verbs share: JSON, the columns of a list, and the last use
//! of a device or a surface.

use std::fmt::Write as _;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Serialize;

/// What a list shows for a value that an entry does not have.
pub(crate) const NONE: &str = "-";

/// `value` as text for a person and a program, with a line end.
///
/// # Errors
///
/// The text of a value that has no JSON form.
pub(crate) fn json_text(value: &impl Serialize) -> Result<String, String> {
    let mut text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    text.push('\n');
    Ok(text)
}

/// One line for each of `rows`. Each cell but the last one of a line is as wide as its column.
pub(crate) fn columns<const N: usize>(rows: &[[String; N]]) -> String {
    let widths: [usize; N] = std::array::from_fn(|column| {
        let cells = rows.iter().map(|row| row[column].chars().count());
        cells.max().unwrap_or_default()
    });
    let mut text = String::new();
    for row in rows {
        let mut line = String::new();
        for (cell, width) in row.iter().zip(widths) {
            let _ = write!(line, "{cell:width$}  ");
        }
        let _ = writeln!(text, "{}", line.trim_end());
    }
    text
}

/// Whether a client is attached, or else the time of the last use in `zone`.
pub(crate) fn presence(attached: bool, last_used_ms: Option<i64>, zone: &TimeZone) -> String {
    match last_used_ms {
        _ if attached => "attached".to_owned(),
        None => "not attached".to_owned(),
        Some(last) => Timestamp::from_millisecond(last).map_or_else(
            |_| "last used ?".to_owned(),
            |time| {
                format!(
                    "last used {}",
                    zone.to_datetime(time).strftime("%Y-%m-%d %H:%M")
                )
            },
        ),
    }
}

/// The time of the last use of `name` for JSON: UTC by RFC 3339.
///
/// # Errors
///
/// The text of a time that no date has.
pub(crate) fn last_used(name: &str, last_used_ms: Option<i64>) -> Result<Option<String>, String> {
    let time = last_used_ms
        .map(Timestamp::from_millisecond)
        .transpose()
        .map_err(|error| format!("{name}: the server gave a bad time of the last use: {error}"))?;
    Ok(time.map(|time| time.to_string()))
}

/// The part of a `show` with the text `settings`, or with no settings.
pub(crate) fn settings_text(settings: Option<&str>) -> String {
    match settings {
        None => "no settings\n".to_owned(),
        Some(text) if text.ends_with('\n') => format!("settings:\n{text}"),
        Some(text) => format!("settings:\n{text}\n"),
    }
}
