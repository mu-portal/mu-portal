//! The table `quote` of a resolved world: how the world takes a quote of lines of its log.

use std::collections::BTreeMap;
use std::sync::Arc;

use fancy_regex::Regex;

use super::check::{check_quote_numbers, check_quote_texts, quote_escape, quote_exclude};
use super::error::FieldError;
use super::layer::QuoteFields;

/// The quote values of a world. A clone is cheap.
#[derive(Clone, Debug)]
pub struct Quote {
    prefix: Arc<str>,
    escape: Arc<BTreeMap<char, String>>,
    max_bytes: u32,
    wait_ms: u32,
    header: Arc<str>,
    footer: Arc<str>,
    exclude: Arc<[Regex]>,
}

impl Quote {
    /// The wait between two texts of a quote of a world whose layers set none, in milliseconds.
    pub const DEFAULT_WAIT_MS: u32 = 1000;

    /// The quote values of `fields`. A field that they do not set gets its default: no prefix,
    /// no escape, no group, a wait of [`Quote::DEFAULT_WAIT_MS`], no header, no footer and no
    /// exclude pattern.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] for a prefix, a header, a footer, a number, an entry of the escape table
    /// or an exclude pattern that is refused.
    pub fn new(fields: &QuoteFields) -> Result<Self, FieldError> {
        let prefix = fields.prefix.as_deref().unwrap_or_default();
        let header = fields.header.as_deref().unwrap_or_default();
        let footer = fields.footer.as_deref().unwrap_or_default();
        check_quote_texts(prefix, header, footer)?;
        check_quote_numbers(fields.max_bytes, fields.wait_ms)?;
        let escape = match &fields.escape {
            Some(escape) => quote_escape(&escape.0)?,
            None => BTreeMap::new(),
        };
        let exclude = quote_exclude(fields.exclude.as_deref().unwrap_or_default())?;
        Ok(Self {
            prefix: prefix.into(),
            escape: Arc::new(escape),
            max_bytes: fields.max_bytes.unwrap_or(0),
            wait_ms: fields.wait_ms.unwrap_or(Self::DEFAULT_WAIT_MS),
            header: header.into(),
            footer: footer.into(),
            exclude: exclude.into(),
        })
    }

    /// The text before each text of a quote, or an empty text.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// The text that replaces each character of a quoted line.
    #[must_use]
    pub fn escape(&self) -> &BTreeMap<char, String> {
        &self.escape
    }

    /// The most bytes of one text of a quote, or 0 for one text for each line.
    #[must_use]
    pub fn max_bytes(&self) -> u32 {
        self.max_bytes
    }

    /// The wait between two texts of a quote, in milliseconds.
    #[must_use]
    pub fn wait_ms(&self) -> u32 {
        self.wait_ms
    }

    /// The text that goes before the lines of a quote, or an empty text.
    #[must_use]
    pub fn header(&self) -> &str {
        &self.header
    }

    /// The text that goes after the lines of a quote, or an empty text.
    #[must_use]
    pub fn footer(&self) -> &str {
        &self.footer
    }

    /// The patterns of the lines that are no IC lines, in the order of the configuration.
    #[must_use]
    pub fn exclude(&self) -> &[Regex] {
        &self.exclude
    }
}

impl Default for Quote {
    fn default() -> Self {
        Self {
            prefix: "".into(),
            escape: Arc::default(),
            max_bytes: 0,
            wait_ms: Self::DEFAULT_WAIT_MS,
            header: "".into(),
            footer: "".into(),
            exclude: Arc::default(),
        }
    }
}

impl PartialEq for Quote {
    fn eq(&self, other: &Self) -> bool {
        self.prefix == other.prefix
            && self.escape == other.escape
            && self.max_bytes == other.max_bytes
            && self.wait_ms == other.wait_ms
            && self.header == other.header
            && self.footer == other.footer
            && (Arc::ptr_eq(&self.exclude, &other.exclude)
                || self
                    .exclude
                    .iter()
                    .map(Regex::as_str)
                    .eq(other.exclude.iter().map(Regex::as_str)))
    }
}
