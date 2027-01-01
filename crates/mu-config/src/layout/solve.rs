//! The solver: from a layout and an area of the screen to the rectangle of each pane.

use super::block::{BlockKind, SizeRule};
use super::change::{PANE_COLUMNS_MIN, PANE_ROWS_MIN};
use super::step::{BlockName, Dir, EDITOR_MAX_DEFAULT, PartSize};
use super::tree::{Block, Node, Part};
use super::{Layout, OutputTable};
use std::fmt::Write as _;

/// A rectangle of cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area {
    /// The first column, from 0.
    pub x: u16,
    /// The first row, from 0.
    pub y: u16,
    /// The count of columns.
    pub width: u16,
    /// The count of rows.
    pub height: u16,
}

impl Area {
    /// An area at the top left corner of the screen.
    #[must_use]
    pub const fn new(width: u16, height: u16) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    /// Whether the cell at column `x` and row `y` is in the area.
    #[must_use]
    pub const fn holds(&self, x: u16, y: u16) -> bool {
        x >= self.x && y >= self.y && x - self.x < self.width && y - self.y < self.height
    }

    const fn start(self, dir: Dir) -> u16 {
        match dir {
            Dir::Rows => self.y,
            Dir::Columns => self.x,
        }
    }

    const fn extent(self, dir: Dir) -> u16 {
        match dir {
            Dir::Rows => self.height,
            Dir::Columns => self.width,
        }
    }

    /// The part of the area from `start` with `extent` cells in `dir`.
    const fn slice(self, dir: Dir, start: u16, extent: u16) -> Self {
        match dir {
            Dir::Rows => Self {
                x: self.x,
                y: start,
                width: self.width,
                height: extent,
            },
            Dir::Columns => Self {
                x: start,
                y: self.y,
                width: extent,
                height: self.height,
            },
        }
    }
}

/// One pane on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    /// The rectangle of the pane, its title row included.
    pub area: Area,
    /// The blocks of the pane. More than one is a stack.
    pub blocks: Vec<Block>,
    /// Whether the first row of the pane is a title row.
    pub title: bool,
}

/// A border between two parts of a split that a drag can move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Border {
    /// The direction of the split.
    pub dir: Dir,
    /// The cells of the divider between the two parts, which a press hits.
    pub line: Area,
    /// The block whose line carries the size of the part beside the border.
    pub owner: BlockName,
    /// The first cell of the part of the owner, in the direction of the split.
    pub owner_start: u16,
    /// The cell after the last cell of the part of the owner.
    pub owner_end: u16,
    /// Whether the part of the owner is before the border.
    pub owner_first: bool,
    /// The count of the cells of the split, in its direction.
    pub total: u16,
}

impl Border {
    /// The cells of the part of the owner if the border moves to the cell `at`.
    #[must_use]
    pub const fn cells_at(&self, at: u16) -> u16 {
        if self.owner_first {
            at.saturating_sub(self.owner_start)
        } else {
            // The divider takes the cell `at`, and the part starts after it.
            self.owner_end.saturating_sub(at.saturating_add(1))
        }
    }
}

/// What the solver gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Solved {
    /// Each pane with room on the screen.
    pub panes: Vec<Placed>,
    /// The cells between two parts that both have room: one column between two columns, and
    /// one row between two rows. Also the row below a bound editor on the bottom edge.
    pub dividers: Vec<Area>,
    /// The borders that a drag can move.
    pub borders: Vec<Border>,
}

impl Solved {
    /// The pane that holds the block `name`.
    #[must_use]
    pub fn pane_of(&self, name: &BlockName) -> Option<&Placed> {
        self.panes
            .iter()
            .find(|pane| pane.blocks.iter().any(|block| &block.name == name))
    }

    /// The pane at column `x` and row `y`.
    #[must_use]
    pub fn pane_at(&self, x: u16, y: u16) -> Option<&Placed> {
        self.panes.iter().find(|pane| pane.area.holds(x, y))
    }
}

