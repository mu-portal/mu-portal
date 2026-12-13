//! The names of the players that the events of a world gave.

use std::collections::VecDeque;

use mu_config::{NameList, PlayerName, is_name_space};

/// The most names that the client keeps for one world.
const MOST_NAMES: usize = 1000;

/// One name of a list of names.
#[derive(Clone, Debug)]
struct Known {
    name: PlayerName,
    /// The text that two names share if they differ only in case.
    key: String,
    /// Whether a line of the game gave the spelling of the name.
    of_game: bool,
    /// Whether the user met the player: a page, a whisper or a typed line. A list of the game
    /// alone does not count.
    met: bool,
}

/// The names of the players of one world: the met names first, then the names that only a list
/// gave, each rank with the newest first. No two differ only in case.
#[derive(Clone, Debug, Default)]
pub(crate) struct KnownNames(VecDeque<Known>);

impl KnownNames {
    /// Takes the `names` of one event, in their order, so the last one is the first of the list.
    /// The event is the line `typed` of the user, or a line of the game. If only spaces split the
    /// list of a typed line, and its words together are a name that `self` holds, they are that one
    /// name. A text that is no name is left out.
    pub(crate) fn take(&mut self, names: &[String], typed: Option<&str>) {
        if names.is_empty() {
            return;
        }
        let of_game = typed.is_none();
        if let Some(name) = typed.and_then(as_one_name)
            && self.place(&name.key()).is_some()
        {
            self.add(name, of_game);
            return;
        }
        for name in names.iter().filter_map(|name| PlayerName::new(name)) {
            self.add(name, of_game);
        }
    }

    /// Takes the names of the rows of a list of the game. A met name keeps its place.
    pub(crate) fn take_listed(&mut self, names: &[String]) {
        for name in names.iter().filter_map(|name| PlayerName::new(name)) {
            let key = name.key();
            let known = Known {
                name,
                key,
                of_game: true,
                met: false,
            };
            match self.place(&known.key) {
                Some(place) if self.0[place].met => {
                    self.0[place] = Known { met: true, ..known };
                }
                held => {
                    if let Some(place) = held {
                        self.0.remove(place);
                    }
                    let first = self.0.iter().position(|known| !known.met);
                    self.0.insert(first.unwrap_or(self.0.len()), known);
                }
            }
        }
        self.0.truncate(MOST_NAMES);
    }

    /// Puts the met `name` at the front. A name that a line of the game gave keeps its spelling
    /// until another line of the game gives it.
    fn add(&mut self, name: PlayerName, of_game: bool) {
        let key = name.key();
        let held = self.place(&key).and_then(|place| self.0.remove(place));
        let known = match held {
            Some(held) if held.of_game && !of_game => Known { met: true, ..held },
            _ => Known {
                name,
                key,
                of_game,
                met: true,
            },
        };
        self.0.push_front(known);
        self.0.truncate(MOST_NAMES);
    }

    fn place(&self, key: &str) -> Option<usize> {
        self.0.iter().position(|known| known.key == key)
    }

    /// Forgets each name.
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    /// The names that start with `word` in any case, in the order of the list, each with its key.
    pub(crate) fn starting_with(&self, word: &str) -> impl Iterator<Item = (&str, &str)> {
        let word = word.to_lowercase();
        self.0
            .iter()
            .filter(move |known| known.key.starts_with(&word))
            .map(|known| (known.name.as_str(), known.key.as_str()))
    }
}

