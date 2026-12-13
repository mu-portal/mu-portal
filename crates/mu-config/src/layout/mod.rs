//! The layout of the screen: a plan of lines, and the tree that the plan builds.

mod block;
mod builtin;
mod change;
mod parse;
mod solve;
mod step;
mod tree;
mod write;

use std::fmt;

use crate::stream::{MAIN, NOTICES, Scope, Selection, StreamName};

pub use block::{BLOCKS, BlockKind, BlockRow, SizeRule};
pub use builtin::{BUILT_IN, BuiltIn, DEFAULT_LAYOUT, LayoutFile};
pub use change::{
    Change, Changed, FILL, LineRef, PANE_COLUMNS_MIN, PANE_ROWS_MIN, RESIZE_STEP, REWRITTEN,
};
pub use parse::{LINE_MAX, LineError};
pub use solve::{Area, Border, Placed, RuleCell, Solved, preview, rule_cells, solve};
pub use solve::{Described, describe};
pub use step::{
    BlockId, Dir, EDITOR_MAX, EDITOR_MAX_DEFAULT, Edge, ID_MAX, Line, PERCENT_MAX, PERCENT_MIN,
    Place, QUIET, Quiet, Side, Size, Step, WORDS,
};
pub(crate) use step::{id_chars, is_id_byte};
pub use tree::{Block, Node, Part, PartSize};

/// The lines `lines` of a plan with their numbers from 1, as each listing of a plan shows them.
#[must_use]
pub fn numbered<S: AsRef<str>>(lines: &[S]) -> Vec<String> {
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| format!("{}. {}", index + 1, line.as_ref()))
        .collect()
}

/// The most lines of a plan.
pub const LINES_MAX: usize = 32;
/// The most levels of splits of a tree.
pub const LEVELS_MAX: usize = 8;

/// What is wrong with a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutError {
    /// The number of the line, from 1. An error about the whole plan has none.
    pub line: Option<usize>,
    /// The word or the id that the error is about.
    pub word: String,
    /// The column of the word, from 1, if the reader stopped at it.
    pub column: Option<usize>,
    /// What is wrong.
    pub reason: String,
}

impl LayoutError {
    pub(crate) fn at(line: usize, word: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            line: Some(line),
            word: word.into(),
            column: None,
            reason: reason.into(),
        }
    }

    pub(crate) fn whole(word: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            line: None,
            word: word.into(),
            column: None,
            reason: reason.into(),
        }
    }
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(line) = self.line {
            write!(f, "line {line}, ")?;
        }
        if let Some(column) = self.column {
            write!(f, "column {column}, ")?;
        }
        write!(f, "`{}`: {}", parse::shown(&self.word), self.reason)
    }
}

impl std::error::Error for LayoutError {}

/// A checked layout: its plan, and the tree that the plan builds. The plan is the lines of the
/// blocks, and at most one `quiet` line after them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    steps: Vec<Step>,
    quiet: Option<Quiet>,
    tree: Node,
}

