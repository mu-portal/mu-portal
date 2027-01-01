//! The target of each bound editor: where a send key in it sends its text, and what it sends.

use std::collections::BTreeMap;

use mu_config::layout::{BlockKind, BlockName, Group};

use crate::WorldId;
use crate::edge::{Place, Seen, SendMode, TabKey, TabPart};
use crate::state::{State, tab_lead};
use crate::texts::{NO_NAME, NO_TARGET, TAB_CHANGED, no_world};

/// One line that a send key of a bound editor sends.
#[derive(Debug, PartialEq, Eq)]
enum BoundLine<'a> {
    /// A page command, which goes as typed.
    Typed(&'a str),
    /// A page of `text` for `names`.
    Page { names: Vec<&'a str>, text: &'a str },
}

/// What a returned page command starts with in an editor, so that it stays page text.
pub(crate) const AS_TEXT: &str = "/pane-tab-send ";

/// The names of the page command that the first line of `text` is: `p` or `page` in any case,
/// spaces, names and `=`.
pub(crate) fn page_command(text: &str) -> Option<&str> {
    let (word, rest) = text.split('\n').next()?.split_once(' ')?;
    let (names, _) = rest.split_once('=')?;
    let names = names.trim();
    let paged = word.eq_ignore_ascii_case("p") || word.eq_ignore_ascii_case("page");
    (paged && !names.is_empty()).then_some(names)
}

/// The names and the text of a new page that `text` starts: `<names>=<text>`, with a comma between
/// two names and with the `=` on the first line. A name that starts with `:` or `;` gives none,
/// because such a text is a pose that holds a `=`.
fn new_page(text: &str) -> Option<(Vec<&str>, &str)> {
    let (names, _) = text.split('\n').next()?.split_once('=')?;
    let rest = &text[names.len() + 1..];
    let names: Vec<&str> = names
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    let pose = names.iter().any(|name| name.starts_with([':', ';']));
    (!names.is_empty() && !pose && !rest.trim().is_empty()).then_some((names, rest))
}

/// The names that the typed `text` of an editor with `target` starts with, with the `=`: those
/// of a page command, or those of a new page. Any other text of a conversation starts with none.
fn typed_names<'a>(target: &Target, text: &'a str) -> &'a str {
    let starts = page_command(text).is_some() || !matches!(target, Target::Conversation(_));
    let names = starts.then(|| text.split_inclusive('=').next()).flatten();
    names.unwrap_or_default()
}

/// The lines of `text` that hold more than white space.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').filter(|line| !line.trim().is_empty())
}

/// The lines that a send key with `mode` sends for `text` in a bound editor with `target`. A text
/// of white space alone gives none.
///
/// # Errors
///
/// The text of a warning for no target, and with the tab `all` for a text that starts no page.
fn bound_lines<'a>(
    target: &'a Target,
    text: &'a str,
    mode: SendMode,
) -> Result<Vec<BoundLine<'a>>, String> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    if *target == Target::Missing {
        return Err(NO_TARGET.to_owned());
    }
    if let Some(names) = page_command(text) {
        return Ok(match mode {
            SendMode::Whole => vec![BoundLine::Typed(text)],
            SendMode::EachLine => {
                let mut rest = lines(text);
                let first = rest.next().map(BoundLine::Typed);
                let pages = rest.map(|text| BoundLine::Page {
                    names: vec![names],
                    text,
                });
                first.into_iter().chain(pages).collect()
            }
        });
    }
    // A text that starts with `//` is page text that starts with `/`.
    let text = text
        .strip_prefix('/')
        .filter(|rest| rest.starts_with('/'))
        .unwrap_or(text);
    let (names, text) = match target {
        Target::Conversation(conversation) => {
            let persons = conversation.persons.iter().map(String::as_str);
            // A text of several lines is no client command, so the start of a returned page
            // command is still there.
            let page = text
                .strip_prefix(AS_TEXT)
                .filter(|rest| page_command(rest).is_some());
            (persons.collect::<Vec<_>>(), page.unwrap_or(text))
        }
        Target::All | Target::Missing => new_page(text).ok_or_else(|| NO_NAME.to_owned())?,
    };
    let page = |text| BoundLine::Page {
        names: names.clone(),
        text,
    };
    Ok(match mode {
        SendMode::Whole => vec![page(text)],
        SendMode::EachLine => lines(text).map(page).collect(),
    })
}

/// Where the text of a bound editor goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// No line of the layout places the output of the binding with `group = "player"`, or the tab
    /// in front has no world or names no person.
    Missing,
    /// The tab `all` is in front of the output, or the output has no tab yet.
    All,
    /// The persons of the tab in front of the output.
    Conversation(Conversation),
}

