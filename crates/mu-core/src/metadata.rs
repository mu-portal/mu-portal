//! The metadata of an event: what mu knows about it and cannot find out again from its text.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use mu_config::stream::Streams;
use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, Visitor};
use serde::ser::{Serialize, Serializer};
use thiserror::Error;

/// The most characters of a key.
pub const KEY_MAX: usize = 64;

/// The most bytes of the keys and the values of one event together.
pub const BYTES_MAX: usize = 4096;

/// The key of a line that answers a command of mu, which the player did not send.
const REPLY: &str = "mu.reply";

/// The value of [`REPLY`] for a line of the list of players that mu asked for.
const PLAYER_NAMES: &str = "player_names";

/// The key of a `typed` event of a bound editor. Its value is a JSON array of the names of the
/// persons that the text was for, and an empty array for the tab `all`.
const TYPED_TO: &str = "mu.typed_to";

/// Metadata that breaks a rule. The text names the key, if one key is the cause, and it never holds
/// a value.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum MetadataError {
    /// The key does not have the form of a key.
    #[error(
        "the key {0:?} of the metadata does not have 1 to {KEY_MAX} characters in parts of lower-case letters, digits, - and _ with a . between them"
    )]
    Key(String),
    /// The key is there two times.
    #[error("the metadata has the key {0} two times")]
    Repeated(String),
    /// The keys and the values are too long.
    #[error("the metadata has {0} bytes, and an event holds at most {BYTES_MAX}")]
    Size(usize),
}

/// Zero or more keys, each with a text as its value.
///
/// A key that starts with `mu.` belongs to mu. A key that this build does not know stays and
/// changes nothing, because a later build can write one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metadata(BTreeMap<String, String>);

impl Metadata {
    /// The metadata of `pairs`.
    ///
    /// # Errors
    ///
    /// A [`MetadataError`] for a key with another form, a key that is there two times, or keys and
    /// values above [`BYTES_MAX`]. No value is ever cut.
    pub fn new(pairs: impl IntoIterator<Item = (String, String)>) -> Result<Self, MetadataError> {
        let mut table = BTreeMap::new();
        let mut size = 0;
        for (key, value) in pairs {
            if !is_key(&key) {
                let start = key.chars().take(KEY_MAX).collect();
                return Err(MetadataError::Key(start));
            }
            size += key.len() + value.len();
            match table.entry(key) {
                Entry::Occupied(known) => {
                    return Err(MetadataError::Repeated(known.key().clone()));
                }
                Entry::Vacant(free) => free.insert(value),
            };
        }
        if size > BYTES_MAX {
            return Err(MetadataError::Size(size));
        }
        Ok(Self(table))
    }

    /// The metadata of a line of the list of players that mu asked for.
    #[must_use]
    pub fn player_names() -> Self {
        Self(BTreeMap::from([(
            REPLY.to_owned(),
            PLAYER_NAMES.to_owned(),
        )]))
    }

    /// The metadata of a `typed` event of a bound editor that had the text for `names`. No name
    /// is the tab `all`.
    ///
    /// # Errors
    ///
    /// [`MetadataError::Size`] if the names are too long.
    pub fn typed_to(names: &[String]) -> Result<Self, MetadataError> {
        let value = serde_json::Value::from(names).to_string();
        Self::new([(TYPED_TO.to_owned(), value)])
    }

    /// The names that [`Metadata::typed_to`] got, or none for an event of no bound editor.
    #[must_use]
    pub fn destination(&self) -> Option<Vec<String>> {
        serde_json::from_str(self.0.get(TYPED_TO)?).ok()
    }

    /// The metadata of an event that an older format stored with the streams `streams`.
    #[must_use]
    pub fn of_old_streams(streams: &Streams) -> Self {
        if *streams == Streams::player_names() {
            Self::player_names()
        } else {
            Self::default()
        }
    }

    /// The streams of an event with this metadata, for which the rules in use give `ruled`. No
    /// rule judges a line that answers a command of mu.
    #[must_use]
    pub fn streams(&self, ruled: Streams) -> Streams {
        match self.0.get(REPLY).map(String::as_str) {
            None => ruled,
            Some(PLAYER_NAMES) => Streams::player_names(),
            Some(_) => Streams::main(),
        }
    }

    /// Whether the event answers a command of mu.
    #[must_use]
    pub fn is_reply(&self) -> bool {
        self.0.contains_key(REPLY)
    }

