//! The id of a world. The server makes it, and a name does not fit where an id belongs.

use std::fmt;

use ulid::Ulid;

/// Why a server gives no id for a world, and what the person does then. Each text about a world
/// with no id ends with it.
pub const NO_WORLD_ID: &str = "because it runs an older version of mu; start the server again";

/// The id of a world: a ULID. A rename keeps it. Only a restore of another journal gives the
/// name of a world another id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorldId(Ulid);

impl WorldId {
    /// The id of `text`, or none for each text that is not the 26 upper-case characters that mu
    /// writes for a ULID.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let id = Ulid::from_string(text).ok()?;
        let mut written = [0; ulid::ULID_LEN];
        // The crate also reads lower case and a first character above `7`, and writes neither.
        (*id.array_to_str(&mut written) == *text).then_some(Self(id))
    }

    /// The id with the number `number`, for a test of this crate.
    #[cfg(test)]
    pub(crate) const fn from_number(number: u128) -> Self {
        Self(Ulid(number))
    }
}

impl fmt::Display for WorldId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// One world that the server lists: its id, which a request holds and which is the key of each
/// state of the world in a client, and its name, which a person reads.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NamedWorld {
    id: WorldId,
    name: String,
}

impl NamedWorld {
    /// The world `id` with the name `name`.
    #[must_use]
    pub fn new(id: WorldId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }

    /// The id of the world.
    #[must_use]
    pub const fn id(&self) -> WorldId {
        self.id
    }

    /// The name of the world, such as `alpha/aria`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const ID: &str = "01JG3ZK0A1B2C3D4E5F6G7H8J9";

    #[test]
    fn the_text_that_mu_writes() {
        let id = WorldId::parse(ID).map(|id| id.to_string());
        assert_eq!(id.as_deref(), Some(ID));
    }

    #[test]
    fn a_text_in_lower_case() {
        assert_eq!(WorldId::parse(&ID.to_lowercase()), None);
    }

    #[test]
    fn a_name() {
        assert_eq!(WorldId::parse("alpha/aria"), None);
    }

    #[test]
    fn an_empty_text() {
        assert_eq!(WorldId::parse(""), None);
    }

    #[test]
    fn a_first_character_above_7() {
        assert_eq!(WorldId::parse("81JG3ZK0A1B2C3D4E5F6G7H8J9"), None);
    }

    #[test]
    fn a_letter_that_the_alphabet_does_not_have() {
        assert_eq!(WorldId::parse("01JG3ZK0A1B2C3D4E5F6G7H8JU"), None);
    }

    #[test]
    fn a_text_of_25_characters() {
        assert_eq!(WorldId::parse(&ID[..25]), None);
    }

    #[test]
    fn a_text_of_27_characters() {
        assert_eq!(WorldId::parse(&format!("{ID}0")), None);
    }

    #[test]
    fn the_highest_id() {
        let highest = "7ZZZZZZZZZZZZZZZZZZZZZZZZZ";
        let id = WorldId::parse(highest).map(|id| id.to_string());
        assert_eq!(id.as_deref(), Some(highest));
    }

    proptest! {
        /// The text of each id gives the same id again.
        #[test]
        fn each_id_reads_back(number in any::<u128>()) {
            let id = WorldId::from_number(number);
            prop_assert_eq!(WorldId::parse(&id.to_string()), Some(id));
        }
    }
}
