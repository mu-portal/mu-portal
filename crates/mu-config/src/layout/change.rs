//! The changes of a plan: the edits of one line, and the changes of the screen.

use super::step::{BlockName, Dir, PERCENT_MAX, PERCENT_MIN, PartSize, Place, Size, Step};
use super::table::{self, OutputTable, TableChange};
use super::tree::{self, LostSize, Node};
use super::{BlockKind, Layout, LayoutError, write};
use crate::names::listed;
use crate::stream::Patterns;

/// The fewest columns of a pane of text.
pub const PANE_COLUMNS_MIN: u16 = 10;
/// The fewest rows of a pane of text.
pub const PANE_ROWS_MIN: u16 = 2;
/// The percent of one step of [`Layout::resize_by`].
pub const RESIZE_STEP: i32 = 5;
/// The notice of a change that no edit of one line gives, so that mu wrote the plan again.
pub const REWRITTEN: &str =
    "no change of one line gives this screen, so mu wrote the whole plan again";
/// The size text that removes each size of a block.
pub const FILL: &str = "fill";

/// The start of a name that mu gives to a new output, before its number.
const NEW_OUTPUT: &str = "main-";

/// The name of the new block of `kind` that has the `number`: the default name of the kind for 1,
/// and the name with the number after it from 2.
#[must_use]
pub fn new_block_name(kind: BlockKind, number: usize) -> String {
    let name = kind.default_name();
    if number < 2 {
        name.to_owned()
    } else {
        format!("{name}-{number}")
    }
}

/// Whether `block` has the form of a name that mu gives to a further output. mu then takes it that
/// the player did not choose it.
fn mu_gave(block: &BlockName) -> bool {
    block
        .as_str()
        .strip_prefix(NEW_OUTPUT)
        .is_some_and(|number| {
            !number.starts_with('0') && number.parse::<usize>().is_ok_and(|number| number >= 2)
        })
}

/// What a rename did with a table of the new name that no line placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leftover {
    /// The block had no table, so it took this one.
    Taken,
    /// The table of the block replaced this one.
    Replaced,
}

/// One line of a plan, by its number or by the name of its block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineRef {
    /// The number of the line, from 1.
    Number(usize),
    /// The name of the block of the line.
    Name(BlockName),
}

impl LineRef {
    /// Reads a number or a name.
    ///
    /// # Errors
    ///
    /// The reason that `text` is neither.
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
            return text
                .parse()
                .map(Self::Number)
                .map_err(|_| "the number of a line is too large");
        }
        BlockName::new(text).map(Self::Name)
    }
}

/// One change of a layout: a change of the screen, or an edit of one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// Put the block of this step on the screen. A block that is on the screen moves.
    Place(Step),
    /// Take this block off the screen.
    Hide(BlockName),
    /// Set the size on the line of this block.
    Size(BlockName, Size),
    /// Remove the size of the part and the `max` from the line of this block.
    Fill(BlockName),
    /// Put this line at the line of this number.
    Insert(usize, Step),
    /// Replace this line with that line.
    Replace(LineRef, Step),
    /// Remove this line.
    Delete(LineRef),
    /// Change the table of this output.
    Output(BlockName, TableChange),
    /// Bind this editor to this output, or remove its binding.
    Editor(BlockName, Option<BlockName>),
    /// Set the quiet streams.
    Quiet(Patterns),
    /// Give the block of the first name the second name.
    Rename(BlockName, BlockName),
}

impl Change {
    /// The change that sets the size of the block `block` from the text `size`: a size of a
    /// sentence, or [`FILL`], which removes each size.
    ///
    /// # Errors
    ///
    /// The [`super::LineError`] of a text that is no size.
    pub fn sized(block: BlockName, size: &str) -> Result<Self, super::LineError> {
        let size = size.trim();
        if size == FILL {
            Ok(Self::Fill(block))
        } else {
            Size::parse(size).map(|size| Self::Size(block, size))
        }
    }
}

/// The result of a change of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    /// The new layout.
    pub layout: Layout,
    /// Whether mu wrote the whole plan again, because no edit of one line gave the screen.
    pub rewritten: bool,
    /// Each size that the change could not keep, with the block whose line gave it.
    pub lost: Vec<LostSize>,
    /// What a rename did with a leftover table of the new name.
    pub leftover: Option<Leftover>,
}

