//! The dictionary of the entry names. An entry name is a noun of the group of the entry, then a
//! verb, then an optional detail, joined with `-`. A number at the end of a name is a detail.

use crate::registry::Group;

/// The nouns of each group. A noun can be more than one word, such as `search-quote`, and each
/// noun belongs to one group.
pub const NOUNS: &[(Group, &[&str])] = &[
    (Group::Editor, &["editor", "draft"]),
    (Group::Completion, &["completion"]),
    (Group::History, &["history"]),
    (Group::Scroll, &["scroll"]),
    (Group::Search, &["search", "search-quote"]),
    (Group::Worlds, &["world", "players"]),
    (Group::Blocks, &["block", "pane", "pane-tab", "output"]),
    (Group::Layouts, &["layout", "plan", "quiet"]),
    (Group::Arrange, &["arrange"]),
    (Group::Modal, &["modal"]),
    (
        Group::Client,
        &["alert", "leader", "help", "commands", "client"],
    ),
];

/// The verbs. The word after the noun of a name is one of them.
pub const VERBS: &[&str] = &[
    "send",
    "newline",
    "join",
    "delete",
    "undo",
    "redo",
    "next",
    "prev",
    "accept",
    "menu",
    "search",
    "page",
    "up",
    "down",
    "top",
    "bottom",
    "open",
    "kind",
    "older",
    "newer",
    "mark",
    "range",
    "preview",
    "switch",
    "connect",
    "disconnect",
    "refresh",
    "place",
    "hide",
    "size",
    "set",
    "use",
    "save",
    "list",
    "show",
    "omit",
    "insert",
    "edit",
    "forget",
    "rename",
    "start",
    "cancel",
    "pick",
    "above",
    "below",
    "left",
    "right",
    "stack",
    "grow",
    "shrink",
    "add",
    "close",
    "run",
    "erase",
    "toggle",
    "quit",
    "dismiss",
];

/// The faults of `entries`, each a group and an entry name, against the dictionary: one line for
/// each noun of two groups, and one line for each name that does not follow the dictionary. The
/// line of a name names it, and the line of a noun of another group also names that group. No
/// line means that each name follows the dictionary.
#[must_use]
pub fn check(entries: &[(Group, &str)]) -> Vec<String> {
    let mut faults: Vec<String> = Vec::new();
    for (place, (group, nouns)) in NOUNS.iter().enumerate() {
        for noun in *nouns {
            for (other, _) in NOUNS[place + 1..]
                .iter()
                .filter(|(_, others)| others.contains(noun))
            {
                faults.push(format!(
                    "the noun {noun} is in the groups {} and {}",
                    group.heading(),
                    other.heading()
                ));
            }
        }
    }
    faults.extend(
        entries
            .iter()
            .filter_map(|(group, name)| fault_of(*group, name)),
    );
    faults
}

/// The fault of the entry `name` of `group`, if its name does not follow the dictionary.
fn fault_of(group: Group, name: &str) -> Option<String> {
    let Some((owner, noun, rest)) = noun_of(name) else {
        return Some(if NOUNS.iter().any(|(_, nouns)| nouns.contains(&name)) {
            format!("{name}: the name is a noun with no verb")
        } else {
            format!("{name}: no noun of the dictionary starts the name")
        });
    };
    if owner != group {
        return Some(format!(
            "{name}: the noun {noun} belongs to the group {}, not {}",
            owner.heading(),
            group.heading()
        ));
    }
    let verb = rest.split('-').next().unwrap_or_default();
    (!VERBS.contains(&verb)).then(|| format!("{name}: {verb} is no verb of the dictionary"))
}

/// The longest noun that starts `name` and is followed by `-`, with its group and the rest of
/// the name after the `-`.
fn noun_of(name: &str) -> Option<(Group, &'static str, &str)> {
    NOUNS
        .iter()
        .flat_map(|(group, nouns)| nouns.iter().map(move |noun| (*group, *noun)))
        .filter_map(|(group, noun)| {
            let rest = name.strip_prefix(noun)?.strip_prefix('-')?;
            Some((group, noun, rest))
        })
        .max_by_key(|(_, noun, _)| noun.len())
}
