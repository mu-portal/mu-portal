//! The layout of the screen: a plan of lines, and the tree that the plan builds.

mod block;
mod builtin;
mod change;
mod parse;
mod solve;
mod step;
mod table;
mod tree;
mod write;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use crate::stream::{Patterns, StreamName};

pub use block::{BLOCKS, BlockKind, BlockRow, SizeRule};
pub use builtin::{BUILT_IN, BuiltIn, DEFAULT_LAYOUT, LayoutFile};
pub use change::{
    Change, Changed, FILL, Leftover, LineRef, PANE_COLUMNS_MIN, PANE_ROWS_MIN, RESIZE_STEP,
    REWRITTEN, lost_notice, new_block_name,
};
pub use parse::{LINE_MAX, LineError};
pub use solve::{Area, Border, Placed, RuleCell, Solved, preview, rule_cells, solve};
pub use solve::{Described, describe};
pub use step::{
    BlockName, Dir, EDITOR_MAX, EDITOR_MAX_DEFAULT, Edge, NAME_MAX, PERCENT_MAX, PERCENT_MIN,
    PartSize, Place, Side, Size, Step, WORDS,
};
pub(crate) use step::{is_name_byte, name_chars};
pub use table::{
    EditorFile, GROUP_NONE, Group, OutputTable, TABLES_MAX, TableChange, TableFile, group_value,
    list_text,
};
pub use tree::{Block, LostSize, Node, Part};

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
    /// The word or the name that the error is about.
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
        if !self.word.is_empty() {
            write!(f, "`{}`: ", parse::shown(&self.word))?;
        }
        f.write_str(&self.reason)
    }
}

impl std::error::Error for LayoutError {}

/// A stream of a line that no output shows, which the notice of the line names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnshownStream {
    /// The name of the stream.
    pub name: StreamName,
    /// The first output of the plan that takes the world and whose `omit` matches the name.
    pub omitted_by: Option<BlockName>,
}

/// A checked layout: its plan, the tree that the plan builds, the quiet streams and the tables
/// of the outputs and the editors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    steps: Vec<Step>,
    quiet: Patterns,
    outputs: BTreeMap<BlockName, OutputTable>,
    /// Each editor with a binding, and the output that it names.
    editors: BTreeMap<BlockName, BlockName>,
    tree: Node,
}

impl Layout {
    /// Reads and checks the lines of a plan with no quiet stream and no table.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] that names the line and the word. An error about the plan as a whole,
    /// such as too many lines, names no line.
    pub fn parse<S: AsRef<str>>(lines: &[S]) -> Result<Self, LayoutError> {
        Self::from_steps(read_lines(lines)?)
    }

    /// Reads and checks the content of a layout file.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] that names the line or the field, and the word.
    pub fn from_file(file: &LayoutFile) -> Result<Self, LayoutError> {
        let steps = read_lines(&file.place)?;
        let quiet = table::list("quiet", &file.quiet)?;
        let (tables, blocks) = table::read(&file.outputs)?;
        table::check_kinds(&steps, blocks.iter())?;
        let editors = table::read_editors(&file.editors)?;
        Self::from_parts(steps, quiet, tables, editors)
    }

    /// Checks a plan of steps with no quiet stream and no table, and builds its tree.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] that names the line and its block. An error about the plan as a whole
    /// names no line.
    pub fn from_steps(steps: Vec<Step>) -> Result<Self, LayoutError> {
        Self::from_parts(steps, Patterns::default(), BTreeMap::new(), BTreeMap::new())
    }