impl Layout {
    /// Reads and checks the lines of a plan.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] that names the line and the word. An error about the plan as a whole,
    /// such as too many lines, names no line.
    pub fn parse<S: AsRef<str>>(lines: &[S]) -> Result<Self, LayoutError> {
        count_lines(lines.len())?;
        let lines = lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                Line::parse(line.as_ref()).map_err(|error| LayoutError {
                    line: Some(index + 1),
                    word: error.word,
                    column: Some(error.column),
                    reason: error.reason,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::from_lines(lines)
    }

    /// Checks a plan of lines, and builds its tree. A `quiet` line is the last line, after at
    /// least one block line, so a plan holds at most one.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] that names the line and the word. An error about the plan as a whole
    /// names no line.
    pub fn from_lines(lines: Vec<Line>) -> Result<Self, LayoutError> {
        count_lines(lines.len())?;
        let last = lines.len().saturating_sub(1);
        let mut steps = Vec::with_capacity(lines.len());
        let mut quiet = None;
        for (index, line) in lines.into_iter().enumerate() {
            match line {
                Line::Block(step) => steps.push(step),
                Line::Quiet(_) if index == 0 => {
                    return Err(LayoutError::at(
                        1,
                        QUIET,
                        "the first line of a plan places a block",
                    ));
                }
                Line::Quiet(_) if index != last => {
                    return Err(LayoutError::at(
                        index + 1,
                        QUIET,
                        "the `quiet` line is the last line of a plan",
                    ));
                }
                Line::Quiet(each) => quiet = Some(each),
            }
        }
        Self::from_plan(steps, quiet)
    }

    /// Checks a plan of steps with no `quiet` line, and builds its tree.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] that names the line and the id. An error about the plan as a whole
    /// names no line.
    pub fn from_steps(steps: Vec<Step>) -> Result<Self, LayoutError> {
        Self::from_plan(steps, None)
    }

    /// Checks the steps and the `quiet` line after them, and builds the tree.
    pub(crate) fn from_plan(steps: Vec<Step>, quiet: Option<Quiet>) -> Result<Self, LayoutError> {
        count_lines(steps.len() + usize::from(quiet.is_some()))?;
        let mut root = None;
        for (index, step) in steps.iter().enumerate() {
            let line = index + 1;
            let held = steps[..index]
                .iter()
                .filter(|earlier| earlier.kind == step.kind)
                .count();
            let row = step.kind.row();
            if held >= row.max {
                return Err(LayoutError::at(
                    line,
                    row.name,
                    format!("a layout holds `{}` at most {} times", row.name, row.max),
                ));
            }
            // The limit is on the line as mu writes it, so each plan reads back.
            let written = step.to_string();
            if written.chars().count() > LINE_MAX {
                return Err(LayoutError::at(
                    line,
                    step.id.as_str(),
                    format!(
                        "a line has at most {LINE_MAX} characters, and mu writes this one with more"
                    ),
                ));
            }
            tree::apply(&mut root, step, line)?;
        }
        let tree = root.ok_or_else(|| LayoutError::whole("", "a layout has at least 1 line"))?;
        check_streams(&steps)?;
        for row in BLOCKS {
            let held = steps.iter().filter(|step| step.kind == row.kind).count();
            if held < row.min {
                return Err(LayoutError::whole(
                    row.name,
                    format!("a layout holds `{}` at least {} times", row.name, row.min),
                ));
            }
        }
        if let Some(quiet) = &quiet
            && quiet.to_string().chars().count() > LINE_MAX
        {
            return Err(LayoutError::at(
                steps.len() + 1,
                QUIET,
                format!(
                    "a line has at most {LINE_MAX} characters, and mu writes this one with more"
                ),
            ));
        }
        Ok(Self { steps, quiet, tree })
    }

    /// The steps of the plan, in order.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The `quiet` line, if the plan has one.
    #[must_use]
    pub fn quiet(&self) -> Option<&Quiet> {
        self.quiet.as_ref()
    }

    /// Whether the `quiet` line of the plan matches the stream `name`.
    #[must_use]
    pub fn is_quiet(&self, name: &StreamName) -> bool {
        self.quiet.as_ref().is_some_and(|quiet| quiet.matches(name))
    }

    /// The lines of the plan, in order: the lines of the blocks, then the `quiet` line.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.plan_lines().iter().map(ToString::to_string).collect()
    }

    /// The lines of the plan as [`Line`] values, in order.
    pub(crate) fn plan_lines(&self) -> Vec<Line> {
        self.steps
            .iter()
            .cloned()
            .map(Line::Block)
            .chain(self.quiet.clone().map(Line::Quiet))
            .collect()
    }

    /// The tree that the plan builds.
    #[must_use]
    pub fn tree(&self) -> &Node {
        &self.tree
    }

    /// The id of each block of `kind`, in the order of the plan.
    pub fn ids_of(&self, kind: BlockKind) -> impl Iterator<Item = &BlockId> {
        self.steps
            .iter()
            .filter(move |step| step.kind == kind)
            .map(|step| &step.id)
    }

    /// Whether the layout holds a block `id` of `kind`.
    #[must_use]
    pub fn holds(&self, kind: BlockKind, id: &BlockId) -> bool {
        self.ids_of(kind).any(|each| each == id)
    }

    /// The lines of the plan with their numbers, as each listing of a plan shows them.
    #[must_use]
    pub fn numbered(&self) -> Vec<String> {
        numbered(&self.lines())
    }

    /// The selection of the `output` `id`, or none when the layout has no such output.
    #[must_use]
    pub fn selection_of(&self, id: &BlockId) -> Option<&Selection> {
        self.steps
            .iter()
            .find(|step| step.kind == BlockKind::Output && &step.id == id)
            .and_then(|step| step.selection.as_ref())
    }

    /// The `output` blocks whose selection shows the stream `name`, in the order of the plan.
    pub fn showing<'a>(
        &'a self,
        name: &'a StreamName,
    ) -> impl Iterator<Item = (&'a BlockId, &'a Selection)> + 'a {
        self.steps.iter().filter_map(move |step| {
            step.selection
                .as_ref()
                .filter(|selection| selection.shows(name))
                .map(|selection| (&step.id, selection))
        })
    }

    /// The same screen as a plan that mu writes from the tree. Each block keeps its id, and the
    /// `quiet` line stays last.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] if the written plan does not build, which is a defect of the writer.
    pub fn written(&self) -> Result<Self, LayoutError> {
        self.with_steps(write::plan(&self.tree))
    }

    /// The layout of `steps` with the `quiet` line of this layout after them.
    pub(crate) fn with_steps(&self, steps: Vec<Step>) -> Result<Self, LayoutError> {
        Self::from_plan(steps, self.quiet.clone())
    }
}

/// The checks of the outputs as a whole: one `main` of the world in focus, and one output that
/// shows the stream `notices`.
fn check_streams(steps: &[Step]) -> Result<(), LayoutError> {
    let main = steps
        .iter()
        .position(|step| step.kind == BlockKind::Output && step.id.as_str() == MAIN);
    let Some(main) = main else {
        return Err(LayoutError::whole(
            MAIN,
            "a layout holds an `output` with the id `main`",
        ));
    };
    if steps[main]
        .selection
        .as_ref()
        .is_some_and(|selection| selection.scope == Scope::AllWorlds)
    {
        return Err(LayoutError::at(
            main + 1,
            MAIN,
            "the output `main` shows the world in focus, so it takes no `of all worlds`",
        ));
    }
    let notices = StreamName::notices();
    if !steps.iter().any(|step| {
        step.selection
            .as_ref()
            .is_some_and(|selection| selection.shows(&notices))
    }) {
        return Err(LayoutError::whole(
            NOTICES,
            "a layout holds an `output` that shows the stream `notices`",
        ));
    }
    Ok(())
}

fn count_lines(count: usize) -> Result<(), LayoutError> {
    if count > LINES_MAX {
        return Err(LayoutError::whole(
            count.to_string(),
            format!("a layout has at most {LINES_MAX} lines"),
        ));
    }
    Ok(())
}
