//! The commands that change, choose or show the layout. A change shows on the screen at once, and an
//! effect saves it on the server. The choice of a layout goes to the server, and it shows with the
//! next configuration.

use mu_client::SurfaceId;
use mu_config::layout::{
    Block, BlockKind, BlockName, BuiltIn, Change, GROUP_NONE, Layout, LineRef, REWRITTEN, Step,
    TableChange, group_value, list_text, lost_notice,
};
use mu_config::stream::Patterns;
use mu_config::{Choice, LayoutName, SaveTarget, WorldKey, save_target, worlds_value};

use crate::edge::{EditId, EditKind, Level};
use crate::input::{Effect, NextLayout, SurfaceChoice};
use crate::state::State;
use crate::state::layout_writes::SaveFrom;
use crate::state::layout_writes::{Start, Write};
use crate::state::renames::{Rename, net};
use crate::state::session::World;

/// The change that the words after `<block>` of `/output-set <block> <field> <value>` give.
fn table_change(field: &str, value: &str) -> Result<TableChange, String> {
    let list = || Patterns::read(value).map_err(|(word, reason)| format!("{word}: {reason}"));
    match (field, value) {
        ("show", _) => Ok(TableChange {
            show: Some(list()?),
            ..TableChange::default()
        }),
        ("omit", _) => Ok(TableChange {
            omit: Some(list()?),
            ..TableChange::default()
        }),
        ("worlds", _) => Ok(TableChange {
            worlds: Some(worlds_value(value).map_err(|(word, reason)| {
                if word.is_empty() {
                    reason.to_owned()
                } else {
                    format!("{word}: {reason}")
                }
            })?),
            ..TableChange::default()
        }),
        ("group", _) => Ok(TableChange {
            group: Some(group_value(value).map_err(|(word, reason)| {
                if word.is_empty() {
                    reason.to_owned()
                } else {
                    format!("{word}: {reason}")
                }
            })?),
            ..TableChange::default()
        }),
        _ => Err("give show, omit, worlds or group".to_owned()),
    }
}

impl State {
    /// The renames that a save of the layout on the screen carries: those that no write holds yet.
    fn renames_to_save(&self) -> SaveFrom {
        let started_from = self.layouts.name_of(self.focused_name()).to_owned();
        let ahead = self.layouts.ahead(&started_from);
        let held = self.writes.renames_of(&started_from).min(ahead.len());
        let renames = ahead[held..].to_vec();
        SaveFrom::new(started_from, renames)
    }

    /// Puts `layout` on the screen under the new name `name`, and saves it. The choice in use then
    /// names it.
    fn save_as(&mut self, name: &LayoutName, layout: Layout) {
        let Some(surface) = self.choosing_surface() else {
            return;
        };
        let then = Some(SurfaceChoice {
            surface,
            choice: self.choice(),
        });
        let shown = self.layouts.name_of(self.focused_name()) == name.as_str();
        let from = self.renames_to_save();
        let renames = from.renames().to_vec();
        self.writes
            .save(name.clone(), layout.clone(), then, shown, from);
        let name = name.as_str().to_owned();
        // The world leaves its layout, so the core keeps the version that its panes followed.
        let left = self.layouts.name_of(self.focused_name()).to_owned();
        for owner in self.owners_of(&left) {
            self.layouts.follow_first(&owner, &left);
        }
        // Each entry with this name gets the layout, because the next save of one of them names
        // the version of this one. Only a save under the name on the screen swaps their
        // panes here.
        if shown {
            self.save_to_worlds(&name, &layout, &renames);
        } else {
            self.layouts.show_saved(&name, &layout);
        }
        let world = self.session.focused().map(World::name);
        self.layouts.show_as(world, name, layout.clone());
        self.layouts.save_in_edit(layout);
        self.send_write();
    }

