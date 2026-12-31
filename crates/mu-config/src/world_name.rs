//! The name of a world: one character on one game.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::layout::BuiltIn;
use crate::names::{LayoutName, NameError, SurfaceName};
#[cfg(doc)]
use crate::stream::Patterns;
use crate::stream::{PATTERNS_MAX, split_list};

/// The name `<game>/<character>` of a world.
///
/// Each part holds only `a` to `z`, digits and hyphens, and starts with a letter.
/// Names sort by their game part and then by their character part.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WorldName {
    text: String,
    slash: usize,
}

/// The error for a text that is not a world name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadWorldName {
    text: String,
}

impl fmt::Display for BadWorldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a world name of the form <game>/<character>: each part {PART_RULE}",
            self.text
        )
    }
}

impl std::error::Error for BadWorldName {}

impl WorldName {
    /// The game part, before the slash.
    #[must_use]
    pub fn game(&self) -> &str {
        &self.text[..self.slash]
    }

    /// The character part, after the slash.
    #[must_use]
    pub fn character(&self) -> &str {
        &self.text[self.slash + 1..]
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// The rule of one part of a world name, as the end of a sentence.
pub const PART_RULE: &str =
    "holds 1 to 64 characters of a-z, 0-9 and '-', and starts with a letter";

/// The most characters of one part of a world name.
pub const PART_MAX: usize = 64;

/// Whether `part` is one part of a world name. [`PART_RULE`] states the rule.
#[must_use]
pub fn is_part(part: &str) -> bool {
    let mut chars = part.chars();
    // Each character is one byte, so the count of the bytes is the count of the characters.
    part.len() <= PART_MAX
        && chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl FromStr for WorldName {
    type Err = BadWorldName;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || BadWorldName {
            text: text.to_owned(),
        };
        let (game, character) = text.split_once('/').ok_or_else(bad)?;
        if !is_part(game) || !is_part(character) {
            return Err(bad());
        }
        Ok(Self {
            text: text.to_owned(),
            slash: game.len(),
        })
    }
}

impl fmt::Display for WorldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Ord for WorldName {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.game(), self.character()).cmp(&(other.game(), other.character()))
    }
}

impl PartialOrd for WorldName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The key of one entry of `[world-layouts]`: a world, or every world of a game.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WorldKey {
    /// One world.
    World(WorldName),
    /// Each world of the game of this name.
    Game(GameName),
}

/// The name of a game: the first part of a world name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GameName(String);

impl GameName {
    /// Checks `text`, which is a name if it follows [`PART_RULE`].
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        is_part(text).then(|| Self(text.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The most characters of a world key: two parts of a world name and the `/`. Each key holds
/// it, because each part holds [`PART_MAX`].
pub const WORLD_KEY_MAX: usize = 2 * PART_MAX + 1;

impl WorldKey {
    /// The key as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::World(world) => world.as_str(),
            Self::Game(game) => game.as_str(),
        }
    }
}

/// The error for a text that is not a world key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadWorldKey {
    text: String,
}

impl fmt::Display for BadWorldKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a world name of the form <game>/<character>, and not the name of a game: each part {PART_RULE}",
            self.text
        )
    }
}

impl std::error::Error for BadWorldKey {}

impl FromStr for WorldKey {
    type Err = BadWorldKey;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || BadWorldKey {
            text: text.to_owned(),
        };
        if let Some(game) = GameName::new(text) {
            return Ok(Self::Game(game));
        }
        text.parse().map(Self::World).map_err(|_| bad())
    }
}

impl fmt::Display for WorldKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One pattern of a list of worlds: a glob with `*` and `?` that matches the whole name of a
/// world. `*` also matches the `/`.
#[derive(Clone, Debug)]
pub struct WorldPattern {
    text: String,
    glob: wildmatch::WildMatch,
}

