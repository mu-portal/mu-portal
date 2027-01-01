//! The commands of the tabs: a step to the next tab or to the one before, a tab to show, and a reply
//! to the persons of the tab in front.

use mu_config::layout::{BlockKind, BlockName, Group};

use crate::WorldId;
use crate::edge::{Command, Level, PaneKey, Seen, SendMode, StatePart, TabId};
use crate::key::key_of;
use crate::layouts::collect_stacks;
use crate::state::State;
use crate::texts::{
    all_in_front, bad_page_form, no_block_to_step, no_page_form, no_persons, no_tabs,
    persons_panes, reply_without_text, step_behind, step_without_tabs, tab_world_gone,
};

impl State {
    /// Whether another block is in front of the block `name` in its stack.
    fn is_behind(&self, name: &BlockName) -> bool {
        let mut stacks = Vec::new();
        collect_stacks(self.layout().tree(), &mut stacks);
        stacks.iter().any(|stack| {
            stack.iter().any(|block| block.name == *name)
                && self.layouts.front_of(stack).map(|block| &block.name) != Some(name)
        })
    }

    /// The output blocks on the screen whose table has a group, each in front of its pane, in the
    /// order of the lines of the plan, with their groups.
    fn grouped_blocks(&self) -> Vec<(BlockName, Group)> {
        let layout = self.layout();
        layout
            .steps()
            .iter()
            .filter(|step| step.kind == BlockKind::Output && !self.is_behind(&step.name))
            .filter_map(|step| {
                let group = layout.table(&step.name).group?;
                Some((step.name.clone(), group))
            })
            .collect()
    }

    /// The output that the layout binds the editor of `seen` to.
    fn bound_output(&self, seen: &Seen) -> Option<&BlockName> {
        let editor = seen.editor.as_ref()?;
        self.layout().editors().get(editor)
    }

    /// The outputs whose tab in front `/pane-tab-send` can take: the output of a bound editor,
    /// also behind another block, or else each pane of persons on the screen.
    fn reply_panes(&self, seen: &Seen) -> Vec<BlockName> {
        let Some(output) = self.bound_output(seen) else {
            return self
                .grouped_blocks()
                .into_iter()
                .filter(|(_, group)| *group == Group::Player)
                .map(|(block, _)| block)
                .collect();
        };
        let layout = self.layout();
        let placed = layout.steps().iter().any(|step| step.name == *output);
        let persons = placed && layout.table(output).group == Some(Group::Player);
        persons.then(|| output.clone()).into_iter().collect()
    }

    /// The block whose tabs the step `entry` takes. With `name`, it is the block of that name. With
    /// none, it is the output of a bound editor, or else the block of [`Seen::scroll`]. If none of
    /// them has tabs, it is the first block with tabs, in the order of the lines of the plan.
    ///
    /// # Errors
    ///
    /// The text of a warning for a name that no block of the layout has, for a block behind another
    /// one, for a block with no group and, with no name, for a screen with no tabs.
    fn step_block(
        &self,
        seen: &Seen,
        name: Option<&str>,
        entry: &str,
    ) -> Result<BlockName, String> {
        let grouped = self.grouped_blocks();
        let has_tabs = |name: &BlockName| grouped.iter().any(|(block, _)| block == name);
        let Some(text) = name else {
            let bound = self.bound_output(seen).filter(|block| has_tabs(block));
            let scrolled = seen.scroll.as_ref().filter(|block| has_tabs(block));
            return bound
                .or(scrolled)
                .or_else(|| grouped.first().map(|(block, _)| block))
                .cloned()
                .ok_or_else(|| no_tabs(entry));
        };
        let named = BlockName::new(text)
            .ok()
            .filter(|name| self.layout().steps().iter().any(|step| step.name == *name))
            .ok_or_else(|| no_block_to_step(text, entry))?;
        if has_tabs(&named) {
            Ok(named)
        } else if self.is_behind(&named) {
            Err(step_behind(text, entry))
        } else {
            Err(step_without_tabs(text, entry))
        }
    }

    /// The key of the pane of the block `block` on the screen.
    pub(crate) fn screen_key(&self, block: &BlockName) -> PaneKey {
        key_of(self.layout(), self.focused(), block)
    }

    /// The tab in front of the pane of the block `block` on the screen, or none for a pane with no
    /// tabs yet.
    pub(crate) fn front_tab(&self, block: &BlockName) -> Option<TabId> {
        self.tabs
            .get(&self.screen_key(block))
            .map(super::state::tabs::PaneTabs::front)
    }

