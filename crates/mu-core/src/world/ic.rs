//! The table `ic` of a resolved world: what counts as an IC line.

use std::sync::Arc;

use super::check::{check_ic_numbers, check_scene_commands};
use super::error::FieldError;
use super::layer::IcFields;

/// The values of the table `ic` of a world. A clone is cheap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ic {
    commands: Arc<[String]>,
    answer_ms: u32,
    login_ms: u32,
}

impl Ic {
    /// The time after a sent line in which a line of the game is its answer, in milliseconds,
    /// for a world whose layers set none.
    pub const DEFAULT_ANSWER_MS: u32 = 1000;

    /// The time after a login in which a line of the game is text of the login, in milliseconds,
    /// for a world whose layers set none.
    pub const DEFAULT_LOGIN_MS: u32 = 2000;

    /// The values of `fields`. A field that they do not set gets its default: no scene command,
    /// [`Ic::DEFAULT_ANSWER_MS`] and [`Ic::DEFAULT_LOGIN_MS`].
    ///
    /// # Errors
    ///
    /// A [`FieldError`] for a list, a scene command or a time that is refused.
    pub fn new(fields: &IcFields) -> Result<Self, FieldError> {
        let commands = fields.commands.as_deref().unwrap_or_default();
        check_scene_commands(commands)?;
        check_ic_numbers(fields.answer_ms, fields.login_ms)?;
        Ok(Self::of_layers(
            commands.to_vec(),
            fields.answer_ms,
            fields.login_ms,
        ))
    }

    /// The values of a world from the joined list of its layers and its merged times. Each layer
    /// passed the checks before, and the joined list can be longer than the list of one layer.
    pub(super) fn of_layers(
        commands: Vec<String>,
        answer_ms: Option<u32>,
        login_ms: Option<u32>,
    ) -> Self {
        Self {
            commands: commands.into(),
            answer_ms: answer_ms.unwrap_or(Self::DEFAULT_ANSWER_MS),
            login_ms: login_ms.unwrap_or(Self::DEFAULT_LOGIN_MS),
        }
    }

    /// The scene commands: the marks and the words of the sent lines whose answer is IC.
    #[must_use]
    pub fn commands(&self) -> &[String] {
        &self.commands
    }

    /// The time after a sent line in which a line of the game is its answer, in milliseconds.
    #[must_use]
    pub fn answer_ms(&self) -> u32 {
        self.answer_ms
    }

    /// The time after a login in which a line of the game is text of the login, in milliseconds.
    #[must_use]
    pub fn login_ms(&self) -> u32 {
        self.login_ms
    }

    /// Whether the sent line `line` is a scene command. A command with no letter and no digit is
    /// a mark, which starts the line. Any other command is the first word of the line in any
    /// case, alone or with a switch such as `/room` after it.
    #[must_use]
    pub(crate) fn is_scene(&self, line: &str) -> bool {
        let line = line.trim_start_matches(' ');
        let word = line.split(' ').next().unwrap_or_default().to_lowercase();
        self.commands.iter().any(|command| {
            if command.chars().any(char::is_alphanumeric) {
                word.strip_prefix(&command.to_lowercase())
                    .is_some_and(|rest| {
                        rest.is_empty() || (rest.len() > 1 && rest.starts_with('/'))
                    })
            } else {
                line.starts_with(command.as_str())
            }
        })
    }
}

impl Default for Ic {
    fn default() -> Self {
        Self::of_layers(Vec::new(), None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_and_words_of_a_scene_command() {
        let ic = Ic::new(&IcFields {
            commands: Some([":", "say", "@emit"].map(str::to_owned).to_vec()),
            ..IcFields::default()
        })
        .unwrap();
        for line in [
            ":nods.",
            "  :nods.",
            "SAY hi",
            "@emit/room Rain falls.",
            "say",
        ] {
            assert!(ic.is_scene(line), "{line}");
        }
        for line in ["sayings", "@emitter x", "look :", "\"hi", "say/", ""] {
            assert!(!ic.is_scene(line), "{line}");
        }
    }
}