impl PartialEq for WorldPattern {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for WorldPattern {}

// The texts of the errors below name these limits.
const _: () = assert!(WORLD_KEY_MAX == 129 && PATTERNS_MAX == 32);

impl WorldPattern {
    /// Reads a pattern, after it turns each upper-case letter to lower case.
    ///
    /// # Errors
    ///
    /// The reason that `text` is no pattern of a world.
    pub fn new(text: &str) -> Result<Self, &'static str> {
        let glob = text.to_ascii_lowercase();
        if glob.is_empty() {
            return Err("a pattern is not empty");
        }
        if !glob.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-/*?".contains(&byte)
        }) {
            return Err("a world pattern holds only a-z, 0-9, '-', '/', '*' and '?'");
        }
        if glob.len() > WORLD_KEY_MAX {
            return Err("a world pattern has at most 129 characters");
        }
        if !glob.contains(['*', '?']) && glob.parse::<WorldName>().is_err() {
            return Err(
                "a world pattern with no * and no ? is a world name of the form <game>/<character>",
            );
        }
        Ok(Self {
            glob: wildmatch::WildMatch::new(&glob),
            text: glob,
        })
    }

    /// The pattern as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the pattern matches the whole name `world`.
    #[must_use]
    pub fn matches(&self, world: &str) -> bool {
        self.glob.matches(world)
    }
}

impl fmt::Display for WorldPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// A list of 1 to [`PATTERNS_MAX`] patterns of worlds. It matches a world if one of its
/// patterns does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldPatterns(Vec<WorldPattern>);

impl WorldPatterns {
    /// The list of the patterns `texts`, in order.
    ///
    /// # Errors
    ///
    /// The text that is wrong, which is empty for a list that is empty or too long, and the
    /// reason.
    pub fn new<S: AsRef<str>>(texts: &[S]) -> Result<Self, (String, &'static str)> {
        if texts.is_empty() {
            return Err((String::new(), "a list of worlds takes at least 1 pattern"));
        }
        if texts.len() > PATTERNS_MAX {
            return Err((String::new(), "a list holds at most 32 patterns"));
        }
        texts
            .iter()
            .map(|text| {
                let text = text.as_ref();
                WorldPattern::new(text).map_err(|reason| (text.to_owned(), reason))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// The list that a player types: patterns with spaces or commas between them, as the list
    /// of [`Patterns::read`].
    ///
    /// # Errors
    ///
    /// As [`WorldPatterns::new`].
    pub fn read(text: &str) -> Result<Self, (String, &'static str)> {
        Self::new(&split_list(text))
    }

    /// The list of the one pattern `*`, which matches every world.
    #[must_use]
    pub fn every() -> Self {
        Self(vec![WorldPattern {
            text: EVERY.to_owned(),
            glob: wildmatch::WildMatch::new(EVERY),
        }])
    }

    /// The patterns, in order.
    #[must_use]
    pub fn as_slice(&self) -> &[WorldPattern] {
        &self.0
    }

    /// The patterns as text, in order.
    #[must_use]
    pub fn to_texts(&self) -> Vec<String> {
        self.0.iter().map(|pattern| pattern.text.clone()).collect()
    }

    /// Whether one pattern matches the name `world`.
    #[must_use]
    pub fn matches(&self, world: &str) -> bool {
        self.0.iter().any(|pattern| pattern.matches(world))
    }

    /// Whether the list holds the pattern `*`, which matches every world.
    #[must_use]
    pub fn has_every(&self) -> bool {
        self.0.iter().any(|pattern| pattern.text == EVERY)
    }
}

impl fmt::Display for WorldPatterns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, pattern) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{pattern}")?;
        }
        Ok(())
    }
}

/// The pattern that matches every world.
const EVERY: &str = "*";

/// The word of a value of `worlds` for the list `["*"]`.
pub const WORLDS_ALL: &str = "all";

/// The word of a value of `worlds` that removes the field, so the output follows the current
/// world.
pub const WORLDS_CURRENT: &str = "current";

/// The change of the field `worlds` that a player types: `all` is the list `["*"]`, `current`
/// is none, which removes the field, and any other text is a list of patterns.
///
/// # Errors
///
/// For an empty text, an empty word and the reason. Else as [`WorldPatterns::read`].
pub fn worlds_value(text: &str) -> Result<Option<WorldPatterns>, (String, &'static str)> {
    match text.trim() {
        "" => Err((
            String::new(),
            "the value of worlds is a list of world patterns, `all` or `current`",
        )),
        WORLDS_ALL => Ok(Some(WorldPatterns::every())),
        WORLDS_CURRENT => Ok(None),
        text => WorldPatterns::read(text).map(Some),
    }
}

/// What gives the layout of a world: an entry of `[world-layouts]`, or the field `layout`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    /// The entry of this key.
    Entry(WorldKey),
    /// The field `layout`.
    Default,
}

/// The choice of the layout of `world`: the entry of its world name, then the entry of its game,
/// then the field `layout`. No world gives the field `layout`.
#[must_use]
pub fn layout_for<V>(world: Option<&WorldName>, entries: &BTreeMap<String, V>) -> Choice {
    let Some(world) = world else {
        return Choice::Default;
    };
    if entries.contains_key(world.as_str()) {
        Choice::Entry(WorldKey::World(world.clone()))
    } else if entries.contains_key(world.game()) {
        Choice::Entry(WorldKey::Game(GameName(world.game().to_owned())))
    } else {
        Choice::Default
    }
}

/// Where a save of a layout goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveTarget {
    /// The layout is a layout of the player, and the save replaces it. No choice changes.
    Same(LayoutName),
    /// The layout is built in, so the save writes a new layout with this name, and the choice
    /// in use then names it.
    New(LayoutName),
}

impl SaveTarget {
    /// The name of the layout that the save writes.
    #[must_use]
    pub const fn name(&self) -> &LayoutName {
        match self {
            Self::Same(name) | Self::New(name) => name,
        }
    }
}

/// The first part of the name of a layout that the surface named `surface` of the device named
/// `device` makes from a built-in one. It can be longer than the name of a layout.
#[must_use]
pub fn base_name(device: &str, surface: &str) -> String {
    if surface == SurfaceName::DEFAULT {
        device.to_owned()
    } else {
        format!("{device}-{surface}")
    }
}

/// Where a save of the layout `layout` goes, for the base name `base` and the choice in use, as
/// [`base_name`] gives it for a surface, and as the name of the device is it for a device. A layout
/// of the player keeps its name. A built-in layout gives a new layout: with the base name for the
/// field `layout`, and with the base name, `.` and the key with `.` in place of `/` for an entry.
///
/// # Errors
///
/// A [`NameError`] for a name that is no good name of a layout file: a name of more than 64
/// characters, the name of a built-in layout, `.` or `..`.
pub fn save_target(choice: &Choice, layout: &str, base: &str) -> Result<SaveTarget, NameError> {
    if BuiltIn::named(layout).is_none() {
        return LayoutName::new(layout).map(SaveTarget::Same);
    }
    let name = match choice {
        Choice::Default => base.to_owned(),
        Choice::Entry(key) => format!("{base}.{}", key.as_str().replace('/', ".")),
    };
    LayoutName::new(&name).map(SaveTarget::New)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn ids_outside_the_rule() {
        for text in [
            "-alpha/aria",
            "alpha",
            "alpha/b/c",
            "alpha/",
            "1alpha/aria",
            "alpha/arïa",
            "Alpha/aria",
            "alpha/a_b",
        ] {
            assert!(text.parse::<WorldName>().is_err(), "{text:?} is refused");
        }
    }

    #[test]
    fn ids_inside_the_rule() {
        for text in ["alpha/aria", "alpha-2/bea", "a/b-9"] {
            let world: WorldName = text.parse().expect("the name parses");
            assert_eq!(world.to_string(), text);
        }
    }

    #[test]
    fn names_sort_by_game_then_character() {
        let mut worlds: Vec<WorldName> = ["alpha-2/cy", "alpha/bea", "alpha/aria"]
            .iter()
            .map(|text| text.parse().unwrap())
            .collect();
        worlds.sort();
        let sorted: Vec<&str> = worlds.iter().map(WorldName::as_str).collect();
        assert_eq!(sorted, ["alpha/aria", "alpha/bea", "alpha-2/cy"]);
    }

    const PART: &str = "[a-z][a-z0-9-]{0,12}";

    /// A world name, or a text of the allowed characters with at least one wildcard.
    fn world_pattern() -> impl Strategy<Value = String> {
        prop_oneof![
            (PART, PART).prop_map(|(game, character)| format!("{game}/{character}")),
            "[a-z0-9/-]{0,10}[*?][a-z0-9/*?-]{0,10}",
        ]
    }

    proptest! {
        #[test]
        fn world_name_round_trip(game in PART, character in PART) {
            let text = format!("{game}/{character}");
            let world: WorldName = text.parse().unwrap();
            prop_assert_eq!(world.to_string(), text);
            prop_assert_eq!(world.game(), game.as_str());
            prop_assert_eq!(world.character(), character.as_str());
        }

        #[test]
        fn world_patterns_round_trip(texts in prop::collection::vec(world_pattern(), 1..=32)) {
            let list = WorldPatterns::new(&texts).unwrap();
            prop_assert_eq!(&list.to_texts(), &texts);
            for text in &texts {
                if text.parse::<WorldName>().is_ok() {
                    prop_assert!(list.as_slice().iter().any(|pattern| pattern.matches(text)));
                }
            }
        }

        #[test]
        fn world_name_refuses_a_foreign_char(
            game in PART,
            character in PART,
            foreign in any::<char>().prop_filter("outside the rule", |c| {
                !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
            }),
            at in any::<prop::sample::Index>(),
        ) {
            let mut text: Vec<char> = format!("{game}/{character}").chars().collect();
            let index = at.index(text.len() + 1);
            text.insert(index, foreign);
            let text: String = text.into_iter().collect();
            prop_assert!(text.parse::<WorldName>().is_err(), "{:?} is refused", text);
        }
    }
}