    /// Whether each pane that `command` acts on, and each pane that `seen` names, has the tab in
    /// front that the client showed. A pane with tabs that `seen` does not name is a mismatch, so
    /// a `seen` from before the first line of a pane acts on no tab. A pane with no line yet has
    /// no tabs, and matches a `seen` that does not name it.
    pub(crate) fn has_its_tabs(&self, seen: &Seen, command: &Command) -> bool {
        let acted: Vec<BlockName> = match command {
            // A step with no block goes on to its warning.
            Command::TabNext(name) => self
                .step_block(seen, name.as_deref(), "pane-tab-next")
                .into_iter()
                .collect(),
            Command::TabPrev(name) => self
                .step_block(seen, name.as_deref(), "pane-tab-prev")
                .into_iter()
                .collect(),
            Command::TabFront(front) => vec![front.block.clone()],
            Command::TabSend(_) => self.reply_panes(seen),
            _ => Vec::new(),
        };
        let named = seen.tabs.iter().map(|shown| &shown.block);
        acted.iter().chain(named).all(|block| {
            let shown = seen.tabs.iter().find(|shown| shown.block == *block);
            self.front_tab(block) == shown.map(|shown| shown.tab)
        })
    }

    /// Shows the next tab of the block that [`Self::step_block`] gives for `seen`, `name` and
    /// `entry`, or with `forward` off the tab before.
    pub(crate) fn tab_step(&mut self, seen: &Seen, name: Option<&str>, entry: &str, forward: bool) {
        let block = match self.step_block(seen, name, entry) {
            Ok(block) => block,
            Err(warning) => {
                self.hint(Level::Warning, &warning);
                return;
            }
        };
        let key = self.screen_key(&block);
        let all = self.pane_at(&key);
        self.tabs.of(&key, all).step(forward);
        self.outbox.mark(StatePart::Pane(all));
    }

    /// Shows the tab `tab` of the pane of the block `block`.
    pub(crate) fn tab_front(&mut self, block: &BlockName, tab: TabId) {
        let key = self.screen_key(block);
        let Some(all) = self.panes.id(&key) else {
            return;
        };
        if self.tabs.get_mut(&key).is_some_and(|tabs| tabs.show(tab)) {
            self.outbox.mark(StatePart::Pane(all));
        }
    }

    /// The world and the line of a reply with `text` to the persons of the tab in front of the
    /// pane that [`Self::reply_panes`] gives for `seen`.
    ///
    /// # Errors
    ///
    /// The text of a warning for an empty text, for no pane of persons or for two of them, for the
    /// tab `all` or a tab with no person in front, for no world, for a world that is not in the
    /// list, and for a world with no page form or with one that breaks a rule.
    pub(crate) fn reply_check(&self, seen: &Seen, text: &str) -> Result<(WorldId, String), String> {
        if text.trim().is_empty() {
            return Err(reply_without_text());
        }
        let panes = self.reply_panes(seen);
        let [block] = panes.as_slice() else {
            return Err(persons_panes(&panes));
        };
        let tabs = self.tabs.get(&self.screen_key(block));
        let Some((persons, world)) = tabs
            .filter(|tabs| tabs.front_key().is_some())
            .map(super::state::tabs::PaneTabs::front_persons)
        else {
            return Err(all_in_front());
        };
        // A shared pane takes its group from the layout of the current world, so its tab in
        // front can be the tab of a stream.
        if persons.is_empty() {
            return Err(no_persons());
        }
        let world = world
            .or_else(|| self.focused())
            .ok_or_else(|| crate::texts::no_world("/pane-tab-send sent nothing"))?;
        let line = self.page_line(world, persons, text, "/pane-tab-send")?;
        Ok((world, line))
    }

    /// The line that pages `text` to `names` in the world `world`, by the page form of that world.
    ///
    /// # Errors
    ///
    /// The text of a warning of `by` for a world that does not show, and for one with no page form
    /// or with one that breaks a rule.
    pub(crate) fn page_line<S: AsRef<str>>(
        &self,
        world: WorldId,
        names: &[S],
        text: &str,
        by: &str,
    ) -> Result<String, String> {
        // The tab of a world stays after the world leaves the list.
        let index = self
            .session
            .find_shown(world)
            .ok_or_else(|| tab_world_gone(self.session.name_of(world).unwrap_or_default(), by))?;
        let of_world = self.session.at(index);
        let name = of_world.name();
        let form = of_world
            .reply()
            .map_err(|reason| bad_page_form(name, reason, by))?;
        form.write(names, text)
            .ok_or_else(|| no_page_form(name, by))
    }

    /// Sends a reply with `text` to the persons of the tab in front, as a typed line of the world
    /// of the tab. A reply that cannot go gives a warning.
    pub(crate) fn tab_send(&mut self, seen: &Seen, text: &str) {
        let sent = self.reply_check(seen, text).and_then(|(world, line)| {
            // A page of a bound editor comes back to its conversation.
            let origin = self.bound_editor(seen).map(|(editor, target)| {
                let mut origin = self.origin(editor, &target, "");
                text.clone_into(&mut origin.page);
                origin
            });
            self.send_typed(Some(world), &line, SendMode::Whole, origin.as_ref())
        });
        if let Err(reason) = sent {
            self.hint(Level::Warning, &reason);
        }
    }
}
