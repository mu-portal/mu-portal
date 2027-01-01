//! The ways of a notification: a notice in the client, the bell of the terminal, and a
//! notification of the desktop.

use std::fmt;

/// One way of a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A notice in the client.
    Notice,
    /// The bell of the terminal.
    Bell,
    /// A notification of the desktop.
    Desktop,
}

impl Way {
    /// Each way, in the order of a text.
    pub const ALL: [Self; 3] = [Self::Notice, Self::Bell, Self::Desktop];

    /// The word of the way in a configuration file.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Notice => "notice",
            Self::Bell => "bell",
            Self::Desktop => "desktop",
        }
    }

    /// The way with the word `text`.
    #[must_use]
    pub fn from_word(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|way| way.as_str() == text)
    }
}

/// A set of ways. The text of a set holds the words in the order of [`Way::ALL`], with a comma
/// between two of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    /// Whether the set has [`Way::Notice`].
    pub notice: bool,
    /// Whether the set has [`Way::Bell`].
    pub bell: bool,
    /// Whether the set has [`Way::Desktop`].
    pub desktop: bool,
}

impl Ways {
    /// The set with no way.
    pub const NONE: Self = Self {
        notice: false,
        bell: false,
        desktop: false,
    };

    /// The set with each way.
    pub const ALL: Self = Self {
        notice: true,
        bell: true,
        desktop: true,
    };

    /// Whether the set has no way.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self == Self::NONE
    }

    /// Whether the set has `way`.
    #[must_use]
    pub const fn has(self, way: Way) -> bool {
        match way {
            Way::Notice => self.notice,
            Way::Bell => self.bell,
            Way::Desktop => self.desktop,
        }
    }

    /// The ways that this set or `other` has.
    #[must_use]
    pub const fn or(self, other: Self) -> Self {
        Self {
            notice: self.notice || other.notice,
            bell: self.bell || other.bell,
            desktop: self.desktop || other.desktop,
        }
    }

    /// The ways that this set and `other` have.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            notice: self.notice && other.notice,
            bell: self.bell && other.bell,
            desktop: self.desktop && other.desktop,
        }
    }

    /// The ways of the set, in the order of [`Way::ALL`].
    pub fn iter(self) -> impl Iterator<Item = Way> {
        Way::ALL.into_iter().filter(move |way| self.has(*way))
    }
}

impl FromIterator<Way> for Ways {
    fn from_iter<I: IntoIterator<Item = Way>>(ways: I) -> Self {
        let mut set = Self::NONE;
        for way in ways {
            match way {
                Way::Notice => set.notice = true,
                Way::Bell => set.bell = true,
                Way::Desktop => set.desktop = true,
            }
        }
        set
    }
}

impl fmt::Display for Ways {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, way) in self.iter().enumerate() {
            if at > 0 {
                f.write_str(",")?;
            }
            f.write_str(way.as_str())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ways_join_and_print_in_order() {
        let desktop = Ways::from_iter([Way::Desktop, Way::Desktop]);
        let joined = desktop.or(Ways::from_iter([Way::Notice]));
        assert_eq!(Ways::NONE.to_string(), "");
        assert_eq!(joined.to_string(), "notice,desktop");
        assert_eq!(joined.or(Ways::ALL).to_string(), "notice,bell,desktop");
        assert_eq!(joined.and(desktop).to_string(), "desktop");
    }
}
