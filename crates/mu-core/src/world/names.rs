//! The table `names` of a resolved world: the commands that take the names of players, the
//! patterns that find the sender of a line from the game, and the list of the players of the
//! game.

use std::sync::Arc;

use fancy_regex::Regex;

use super::check::{check_name_commands, check_who_command, name_pattern, name_patterns};
use super::error::FieldError;
use super::layer::WhoFields;

/// The name commands and the name patterns of a world. A clone is cheap.
#[derive(Clone, Debug, Default)]
pub struct Names {
    commands: Arc<[String]>,
    patterns: Arc<[Regex]>,
    who: Option<Arc<WhoList>>,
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
        })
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
        self.who == other.who
            && (Arc::ptr_eq(&self.patterns, &other.patterns)
                || self
                    .patterns
                    .iter()
                    .map(Regex::as_str)
                    .eq(other.patterns.iter().map(Regex::as_str)))
    }
}

impl PartialEq for Names {
    fn eq(&self, other: &Self) -> bool {
        self.commands == other.commands && self.same_patterns(other)
    }
}