struct Solver<'a> {
    rows_of: &'a dyn Fn(&BlockName, u16) -> u16,
    /// Whether the layout holds more than one `output`, so each pane of outputs has a title.
    titles: bool,
    /// The count of rows between two parts of a split of rows, and of the rule below a bound editor
    /// on the bottom edge.
    row_gap: u16,
    /// The bound editors on the bottom edge of the screen. Each gets one more row, for a rule
    /// below it.
    lined: Vec<BlockName>,
    layout: &'a Layout,
    solved: Solved,
}

fn is_text(node: &Node) -> bool {
    matches!(node, Node::Pane(blocks) if blocks.iter().any(|block| block.kind == BlockKind::Output))
}

fn sum(values: impl Iterator<Item = u16>) -> u16 {
    values.fold(0, u16::saturating_add)
}

impl Solver<'_> {
    const fn gap(&self, dir: Dir) -> u16 {
        match dir {
            Dir::Columns => 1,
            Dir::Rows => self.row_gap,
        }
    }

    /// The fewest cells of `node` in `dir`.
    fn least(&self, node: &Node, dir: Dir) -> u16 {
        match node {
            Node::Pane(_) if is_text(node) => match dir {
                Dir::Columns => PANE_COLUMNS_MIN,
                Dir::Rows => PANE_ROWS_MIN,
            },
            Node::Pane(blocks) => {
                1 + if dir == Dir::Rows {
                    self.line_of(blocks)
                } else {
                    0
                }
            }
            Node::Split { dir: own, parts } => {
                if *own == dir {
                    let each = parts.iter().map(|part| self.least_part(part, dir));
                    let gaps = self
                        .gap(dir)
                        .saturating_mul(Self::count(parts).saturating_sub(1));
                    sum(each).saturating_add(gaps)
                } else {
                    parts
                        .iter()
                        .map(|part| self.least(&part.node, dir))
                        .max()
                        .unwrap_or(0)
                }
            }
        }
    }

    /// The fewest cells of `part` in its split in the direction `dir`. A part whose line gives a
    /// width keeps the columns of a pane of text, also if it holds only an editor.
    fn least_part(&self, part: &Part, dir: Dir) -> u16 {
        let least = self.least(&part.node, dir);
        if part.size.is_some() && dir == Dir::Columns {
            least.max(PANE_COLUMNS_MIN)
        } else {
            least
        }
    }

    fn count(parts: &[Part]) -> u16 {
        u16::try_from(parts.len()).unwrap_or(u16::MAX)
    }

    /// The rows that `node` wants in a split of rows of `total` rows, at `width` columns. A
    /// node that shares the rest wants none.
    fn wanted_rows(&self, node: &Node, width: u16, total: u16) -> Option<u16> {
        match node {
            Node::Pane(blocks) => {
                let block = blocks.first()?;
                match block.kind.row().size {
                    SizeRule::OneRow => Some(1),
                    SizeRule::Free => None,
                    SizeRule::Editor => {
                        let limit = block
                            .max
                            .unwrap_or(EDITOR_MAX_DEFAULT)
                            .min(total / 2)
                            .max(1);
                        let rows = (self.rows_of)(&block.name, width).clamp(1, limit);
                        Some(rows.saturating_add(self.line_of(blocks)))
                    }
                }
            }
            Node::Split {
                dir: Dir::Columns,
                parts,
            } => {
                let widths = self.sizes(parts, Dir::Columns, width, 0);
                parts
                    .iter()
                    .zip(widths)
                    .map(|(part, width)| self.wanted_rows(&part.node, width, total))
                    .try_fold(0, |most, rows| rows.map(|rows| most.max(rows)))
            }
            Node::Split { dir: Dir::Rows, .. } => None,
        }
    }

    /// The cells of each part of a split of `total` cells in `dir`. `cross` is the count of
    /// the cells in the other direction. A part with no cells has no divider, so its gap goes
    /// back to the other parts.
    fn sizes(&self, parts: &[Part], dir: Dir, total: u16, cross: u16) -> Vec<u16> {
        let all = Self::count(parts).saturating_sub(1);
        let sizes = self.sizes_with(parts, dir, total, cross, all);
        let shown = Self::count_shown(&sizes);
        if self.gap(dir) == 0 || shown == 0 || shown.saturating_sub(1) == all {
            return sizes;
        }
        self.sizes_with(parts, dir, total, cross, shown - 1)
    }

    fn count_shown(sizes: &[u16]) -> u16 {
        u16::try_from(sizes.iter().filter(|size| **size > 0).count()).unwrap_or(u16::MAX)
    }

    /// The cells of each part, with `dividers` gaps between the parts.
    fn sizes_with(
        &self,
        parts: &[Part],
        dir: Dir,
        total: u16,
        cross: u16,
        dividers: u16,
    ) -> Vec<u16> {
        let gaps = self.gap(dir).saturating_mul(dividers);
        let room = total.saturating_sub(gaps);
        // The size that each part asks for. A part with none shares the rest.
        let asked: Vec<Option<u16>> = parts
            .iter()
            .map(|part| match part.size {
                Some(PartSize::Percent(percent)) => {
                    let cells = u32::from(total) * u32::from(percent) / 100;
                    Some(u16::try_from(cells).unwrap_or(u16::MAX))
                }
                Some(PartSize::Cells(cells)) => Some(cells),
                None if dir == Dir::Rows => self.wanted_rows(&part.node, cross, total),
                None => None,
            })
            .collect();
        let least: Vec<u16> = parts
            .iter()
            .map(|part| self.least_part(part, dir))
            .collect();
        let sharing = asked.iter().filter(|size| size.is_none()).count();
        // Each part with a size takes it in order, raised to its smallest size. It takes no
        // cell that another part needs for its own smallest size.
        let mut left = room.saturating_sub(sum(least.iter().copied()));
        let mut sizes: Vec<u16> = asked
            .iter()
            .zip(&least)
            .map(|(size, least)| {
                size.map_or(0, |cells| {
                    let cells = cells.max(*least).min(left.saturating_add(*least));
                    left = left.saturating_sub(cells.saturating_sub(*least));
                    cells
                })
            })
            .collect();
        let used = sum(sizes.iter().copied());
        let rest = room.saturating_sub(used);
        if sharing == 0 {
            // Every part has a size. The last part takes the cells that are left over.
            if let Some(last) = sizes.last_mut() {
                *last = last.saturating_add(rest);
            }
            return sizes;
        }
        // Each sharing part takes its smallest size first. The parts then share the cells that
        // are left in equal parts, and the first ones take the cells left over.
        let kept = sum(asked
            .iter()
            .zip(&least)
            .filter(|(size, _)| size.is_none())
            .map(|(_, least)| *least));
        let floor = if rest >= kept { kept } else { 0 };
        let spare = rest - floor;
        let sharing = u16::try_from(sharing).unwrap_or(u16::MAX);
        let (each, mut extra) = (spare / sharing, spare % sharing);
        for ((size, asked), least) in sizes.iter_mut().zip(&asked).zip(&least) {
            if asked.is_none() {
                let base = if floor == 0 { 0 } else { *least };
                *size = base + each + u16::from(extra > 0);
                extra = extra.saturating_sub(1);
            }
        }
        sizes
    }

    /// The rows of the rule below the pane of `blocks`, for a bound editor on the bottom edge.
    fn line_of(&self, blocks: &[Block]) -> u16 {
        let lined = blocks
            .first()
            .is_some_and(|block| self.lined.contains(&block.name));
        if lined { self.row_gap } else { 0 }
    }

    fn node(&mut self, node: &Node, area: Area) {
        match node {
            Node::Pane(blocks) => {
                if area.width == 0 || area.height == 0 {
                    return;
                }
                // An output with a group shows its tabs in the title row, also alone.
                let grouped = blocks.iter().any(|block| {
                    block.kind == BlockKind::Output
                        && self.layout.table(&block.name).group.is_some()
                });
                let title = is_text(node) && (blocks.len() > 1 || self.titles || grouped);
                let mut area = area;
                let line = self.line_of(blocks);
                if line > 0 && area.height > line {
                    area.height -= line;
                    self.solved.dividers.push(Area {
                        y: area.y + area.height,
                        height: line,
                        ..area
                    });
                }
                self.solved.panes.push(Placed {
                    area,
                    blocks: blocks.clone(),
                    title,
                });
            }
            Node::Split { dir, parts } => self.split(*dir, parts, area),
        }
    }

    /// The block that owns the border between the parts `index` and `index + 1`, and whether
    /// its part is the first of the two.
    fn border_owner(&self, parts: &[Part], index: usize) -> Option<(BlockName, bool)> {
        let takes_size = |block: &BlockName| {
            self.layout
                .steps()
                .iter()
                .any(|step| &step.name == block && step.takes_size())
        };
        let (first, second) = (&parts[index], &parts[index + 1]);
        [
            (second, false, true),
            (first, true, true),
            (second, false, false),
            (first, true, false),
        ]
        .into_iter()
        .filter(|(part, _, sized)| !sized || part.size.is_some())
        .find_map(|(part, is_first, _)| {
            let owner = part.owner.as_ref().filter(|block| takes_size(block))?;
            Some((owner.clone(), is_first))
        })
    }

    fn split(&mut self, dir: Dir, parts: &[Part], area: Area) {
        let cross = match dir {
            Dir::Rows => area.width,
            Dir::Columns => area.height,
        };
        let sizes = self.sizes(parts, dir, area.extent(dir), cross);
        let gap = self.gap(dir);
        let end = area.start(dir).saturating_add(area.extent(dir));
        let mut at = area.start(dir);
        let mut areas = Vec::with_capacity(parts.len());
        // The divider before each part, if it has one.
        let mut before: Vec<Option<Area>> = Vec::with_capacity(parts.len());
        let mut placed = false;
        for size in &sizes {
            // A terminal with too little room cuts the last parts. A divider lies only between
            // two parts with room, so no divider lies on the edge of the area. With no room
            // for the divider, the part keeps its cells and has no divider.
            let mut size = (*size).min(end - at);
            let mut divider = None;
            if size > 0 && placed && end - at > gap {
                divider = Some(area.slice(dir, at, gap));
                at += gap;
                size = size.min(end - at);
            }
            placed |= size > 0;
            before.push(divider);
            areas.push(area.slice(dir, at, size));
            at += size;
        }
        self.solved.dividers.extend(before.iter().flatten());
        for index in 0..parts.len().saturating_sub(1) {
            let Some(line) = before[index + 1] else {
                continue;
            };
            if areas[index].extent(dir) == 0 {
                continue;
            }
            let Some((owner, owner_first)) = self.border_owner(parts, index) else {
                continue;
            };
            let after = areas[index + 1];
            let part_area = if owner_first { areas[index] } else { after };
            self.solved.borders.push(Border {
                dir,
                line,
                owner,
                owner_start: part_area.start(dir),
                owner_end: part_area.start(dir).saturating_add(part_area.extent(dir)),
                owner_first,
                total: area.extent(dir),
            });
        }
        for (part, part_area) in parts.iter().zip(areas) {
            self.node(&part.node, part_area);
        }
    }
}