/// The other persons of one tab, in their world. Two values are equal when they name the same
/// persons of the same world, in any order and any case.
#[derive(Clone, Debug)]
pub struct Conversation {
    /// The world of the tab.
    pub world: WorldId,
    /// The names, as the tab spells them.
    pub persons: Vec<String>,
    /// The name of the tab, as the title row shows it: the names joined with `+`, after the
    /// character of its world in a shared pane.
    pub tab: String,
}

impl Conversation {
    /// The name of a tab of several persons with the count of the others, such as `Jo+2`.
    #[must_use]
    pub fn short_tab(&self) -> String {
        let names = self.persons.join("+");
        let lead = self.tab.strip_suffix(&names).unwrap_or_default();
        let first = self.persons.first().map_or("", String::as_str);
        let others = self.persons.len().saturating_sub(1);
        format!("{lead}{first}+{others}")
    }

    /// The names in lower case and in sorted order.
    fn folded(&self) -> Vec<String> {
        mu_drafts::folded(&self.persons)
    }
}

impl Target {
    /// The world of the conversation, or `focus` for a target of no world.
    pub(crate) const fn world_or(&self, focus: Option<WorldId>) -> Option<WorldId> {
        match self {
            Self::Conversation(conversation) => Some(conversation.world),
            Self::All | Self::Missing => focus,
        }
    }

    /// The tab key of the text that a bound editor holds for this target. Two targets that are
    /// equal give one key, apart from the world, which the owner of the editor holds. An editor
    /// with no binding has no tab key.
    #[must_use]
    pub fn tab_key(&self) -> TabKey {
        let part = match self {
            // No stream has an empty name, so no other key takes this one.
            Self::Missing => TabPart::Stream(String::new()),
            Self::All => return persons_key(&[]),
            Self::Conversation(conversation) => return persons_key(&conversation.persons),
        };
        TabKey { world: None, part }
    }
}

/// The tab key of the text of a bound editor for the tab of `persons`, as
/// [`Target::tab_key`] gives it. No person is the tab `all`.
#[must_use]
pub fn persons_key(persons: &[String]) -> TabKey {
    TabKey {
        world: None,
        part: TabPart::Persons(mu_drafts::folded(persons)),
    }
}

impl PartialEq for Conversation {
    fn eq(&self, other: &Self) -> bool {
        self.world == other.world && self.folded() == other.folded()
    }
}

impl Eq for Conversation {}

/// A typed text for a call of `RecordTyped`, with the persons that a bound editor had it for.
#[derive(Debug)]
pub(crate) struct Typed {
    pub(crate) text: String,
    pub(crate) to: Option<Vec<String>>,
}

/// A text for a world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    /// The text that goes to the server.
    pub(crate) text: String,
    /// Where a person typed it, if a bound editor sent it.
    pub(crate) origin: Option<Origin>,
}

impl From<String> for Line {
    fn from(text: String) -> Self {
        Self { text, origin: None }
    }
}

/// The typed text of a line that a bound editor sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Origin {
    /// The editor and the target.
    pub(crate) place: Place,
    /// The number of the send, so the lines of one typed text come back as one text.
    pub(crate) press: u64,
    /// The names that the typed text started with, with the `=`.
    pub(crate) names: String,
    /// The page text of the line.
    pub(crate) page: String,
}