    /// Checks the steps with the tables, and builds the tree.
    fn from_parts(
        steps: Vec<Step>,
        quiet: Patterns,
        outputs: BTreeMap<BlockName, OutputTable>,
        editors: BTreeMap<BlockName, BlockName>,
    ) -> Result<Self, LayoutError> {
        count_lines(steps.len())?;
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
                    row.word,
                    format!("a layout holds `{}` at most {} times", row.word, row.max),
                ));
            }
            // The limit is on the line as mu writes it, so each plan reads back.
            let written = step.to_string();
            if written.chars().count() > LINE_MAX {
                return Err(LayoutError::at(
                    line,
                    step.name.as_str(),
                    format!(
                        "a line has at most {LINE_MAX} characters, and mu writes this one with more"
                    ),
                ));
            }
            tree::apply(&mut root, step, line)?;
        }
        let tree = root.ok_or_else(|| LayoutError::whole("", "a layout has at least 1 line"))?;
        table::check(&steps, &outputs)?;
        table::check_editors(&steps, &editors)?;
        for row in BLOCKS {
            let held = steps.iter().filter(|step| step.kind == row.kind).count();
            if held < row.min {
                return Err(LayoutError::whole(
                    row.word,
                    format!("a layout holds `{}` at least {} times", row.word, row.min),
                ));
            }
        }
        Ok(Self {
            steps,
            quiet,
            outputs,
            editors,
            tree,
        })
    }

    /// The steps of the plan, in order.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The quiet streams.
    #[must_use]
    pub fn quiet(&self) -> &Patterns {
        &self.quiet
    }

    /// Whether the stream `name` is quiet.
    #[must_use]
    pub fn is_quiet(&self, name: &StreamName) -> bool {
        self.quiet.matches(name)
    }

    /// The tables of the outputs, by name. A table can name an output that no line places.
    #[must_use]
    pub fn outputs(&self) -> &BTreeMap<BlockName, OutputTable> {
        &self.outputs
    }

    /// The table of the output `block`, which is the default one if the layout holds none.
    #[must_use]
    pub fn table(&self, block: &BlockName) -> OutputTable {
        self.outputs.get(block).cloned().unwrap_or_default()
    }

    /// The output that each bound editor names. A table can name an editor or an output that no
    /// line places.
    #[must_use]
    pub fn editors(&self) -> &BTreeMap<BlockName, BlockName> {
        &self.editors
    }

    /// The layout with the editor `editor` bound to `output`, or with no binding of it.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for an editor that no line places, and for an output that no line
    /// places or whose table has no `group = "player"`.
    pub(crate) fn set_editor(
        &self,
        editor: &BlockName,
        output: Option<BlockName>,
    ) -> Result<Self, LayoutError> {
        if !self.holds(BlockKind::Editor, editor) {
            return Err(LayoutError::whole(
                editor.as_str(),
                "no editor of the layout has this name",
            ));
        }
        let mut editors = self.editors.clone();
        match output {
            Some(output) => {
                if !self.holds(BlockKind::Output, &output)
                    || self.table(&output).group != Some(Group::Player)
                {
                    return Err(LayoutError::whole(
                        output.as_str(),
                        "an editor takes an output of the layout with `group = \"player\"`",
                    ));
                }
                editors.insert(editor.clone(), output);
            }
            None => {
                editors.remove(editor);
            }
        }
        Self::from_parts(
            self.steps.clone(),
            self.quiet.clone(),
            self.outputs.clone(),
            editors,
        )
    }

    /// The `output` blocks that show a line of `world`, or of no world, in `streams`, in the
    /// order of the plan.
    pub fn showing<'a>(
        &'a self,
        world: Option<&'a str>,
        streams: &'a [StreamName],
    ) -> impl Iterator<Item = &'a BlockName> + 'a {
        self.names_of(BlockKind::Output).filter(move |block| {
            let table = self.table(block);
            table.admits(world) && table.shows(block, streams)
        })
    }

    /// The streams that the notice of a line of `world` in `streams` names: none if an output
    /// shows the line, and else those of [`Layout::unshown`].
    #[must_use]
    pub fn missing<'a>(
        &self,
        world: Option<&str>,
        streams: &'a [StreamName],
    ) -> Vec<&'a StreamName> {
        if self.showing(world, streams).next().is_some() {
            Vec::new()
        } else {
            self.unshown(world, streams)
        }
    }

    /// Each stream that a notice would name for `world`, in the order of the alphabet: the
    /// streams of [`Layout::missing`] for each set of `seen`, and for each plain name of an
    /// `omit` that no set holds.
    #[must_use]
    pub fn unshown_streams<S: AsRef<[StreamName]>>(
        &self,
        world: Option<&str>,
        seen: &[S],
    ) -> Vec<UnshownStream> {
        let tables: Vec<(&BlockName, OutputTable)> = self
            .names_of(BlockKind::Output)
            .map(|block| (block, self.table(block)))
            .filter(|(_, table)| table.admits(world))
            .collect();
        // `StreamName::new` refuses a pattern with `*` or `?`, and the name of an internal stream.
        let typed: Vec<StreamName> = tables
            .iter()
            .flat_map(|(_, table)| table.omit.to_texts())
            .filter_map(|text| StreamName::new(&text).ok())
            .filter(|name| !seen.iter().any(|set| set.as_ref().contains(name)))
            .collect();
        let names: BTreeSet<&StreamName> = seen
            .iter()
            .map(AsRef::as_ref)
            .chain(typed.iter().map(std::slice::from_ref))
            .flat_map(|set| self.missing(world, set))
            .collect();
        names
            .into_iter()
            .map(|name| UnshownStream {
                name: name.clone(),
                omitted_by: tables
                    .iter()
                    .find(|(_, table)| table.omit.matches(name))
                    .map(|(block, _)| (*block).clone()),
            })
            .collect()
    }

    /// The streams that the notice of a line of `world` names, when no output shows it: each
    /// stream that no `show` of an output that takes the world matches, or else each that an
    /// `omit` of such an output matches. A quiet stream is not one.
    #[must_use]
    pub fn unshown<'a>(
        &self,
        world: Option<&str>,
        streams: &'a [StreamName],
    ) -> Vec<&'a StreamName> {
        let outputs: Vec<(&BlockName, OutputTable)> = self
            .names_of(BlockKind::Output)
            .map(|block| (block, self.table(block)))
            .filter(|(_, table)| table.admits(world))
            .collect();
        let mut named: Vec<&StreamName> = streams
            .iter()
            .filter(|name| {
                !outputs
                    .iter()
                    .any(|(block, table)| table.takes(block, name))
            })
            .collect();
        if named.is_empty() {
            named = streams
                .iter()
                .filter(|name| outputs.iter().any(|(_, table)| table.omit.matches(name)))
                .collect();
        }
        named.retain(|name| !self.is_quiet(name));
        named
    }

    /// The lines of the plan, in order.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.steps.iter().map(ToString::to_string).collect()
    }

    /// The content of a layout file of this layout.
    #[must_use]
    pub fn file(&self) -> LayoutFile {
        LayoutFile {
            place: self.lines(),
            quiet: self.quiet.to_texts(),
            outputs: self
                .outputs
                .iter()
                .map(|(block, table)| (block.to_string(), table.file()))
                .collect(),
            editors: self
                .editors
                .iter()
                .map(|(editor, output)| {
                    let table = EditorFile {
                        to: output.to_string(),
                    };
                    (editor.to_string(), table)
                })
                .collect(),
        }
    }

    /// The lines of `quiet` and of the tables, as a layout file writes them: `quiet` if it is
    /// not empty, then each table in the order of the names.
    #[must_use]
    pub fn tables_text(&self) -> Vec<String> {
        let quiet = (!self.quiet.is_empty()).then(|| list_text("quiet", &self.quiet));
        quiet
            .into_iter()
            .chain(
                self.outputs
                    .iter()
                    .flat_map(|(block, table)| table.text(block)),
            )
            .chain(
                self.editors
                    .iter()
                    .flat_map(|(editor, output)| table::editor_text(editor, output)),
            )
            .collect()
    }

    /// The text of a layout file of this layout. A line of a plan holds no quote and no
    /// backslash, so it needs no escape.
    #[must_use]
    pub fn file_text(&self) -> String {
        let mut text = "place = [".to_owned();
        for line in self.lines() {
            let _ = write!(text, "\n  \"{line}\",");
        }
        text.push_str("\n]\n");
        for line in self.tables_text() {
            if line.starts_with('[') {
                text.push('\n');
            }
            text.push_str(&line);
            text.push('\n');
        }
        text
    }

    /// The tree that the plan builds.
    #[must_use]
    pub fn tree(&self) -> &Node {
        &self.tree
    }

    /// The name of each block of `kind`, in the order of the plan.
    pub fn names_of(&self, kind: BlockKind) -> impl Iterator<Item = &BlockName> {
        self.steps
            .iter()
            .filter(move |step| step.kind == kind)
            .map(|step| &step.name)
    }

    /// Whether the layout holds a block `block` of `kind`.
    #[must_use]
    pub fn holds(&self, kind: BlockKind, block: &BlockName) -> bool {
        self.names_of(kind).any(|each| each == block)
    }

    /// The lines of the plan with their numbers, as each listing of a plan shows them.
    #[must_use]
    pub fn numbered(&self) -> Vec<String> {
        numbered(&self.lines())
    }

    /// The same screen as a plan that mu writes from the tree. Each block keeps its name, and the
    /// quiet streams and the tables stay.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] if the written plan does not build, which is a defect of the writer.
    pub fn written(&self) -> Result<Self, LayoutError> {
        self.with_steps(write::plan(&self.tree))
    }

    /// The layout of `steps` with the quiet streams and the tables of this layout.
    pub(crate) fn with_steps(&self, steps: Vec<Step>) -> Result<Self, LayoutError> {
        Self::from_parts(
            steps,
            self.quiet.clone(),
            self.outputs.clone(),
            self.editors.clone(),
        )
    }

    /// The layout with the quiet streams `quiet`.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] if the layout does not build, which no quiet list causes.
    pub(crate) fn set_quiet(&self, quiet: Patterns) -> Result<Self, LayoutError> {
        Self::from_parts(
            self.steps.clone(),
            quiet,
            self.outputs.clone(),
            self.editors.clone(),
        )
    }

    /// The layout with `change` to the table of the output `block`.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] for a name that no line places as an output and that has no table, and
    /// for tables that the layout rules refuse.
    pub(crate) fn set_table(
        &self,
        block: &BlockName,
        change: TableChange,
    ) -> Result<Self, LayoutError> {
        if !self.holds(BlockKind::Output, block) && !self.outputs.contains_key(block) {
            return Err(LayoutError::whole(
                block.as_str(),
                "no output of the layout has this name",
            ));
        }
        let table = self.table(block).changed(change);
        let mut outputs = self.outputs.clone();
        if table == OutputTable::default() {
            outputs.remove(block);
        } else {
            outputs.insert(block.clone(), table);
        }
        Self::from_parts(
            self.steps.clone(),
            self.quiet.clone(),
            outputs,
            self.editors.clone(),
        )
    }
}

/// The steps of the lines of a plan.
fn read_lines<S: AsRef<str>>(lines: &[S]) -> Result<Vec<Step>, LayoutError> {
    count_lines(lines.len())?;
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            Step::parse(line.as_ref()).map_err(|error| LayoutError {
                line: Some(index + 1),
                word: error.word,
                column: Some(error.column),
                reason: error.reason,
            })
        })
        .collect()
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
