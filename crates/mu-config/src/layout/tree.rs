//! The tree of a layout, and how a plan builds it.

use super::block::{BlockKind, SizeRule};
use super::step::{
    BlockName, Dir, EDITOR_MAX, PERCENT_MAX, PERCENT_MIN, PartSize, Place, Side, Size, Step,
};
use super::{LEVELS_MAX, LayoutError, write};

/// One block in a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The kind of the block.
    pub kind: BlockKind,
    /// Its name.
    pub name: BlockName,
    /// The `max` of an editor whose line gives one.
    pub max: Option<u16>,
}

/// One part of a split.
#[derive(Clone, Debug)]
pub struct Part {
    /// The size of the part. A part with none shares the rest of the split.
    pub size: Option<PartSize>,
    /// The block whose line made the part, and so carries its size. The part of an anchor has
    /// none.
    pub owner: Option<BlockName>,
    /// What the part holds.
    pub node: Node,
}

/// Two parts are the same part of the screen if they have the same size and hold the same
/// node. The owner says which line carries the size, and is no part of the screen.
impl PartialEq for Part {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.node == other.node
    }
}

impl Eq for Part {}

/// A node of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// One or more blocks in one rectangle. More than one is a stack.
    Pane(Vec<Block>),
    /// Two or more parts in one direction.
    Split {
        /// The direction.
        dir: Dir,
        /// The parts, from the top or from the left.
        parts: Vec<Part>,
    },
}

impl Node {
    /// Each block of the tree, from the top left.
    pub fn blocks(&self) -> Box<dyn Iterator<Item = &Block> + '_> {
        match self {
            Self::Pane(blocks) => Box::new(blocks.iter()),
            Self::Split { parts, .. } => Box::new(parts.iter().flat_map(|part| part.node.blocks())),
        }
    }

    /// The count of the levels of splits: 0 for a pane, and 1 for a split of panes.
    #[must_use]
    pub fn levels(&self) -> usize {
        match self {
            Self::Pane(_) => 0,
            Self::Split { parts, .. } => {
                1 + parts
                    .iter()
                    .map(|part| part.node.levels())
                    .max()
                    .unwrap_or(0)
            }
        }
    }

    /// Whether a part of the tree has a size from the line of `owner`.
    pub(super) fn sized_by(&self, owner: &BlockName) -> bool {
        match self {
            Self::Pane(_) => false,
            Self::Split { parts, .. } => parts.iter().any(|part| {
                (part.size.is_some() && part.owner.as_ref() == Some(owner))
                    || part.node.sized_by(owner)
            }),
        }
    }

    /// The path to the pane that holds `name`: the index of a part at each split.
    pub(super) fn path_of(&self, name: &BlockName) -> Option<Vec<usize>> {
        match self {
            Self::Pane(blocks) => blocks
                .iter()
                .any(|block| &block.name == name)
                .then(Vec::new),
            Self::Split { parts, .. } => parts.iter().enumerate().find_map(|(index, part)| {
                let mut path = part.node.path_of(name)?;
                path.insert(0, index);
                Some(path)
            }),
        }
    }

    pub(super) fn at_mut(&mut self, path: &[usize]) -> &mut Self {
        match (self, path) {
            (Self::Split { parts, .. }, [first, rest @ ..]) => parts[*first].node.at_mut(rest),
            (node, _) => node,
        }
    }

    fn pane(block: Block) -> Self {
        Self::Pane(vec![block])
    }

    /// Puts `new` on `side` of the node at `path`.
    fn put_beside(&mut self, path: &[usize], side: Side, new: Part) {
        if let [parent @ .., index] = path
            && let Self::Split { dir, parts } = self.at_mut(parent)
            && *dir == side.dir()
        {
            let at = if side.before() { *index } else { index + 1 };
            parts.insert(at, new);
            return;
        }
        let target = self.at_mut(path);
        let old = Part {
            size: None,
            owner: None,
            node: std::mem::replace(target, Self::Pane(Vec::new())),
        };
        let parts = if side.before() {
            vec![new, old]
        } else {
            vec![old, new]
        };
        *target = Self::Split {
            dir: side.dir(),
            parts,
        };
    }
}

/// A size that a change drops, with the block whose line gave it.
pub type LostSize = (BlockName, PartSize);