/// The notice of the sizes that a change could not keep, if it lost one. Each entry is a block
/// and its size.
#[must_use]
pub fn lost_notice<B: std::fmt::Display, S: std::fmt::Display>(lost: &[(B, S)]) -> Option<String> {
    let sizes: Vec<String> = lost
        .iter()
        .map(|(block, size)| format!("the size {size} of {block}"))
        .collect();
    (!sizes.is_empty()).then(|| format!("{} went away", listed(&sizes)))
}

/// The range of the percent that keeps a block and the rest of its split at the smallest size
/// of a pane, in a split of `total` cells. `None` if no percent does.
fn percent_range(total: u16, dir: Dir) -> Option<(u32, u32)> {
    let total = u32::from(total);
    // A rule of one cell lies between the two parts in each direction.
    let divider = 1;
    let least = match dir {
        Dir::Columns => u32::from(PANE_COLUMNS_MIN),
        Dir::Rows => u32::from(PANE_ROWS_MIN),
    };
    if total == 0 {
        return None;
    }
    let low = u32::from(PERCENT_MIN).max((least * 100).div_ceil(total));
    // The solver rounds a percent down. So the largest good percent is the largest one whose
    // cells leave the smallest size and the divider to the other side.
    let room = total.checked_sub(least + divider)?;
    let high = u32::from(PERCENT_MAX).min((100 * (room + 1) - 1) / total);
    (low <= high).then_some((low, high))
}

impl Layout {
    /// The notice of a rename to `block`, a block of this layout, that met a leftover table.
    #[must_use]
    pub fn leftover_notice(&self, block: &BlockName, leftover: Leftover) -> String {
        let tables = if self.holds(BlockKind::Editor, block) {
            "editors"
        } else {
            "outputs"
        };
        match leftover {
            Leftover::Taken => {
                format!("{block} took the table [{tables}.{block}] that no block used")
            }
            Leftover::Replaced => {
                format!(
                    "the table of {block} replaced a table [{tables}.{block}] that no block used"
                )
            }
        }
    }

    /// Applies `change`.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a change that the layout rules refuse.
    pub fn apply(&self, change: Change) -> Result<Changed, LayoutError> {
        let edited = |layout: Self| Changed {
            layout,
            rewritten: false,
            lost: Vec::new(),
            leftover: None,
        };
        match change {
            Change::Place(step) => self.place(step),
            Change::Hide(block) => self.hide(&block),
            Change::Size(block, size) => self.resize(&block, size),
            Change::Fill(block) => self.fill(&block),
            Change::Insert(number, new) => self.insert(number, new).map(edited),
            Change::Replace(line, new) => self.replace(&line, new).map(edited),
            Change::Delete(line) => self.delete(&line).map(edited),
            Change::Output(block, change) => self.set_table(&block, change).map(edited),
            Change::Quiet(quiet) => self.set_quiet(quiet).map(edited),
            Change::Editor(editor, output) => self.set_editor(&editor, output).map(edited),
            Change::Rename(old, new) => self.rename(&old, &new),
        }
    }

    fn index_of(&self, block: &BlockName) -> Result<usize, LayoutError> {
        self.steps
            .iter()
            .position(|step| &step.name == block)
            .ok_or_else(|| {
                LayoutError::whole(block.as_str(), "no block of the layout has this name")
            })
    }

    /// The index of `line` in the lines of the plan. `line` is a number from 1 to the count of
    /// the lines, or the name of a block.
    fn index(&self, line: &LineRef) -> Result<usize, LayoutError> {
        let count = self.steps.len();
        match line {
            LineRef::Name(block) => self.index_of(block),
            LineRef::Number(number) if (1..=count).contains(number) => Ok(number - 1),
            LineRef::Number(number) => Err(LayoutError::whole(
                number.to_string(),
                format!("the plan has the lines 1 to {count}"),
            )),
        }
    }

    /// Puts `new` at line `number`, from 1 to one more than the count of the lines.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a number outside that range, and for a plan that does not build.
    pub fn insert(&self, number: usize, new: Step) -> Result<Self, LayoutError> {
        let mut lines = self.steps.clone();
        if !(1..=lines.len() + 1).contains(&number) {
            return Err(LayoutError::whole(
                number.to_string(),
                format!("a new line takes a number from 1 to {}", lines.len() + 1),
            ));
        }
        lines.insert(number - 1, new);
        self.with_steps(lines)
    }