/// The list of the typed `line` as one name. The first word of `line` is its command.
fn as_one_name(line: &str) -> Option<PlayerName> {
    let command = &line[..line.bytes().position(is_name_space)?];
    NameList::parse(line, &[command])?.as_one_name()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use proptest::prelude::*;

    use super::*;

    /// The names of one event, and its line if the user typed it.
    type Given<'a> = (&'a [&'a str], Option<&'a str>);

    /// A typed line whose list is not one name.
    const TYPED: Option<&str> = Some("page ,=hi");

    /// The names of a list after `events`.
    fn after(events: &[Given<'_>]) -> Vec<String> {
        let mut known = KnownNames::default();
        for (names, typed) in events {
            let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
            known.take(&names, *typed);
        }
        list(&known)
    }

    fn list(known: &KnownNames) -> Vec<String> {
        known
            .starting_with("")
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    #[test]
    fn the_newest_name_is_first() {
        assert_eq!(
            after(&[(&["Bob"], None), (&["Ann"], None), (&["Bob"], None)]),
            ["Bob", "Ann"]
        );
    }

    #[test]
    fn the_last_name_of_a_line_is_first() {
        assert_eq!(after(&[(&["Bob", "Ann"], TYPED)]), ["Ann", "Bob"]);
    }

    #[test]
    fn the_oldest_name_goes_at_1001() {
        let mut known = KnownNames::default();
        let mut take = |name: &str| {
            known.take(&[name.to_owned()], None);
            let held = list(&known);
            (held.len(), held.last().cloned().unwrap_or_default())
        };
        for n in 1..1000 {
            take(&format!("n{n}"));
        }
        assert_eq!(
            [take("n1000"), take("n1000"), take("n1001")],
            [(1000, "n1"), (1000, "n1"), (1000, "n2")]
                .map(|(count, last)| (count, last.to_owned()))
        );
    }

    #[test]
    fn the_spelling_of_the_game_stays() {
        let cases: [(&[Given<'_>], &str); 4] = [
            (&[(&["Bob"], None), (&["bob"], TYPED)], "Bob"),
            (&[(&["bob"], TYPED), (&["Bob"], None)], "Bob"),
            (&[(&["Bob"], None), (&["BOB"], None)], "BOB"),
            (&[(&["bob"], TYPED), (&["BOB"], TYPED)], "BOB"),
        ];
        for (events, spelling) in cases {
            assert_eq!(after(events), [spelling], "{events:?}");
        }
    }

    #[test]
    fn the_words_of_a_known_name() {
        let known: Given<'_> = (&["Jo Ann"], None);
        for (names, line, expected) in [
            (&["jo", "ann"][..], "page jo  ann = hi", &["Jo Ann"][..]),
            // The server leaves out the own character, here `ann`.
            (&["jo"], "page jo ann=hi", &["Jo Ann"]),
            (&["jo", "ann"], "page jo,ann=hi", &["ann", "jo", "Jo Ann"]),
            (
                &["jo", "ann"],
                "page \"jo\" ann=hi",
                &["ann", "jo", "Jo Ann"],
            ),
            (&[], "say jo ann=hi", &["Jo Ann"]),
        ] {
            assert_eq!(after(&[known, (names, Some(line))]), expected, "{line:?}");
        }
        let unknown: Given<'_> = (&["jo", "ann"], Some("page jo ann=hi"));
        assert_eq!(after(&[unknown]), ["ann", "jo"]);
    }

    /// Takes the `names` as rows of a list of the game.
    fn listed(known: &mut KnownNames, names: &[&str]) {
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        known.take_listed(&names);
    }

    fn met(known: &mut KnownNames, name: &str) {
        known.take(&[name.to_owned()], None);
    }

    #[test]
    fn a_met_name_ranks_before_a_later_list() {
        let mut known = KnownNames::default();
        met(&mut known, "Cid");
        listed(&mut known, &["Ann", "Bob"]);
        assert_eq!(list(&known), ["Cid", "Bob", "Ann"]);
    }

    #[test]
    fn a_listed_name_that_is_met_ranks_first() {
        let mut known = KnownNames::default();
        met(&mut known, "Cid");
        listed(&mut known, &["Ann", "Bob"]);
        met(&mut known, "Ann");
        assert_eq!(list(&known), ["Ann", "Cid", "Bob"]);
    }

    #[test]
    fn a_met_name_in_a_list_stays_met() {
        let mut known = KnownNames::default();
        met(&mut known, "Cid");
        met(&mut known, "Ann");
        listed(&mut known, &["Cid", "Bob"]);
        assert_eq!(list(&known), ["Ann", "Cid", "Bob"]);
    }

    #[test]
    fn the_oldest_listed_name_goes_at_1001() {
        let mut known = KnownNames::default();
        for n in 1..MOST_NAMES {
            met(&mut known, &format!("n{n}"));
        }
        listed(&mut known, &["Old"]);
        listed(&mut known, &["New"]);
        let names = list(&known);
        assert_eq!(
            (names.len(), names.last().map(String::as_str)),
            (MOST_NAMES, Some("New"))
        );
    }

    proptest! {
        #[test]
        fn known_names_are_unique_and_bounded(
            events in prop::collection::vec(
                (prop::collection::vec("[aAbBéÉ ,=\"]{0,3}|[a-c][a-z]{2}", 1..4), any::<bool>()),
                0..20,
            )
        ) {
            let mut known = KnownNames::default();
            for n in 10..MOST_NAMES {
                known.take(&[format!("n{n}")], None);
            }
            for (names, of_game) in &events {
                let typed = format!("page {}=hi", names.join(" "));
                known.take(names, (!of_game).then_some(typed.as_str()));
            }
            let names = list(&known);
            let keys: HashSet<String> = names.iter().map(|name| name.to_lowercase()).collect();
            prop_assert!(names.len() <= MOST_NAMES);
            prop_assert_eq!(keys.len(), names.len());
            prop_assert!(names.iter().all(|name| PlayerName::new(name).is_some()));
        }
    }
}