/// Adds to `lined` each editor with a binding on the bottom edge of `node`.
fn bottom_editors(layout: &Layout, node: &Node, lined: &mut Vec<BlockName>) {
    match node {
        Node::Pane(blocks) => {
            let bound = blocks.iter().filter(|block| {
                block.kind == BlockKind::Editor && layout.editors().contains_key(&block.name)
            });
            lined.extend(bound.map(|block| block.name.clone()));
        }
        Node::Split { dir, parts } => {
            let above = match dir {
                Dir::Rows => parts.len().saturating_sub(1),
                Dir::Columns => 0,
            };
            for part in parts.iter().skip(above) {
                bottom_editors(layout, &part.node, lined);
            }
        }
    }
}

fn solve_with(
    layout: &Layout,
    area: Area,
    rows_of: &dyn Fn(&BlockName, u16) -> u16,
    row_gap: u16,
    titles: bool,
) -> Solved {
    let mut lined = Vec::new();
    bottom_editors(layout, layout.tree(), &mut lined);
    let mut solver = Solver {
        rows_of,
        titles,
        row_gap,
        lined,
        layout,
        solved: Solved::default(),
    };
    solver.node(layout.tree(), area);
    solver.solved
}

/// The rectangle of each pane of `layout` in `area`. `rows_of` gives the wrapped rows of the
/// text of an editor at a width.
#[must_use]
pub fn solve(layout: &Layout, area: Area, rows_of: &dyn Fn(&BlockName, u16) -> u16) -> Solved {
    let outputs = layout
        .steps()
        .iter()
        .filter(|step| step.kind == BlockKind::Output)
        .count();
    solve_with(layout, area, rows_of, 1, outputs > 1)
}

