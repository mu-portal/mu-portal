//! The writer: from a tree to a plan that builds the same tree.

use super::step::{BlockName, Dir, PartSize, Place, Side, Step};
use super::tree::{Block, Node, Part};

/// Whether a block of `node` can stand for it. `sized` is the direction of the split in which the
/// part of `node`, or a part around it that `node` stands for, has a size. The line of the block
/// carries that size, so the block must take one in that direction.
pub(super) fn stands(node: &Node, sized: Option<Dir>) -> bool {
    match node {
        Node::Pane(blocks) => blocks
            .first()
            .is_some_and(|block| sized.is_none_or(|dir| block.kind.row().size.takes_part(dir))),
        Node::Split { parts, .. } => parts
            .iter()
            .any(|part| part.size.is_none() && stands(&part.node, sized)),
    }
}

/// The part of a split that the other parts are placed beside: the first part with no size
/// whose block can stand for the split.
fn anchor_index(parts: &[Part], sized: Option<Dir>) -> usize {
    parts
        .iter()
        .position(|part| part.size.is_none() && stands(&part.node, sized))
        .unwrap_or(0)
}

/// The block that stands for a node: the first block of the anchor part, down to a pane.
fn rep(node: &Node, sized: Option<Dir>) -> Option<&Block> {
    match node {
        Node::Pane(blocks) => blocks.first(),
        Node::Split { parts, .. } => rep(&parts[anchor_index(parts, sized)].node, sized),
    }
}

fn step(block: &Block, place: Place, size: Option<PartSize>) -> Step {
    Step {
        kind: block.kind,
        name: block.name.clone(),
        place,
        size,
        max: block.max,
    }
}

fn beside(side: Side, anchor: &BlockName) -> Place {
    Place::Beside {
        side,
        anchors: vec![anchor.clone()],
    }
}

/// Writes the inside of `node`, whose block `rep(node)` is already placed as one pane. `sized`
/// is as in [`stands`].
fn expand(node: &Node, sized: Option<Dir>, plan: &mut Vec<Step>) {
    match node {
        Node::Pane(blocks) => {
            if let [first, rest @ ..] = blocks.as_slice() {
                for block in rest {
                    plan.push(step(block, Place::With(first.name.clone()), None));
                }
            }
        }
        Node::Split { dir, parts } => {
            let anchor = anchor_index(parts, sized);
            let Some(anchor_block) = rep(&parts[anchor].node, sized) else {
                return;
            };
            let (before, after) = match dir {
                Dir::Rows => (Side::Above, Side::Below),
                Dir::Columns => (Side::Left, Side::Right),
            };
            // Each line puts its block next to the anchor. So the parts before the anchor go
            // in order, and the parts after it go from the last one.
            let order = (0..anchor)
                .map(|index| (index, before))
                .chain((anchor + 1..parts.len()).rev().map(|index| (index, after)));
            for (index, side) in order {
                let part_sized = parts[index].size.map(|_| *dir);
                if let Some(block) = rep(&parts[index].node, part_sized) {
                    plan.push(step(
                        block,
                        beside(side, &anchor_block.name),
                        parts[index].size,
                    ));
                }
            }
            for (index, part) in parts.iter().enumerate() {
                let part_sized = if index == anchor {
                    sized
                } else {
                    part.size.map(|_| *dir)
                };
                expand(&part.node, part_sized, plan);
            }
        }
    }
}

/// The plan of `tree`.
pub(super) fn plan(tree: &Node) -> Vec<Step> {
    let mut plan = Vec::new();
    if let Some(first) = rep(tree, None) {
        plan.push(step(first, Place::First, None));
        expand(tree, None, &mut plan);
    }
    plan
}