    /// Replaces `line` with `new`.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a line that the plan does not have, and for a plan that does not
    /// build.
    pub fn replace(&self, line: &LineRef, new: Step) -> Result<Self, LayoutError> {
        let index = self.index(line)?;
        let mut lines = self.steps.clone();
        lines[index] = new;
        self.with_steps(lines)
    }

    /// Removes `line`.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a line that the plan does not have, for a block that a later line
    /// names as an anchor, and for a plan that does not build.
    pub fn delete(&self, line: &LineRef) -> Result<Self, LayoutError> {
        let index = self.index(line)?;
        let block = &self.steps[index].name;
        let users: Vec<String> = self
            .steps
            .iter()
            .enumerate()
            .filter(|(_, step)| match &step.place {
                Place::Beside { anchors, .. } => anchors.contains(block),
                Place::With(anchor) => anchor == block,
                Place::First | Place::At(_) => false,
            })
            .map(|(user, _)| (user + 1).to_string())
            .collect();
        if !users.is_empty() {
            return Err(LayoutError::whole(
                block.as_str(),
                format!("line {} names this block as an anchor", listed(&users)),
            ));
        }
        let mut lines = self.steps.clone();
        lines.remove(index);
        self.with_steps(lines)
    }

    /// Gives the block `old` the name `new`: on its line, in each anchor, for its table and in
    /// each `to` of an editor. The order of the lines stays. An output keeps what it shows: unless mu gave `old`, a table
    /// with no `show` gets the streams that `old` gave.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that the layout does not have, for a new name that another
    /// block has, and for a result that the layout rules refuse.
    pub fn rename(&self, old: &BlockName, new: &BlockName) -> Result<Changed, LayoutError> {
        let index = self.index_of(old)?;
        if old == new {
            return Ok(Changed {
                layout: self.clone(),
                rewritten: false,
                lost: Vec::new(),
                leftover: None,
            });
        }
        if self.index_of(new).is_ok() {
            return Err(LayoutError::whole(
                new.as_str(),
                "another block of the layout has this name",
            ));
        }
        let mut outputs = self.outputs.clone();
        let mut table = outputs.remove(old).unwrap_or_default();
        if self.steps[index].kind == BlockKind::Output && table.show.is_none() && !mu_gave(old) {
            let texts: Vec<String> = table::default_streams(old)
                .into_iter()
                .map(str::to_owned)
                .collect();
            table.show = Some(table::list("show", &texts)?);
        }
        let mut editors = self.editors.clone();
        let leftover = if self.steps[index].kind == BlockKind::Editor {
            match editors.remove(old) {
                Some(output) => editors
                    .insert(new.clone(), output)
                    .map(|_| Leftover::Replaced),
                None => editors.contains_key(new).then_some(Leftover::Taken),
            }
        } else if table == OutputTable::default() {
            outputs.contains_key(new).then_some(Leftover::Taken)
        } else {
            outputs
                .insert(new.clone(), table)
                .map(|_| Leftover::Replaced)
        };
        // An editor renamed onto the name of a leftover table of an output is refused below.
        if self.steps[index].kind == BlockKind::Output {
            editors
                .values_mut()
                .filter(|output| *output == old)
                .for_each(|output| output.clone_from(new));
        }
        let renamed = |block: &mut BlockName| {
            if block == old {
                block.clone_from(new);
            }
        };
        let mut steps = self.steps.clone();
        for step in &mut steps {
            renamed(&mut step.name);
            match &mut step.place {
                Place::Beside { anchors, .. } => anchors.iter_mut().for_each(renamed),
                Place::With(anchor) => renamed(anchor),
                Place::First | Place::At(_) => {}
            }
        }
        Ok(Changed {
            layout: Self::from_parts(steps, self.quiet.clone(), outputs, editors)?,
            rewritten: false,
            lost: Vec::new(),
            leftover,
        })
    }