/// The mark of a line of the picture, from the lines above it, below it, left of it and right of
/// it.
fn mark(around: [bool; 4]) -> char {
    match (around[0], around[1], around[2], around[3]) {
        (true, true, true, true) => '┼',
        (true, true, true, false) => '┤',
        (true, true, false, true) => '├',
        (true, false, true, true) => '┴',
        (false, true, true, true) => '┬',
        (true, false, true, false) => '┘',
        (true, false, false, true) => '└',
        (false, true, true, false) => '┐',
        (false, true, false, true) => '┌',
        (true, _, false, false) | (false, true, false, false) => '│',
        _ => '─',
    }
}

/// One cell of a rule, with the box character that its neighbor cells give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleCell {
    /// The column.
    pub x: u16,
    /// The row.
    pub y: u16,
    /// The box character.
    pub mark: char,
}

/// The cells of `lines` inside `area`, each with its box character. A cell joins each neighbor
/// cell that is also a cell of a line.
fn joins(lines: &[Area], area: Area) -> Vec<RuleCell> {
    let (columns, rows) = (usize::from(area.width), usize::from(area.height));
    let mut grid = vec![vec![false; columns]; rows];
    for line in lines {
        for row in line.y..line.y.saturating_add(line.height) {
            for column in line.x..line.x.saturating_add(line.width) {
                let (Some(row), Some(column)) =
                    (row.checked_sub(area.y), column.checked_sub(area.x))
                else {
                    continue;
                };
                if let Some(cell) = grid
                    .get_mut(usize::from(row))
                    .and_then(|cells| cells.get_mut(usize::from(column)))
                {
                    *cell = true;
                }
            }
        }
    }
    let is_line = |row: Option<usize>, column: Option<usize>| {
        row.zip(column)
            .and_then(|(row, column)| grid.get(row)?.get(column).copied())
            .unwrap_or(false)
    };
    let mut cells = Vec::new();
    for (row, line) in grid.iter().enumerate() {
        for (column, _) in line.iter().enumerate().filter(|(_, on)| **on) {
            let mark = mark([
                is_line(row.checked_sub(1), Some(column)),
                is_line(Some(row + 1), Some(column)),
                is_line(Some(row), column.checked_sub(1)),
                is_line(Some(row), Some(column + 1)),
            ]);
            cells.push(RuleCell {
                x: area.x + u16::try_from(column).unwrap_or(u16::MAX),
                y: area.y + u16::try_from(row).unwrap_or(u16::MAX),
                mark,
            });
        }
    }
    cells
}