    /// Whether there is no key.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Each key with its value, in the order of the bytes of the keys.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// The bytes that the hash of an event covers: the count of the keys, and then each key and
    /// each value with its length before it.
    pub(crate) fn hashed(&self) -> Vec<u8> {
        let mut bytes = (self.0.len() as u64).to_be_bytes().to_vec();
        for text in self.iter().flat_map(|(key, value)| [key, value]) {
            bytes.extend((text.len() as u64).to_be_bytes());
            bytes.extend(text.as_bytes());
        }
        bytes
    }
}

fn is_key(key: &str) -> bool {
    let is_part = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
    };
    key.len() <= KEY_MAX && key.split('.').all(is_part)
}

impl Serialize for Metadata {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

impl<'de> Deserialize<'de> for Metadata {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Pairs;

        impl<'de> Visitor<'de> for Pairs {
            type Value = Metadata;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object of strings")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Metadata, A::Error> {
                let mut pairs = Vec::new();
                while let Some(pair) = map.next_entry::<String, String>()? {
                    pairs.push(pair);
                }
                Metadata::new(pairs).map_err(A::Error::custom)
            }
        }

        deserializer.deserialize_map(Pairs)
    }
}

#[cfg(test)]
mod tests {
    use mu_config::stream::StreamName;
    use proptest::prelude::*;

    use super::*;

    fn of(pairs: &[(&str, &str)]) -> Result<Metadata, MetadataError> {
        Metadata::new(
            pairs
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned())),
        )
    }

    #[test]
    fn the_edges_of_a_key() {
        let longest = "k".repeat(KEY_MAX);
        for key in ["a", "x.a", "a-b_c.0", longest.as_str()] {
            assert!(of(&[(key, "v")]).is_ok(), "{key}");
        }
        let too_long = "k".repeat(KEY_MAX + 1);
        for key in [
            "", ".", "a.", ".a", "a..b", "A", "a b", "é", "a/b", &too_long,
        ] {
            assert!(
                matches!(of(&[(key, "v")]), Err(MetadataError::Key(_))),
                "{key}"
            );
        }
    }

    #[test]
    fn the_edges_of_the_size() {
        let largest = "v".repeat(BYTES_MAX - "x.a".len());
        assert!(of(&[("x.a", &largest)]).is_ok());
        let error = of(&[("x.a", &format!("{largest}v"))]).unwrap_err();
        assert_eq!(error, MetadataError::Size(BYTES_MAX + 1));
        assert!(!error.to_string().contains("vv"), "{error}");
    }

    #[test]
    fn an_unknown_key_with_the_prefix_of_mu() {
        let metadata = of(&[("mu.later", "x")]).unwrap();
        assert_eq!(
            metadata.iter().collect::<Vec<_>>(),
            [("mu.later", "x")],
            "the key stays"
        );
        assert_eq!(metadata.streams(Streams::main()), Streams::main());
    }

    #[test]
    fn a_key_two_times() {
        let error = of(&[("x.a", "secret"), ("x.a", "other")]).unwrap_err();
        assert_eq!(error, MetadataError::Repeated("x.a".to_owned()));
        let table = serde::de::value::MapDeserializer::<_, serde::de::value::Error>::new(
            [("x.a", "secret"), ("x.a", "other")].into_iter(),
        );
        let error = Metadata::deserialize(table).unwrap_err().to_string();
        assert!(
            error.contains("x.a") && !error.contains("secret") && !error.contains("other"),
            "{error}"
        );
    }

    #[test]
    fn the_metadata_of_old_streams() {
        let pages = Streams::new([StreamName::new("pages").unwrap()]).unwrap();
        let reply = Metadata::of_old_streams(&Streams::player_names());
        assert_eq!(
            reply.iter().collect::<Vec<_>>(),
            [("mu.reply", "player_names")]
        );
        assert_eq!(reply.streams(pages.clone()), Streams::player_names());
        for streams in [Streams::main(), pages] {
            let metadata = Metadata::of_old_streams(&streams);
            assert!(metadata.is_empty());
            assert_eq!(metadata.streams(streams.clone()), streams);
        }
        // A later build can answer with another list.
        let other = of(&[("mu.reply", "rooms")]).unwrap();
        assert_eq!(other.streams(Streams::player_names()), Streams::main());
    }

    fn tables() -> impl Strategy<Value = BTreeMap<String, String>> {
        prop::collection::btree_map("[ab](\\.[ab])?", "[ab.]{0,3}", 0..3)
    }

    proptest! {
        #[test]
        fn each_table_has_its_own_bytes(one in tables(), other in tables()) {
            let bytes = |table: &BTreeMap<String, String>| {
                Metadata::new(table.clone()).unwrap().hashed()
            };
            prop_assert_eq!(bytes(&one) == bytes(&other), one == other);
        }
    }
}