    /// The first of `plans` that builds `wanted`, or the plan that the writer gives for it. Each
    /// keeps the quiet streams and the tables of this layout.
    fn settle(&self, wanted: &Node, plans: Vec<Vec<Step>>) -> Result<Changed, LayoutError> {
        for steps in plans {
            if let Ok(layout) = self.with_steps(steps)
                && &layout.tree == wanted
            {
                return Ok(Changed {
                    layout,
                    rewritten: false,
                    lost: Vec::new(),
                    leftover: None,
                });
            }
        }
        let layout = self.with_steps(write::plan(wanted))?;
        if &layout.tree != wanted {
            return Err(LayoutError::whole(
                "plan",
                "mu found no plan that gives this screen",
            ));
        }
        Ok(Changed {
            layout,
            rewritten: true,
            lost: Vec::new(),
            leftover: None,
        })
    }

    /// The size that goes with `block` if the block moves: the size on its line, unless other
    /// blocks stay in the part of that size and keep it.
    #[must_use]
    pub fn moving_size(&self, block: &BlockName) -> Option<PartSize> {
        let size = self.steps.iter().find(|step| &step.name == block)?.size?;
        let rest = tree::without(self.tree.clone(), block, &mut Vec::new());
        (!rest.is_some_and(|rest| rest.sized_by(block))).then_some(size)
    }

    /// Puts the block of `step` on the screen. A block that is on the screen moves.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a step that the layout rules refuse.
    pub fn place(&self, step: Step) -> Result<Changed, LayoutError> {
        let Some(index) = self.steps.iter().position(|each| each.name == step.name) else {
            let mut steps = self.steps.clone();
            steps.push(step);
            return Ok(Changed {
                layout: self.with_steps(steps)?,
                rewritten: false,
                lost: Vec::new(),
                leftover: None,
            });
        };
        let mut lost = Vec::new();
        let mut wanted = tree::without(self.tree.clone(), &step.name, &mut lost);
        // A size that the step gives its block again moves with the block.
        lost.retain(|(owner, size)| owner != &step.name || step.size != Some(*size));
        tree::apply(&mut wanted, &step, index + 1)?;
        let Some(wanted) = wanted else {
            return Err(LayoutError::whole(
                step.name.as_str(),
                "the layout has no block",
            ));
        };
        let mut in_place = self.steps.clone();
        in_place[index] = step.clone();
        let mut at_end = self.steps.clone();
        at_end.remove(index);
        at_end.push(step);
        let changed = self.settle(&wanted, vec![in_place, at_end])?;
        Ok(Changed { lost, ..changed })
    }

    /// Takes the block `block` off the screen.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that the layout does not have, and for a layout that needs
    /// the block.
    pub fn hide(&self, block: &BlockName) -> Result<Changed, LayoutError> {
        let index = self.index_of(block)?;
        let kind = self.steps[index].kind;
        let held = self.steps.iter().filter(|step| step.kind == kind).count();
        if held <= kind.row().min {
            return Err(LayoutError::whole(
                block.as_str(),
                format!(
                    "a layout holds `{}` at least {} times",
                    kind.word(),
                    kind.row().min
                ),
            ));
        }
        let mut lost = Vec::new();
        let Some(wanted) = tree::without(self.tree.clone(), block, &mut lost) else {
            return Err(LayoutError::whole(
                block.as_str(),
                "the layout has no other block",
            ));
        };
        let mut steps = self.steps.clone();
        steps.remove(index);
        let changed = self.settle(&wanted, vec![steps])?;
        Ok(Changed { lost, ..changed })
    }

    /// The error of a size for the block of the first line. It names the blocks that a line places
    /// on a side of that block and that can take a size. If some of them have a size, it names only
    /// those.
    fn first_line_error(&self) -> LayoutError {
        let block = &self.steps[0].name;
        let beside = self.steps.iter().filter(|step| {
            step.takes_size()
                && matches!(&step.place, Place::Beside { anchors, .. } if anchors.contains(block))
        });
        let (sized, others): (Vec<&Step>, Vec<&Step>) =
            beside.partition(|step| step.size.is_some());
        let shown = if sized.is_empty() { others } else { sized };
        let names: Vec<&BlockName> = shown.iter().map(|step| &step.name).collect();
        let reason = if names.is_empty() {
            "the block of the first line takes the rest of the screen, and has no size".to_owned()
        } else {
            format!(
                "the block of the first line takes the rest of its split: set the size of {}",
                listed(&names)
            )
        };
        LayoutError::at(1, block.as_str(), reason)
    }

