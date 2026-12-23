//! The rules of a text around a quote: its prefix, its header and its footer. The server checks
//! the configuration of a world with them, and the client core checks a quote with them.

/// The most characters of the prefix of a quote.
pub const QUOTE_PREFIX_MAX: usize = 64;

/// The most characters of the header of a quote, and of its footer.
pub const QUOTE_END_MAX: usize = 256;

/// Why a text around a quote is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteTextError {
    /// The text has this count of characters, which is too high.
    Long(usize),
    /// The text holds a control character.
    Control,
}

/// Checks `text`: at most `most` characters, and no control character.
///
/// # Errors
///
/// The rule that the text breaks.
pub fn check_quote_text(text: &str, most: usize) -> Result<(), QuoteTextError> {
    let count = text.chars().count();
    if count > most {
        return Err(QuoteTextError::Long(count));
    }
    if text.chars().any(char::is_control) {
        return Err(QuoteTextError::Control);
    }
    Ok(())
}