/// Takes the size of `part` away, and puts it on `lost` if it had one.
fn lose(part: &mut Part, lost: &mut Vec<LostSize>) {
    if let (Some(owner), Some(size)) = (&part.owner, part.size.take()) {
        lost.push((owner.clone(), size));
    }
}

/// The tree with no block `name`. An empty pane and a split of one part go away, and a split never
/// holds a split of its own direction. The result is `None` if `name` was the only block.
///
/// `lost` gets each size that goes from a part whose blocks stay: the split in the part joins the
/// split around it, or no block can stand for the part with that size. A split that is left with
/// one part drops the size of that part. If each part of a split has a size, the first one loses
/// its size.
pub(super) fn without(node: Node, name: &BlockName, lost: &mut Vec<LostSize>) -> Option<Node> {
    match node {
        Node::Pane(mut blocks) => {
            blocks.retain(|block| &block.name != name);
            (!blocks.is_empty()).then_some(Node::Pane(blocks))
        }
        Node::Split { dir, parts } => {
            let mut kept: Vec<Part> = Vec::new();
            for mut part in parts {
                let node = std::mem::replace(&mut part.node, Node::Pane(Vec::new()));
                match without(node, name, lost) {
                    None => {}
                    Some(Node::Split {
                        dir: inner_dir,
                        parts: inner,
                    }) if inner_dir == dir => {
                        lose(&mut part, lost);
                        kept.extend(inner);
                    }
                    Some(node) => {
                        if !write::stands(&node, part.size.map(|_| dir)) {
                            lose(&mut part, lost);
                        }
                        part.node = node;
                        kept.push(part);
                    }
                }
            }
            if kept.len() < 2 {
                return kept.pop().map(|mut part| {
                    lose(&mut part, lost);
                    part.node
                });
            }
            if kept.iter().all(|part| part.size.is_some()) {
                lose(&mut kept[0], lost);
            }
            Some(Node::Split { dir, parts: kept })
        }
    }
}

/// The block that one step makes, after a check of its sizes.
fn made(step: &Step, line: usize) -> Result<Block, LayoutError> {
    let bad = |size: Size, reason: &str| Err(LayoutError::at(line, size.to_string(), reason));
    let part = step.size.map(Size::Part);
    let max = step.max.map(Size::Max);
    for size in [part, max].into_iter().flatten() {
        let in_range = match size {
            Size::Part(PartSize::Percent(percent)) => {
                (PERCENT_MIN..=PERCENT_MAX).contains(&percent)
            }
            Size::Part(PartSize::Cells(cells)) => cells >= 1,
            Size::Max(rows) => (1..=EDITOR_MAX).contains(&rows),
        };
        if !in_range {
            return bad(
                size,
                "bad size: a percent is from 10% to 90%, a count is from 1, and `max` is from 1 to 100",
            );
        }
    }
    let rule = step.kind.row().size;
    if let Some(size) = part.or(max)
        && rule == SizeRule::OneRow
    {
        return bad(
            size,
            &format!("bad size: `{}` always takes 1 row", step.kind.word()),
        );
    }
    if let Some(size) = max
        && rule != SizeRule::Editor
    {
        return bad(size, "bad size: only an editor takes `max`");
    }
    if let Some(size) = part
        && !step.takes_size()
    {
        let reason = if rule == SizeRule::Editor {
            "bad size: an editor here takes only a `max`, such as `max 3`. It takes a width left or right of a block, or at the left or right edge"
        } else {
            "bad size: only a block beside another or at an edge takes a size"
        };
        return bad(size, reason);
    }
    Ok(Block {
        kind: step.kind,
        name: step.name.clone(),
        max: step.max,
    })
}

fn path_to(root: &Node, anchor: &BlockName, line: usize) -> Result<Vec<usize>, LayoutError> {
    root.path_of(anchor)
        .ok_or_else(|| LayoutError::at(line, anchor.as_str(), "no earlier line places this anchor"))
}