    /// Sends the next write of a layout to the server, unless one is there.
    pub(crate) fn send_write(&mut self) {
        let Some(write) = self.writes.release() else {
            return;
        };
        let effect = match write {
            Write::Save(save) => Effect::SaveLayout {
                started_from: save.from().started_from().to_owned(),
                renames: net(save.from().renames()),
                name: save.name().to_owned(),
                plan: save.layout().file(),
                // The version of the last save of this layout is known only now.
                base: match save.start() {
                    Start::Shown => self.layouts.version_of(save.name()).cloned(),
                    Start::New { replaces } => replaces.clone(),
                },
                then: save.then().cloned(),
            },
            Write::Use { name, choice } => Effect::UseLayout {
                name: name.clone(),
                choice: choice.clone(),
            },
        };
        self.outbox.effect(effect);
    }

    /// The surface whose settings take a choice of a layout. A client with no surface has none, and
    /// a warning says why.
    fn choosing_surface(&mut self) -> Option<SurfaceId> {
        match &self.surface {
            Ok(surface) => Some(surface.id),
            Err(refusal) => {
                let text =
                    format!("this client runs no surface, so it chooses no layout: {refusal}");
                self.notice(Level::Warning, &text);
                None
            }
        }
    }

    /// Whether this client can save a change of the layout on the screen. The change of a built-in
    /// layout makes a new layout and chooses it, so it needs a surface. With none, a warning says
    /// so.
    fn can_save_shown(&mut self) -> bool {
        let name = self.layouts.name_of(self.focused_name());
        BuiltIn::named(name).is_none() || self.choosing_surface().is_some()
    }

    /// Adds a choice of the layout `name`, or of none to remove the entry, to the writes.
    fn choose_layout(&mut self, name: Option<String>, choice: SurfaceChoice) {
        self.writes.choose(name, choice);
        self.send_write();
    }

    /// The entry or the field that gives the layout on the screen.
    pub(crate) fn choice(&self) -> Choice {
        self.layouts.choice(self.focused_name())
    }

    /// Starts an edit of the layout on the screen, unless one runs.
    pub(crate) fn begin_edit(&mut self, kind: EditKind) -> Option<EditId> {
        let world = self.session.focused().map(World::name);
        self.layouts.begin_edit(world, kind)
    }

    /// Shows `layout`, a step of the edit `id`, and saves nothing. With another edit, or with
    /// none, nothing changes.
    pub(crate) fn show_edit(&mut self, id: EditId, layout: Layout, renames: Vec<Rename>) {
        let Some(step) = self.layouts.edit_step(id, renames) else {
            return;
        };
        let name = self.layouts.name_of(self.focused_name()).to_owned();
        self.screen_renamed(&name, &step, |state| {
            let world = state.session.focused().map(World::name);
            state.layouts.show_edit(world, id, layout);
        });
    }

    /// Ends the edit `id`. With `save`, it saves the layout, unless the edit changed nothing.
    /// Otherwise, and if this client cannot save it, it puts back the layout from before the edit,
    /// or the one of the last save while the edit ran. With another edit, or with none, nothing
    /// changes.
    pub(crate) fn end_edit(&mut self, id: EditId, save: bool) {
        if self.layouts.edit().is_none_or(|edit| edit.id != id) {
            return;
        }
        let is_changed = self.layouts.is_edit_changed(self.focused_name());
        if !save || (is_changed && !self.can_save_shown()) {
            self.drop_edit();
            return;
        }
        let world = self.session.focused().map(World::name);
        if self.layouts.close_edit(world) {
            self.save_shown();
        }
    }

    /// The first part of the name of a layout that this client makes from a built-in one.
    fn base_name(&self) -> String {
        match &self.surface {
            Ok(surface) => mu_config::base_name(&self.device, &surface.name),
            Err(_) => self.device.clone(),
        }
    }