/// The cells of the rules of `solved` in `area`, each with its box character. A rule of rows
/// is `─` and a rule of columns is `│`, and where rules meet the cell has the joined box
/// character, such as `┬` or `┼`.
#[must_use]
pub fn rule_cells(solved: &Solved, area: Area) -> Vec<RuleCell> {
    joins(&solved.dividers, area)
}

/// A picture of `layout` with box characters, `width` columns and `height` rows. Each pane
/// shows the names of its blocks.
#[must_use]
pub fn preview(layout: &Layout, width: u16, height: u16) -> Vec<String> {
    let (columns, rows) = (usize::from(width), usize::from(height));
    if columns < 3 || rows < 3 {
        return Vec::new();
    }
    let inner = Area {
        x: 1,
        y: 1,
        width: width - 2,
        height: height - 2,
    };
    let solved = solve_with(layout, inner, &|_, _| 1, 1, false);
    let screen = Area {
        x: 0,
        y: 0,
        width,
        height,
    };
    // The frame of the picture, then the rules of the layout.
    let mut lines = vec![
        Area {
            height: 1,
            ..screen
        },
        Area {
            y: height - 1,
            height: 1,
            ..screen
        },
        Area { width: 1, ..screen },
        Area {
            x: width - 1,
            width: 1,
            ..screen
        },
    ];
    lines.extend(solved.dividers.iter().copied());
    let mut picture = vec![vec![' '; columns]; rows];
    for cell in joins(&lines, screen) {
        picture[usize::from(cell.y)][usize::from(cell.x)] = cell.mark;
    }
    for pane in &solved.panes {
        let names: Vec<&str> = pane
            .blocks
            .iter()
            .map(|block| block.name.as_str())
            .collect();
        let text = names.join(" + ");
        let room = usize::from(pane.area.width.saturating_sub(1));
        for (offset, character) in text.chars().take(room).enumerate() {
            let column = usize::from(pane.area.x) + 1 + offset;
            if let Some(cell) = picture
                .get_mut(usize::from(pane.area.y))
                .and_then(|cells| cells.get_mut(column))
            {
                *cell = character;
            }
        }
    }
    picture
        .into_iter()
        .map(|cells| cells.into_iter().collect::<String>().trim_end().to_owned())
        .collect()
}

