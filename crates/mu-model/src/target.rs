//! The target of each bound editor: where a send key in it sends its text.

use std::collections::BTreeMap;

use mu_config::layout::{BlockKind, BlockName, Group};

use crate::WorldId;
use crate::state::{State, tab_lead};

/// Where the text of a bound editor goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// No line of the layout places the output of the binding with `group = "player"`.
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
        let mut names: Vec<String> = self
            .persons
            .iter()
            .map(|name| name.to_lowercase())
            .collect();
        names.sort_unstable();
        names
    }
}

impl PartialEq for Conversation {
    fn eq(&self, other: &Self) -> bool {
        self.world == other.world && self.folded() == other.folded()
    }
}

impl Eq for Conversation {}

impl State {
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
            // A shared pane can hold the tab of a stream, which names no person.
            Some((persons, world, tab)) if !persons.is_empty() => world
                .or_else(|| self.focused())
                .map_or(Target::Missing, |world| {
                    Target::Conversation(Conversation {
                        world,
                        persons: persons.to_vec(),
                        tab,
                    })
                }),
            _ => Target::All,
        }
    }
}
