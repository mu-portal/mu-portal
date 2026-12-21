//! The table `names` of a resolved world: the commands that take the names of players, the
//! patterns that find the sender of a line from the game, and the list of the players of the
//! game.

use std::sync::Arc;

use fancy_regex::Regex;

use super::check::{
    check_name_commands, check_who_command, name_pattern, name_patterns, page_patterns,
};
use super::error::FieldError;
use super::layer::WhoFields;

/// The name commands and the name patterns of a world. A clone is cheap.
#[derive(Clone, Debug, Default)]
pub struct Names {
    commands: Arc<[String]>,
    patterns: Arc<[Regex]>,
    who: Option<Arc<WhoList>>,
    reply: ReplyForm,
    pages: Arc<[Regex]>,
}

/// The most characters of `names.reply`.
pub const REPLY_MAX: usize = 128;

/// The part of `names.reply` that the names of a page replace.
const NAMES_PART: &str = "{names}";

/// The part of `names.reply` that the text of a page replaces.
const TEXT_PART: &str = "{text}";

/// The page form of a world, such as `page {names}={text}`: the line that sends a text to a set
/// of persons. An empty form means that the world has no page form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplyForm {
    text: String,
    names_at: usize,
    text_at: usize,
}

impl ReplyForm {
    /// The page form of the text `form`: at most [`REPLY_MAX`] characters, and, when it is not
    /// empty, `{names}` one time and then `{text}` one time, no other `{` or `}`, and no control
    /// character.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] of `names.reply` for a text that breaks a rule.
    pub fn new(form: &str) -> Result<Self, FieldError> {
        let fail = |message: &str| Err(FieldError::new("names.reply", message));
        if form.chars().count() > REPLY_MAX {
            return fail(&format!("must hold at most {REPLY_MAX} characters"));
        }
        if form.is_empty() {
            return Ok(Self::default());
        }
        if form.chars().any(char::is_control) {
            return fail("must hold no control character");
        }
        let (Some(names_at), Some(text_at)) = (form.find(NAMES_PART), form.find(TEXT_PART)) else {
            return fail("must hold `{names}` and `{text}`");
        };
        let braces = form.matches(['{', '}']).count();
        if names_at > text_at || braces != 4 {
            return fail(
                "must hold `{names}` one time, then `{text}` one time, and no other brace",
            );
        }
        Ok(Self {
            text: form.to_owned(),
            names_at,
            text_at,
        })
    }

    /// The text of the form, empty for no page form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the world has no page form.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The line that sends `text` to `names`: the names, joined by `, `, in place of `{names}`,
    /// and `text` in place of `{text}`. None for an empty form.
    #[must_use]
    pub fn write<S: AsRef<str>>(&self, names: &[S], text: &str) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        let joined: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
        let form = &self.text;
        Some(format!(
            "{}{}{}{}{}",
            &form[..self.names_at],
            joined.join(", "),
            &form[self.names_at + NAMES_PART.len()..self.text_at],
            text,
            &form[self.text_at + TEXT_PART.len()..],
        ))
    }
}

/// The table `names.who`: how mu asks the game for its players, and how it reads the reply.
#[derive(Clone, Debug)]
pub struct WhoList {
    command: String,
    first: Regex,
    row: Regex,
    last: Regex,
    auto: bool,
}

impl WhoList {
    /// The list of `fields`, or none when they set none of `command`, `first`, `row` and `last`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `fields` set only a part of `command`, `first`, `row` and `last`,
    /// and for a value that is refused.
    fn new(fields: &WhoFields) -> Result<Option<Self>, FieldError> {
        let WhoFields {
            command,
            first,
            row,
            last,
            auto,
        } = fields;
        if command.is_none() && first.is_none() && row.is_none() && last.is_none() {
            return Ok(None);
        }
        let need = |field: &str, value: &Option<String>| {
            value.clone().ok_or_else(|| {
                FieldError::new(
                    field,
                    "is missing: `command`, `first`, `row` and `last` of `names.who` go together",
                )
            })
        };
        let command = need("names.who.command", command)?;
        check_who_command(&command)?;
        Ok(Some(Self {
            command,
            first: name_pattern("names.who.first", &need("names.who.first", first)?, false)?,
            row: name_pattern("names.who.row", &need("names.who.row", row)?, true)?,
            last: name_pattern("names.who.last", &need("names.who.last", last)?, false)?,
            auto: auto.unwrap_or(true),
        }))
    }

    /// The line that asks the game for the list.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// The pattern of the first line of the reply.
    #[must_use]
    pub fn first(&self) -> &Regex {
        &self.first
    }

    /// The pattern of a row of the reply. Its group 1 is a name.
    #[must_use]
    pub fn row(&self) -> &Regex {
        &self.row
    }