    /// Saves the layout on the screen. A player layout keeps its name, and each
    /// world that uses it gets the change. A built-in layout gives a new layout, and the choice
    /// in use then names it.
    fn save_shown(&mut self) {
        let name = self.layouts.name_of(self.focused_name()).to_owned();
        let layout = self.layout().clone();
        match save_target(&self.choice(), &name, &self.base_name()) {
            Ok(SaveTarget::Same(name)) => {
                let from = self.renames_to_save();
                self.save_to_worlds(name.as_str(), &layout, from.renames());
                self.layouts.save_in_edit(layout.clone());
                self.writes.save(name, layout, None, true, from);
                self.send_write();
            }
            Ok(SaveTarget::New(target)) => self.save_as(&target, layout),
            Err(error) => {
                self.notice(
                    Level::Warning,
                    &format!("the layout is not saved: {error}. Use /layout-save <name>"),
                );
            }
        }
    }

    /// Applies `change` to the layout on the screen and saves the result. A change that the
    /// layout rules refuse changes nothing and gives a notice.
    fn change_layout(&mut self, change: Change) {
        let renames = match &change {
            Change::Rename(old, new) if old != new => vec![(old.clone(), new.clone())],
            _ => Vec::new(),
        };
        let new_name = renames.first().map(|(_, new)| new.clone());
        match self.layout().apply(change) {
            // A change that gives the same plan changes nothing, so it saves nothing.
            Ok(changed) if &changed.layout == self.layout() => {}
            Ok(_) if !self.can_save_shown() => {}
            Ok(changed) => {
                let leftover = changed
                    .leftover
                    .zip(new_name.as_ref())
                    .map(|(leftover, name)| changed.layout.leftover_notice(name, leftover));
                // The notice goes to an output of the new layout, so it shows after the change.
                let name = self.layouts.name_of(self.focused_name()).to_owned();
                self.screen_renamed(&name, &renames, |state| {
                    let world = state.session.focused().map(World::name);
                    state.layouts.show(world, changed.layout);
                });
                if changed.rewritten {
                    self.notice(Level::Info, REWRITTEN);
                }
                if let Some(notice) = lost_notice(&changed.lost) {
                    self.notice(Level::Info, &notice);
                }
                if let Some(notice) = leftover {
                    self.notice(Level::Info, &notice);
                }
                self.save_shown();
            }
            Err(error) => {
                self.notice(Level::Warning, &error.to_string());
            }
        }
    }

    /// The change of `/block-place <sentence>`.
    pub(crate) fn place(&mut self, sentence: &str) {
        match Change::place(sentence) {
            Ok(change) => self.change_layout(change),
            Err(error) => {
                self.notice(Level::Warning, &format!("{sentence}: {error}"));
            }
        }
    }

