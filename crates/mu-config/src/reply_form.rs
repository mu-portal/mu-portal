//! The page form of a world, which writes a page to a set of persons.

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
    /// The rule that the text breaks.
    pub fn new(form: &str) -> Result<Self, String> {
        let fail = |message: &str| Err(message.to_owned());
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
    /// and `text` in place of `{text}`. None for an empty form and for no name, so no page goes
    /// to nobody.
    #[must_use]
    pub fn write<S: AsRef<str>>(&self, names: &[S], text: &str) -> Option<String> {
        if self.is_empty() || names.is_empty() {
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

#[cfg(test)]
mod tests {
    use super::ReplyForm;

    #[test]
    fn no_page_goes_to_nobody() {
        let form = ReplyForm::new("page {names}={text}").expect("a good form");
        assert_eq!(form.write::<&str>(&[], "hi"), None);
    }
}