    /// The pattern of the last line of the reply.
    #[must_use]
    pub fn last(&self) -> &Regex {
        &self.last
    }

    /// Whether mu sends the command after a login.
    #[must_use]
    pub fn auto(&self) -> bool {
        self.auto
    }
}

impl PartialEq for WhoList {
    fn eq(&self, other: &Self) -> bool {
        self.command == other.command
            && self.auto == other.auto
            && self.first.as_str() == other.first.as_str()
            && self.row.as_str() == other.row.as_str()
            && self.last.as_str() == other.last.as_str()
    }
}

impl Names {
    /// The names of the list `commands`, the list `patterns` and the table `who`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] for a list that is too long, for a bad command, for a pattern that
    /// does not compile or has no group 1, and for a part of the table `who`.
    pub fn new(
        commands: Vec<String>,
        patterns: &[String],
        who: &WhoFields,
    ) -> Result<Self, FieldError> {
        check_name_commands(&commands)?;
        Ok(Self {
            commands: commands.into(),
            patterns: name_patterns(patterns)?.into(),
            who: WhoList::new(who)?.map(Arc::new),
            reply: ReplyForm::default(),
            pages: Arc::from([]),
        })
    }

    /// These names with the page form `reply` and the page patterns `pages`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] of `names.reply` or `names.pages` for a value that breaks a rule.
    pub fn with_pages(mut self, reply: &str, pages: &[String]) -> Result<Self, FieldError> {
        self.reply = ReplyForm::new(reply)?;
        self.pages = page_patterns(pages)?.into();
        Ok(self)
    }

    /// The page form of the world.
    #[must_use]
    pub fn reply(&self) -> &ReplyForm {
        &self.reply
    }

    /// The page patterns, in the order that the server tries them. Each group of a match is a
    /// list of the other persons of a page.
    #[must_use]
    pub fn pages(&self) -> &[Regex] {
        &self.pages
    }

    /// The commands whose text up to the first `=` is a list of names.
    #[must_use]
    pub fn commands(&self) -> &[String] {
        &self.commands
    }

    /// The patterns, in the order that the server tries them. Group 1 of each one is the name.
    #[must_use]
    pub fn patterns(&self) -> &[Regex] {
        &self.patterns
    }

    /// The list of the players of the game, or none for a world with no `names.who`.
    #[must_use]
    pub fn who(&self) -> Option<&Arc<WhoList>> {
        self.who.as_ref()
    }

    /// These names, with a list that no connect asks for. A request still asks for it.
    #[must_use]
    pub fn without_auto(mut self) -> Self {
        if let Some(who) = &mut self.who {
            Arc::make_mut(who).auto = false;
        }
        self
    }

    /// Whether `other` has the texts of these patterns in the same order, and the same list.
    pub(crate) fn same_patterns(&self, other: &Self) -> bool {
        let same = |one: &Arc<[Regex]>, two: &Arc<[Regex]>| {
            Arc::ptr_eq(one, two)
                || one
                    .iter()
                    .map(Regex::as_str)
                    .eq(two.iter().map(Regex::as_str))
        };
        self.who == other.who
            && same(&self.patterns, &other.patterns)
            && same(&self.pages, &other.pages)
    }
}

impl PartialEq for Names {
    fn eq(&self, other: &Self) -> bool {
        self.commands == other.commands && self.reply == other.reply && self.same_patterns(other)
    }
}

#[cfg(test)]
mod tests {
    use mu_config::NameList;
    use proptest::prelude::*;

    use super::ReplyForm;

    fn name() -> impl Strategy<Value = String> {
        "[A-Z][a-z]{0,6}( [A-Z][a-z]{0,6})?"
    }

    proptest! {
        #[test]
        fn a_written_reply_reads_back(
            command in "[a-z+]{1,6}",
            tail in "[ a-z.]{0,4}",
            names in prop::collection::vec(name(), 1..=8),
            text in any::<String>().prop_map(|text| text.replace(char::is_control, "")),
            extra in prop_oneof![
                Just(String::new()),
                Just("{names}".to_owned()),
                Just("{text}".to_owned()),
                Just("=".to_owned()),
                Just(",".to_owned()),
            ],
        ) {
            let text = format!("{text}{extra}");
            let form = ReplyForm::new(&format!("{command} {{names}}={{text}}{tail}"))
                .expect("a good form");
            let line = form.write(&names, &text).expect("a form that is not empty");
            prop_assert_eq!(&line, &format!("{command} {}={text}{tail}", names.join(", ")));
            let list = NameList::parse(&line, &[command.as_str()]).expect("a list");
            let read: Vec<String> = if names.len() == 1 {
                list.as_one_name().into_iter().map(|name| name.as_str().to_owned()).collect()
            } else {
                list.names().iter().map(|name| name.as_str().to_owned()).collect()
            };
            prop_assert_eq!(read, names);
        }
    }
}