    /// The change of `/block-hide <block>`.
    pub(crate) fn pane_hide(&mut self, name: &str) {
        match BlockName::new(name) {
            Ok(block) => self.change_layout(Change::Hide(block)),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{name}: {reason}"));
            }
        }
    }

    /// The change of `/block-size <block> <size>`. The size `fill` removes each size.
    pub(crate) fn pane_size(&mut self, text: &str) {
        let Some((name, size)) = text.split_once(' ') else {
            self.notice(
                Level::Warning,
                "/block-size needs the name of a block and a size",
            );
            return;
        };
        let change = BlockName::new(name)
            .map_err(str::to_owned)
            .and_then(|block| Change::sized(block, size).map_err(|error| error.to_string()));
        match change {
            Ok(change) => self.change_layout(change),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{text}: {reason}"));
            }
        }
    }

    /// The change of `/block-rename <block> <name>`.
    pub(crate) fn block_rename(&mut self, text: &str) {
        let Some((old, name)) = text.trim().split_once(' ') else {
            self.notice(
                Level::Warning,
                "/block-rename needs the name of a block and a new name",
            );
            return;
        };
        let names = BlockName::new(old).and_then(|block| Ok((block, BlockName::new(name.trim())?)));
        match names {
            Ok((block, name)) => self.change_layout(Change::Rename(block, name)),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{text}: {reason}"));
            }
        }
    }

    /// The change of `/editor-set <editor> to <output|none>`.
    pub(crate) fn editor_set(&mut self, text: &str) {
        let words: Vec<&str> = text.split_whitespace().collect();
        let [editor, "to", output] = words.as_slice() else {
            self.notice(
                Level::Warning,
                "/editor-set needs the name of an editor, the word to, and an output or none",
            );
            return;
        };
        let names = BlockName::new(editor).and_then(|editor| {
            let output = (*output != GROUP_NONE)
                .then(|| BlockName::new(output))
                .transpose()?;
            Ok((editor, output))
        });
        match names {
            Ok((editor, output)) => self.change_layout(Change::Editor(editor, output)),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{text}: {reason}"));
            }
        }
    }

    /// Shows the next block of the first stack of the screen, in the order of the tree.
    pub(crate) fn pane_next(&mut self) {
        let mut stacks: Vec<Vec<Block>> = Vec::new();
        collect_stacks(self.layout().tree(), &mut stacks);
        let Some(stack) = stacks.first() else {
            self.hint(Level::Warning, "the layout has no stack");
            return;
        };
        let first = stack[0].name.clone();
        let front = self
            .layouts
            .front_of(stack)
            .map_or(&first, |block| &block.name);
        let place = stack
            .iter()
            .position(|block| &block.name == front)
            .unwrap_or(0);
        let next = stack[(place + 1) % stack.len()].name.clone();
        self.layouts.bring_to_front(first, next);
    }

    /// The replies of `/plan-show`: each line with its number, then the quiet streams and
    /// the tables.
    pub(crate) fn layout_plan(&mut self) {
        let layout = self.layout();
        let lines: Vec<String> = layout
            .numbered()
            .into_iter()
            .chain(layout.tables_text())
            .collect();
        for line in lines {
            self.reply(&line);
        }
    }

    /// `/output-set <block>`, which prints the table, or `/output-set <block> <field> <value>`,
    /// which changes one field of it.
    pub(crate) fn output(&mut self, text: &str) {
        let mut words = text.trim().splitn(3, char::is_whitespace);
        let name = words.next().unwrap_or_default();
        let field = words.next();
        let value = words.next().unwrap_or_default().trim();
        let block = match BlockName::new(name) {
            Ok(block) => block,
            Err(reason) => {
                self.notice(Level::Warning, &format!("{text}: {reason}"));
                return;
            }
        };
        let Some(field) = field else {
            let layout = self.layout();
            if !layout.holds(BlockKind::Output, &block) && !layout.outputs().contains_key(&block) {
                self.notice(
                    Level::Warning,
                    &format!("{block}: no output of the layout has this name"),
                );
                return;
            }
            for line in layout.table(&block).text(&block) {
                self.reply(&line);
            }
            return;
        };
        match table_change(field, value) {
            Ok(change) => self.change_layout(Change::Output(block, change)),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{text}: {reason}"));
            }
        }
    }

    /// `/quiet-set`, which prints the quiet streams, or `/quiet-set <patterns>`, which sets them.
    pub(crate) fn quiet(&mut self, text: Option<&str>) {
        let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
            let line = list_text("quiet", self.layout().quiet());
            self.reply(&line);
            return;
        };
        match Patterns::read(text) {
            Ok(quiet) => self.change_layout(Change::Quiet(quiet)),
            Err((word, reason)) => {
                self.notice(Level::Warning, &format!("{word}: {reason}"));
            }
        }
    }

    /// The change of `/plan-insert <number> <sentence>`.
    pub(crate) fn layout_insert(&mut self, text: &str) {
        let parsed = text.split_once(' ').and_then(|(number, sentence)| {
            Some((number.parse::<usize>().ok()?, Step::parse(sentence.trim())))
        });
        match parsed {
            Some((number, Ok(new))) => self.change_layout(Change::Insert(number, new)),
            Some((_, Err(error))) => {
                self.notice(Level::Warning, &format!("{text}: {error}"));
            }
            None => {
                self.notice(
                    Level::Warning,
                    "/plan-insert needs the number of the new line and a sentence",
                );
            }
        }
    }

    /// The change of `/plan-delete <line>`.
    pub(crate) fn layout_delete(&mut self, line: &str) {
        match LineRef::parse(line.trim()) {
            Ok(line) => self.change_layout(Change::Delete(line)),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{line}: {reason}"));
            }
        }
    }

    /// The change of `/plan-edit <line> <sentence>`.
    pub(crate) fn layout_edit(&mut self, text: &str) {
        let Some((line, sentence)) = text.split_once(' ') else {
            self.notice(Level::Warning, "/plan-edit needs a line and a sentence");
            return;
        };
        let change = LineRef::parse(line)
            .map_err(str::to_owned)
            .and_then(|line| {
                Step::parse(sentence.trim())
                    .map(|new| Change::Replace(line, new))
                    .map_err(|error| error.to_string())
            });
        match change {
            Ok(change) => self.change_layout(change),
            Err(reason) => {
                self.notice(Level::Warning, &format!("{text}: {reason}"));
            }
        }
    }

    /// `/layout-use <name>`: the field `layout` in the settings of the surface takes `name`.
    pub(crate) fn layout_use(&mut self, name: &str) {
        let Some(surface) = self.choosing_surface() else {
            return;
        };
        if self.choice() != Choice::Default {
            self.notice(
                Level::Warning,
                "this world has a layout of its own, so the screen does not change. Use /layout-forget to remove it",
            );
        }
        let choice = Choice::Default;
        self.choose_layout(Some(name.to_owned()), SurfaceChoice { surface, choice });
    }

    /// `/layout-use-world <name>`, or `/layout-forget` with no name.
    pub(crate) fn world_layout(&mut self, name: Option<&str>) {
        let Some(surface) = self.choosing_surface() else {
            return;
        };
        let Some(world) = self.focused_name().map(str::to_owned) else {
            self.notice(
                Level::Warning,
                "there is no current world, so the layout of no world changes",
            );
            return;
        };
        let Ok(key) = world.parse::<WorldKey>() else {
            self.notice(
                Level::Warning,
                &format!("{world} is no world name, so the layout of no world changes"),
            );
            return;
        };
        let choice = Choice::Entry(key);
        self.choose_layout(name.map(str::to_owned), SurfaceChoice { surface, choice });
    }

    /// `/layout-save <name>`: the layout on the screen under `name`, which the
    /// choice in use then names.
    pub(crate) fn layout_save(&mut self, name: &str) {
        match LayoutName::new(name) {
            Ok(name) => {
                let layout = self.layout().clone();
                self.save_as(&name, layout);
            }
            Err(error) => {
                self.notice(Level::Warning, &error.to_string());
            }
        }
    }

    /// `/layout-next`: a list of the layouts from the server, and then the layout after the one on
    /// the screen.
    pub(crate) fn layout_next(&mut self) {
        if self.choosing_surface().is_none() {
            return;
        }
        let next = NextLayout {
            after: self.layouts.name_of(self.focused_name()).to_owned(),
            choice: self.choice(),
        };
        self.outbox.effect(Effect::ListLayouts { next: Some(next) });
    }

    /// Uses the layout after the one of `next`, in the order of the server.
    pub(crate) fn layout_after(&mut self, next: NextLayout) {
        let name = self.layouts.name_after(&next.after).map(str::to_owned);
        let Some(name) = name else {
            return;
        };
        let Some(surface) = self.choosing_surface() else {
            return;
        };
        let choice = next.choice;
        self.choose_layout(Some(name), SurfaceChoice { surface, choice });
    }
}

/// Each pane of `node` with more than one block, in the order of the tree.
pub(crate) fn collect_stacks(node: &mu_config::layout::Node, stacks: &mut Vec<Vec<Block>>) {
    match node {
        mu_config::layout::Node::Pane(blocks) if blocks.len() > 1 => stacks.push(blocks.clone()),
        mu_config::layout::Node::Pane(_) => {}
        mu_config::layout::Node::Split { parts, .. } => {
            for part in parts {
                collect_stacks(&part.node, stacks);
            }
        }
    }
}