/// Applies the step of line `line` to the tree.
pub(super) fn apply(root: &mut Option<Node>, step: &Step, line: usize) -> Result<(), LayoutError> {
    let block = made(step, line)?;
    let Some(tree) = root else {
        if step.place != Place::First {
            return Err(LayoutError::at(
                line,
                step.kind.word(),
                "the first line is one block with no place",
            ));
        }
        *root = Some(Node::pane(block));
        return Ok(());
    };
    if tree.blocks().any(|each| each.name == step.name) {
        return Err(LayoutError::at(
            line,
            step.name.as_str(),
            "an earlier line places a block with this name, so give this block its own name with `as`",
        ));
    }
    let new = Part {
        size: step.size,
        owner: Some(block.name.clone()),
        node: Node::pane(block.clone()),
    };
    match &step.place {
        Place::First => {
            return Err(LayoutError::at(
                line,
                step.kind.word(),
                "unknown form: only the first line has no place",
            ));
        }
        Place::With(anchor) => {
            let path = path_to(tree, anchor, line)?;
            let Node::Pane(blocks) = tree.at_mut(&path) else {
                return Err(LayoutError::at(
                    line,
                    anchor.as_str(),
                    "the anchor has no pane",
                ));
            };
            let stacks = |kind: BlockKind| kind.row().stacks;
            if !stacks(step.kind) || !blocks.iter().all(|each| stacks(each.kind)) {
                return Err(LayoutError::at(
                    line,
                    step.kind.word(),
                    "only `output` blocks share a pane",
                ));
            }
            blocks.push(block);
        }
        Place::At(edge) => {
            let side = edge.side();
            match tree {
                Node::Split { dir, parts } if *dir == side.dir() => {
                    let at = if side.before() { 0 } else { parts.len() };
                    parts.insert(at, new);
                }
                _ => tree.put_beside(&[], side, new),
            }
        }
        Place::Beside { side, anchors } => beside(tree, *side, anchors, new, line)?,
    }
    if tree.levels() > LEVELS_MAX {
        return Err(LayoutError::at(
            line,
            step.name.as_str(),
            format!("a layout has at most {LEVELS_MAX} levels of splits"),
        ));
    }
    Ok(())
}

fn beside(
    tree: &mut Node,
    side: Side,
    anchors: &[BlockName],
    new: Part,
    line: usize,
) -> Result<(), LayoutError> {
    if let Some(twice) = anchors
        .iter()
        .enumerate()
        .find_map(|(index, anchor)| anchors[..index].contains(anchor).then_some(anchor))
    {
        return Err(LayoutError::at(
            line,
            twice.as_str(),
            "the line names this anchor twice",
        ));
    }
    let paths = anchors
        .iter()
        .map(|anchor| path_to(tree, anchor, line))
        .collect::<Result<Vec<_>, _>>()?;
    // A caller can make a step with no anchor, which no sentence gives.
    let Some(first) = paths.first() else {
        return Err(LayoutError::at(
            line,
            new.owner.as_ref().map_or("", BlockName::as_str),
            "a place beside needs an anchor",
        ));
    };
    let common = (0..first.len())
        .find(|&depth| paths.iter().any(|path| path.get(depth) != first.get(depth)))
        .unwrap_or(first.len());
    let shared = &first[..common];
    if paths.iter().any(|path| path.len() == common) {
        // Every anchor is in one pane.
        tree.put_beside(shared, side, new);
        return Ok(());
    }
    let mut indexes: Vec<usize> = paths.iter().map(|path| path[common]).collect();
    indexes.sort_unstable();
    indexes.dedup();
    let (low, high) = (indexes[0], indexes[indexes.len() - 1]);
    let names = || crate::names::listed(anchors);
    if high - low + 1 != indexes.len() {
        return Err(LayoutError::at(
            line,
            names(),
            "these anchors are not neighbors in one split",
        ));
    }
    let Node::Split { dir, parts } = tree.at_mut(shared) else {
        return Err(LayoutError::at(
            line,
            names(),
            "these anchors share no split",
        ));
    };
    if *dir == side.dir() {
        let at = if side.before() { low } else { high + 1 };
        parts.insert(at, new);
        return Ok(());
    }
    if indexes.len() == parts.len() {
        tree.put_beside(shared, side, new);
        return Ok(());
    }
    if parts[low..=high].iter().all(|part| part.size.is_some()) {
        return Err(LayoutError::at(
            line,
            names(),
            "one of these anchors must have no size",
        ));
    }
    let wrapped: Vec<Part> = parts.drain(low..=high).collect();
    let old = Part {
        size: None,
        owner: None,
        node: Node::Split {
            dir: *dir,
            parts: wrapped,
        },
    };
    let inner = if side.before() {
        vec![new, old]
    } else {
        vec![old, new]
    };
    parts.insert(
        low,
        Part {
            size: None,
            owner: None,
            node: Node::Split {
                dir: side.dir(),
                parts: inner,
            },
        },
    );
    Ok(())
}