    /// Sets the size on the line of the block `block`. A change of the size of the part keeps the
    /// `max`, and a change of the `max` keeps the size of the part.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that the layout does not have, for a percent or a count of
    /// cells on the block of the first line, and for a size that the block refuses.
    pub fn resize(&self, block: &BlockName, size: Size) -> Result<Changed, LayoutError> {
        let index = self.index_of(block)?;
        if index == 0 && matches!(size, Size::Part(_)) {
            return Err(self.first_line_error());
        }
        let mut steps = self.steps.clone();
        match size {
            Size::Part(size) => steps[index].size = Some(size),
            Size::Max(rows) => steps[index].max = Some(rows),
        }
        Ok(Changed {
            layout: self.with_steps(steps)?,
            rewritten: false,
            lost: Vec::new(),
            leftover: None,
        })
    }

    /// Removes each size from the line of the block `block`.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that the layout does not have, and for the block of the first
    /// line if it has no `max` to remove.
    pub fn fill(&self, block: &BlockName) -> Result<Changed, LayoutError> {
        let index = self.index_of(block)?;
        if index == 0 && self.steps[index].max.is_none() {
            return Err(self.first_line_error());
        }
        let mut steps = self.steps.clone();
        steps[index].size = None;
        steps[index].max = None;
        Ok(Changed {
            layout: self.with_steps(steps)?,
            rewritten: false,
            lost: Vec::new(),
            leftover: None,
        })
    }

    /// The direction of the split that the line `index` adds a part to.
    fn dir_of(&self, index: usize) -> Result<Dir, LayoutError> {
        let step = &self.steps[index];
        step.place.dir().ok_or_else(|| {
            LayoutError::at(
                index + 1,
                step.name.as_str(),
                "only a block beside another or at an edge takes a size",
            )
        })
    }

    /// Sets the size of `block` to `percent`, kept in the range that [`percent_range`] gives. With
    /// no such range, the split has no room for another size, which is an error.
    fn resize_within(
        &self,
        block: &BlockName,
        percent: u32,
        total: u16,
    ) -> Result<Changed, LayoutError> {
        let index = self.index_of(block)?;
        let Some((low, high)) = percent_range(total, self.dir_of(index)?) else {
            return Err(LayoutError::at(
                index + 1,
                block.as_str(),
                "the split has no room for another size",
            ));
        };
        let percent = u8::try_from(percent.clamp(low, high)).unwrap_or(PERCENT_MAX);
        self.resize(block, Size::Part(PartSize::Percent(percent)))
    }

    /// Makes the block `block` larger or smaller by `steps` of 5 percent. The block has `cells`
    /// of the `total` cells of its split now. The percent stays from 10 to 90, and both sides
    /// keep the smallest size of a pane.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that the layout does not have, for a block that takes no
    /// size, and for a split with no room for another size.
    pub fn resize_by(
        &self,
        block: &BlockName,
        steps: i32,
        cells: u16,
        total: u16,
    ) -> Result<Changed, LayoutError> {
        let index = self.index_of(block)?;
        let now = match self.steps[index].size {
            Some(PartSize::Percent(percent)) => i32::from(percent),
            _ if total == 0 => 0,
            _ => i32::from(cells) * 100 / i32::from(total),
        };
        let wanted = now.saturating_add(steps.saturating_mul(RESIZE_STEP)).max(0);
        self.resize_within(block, u32::try_from(wanted).unwrap_or(0), total)
    }

    /// Sets the size of the block `block` to the smallest whole percent that gives `cells` of the
    /// `total` cells of its split. The percent stays from 10 to 90, and both sides keep the
    /// smallest size of a pane.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that the layout does not have, for a block that takes no
    /// size, and for a split with no room for another size.
    pub fn resize_border(
        &self,
        block: &BlockName,
        cells: u16,
        total: u16,
    ) -> Result<Changed, LayoutError> {
        let percent = if total == 0 {
            0
        } else {
            (u32::from(cells) * 100).div_ceil(u32::from(total))
        };
        self.resize_within(block, percent, total)
    }
}
