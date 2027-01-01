//! The target of each bound editor: where a send key in it sends its text.

use std::collections::BTreeMap;

use mu_config::layout::{BlockKind, BlockName, Group};

use crate::WorldId;
use crate::state::State;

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
}

impl Conversation {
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
            .map(super::state::tabs::PaneTabs::front_persons);
        match front {
            // A shared pane can hold the tab of a stream, which names no person.
            Some((persons, world)) if !persons.is_empty() => world
                .or_else(|| self.focused())
                .map_or(Target::Missing, |world| {
                    Target::Conversation(Conversation {
                        world,
                        persons: persons.to_vec(),
                    })
                }),
            _ => Target::All,
        }
    }
}