impl State {
    /// Sends what a send key with `mode` gives for `text` in the bound editor `editor` with
    /// `target`, of a client that showed `seen`. Nothing goes if one line of it cannot go.
    ///
    /// # Errors
    ///
    /// The text of a warning for a layout or a tab that is not the one that the client showed, and
    /// for a text that cannot go.
    pub(crate) fn bound_send(
        &mut self,
        seen: &Seen,
        editor: &BlockName,
        target: &Target,
        text: &str,
        mode: SendMode,
    ) -> Result<(), String> {
        if !self.shows_its_target(seen, editor) {
            return Err(TAB_CHANGED.to_owned());
        }
        let lines = bound_lines(target, text, mode)?;
        if lines.is_empty() {
            return Ok(());
        }
        let nowhere = "the line goes nowhere";
        let world = target.world_or(seen.focus);
        let world = world.ok_or_else(|| no_world(nowhere))?;
        let named = self
            .named(world)
            .filter(|_| self.session.find_shown(world).is_some())
            .ok_or_else(|| format!("{}, so {nowhere}", self.not_shown(world)))?;
        let head = typed_names(target, text);
        let origin = self.origin(editor, target, head);
        let texts = lines
            .into_iter()
            .map(|line| {
                let (text, page) = match line {
                    BoundLine::Typed(line) => {
                        let page = line.strip_prefix(head).unwrap_or(line);
                        (line.to_owned(), page)
                    }
                    BoundLine::Page { names, text } => {
                        (self.page_line(world, &names, text, "the editor")?, text)
                    }
                };
                let origin = Origin {
                    page: page.to_owned(),
                    ..origin.clone()
                };
                Ok(Line {
                    text,
                    origin: Some(origin),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.enter_history(Some(world), Some(target), text);
        self.deliver(&named, texts);
        Ok(())
    }

    /// Whether the layout and the tab that give the bound editor `editor` its target are still the
    /// ones of `seen`.
    pub(crate) fn shows_its_target(&self, seen: &Seen, editor: &BlockName) -> bool {
        self.layouts.has_id(self.focused_name(), seen.layout)
            && self.layout().editors().get(editor).is_some_and(|output| {
                let tab = seen.tabs.iter().find(|shown| shown.block == *output);
                self.front_tab(output) == tab.map(|shown| shown.tab)
            })
    }

    /// Where the next send of the bound editor `editor` with `target` was typed, with the names
    /// that its text started with and with no page text.
    pub(crate) fn origin(&mut self, editor: &BlockName, target: &Target, names: &str) -> Origin {
        Origin {
            place: Place {
                block: editor.clone(),
                tab: target.tab_key(),
            },
            press: self.session.next_press(),
            names: names.to_owned(),
            page: String::new(),
        }
    }

    /// The target of each editor of the layout on the screen that has a binding, by its block.
    pub(crate) fn targets(&self) -> BTreeMap<BlockName, Target> {
        let layout = self.layout();
        layout
            .editors()
            .iter()
            .filter(|(editor, _)| layout.holds(BlockKind::Editor, editor))
            .map(|(editor, output)| (editor.clone(), self.target_of(output)))
            .collect()
    }

    /// The target of an editor that the layout on the screen binds to `output`, also while
    /// another block hides the output.
    fn target_of(&self, output: &BlockName) -> Target {
        let layout = self.layout();
        let placed = layout.holds(BlockKind::Output, output)
            && layout.table(output).group == Some(Group::Player);
        if !placed {
            return Target::Missing;
        }
        let front = self
            .tabs
            .get(&self.screen_key(output))
            .filter(|tabs| tabs.front_key().is_some())
            .map(|tabs| {
                let (persons, world) = tabs.front_persons();
                let lead = |world| tab_lead(self.session.name_of(world));
                let front = tabs.infos(lead).into_iter().find(|info| info.front);
                (
                    persons,
                    world,
                    front.map_or_else(String::new, |info| info.name),
                )
            });
        match front {
            Some((persons, world, tab)) if !persons.is_empty() => world
                .or_else(|| self.focused())
                .map_or(Target::Missing, |world| {
                    Target::Conversation(Conversation {
                        world,
                        persons: persons.to_vec(),
                        tab,
                    })
                }),
            // A shared pane can hold the tab of a stream, which names no person.
            Some(_) => Target::Missing,
            None => Target::All,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{BoundLine, Conversation, Target, bound_lines, page_command};
    use crate::WorldId;
    use crate::edge::SendMode;

    fn target() -> impl Strategy<Value = Target> {
        let conversation = Target::Conversation(Conversation {
            world: WorldId::parse("01ARZ3NDEKTSV4RRFFQ69G5FAV").expect("an id"),
            persons: vec!["Bob".to_owned()],
            tab: "Bob".to_owned(),
        });
        prop_oneof![Just(Target::Missing), Just(Target::All), Just(conversation),]
    }

    proptest! {
        /// Each line goes by the page form, or is a page command as typed.
        #[test]
        fn each_bound_send_is_a_page(
            target in target(),
            text in "(p |page |//|:|;|Jo=|=|,| |\\n|[a-z]){0,8}",
            each in any::<bool>(),
        ) {
            let mode = if each { SendMode::EachLine } else { SendMode::Whole };
            for line in bound_lines(&target, &text, mode).unwrap_or_default() {
                match line {
                    BoundLine::Typed(line) => prop_assert!(page_command(line).is_some(), "{line}"),
                    BoundLine::Page { names, text } => {
                        prop_assert!(!names.is_empty() && !text.trim().is_empty());
                    }
                }
                prop_assert!(target != Target::Missing);
            }
        }
    }
}