/// One block of a layout for a caller that cannot see the screen: where it is and what it
/// shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Described {
    /// The name of the block.
    pub name: BlockName,
    /// The kind of the block, as the word of a sentence.
    pub kind: &'static str,
    /// The number of its line, from 1.
    pub line: usize,
    /// The rectangle of its pane. A block with no room has an empty rectangle.
    pub area: Area,
    /// Whether the block is the first of its pane, which shows when the client starts.
    pub front: bool,
    /// What the block shows.
    pub source: String,
}

/// What the output `block` with `table` shows, in words.
fn shown(block: &BlockName, table: &OutputTable) -> String {
    let patterns = table.shown_patterns(block);
    let worlds = match &table.worlds {
        Some(worlds) => format!("the worlds {worlds}"),
        None => "the current world".to_owned(),
    };
    let streams = if patterns.len() == 1 {
        "stream"
    } else {
        "streams"
    };
    let mut source = format!("the {streams} {} of {worlds}", patterns.join(", "));
    if !table.omit.is_empty() {
        let _ = write!(source, ", without {}", table.omit);
    }
    source
}

/// Each block of `layout` on a screen of `width` columns and `height` rows, in the order of
/// the plan.
#[must_use]
pub fn describe(layout: &Layout, width: u16, height: u16) -> Vec<Described> {
    let solved = solve(layout, Area::new(width, height), &|_, _| 1);
    layout
        .steps()
        .iter()
        .enumerate()
        .map(|(index, step)| {
            let pane = solved.pane_of(&step.name);
            let source = match step.kind {
                BlockKind::Tabs => "one tab for each world of the server".to_owned(),
                BlockKind::Editor => {
                    "the text that the player types for the current world".to_owned()
                }
                BlockKind::Statusline => "the segments of the current world".to_owned(),
                BlockKind::Output => shown(&step.name, &layout.table(&step.name)),
            };
            Described {
                name: step.name.clone(),
                kind: step.kind.word(),
                line: index + 1,
                area: pane.map_or_else(Area::default, |pane| pane.area),
                front: pane.is_none_or(|pane| {
                    pane.blocks
                        .first()
                        .is_some_and(|block| block.name == step.name)
                }),
                source,
            }
        })
        .collect()
}
